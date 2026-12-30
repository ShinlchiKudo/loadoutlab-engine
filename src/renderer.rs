//! Drawing with wgpu: talks to the graphics card and puts each frame on the screen.

use std::io;
use std::sync::Arc;

use glam::{Mat4, Vec2, Vec3, Vec4};
use image::RgbaImage;
use wgpu::util::DeviceExt;
use winit::event_loop::OwnedDisplayHandle;
use winit::window::Window;

use crate::camera::Camera;
use crate::dlss::{self, Dlss, Nvidia};
use crate::font::{FontId, Fonts};
use crate::label::Label;
use crate::light::{Frame, Light};
use crate::mesh::Mesh;
use crate::object::Object;
use crate::overlay::{Area, Layers, Overlay};
use crate::picture::Picture;
use crate::plate::Plate;
use crate::projector::Projector;
use crate::scene::{self, Scene};
use crate::shadow::ShadowMap;
use crate::smoothing::{self, DlssQuality, Smoothing};
use crate::taa::{self, Fresh, Taa};
use crate::texture::{self, Layer, Texture};
use crate::video::VideoFrame;
use crate::window::Canvas;

/// The pixel format of the depth buffer: one 32-bit float per pixel.
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Bytes of immediates per draw call: one `ObjectData`.
const IMMEDIATE_SIZE: u32 = std::mem::size_of::<ObjectData>() as u32;

/// The shader fot everything at the table. include_str! puts the files into the programm wehn it is
/// compiled. mesh.wgsl comes firs, so its line numbers in error messages are right.
pub(crate) const SHADER: &str = concat! (
    include_str!("shaders/mesh.wgsl"),
    include_str!("shaders/light.wgsl"),
    include_str!("shaders/shadow.wgsl"),
);

/// What the shader gets with every object, in the same order as `ObjectData` in mesh.wgsl.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct ObjectData {
    transform: [Vec4; 3],   // Moves the shape to its place at the table,
    before: [Vec4; 3],      // and to where it was in the last frame.
    shine: [f32; 4],        // How the lamp mirrors in it.
}

impl ObjectData {
    /// `before` is the transform of the object in the last frame.
    fn new(object: &Object, before: Mat4, texture: &Texture) -> Self {
        Self {
            transform: rows(object.transform),
            before: rows(before),
            shine: texture.shine.pack(),
        }
    }
}

/// The first three rows of a transform. The fourth is always (0, 0, 0, 1), and without it two
/// transforms fit into the 128 bytes of immediates that every graphics card has.
fn rows(transform: Mat4) -> [Vec4; 3] {
    let transform = transform.transpose();
    [transform.x_axis, transform.y_axis, transform.z_axis]
}

/// The opened graphics card and the part of the window it draws into.
pub(crate) struct Card {
    pub(crate) surface: wgpu::Surface<'static>,
    pub(crate) adapter: wgpu::Adapter,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
}

impl Card {
    /// Looks for a graphics card that fits the window and opens it with `open`, which gets the
    /// card and what the engine needs from it. Returns None if there is none or `open` can't do it.
    pub(crate) fn open(
        instance: &wgpu::Instance,
        window: &Arc<Window>,
        open: impl FnOnce(
            &wgpu::Adapter,
            &wgpu::DeviceDescriptor,
        ) -> Option<(wgpu::Device, wgpu::Queue)>,
    ) -> Option<Self> {
        let surface = instance.create_surface(Canvas(window.clone())).ok()?;
        // wgpu's setup functions are async; block_on simply waits for the answer.
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .ok()?;
        // Immediates must be switched on: room for one `ObjectData` per draw call. The other
        // feature allows more kinds of edge smoothing; a card without it still works.
        let wishes = wgpu::DeviceDescriptor {
            required_features: wgpu::Features::IMMEDIATES
                | (adapter.features() & smoothing::CARD_FORMATS),
            required_limits: wgpu::Limits {
                max_immediate_size: IMMEDIATE_SIZE,
                ..Default::default()
            },
            ..Default::default()
        };
        let (device, queue) = open(&adapter, &wishes)?;
        Some(Self {
            surface,
            adapter,
            device,
            queue,
        })
    }
}

/// Everything needed to draw into the window.
pub struct Renderer {
    /// The part of the window wgpu draws into.
    surface: wgpu::Surface<'static>,

    /// The opened graphics card; creates buffers, textures and command lists.
    device: wgpu::Device,

    /// Sends finished command lists to the graphics card.
    queue: wgpu::Queue,

    /// Size and pixel format of the surface; changed when the window is resized.
    config: wgpu::SurfaceConfiguration,

    /// The depth buffer: for every sample of the 3D picture, how far away the nearest thing
    /// drawn so far is.
    depth_view: wgpu::TextureView,

    /// The kinds of edge smoothing this graphics card can do, and the one that is used.
    smoothings: Vec<Smoothing>,
    smoothing: Smoothing,

    /// The colors of all samples; `None` when every pixel has only one.
    samples: Option<wgpu::TextureView>,

    /// The resolution the player chose for the 3D picture; `None` is the one of the window.
    resolution: Option<(u32, u32)>,

    /// The 3D picture, when it has another resolution than the window.
    scene: Option<Scene>,

    /// The recipe for stretching that picture over the window.
    stretch: wgpu::RenderPipeline,

    /// The new frame, while the edge smoothing mixes it with the ones before.
    fresh: Option<Fresh>,

    /// The mixes of TAA while it is on, and how they are made.
    taa: Option<Taa>,
    taa_recipes: taa::Recipes,

    /// NVIDIA's part of the graphics card, if it has one, and DLAA or DLSS while it is on.
    nvidia: Option<Nvidia>,
    dlss: Option<Dlss>,
    dlss_quality: DlssQuality,

    /// Where the game is seen from.
    camera: Camera,

    /// The light over the table.
    light: Light,

    /// The table as the lamp sees it, for the shadows.
    shadows: ShadowMap,

    /// The camera and the light on the graphics card; the shader reads them (`Frame`).
    camera_buffer: wgpu::Buffer,

    /// Hands the camera buffer to the shader (`@group(0) @binding(0)` in light.wgsl).
    camera_bind_group: wgpu::BindGroup,

    /// The socket every texture is plugged into (`@group(1)` in mesh.wgsl).
    texture_layout: wgpu::BindGroupLayout,

    /// How the shader reads textures; shared by all that don't repeat.
    sampler: wgpu::Sampler,

    /// The same for textures that repeat beyond their edges.
    tile_sampler: wgpu::Sampler,

    /// The shader for everything at the table and the data it reads. Another edge smoothing
    /// needs new recipes made of them.
    shader: wgpu::ShaderModule,
    mesh_layout: wgpu::PipelineLayout,

    /// The recipes for drawing meshes, one for every layer: which shader, which corner layout,
    /// which output format.
    pipelines: Vec<(Layer, wgpu::RenderPipeline)>,

    /// Draws the labels over the finished 3D picture.
    overlay: Overlay,

    /// Shows a video instead of the 3D picture; only there while one plays.
    projector: Option<Projector>,
}

impl Renderer {
    /// Opens the graphics card and connects it to the window. `id` is the number of the game.
    pub fn new(window: Arc<Window>, display: OwnedDisplayHandle, id: Option<u128>) -> Self {
        let size = window.inner_size();
        // First with NVIDIA's extras. If that doesn't work, every other card will do.
        let (card, nvidia) = match id.and_then(|id| dlss::open(&window, id)) {
            Some((card, nvidia)) => (card, Some(nvidia)),
            None => {
                let wishes = wgpu::InstanceDescriptor::new_with_display_handle(Box::new(display));
                let instance = wgpu::Instance::new(wishes);
                let card = Card::open(&instance, &window, |adapter, wishes| {
                    pollster::block_on(adapter.request_device(wishes)).ok()
                });
                (card.expect("could not open a graphics card"), None)
            }
        };
        let Card {
            surface,
            adapter,
            device,
            queue,
        } = card;
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("the surface does not fit this graphics card");
        // The default config takes whatever the driver names first, and that isn't always VSync.
        config.present_mode = present_mode(true);
        surface.configure(&device, &config);
        let formats = [config.format, DEPTH_FORMAT];
        let smoothings = smoothing::possible(&adapter, &device, formats, nvidia.is_some());
        let smoothing = Smoothing::Off;
        let window = (config.width, config.height);
        let depth_view = smoothing::create_target(&device, "depth", window, 1, DEPTH_FORMAT);
        let camera = Camera::new(config.width, config.height);
        let (camera_buffer, camera_layout, camera_bind_group) =
            create_camera_binding(&device, &Frame::new(&camera, &Light::default()));
        let texture_layout = texture::create_layout(&device);
        let sampler = texture::create_sampler(&device, wgpu::AddressMode::ClampToEdge);
        let tile_sampler = texture::create_sampler(&device, wgpu::AddressMode::Repeat);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("mesh.wgsl, light.wgsl and shadow.wgsl"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let shadows = ShadowMap::new(
            &device,
            &shader,
            &camera_layout,
            &texture_layout,
            IMMEDIATE_SIZE,
        );
        let layouts = [&camera_layout, &texture_layout, shadows.layout()];
        let mesh_layout = create_mesh_layout(&device, layouts);
        let pipelines =
            create_mesh_pipelines(&device, config.format, &shader, &mesh_layout, smoothing);
        let overlay = Overlay::new(&device, config.format, &texture_layout);
        let stretch = scene::create_pipeline(&device, config.format, &texture_layout);
        let taa_recipes = taa::Recipes::new(&device, config.format, &texture_layout);
        Self {
            surface,
            device,
            queue,
            config,
            depth_view,
            smoothings,
            smoothing,
            samples: None,
            resolution: None,
            scene: None,
            stretch,
            fresh: None,
            taa: None,
            taa_recipes,
            nvidia,
            dlss: None,
            dlss_quality: DlssQuality::Quality,
            camera,
            light: Light::default(),
            shadows,
            camera_buffer,
            camera_bind_group,
            texture_layout,
            sampler,
            tile_sampler,
            shader,
            mesh_layout,
            pipelines,
            overlay,
            projector: None,
        }
    }

    /// The opened graphics card, for building meshes.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// Copies an image to the graphics card as a texture.
    pub fn create_texture(&self, label: &str, image: RgbaImage) -> Texture {
        self.texture(&self.sampler, label, image)
    }

    /// The same for an image that repeats beyond its edges.
    pub fn create_tiles(&self, label: &str, image: RgbaImage) -> Texture {
        self.texture(&self.tile_sampler, label, image)
    }

    fn texture(&self, sampler: &wgpu::Sampler, label: &str, image: RgbaImage) -> Texture {
        Texture::new(
            &self.device,
            &self.queue,
            &self.texture_layout,
            sampler,
            label,
            image,
        )
    }

    /// Text on 3D surfaces uses the first font of the labels.
    pub(crate) fn text_image(&self, text: &str, color: [u8; 3]) -> Option<RgbaImage> {
        self.overlay.fonts()?.text_image(text, color)
    }

    /// Takes a font for labels from the bytes of a font file.
    pub fn add_font(&mut self, bytes: &[u8]) -> io::Result<FontId> {
        self.overlay.add_font(bytes, |bytes| {
            Fonts::new(&self.device, &self.texture_layout, &self.sampler, bytes)
        })
    }

    /// Converts label units back to camera coordinates before intersecting the plane.
    pub(crate) fn point_at_height(&self, point: Vec2, height: f32) -> Option<Vec3> {
        let pixels = self.area().to_pixels(point);
        let x = 2.0 * pixels.x / self.config.width as f32 - 1.0;
        let y = 1.0 - 2.0 * pixels.y / self.config.height as f32;
        self.camera.point_at_height(x, y, height)
    }

    /// Where a point at the table appears on the screen, in the units of the labels.
    pub fn screen_position(&self, point: Vec3) -> Vec2 {
        // The camera's matrix gives -1 to 1 in both directions, with y pointing up;
        // pixels count from the top left corner, with y pointing down.
        let clip = self.camera.view_projection().project_point3(point);
        let pixels = Vec2::new(
            (clip.x + 1.0) / 2.0 * self.config.width as f32,
            (1.0 - clip.y) / 2.0 * self.config.height as f32,
        );
        self.area().to_units(pixels)
    }

    /// Where a label lies with its plate: its top left corner and its size, in the units of
    /// the labels. `None` before a font is loaded.
    pub fn label_bounds(&self, label: &Label) -> Option<(Vec2, Vec2)> {
        self.overlay.label_bounds(label, self.area())
    }

    /// A point in the window, from pixels to the units of the labels.
    pub fn to_units(&self, pixels: Vec2) -> Vec2 {
        self.area().to_units(pixels)
    }

    /// The top left and the bottom right corner of the window, in the units of the labels.
    pub fn corners(&self) -> (Vec2, Vec2) {
        self.area().corners()
    }

    /// How the 1920 x 1080 units of the labels fit into the window.
    fn area(&self) -> Area {
        Area::new(self.config.width, self.config.height)
    }

    /// Moves the camera and hands its new matrix to the shader.
    pub fn set_camera(&mut self, eye: Vec3, target: Vec3) {
        self.camera.look(eye, target);
        self.write_camera();
    }

    /// Changes the light an hands it to the shader.
    pub fn set_light(&mut self, light: Light) {
        self.light = light;
        self.write_camera();
        self.changed();
    }

    /// Something looks different now without having moved. TAA has to know that.
    pub fn changed(&mut self) {
        if let Some(fresh) = &mut self.fresh {
            fresh.changed();
        }
    }

    /// Covers the table with a black window for a video.
    pub fn start_video(&mut self) {
        self.projector = Some(Projector::new(&self.device, self.config.format));
    }

    /// Shows this picture of the video from now on.
    pub fn show_video(&mut self, frame: &VideoFrame) {
        if let Some(projector) = &mut self.projector {
            projector.show(&self.device, &self.queue, frame);
        }
    }

    /// The table can be seen again.
    pub fn end_video(&mut self) {
        self.projector = None;
    }

    /// Adapts the surface to a new window size.
    pub fn resize(&mut self, width: u32, height: u32) {
        // A minimized window has size 0; the surface can't have that size.
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.fit_scene();
        // The camera follows the window's new shape, so nothing gets stretched.
        self.camera.resize(width, height);
        self.write_camera();
    }

    /// Turns VSync on or off.
    pub fn set_vsync(&mut self, on: bool) {
        let mode = present_mode(on);
        if self.config.present_mode != mode {
            self.config.present_mode = mode;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// Sets the resolution of the 3D picture; `None` is the one of the window.
    pub fn set_resolution(&mut self, resolution: Option<(u32, u32)>) {
        if self.resolution != resolution {
            self.resolution = resolution;
            self.fit_scene();
        }
    }

    /// The kinds of edge smoothing this graphics card can do.
    pub fn smoothings(&self) -> &[Smoothing] {
        &self.smoothings
    }

    /// Changes the edge smoothing. The recipes for drawing are made for a fixed number of
    /// samples, so they have to be made again.
    pub fn set_smoothing(&mut self, smoothing: Smoothing) {
        let smoothing = smoothing.among(&self.smoothings);
        if self.smoothing != smoothing {
            self.smoothing = smoothing;
            self.pipelines = create_mesh_pipelines(
                &self.device,
                self.config.format,
                &self.shader,
                &self.mesh_layout,
                smoothing,
            );
            self.fit_scene();
            // TAA, DLAA and DLSS shift the camera a little; without them it stands still again.
            self.write_camera();
        }
    }

    /// Changes how small DLSS draws the table.
    pub fn set_dlss_quality(&mut self, quality: DlssQuality) {
        if self.dlss_quality != quality {
            self.dlss_quality = quality;
            if self.smoothing == Smoothing::Dlss {      // While something else is on, it is only remembered.
                self.fit_scene();
            }
        }
    }

    /// Prepares the 3D picture for the size of the window and the chosen resolution. When both
    /// are the same, the objects are drawn right into the window.
    fn fit_scene(&mut self) {
        let window = (self.config.width, self.config.height);
        let size = scene::size(window, self.resolution);
        // TAA, DLAA and DLSS have pictures of their own, in every size.
        (self.fresh, self.taa, self.dlss) = (None, None, None);
        if self.smoothing.mixes() {
            self.dlss = self.create_dlss(size);
            // For DLSS the table is drawn smaller than the finished picture.
            let draw_size = self.dlss.as_ref().map_or(size, Dlss::draw_size);
            let fresh = Fresh::new(&self.device, self.config.format, DEPTH_FORMAT, draw_size);
            // When NVIDIA can't do this size, TAA takes over.
            if self.dlss.is_none() {
                self.taa = Some(Taa::new(
                    &self.device,
                    &self.taa_recipes,
                    &fresh,
                    &self.texture_layout,
                    &self.sampler,
                    size,
                ));
            }
            self.depth_view = fresh.depth().clone();
            self.fresh = Some(fresh);
            self.samples = None;
            self.scene = None;
            return;
        }
        // The depth buffer must be exactly as big as the picture and have as many samples.
        let samples = self.smoothing.samples();
        let target =
            |label, format| smoothing::create_target(&self.device, label, size, samples, format);
        self.depth_view = target("depth", DEPTH_FORMAT);
        self.samples = (samples > 1).then(|| target("samples", self.config.format));
        self.scene = (size != window).then(|| {
            Scene::new(
                &self.device,
                self.config.format,
                &self.texture_layout,
                &self.sampler,
                size,
                wgpu::TextureUsages::RENDER_ATTACHMENT,
            )
        });
    }

    /// DLAA or DLSS for a picture of this size, if it is chosen and NVIDIA can do it.
    fn create_dlss(&self, size: (u32, u32)) -> Option<Dlss> {
        let nvidia = self.nvidia.as_ref()?;
        let quality = match self.smoothing {
            Smoothing::Dlaa => None,
            Smoothing::Dlss => Some(self.dlss_quality),
            _ => return None,
        };
        let result = Scene::new(
            &self.device,
            dlss::RESULT_FORMAT,
            &self.texture_layout,
            &self.sampler,
            size,
            // NVIDIA writes into it, and empties it before the first frame.
            wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_DST,
        );
        Dlss::new(nvidia, &self.device, &self.queue, result, size, quality)
    }

    /// Writes the camera and the light into their buffer, where the shader reads them.
    fn write_camera(&self) {
        let frame = Frame::new(&self.camera, &self.light);
        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&frame));
    }

    /// Draws one frame: fills the window with the room's color, draws every object and then
    /// the plates, the pictures and the labels over it. A video covers the objects, and `blackout`
    /// says how black everything is.
    pub fn render(
        &mut self,
        meshes: &[Mesh],
        textures: &[Texture],
        objects: &[Object],
        (plates, pictures, labels): (&[Plate], &[Picture], &[Label]),
        blackout: f32,
    ) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            // The surface no longer fits the window: set it up again, skip this frame.
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            // Timeout, window hidden and so on: just skip this frame.
            _ => return,
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        // TAA, DLAA and DLSS shift the camera a little and have to know where everything was in the
        // last frame. Without them that doesn't matter.
        let places = match &mut self.fresh {
            Some(fresh) => {
                let plan = fresh.next(self.camera.view_projection(), objects);
                let sharper = self.dlss.as_ref().map_or(taa::SHARPER, Dlss::sharper);
                let frame = Frame::new(&self.camera, &self.light);
                let frame = frame.mixed(plan.shift, plan.camera, sharper);
                self.queue
                    .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&frame));
                plan.places
            }
            None => objects.iter().map(|object| object.transform).collect(),
        };
        let objects = || objects.iter().zip(places.iter().copied());
        // Plugs in the texture of an object and draws it.
        let draw = |pass: &mut wgpu::RenderPass<'_>, object: &Object, before: Mat4| {
            let texture = &textures[object.texture.0];
            pass.set_bind_group(1, texture.bind_group(), &[]);
            let data = ObjectData::new(object, before, texture);
            pass.set_immediates(0, bytemuck::bytes_of(&data));
            meshes[object.mesh.0].draw(pass);
        };
        // First the lamp looks at the table. Letters and prints are too flat for a shadow, and glass
        // lets the light through.
        if self.light.shadow.strength > 0.0 {
            let mut pass = self.shadows.begin(&mut encoder);
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            for (object, before) in objects() {
                if textures[object.texture.0].layer == Layer::Solid {
                    draw(&mut pass, object, before);
                }
            }
            drop(pass);
            self.shadows.finish(&mut encoder);
        }
        // The objects go right into the window, or first into a picture of their own.
        let picture = self.scene.as_ref().map_or(&view, Scene::view);
        // With several samples per pixel they are drawn into those. At the end of the pass the
        // graphics card mixes the samples of every pixel into the picture.
        let (target, resolve_target, store) = match &self.samples {
            Some(samples) => (samples, Some(picture), wgpu::StoreOp::Discard),
            None => (picture, None, wgpu::StoreOp::Store),
        };
        // The room behind the table: a dark brown.
        let room = wgpu::Color {
            r: 0.03,
            g: 0.02,
            b: 0.015,
            a: 1.0,
        };
        let attachment = |view, resolve_target, color, store| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(color),
                    store,
                },
            })
        };
        // They also need to know how far every pixel moved; the room doesn't.
        let attachments = match &self.fresh {
            Some(fresh) => {
                let [color, motion] = fresh.targets();
                let still = wgpu::Color::TRANSPARENT;
                vec![
                    attachment(color, None, room, wgpu::StoreOp::Store),
                    attachment(motion, None, still, wgpu::StoreOp::Store),
                ]
            }
            None => vec![attachment(target, resolve_target, room, store)],
        };
        // The render pass lives in its own block, so it ends before encoder.finish().
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main"),
                color_attachments: &attachments,
                // Every frame the depth buffer starts at 1.0, the farthest possible.
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        // Only TAA, DLAA and DLSS need the depth values after this pass.
                        store: if self.fresh.is_some() {
                            wgpu::StoreOp::Store
                        } else {
                            wgpu::StoreOp::Discard
                        },
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            pass.set_bind_group(2, self.shadows.bind_group(), &[]);
            // Letters and glass mix with what is behind them, so that has to be there first.
            for (layer, pipeline) in &self.pipelines {
                pass.set_pipeline(pipeline);
                for (object, before) in objects() {
                    if textures[object.texture.0].layer == *layer {
                        draw(&mut pass, object, before);
                    }
                }
            }
        }
        if let Some(scene) = &self.scene {
            scene.stretch(&mut encoder, &self.stretch, &view);
        }
        if let (Some(taa), Some(fresh)) = (&mut self.taa, &self.fresh) {
            taa.finish(&mut encoder, &self.taa_recipes, fresh, &view);
        }
        // All commands of this frame, in their order. NVIDIA's own ones come right after the table.
        let mut commands = Vec::new();
        if let (Some(dlss), Some(nvidia), Some(fresh)) = (&mut self.dlss, &self.nvidia, &self.fresh)
        {
            let mix = dlss.mix(nvidia, &mut encoder, fresh);
            let next = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
            commands.push(std::mem::replace(&mut encoder, next).finish());
            commands.extend(mix);
            dlss.show(&mut encoder, &self.stretch, &view);
        }
        if let Some(projector) = &self.projector {
            let window = (self.config.width, self.config.height);
            projector.draw(&mut encoder, &view, window);
        }
        // Plates, pictures and labels come last, in a render pass of their own without a depth buffer.
        let area = self.area();
        self.overlay.draw(
            &self.device,
            &self.queue,
            &mut encoder,
            &view,
            Layers {
                plates,
                pictures,
                labels,
                blackout,
                textures,
            },
            area,
        );
        commands.push(encoder.finish());
        self.queue.submit(commands);
        self.queue.present(frame);
    }
}

/// How finished frames get to the screen. With VSync they wait in line for it, which every
/// driver can do. Without it they go out as fast as the driver allows.
fn present_mode(vsync: bool) -> wgpu::PresentMode {
    if vsync {
        wgpu::PresentMode::Fifo
    } else {
        wgpu::PresentMode::AutoNoVsync
    }
}

/// Lists the data the shader reads: bind group 0 is the camera with the light, bind group 1 the
/// object's texture, bind group 2 the shadow maps, and the immediates hold an `ObjectData`.
fn create_mesh_layout(
    device: &wgpu::Device,
    layouts: [&wgpu::BindGroupLayout; 3],
) -> wgpu::PipelineLayout {
    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("mesh layout"),
        bind_group_layouts: &layouts.map(Some),
        immediate_size: IMMEDIATE_SIZE,
    })
}

/// The recipes for all layers, in the order they are drawn. They share the corners and the camera.
fn create_mesh_pipelines(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    smoothing: Smoothing,
) -> Vec<(Layer, wgpu::RenderPipeline)> {
    let samples = smoothing.samples();
    let build = |entry: &str, blend: wgpu::BlendState, write_depth: bool| {
        let mut targets = vec![Some(wgpu::ColorTargetState {
            format,
            blend: Some(blend),
            // The picture itself is never see-through.
            write_mask: wgpu::ColorWrites::COLOR,
        })];
        // For TAA, DLAA and DLSS solid things also write how far they moved. Prints move with what
        // is below them.
        if smoothing.mixes() {
            targets.push(Some(wgpu::ColorTargetState {
                format: taa::MOTION_FORMAT,
                blend: None,
                write_mask: if write_depth {
                    wgpu::ColorWrites::ALL
                } else {
                    wgpu::ColorWrites::empty()
                },
            }));
        }
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(entry),
            layout: Some(layout),
            // The vertex shader reads the corners from the buffer of a `Mesh`.
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(Mesh::layout())], // new in wgpu 31
            },
            // Every 3 corners make one triangle. Triangles seen from behind are skipped
            // (back-face culling), so a card only shows the side that faces the camera.
            primitive: wgpu::PrimitiveState {
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            // Depth: a pixel is only drawn when it is nearer than what is already there.
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(write_depth),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            // Several samples smooth the edges of shapes. An edge inside an image, like the
            // round corner of a card, needs `fs_smooth`: its alpha says how many samples count.
            multisample: wgpu::MultisampleState {
                count: samples,
                alpha_to_coverage_enabled: entry == "fs_smooth",
                ..Default::default()
            },
            // The fragment shader colors the pixels and writes into the surface's format.
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let solid = match smoothing {
        Smoothing::Off => "fs_main",
        Smoothing::Msaa2 | Smoothing::Msaa4 | Smoothing::Msaa8 => "fs_smooth",
        Smoothing::Taa | Smoothing::Dlaa | Smoothing::Dlss => "fs_moving",
    };
    let print = build("fs_text", wgpu::BlendState::ALPHA_BLENDING, false);
    // `fs_glass` has already weakened the color of the glass itself, only not what mirrors in it.
    let glass = wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING;
    vec![
        (Layer::Solid, build(solid, wgpu::BlendState::REPLACE, true)),
        (Layer::Print, print),
        (Layer::Glass, build("fs_glass", glass, false)),
    ]
}

/// Puts the camera and the light on the graphics card and describes how the shader reads them.
fn create_camera_binding(
    device: &wgpu::Device,
    frame: &Frame,
) -> (wgpu::Buffer, wgpu::BindGroupLayout, wgpu::BindGroup) {
    // UNIFORM: the shader reads it; COPY_DST: it can be overwritten when something changes.
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("camera"),
        contents: bytemuck::bytes_of(frame),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    // The layout is the socket: one uniform buffer at binding 0. The vertex shader reads the
    // camera, the fragment shader the light.
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("camera layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    // The bind group is the plug: it puts the real buffer into that socket.
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("camera"),
        layout: &layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    });
    (buffer, layout, bind_group)
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_card_has_room_for_the_data_of_an_object() {
        assert_eq!(super::IMMEDIATE_SIZE, 2 * 48 + 16);
        assert!(super::IMMEDIATE_SIZE <= 128);
    }
}
