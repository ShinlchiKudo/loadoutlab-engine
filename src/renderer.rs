//! Drawing with wgpu: talks to the graphics card and puts each frame on the screen.

use std::io;
use std::sync::Arc;

use glam::{Mat4, Vec2, Vec3};
use image::RgbaImage;
use wgpu::util::DeviceExt;
use winit::event_loop::OwnedDisplayHandle;
use winit::window::Window;

use crate::camera::Camera;
use crate::font::Font;
use crate::label::Label;
use crate::mesh::{Mesh, Vertex};
use crate::object::Object;
use crate::overlay::{Area, Overlay};
use crate::plate::Plate;
use crate::scene::{self, Scene};
use crate::texture::{self, Texture};

/// The pixel format of the depth buffer: one 32-bit float per pixel.
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Bytes of immediates per draw call: the object's transform, one 4 × 4 matrix.
const IMMEDIATE_SIZE: u32 = std::mem::size_of::<Mat4>() as u32;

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

    /// The depth buffer: for every pixel of the 3D picture, how far away the nearest thing
    /// drawn so far is.
    depth_view: wgpu::TextureView,

    /// The resolution the player chose for the 3D picture; `None` is the one of the window.
    resolution: Option<(u32, u32)>,

    /// The 3D picture, when it has another resolution than the window.
    scene: Option<Scene>,

    /// The recipe for stretching that picture over the window.
    stretch: wgpu::RenderPipeline,

    /// Where the game is seen from.
    camera: Camera,

    /// The camera's matrix on the graphics card; the shader reads it.
    camera_buffer: wgpu::Buffer,

    /// Hands the camera buffer to the shader (`@group(0) @binding(0)` in mesh.wgsl).
    camera_bind_group: wgpu::BindGroup,

    /// The socket every texture is plugged into (`@group(1)` in mesh.wgsl).
    texture_layout: wgpu::BindGroupLayout,

    /// How the shader reads textures; shared by all of them.
    sampler: wgpu::Sampler,

    /// The recipe for drawing meshes: which shader, which corner layout, which output format.
    pipeline: wgpu::RenderPipeline,
    text_pipeline: wgpu::RenderPipeline,

    /// Draws the labels over the finished 3D picture.
    overlay: Overlay,
}

impl Renderer {
    /// Opens the graphics card and connects it to the window.
    pub fn new(window: Arc<Window>, display: OwnedDisplayHandle) -> Self {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
            Box::new(display),
        ));
        let surface = instance
            .create_surface(window)
            .expect("could not create the surface");
        // wgpu's setup functions are async; block_on simply waits for the answer.
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .expect("no graphics card found");
        // Immediates must be switched on: room for one transform per draw call.
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features: wgpu::Features::IMMEDIATES,
            required_limits: wgpu::Limits {
                max_immediate_size: IMMEDIATE_SIZE,
                ..Default::default()
            },
            ..Default::default()
        }))
        .expect("could not open the graphics card");
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("the surface does not fit this graphics card");
        // The default config takes whatever the driver names first, and that isn't always VSync.
        config.present_mode = present_mode(true);
        surface.configure(&device, &config);
        let depth_view = create_depth_view(&device, config.width, config.height);
        let camera = Camera::new(config.width, config.height);
        let (camera_buffer, camera_layout, camera_bind_group) =
            create_camera_binding(&device, &camera);
        let texture_layout = texture::create_layout(&device);
        let sampler = texture::create_sampler(&device);
        let (pipeline, text_pipeline) =
            create_mesh_pipelines(&device, config.format, &camera_layout, &texture_layout);
        let overlay = Overlay::new(&device, config.format, &texture_layout);
        let stretch = scene::create_pipeline(&device, config.format, &texture_layout);
        Self {
            surface,
            device,
            queue,
            config,
            depth_view,
            resolution: None,
            scene: None,
            stretch,
            camera,
            camera_buffer,
            camera_bind_group,
            texture_layout,
            sampler,
            pipeline,
            text_pipeline,
            overlay,
        }
    }

    /// The opened graphics card, for building meshes.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// Copies an image to the graphics card as a texture.
    pub fn create_texture(&self, label: &str, image: RgbaImage) -> Texture {
        Texture::new(
            &self.device,
            &self.queue,
            &self.texture_layout,
            &self.sampler,
            label,
            image,
        )
    }

    /// Use the same font for labels and text on 3D surfaces.
    pub(crate) fn text_image(&self, text: &str, color: [u8; 3]) -> Option<RgbaImage> {
        self.overlay.font()?.text_image(text, color)
    }

    /// Takes the font for all labels from the bytes of a font file.
    pub fn set_font(&mut self, bytes: &[u8]) -> io::Result<()> {
        let font = Font::new(&self.device, &self.texture_layout, &self.sampler, bytes)?;
        self.overlay.set_font(font);
        Ok(())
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

    /// How the 1920 x 1080 units of the labels fit into the window.
    fn area(&self) -> Area {
        Area::new(self.config.width, self.config.height)
    }

    /// Moves the camera and hands its new matrix to the shader.
    pub fn set_camera(&mut self, eye: Vec3, target: Vec3) {
        self.camera.look(eye, target);
        self.write_camera();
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

    /// Prepares the 3D picture for the size of the window and the chosen resolution. When both
    /// are the same, the objects are drawn right into the window.
    fn fit_scene(&mut self) {
        let window = (self.config.width, self.config.height);
        let size = scene::size(window, self.resolution);
        // The depth buffer must be exactly as big as the picture.
        self.depth_view = create_depth_view(&self.device, size.0, size.1);
        self.scene = (size != window).then(|| {
            Scene::new(
                &self.device,
                self.config.format,
                &self.texture_layout,
                &self.sampler,
                size,
            )
        });
    }

    /// Writes the camera's current matrix into its buffer, where the shader reads it.
    fn write_camera(&self) {
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::bytes_of(&self.camera.view_projection()),
        );
    }

    /// Draws one frame: fills the window with the room's color, draws every object and then
    /// the plates and the labels over it.
    pub fn render(
        &mut self,
        meshes: &[Mesh],
        textures: &[Texture],
        objects: &[Object],
        plates: &[Plate],
        labels: &[Label],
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
        // The objects go right into the window, or first into a picture of their own.
        let target = self.scene.as_ref().map_or(&view, Scene::view);
        // The render pass lives in its own block, so it ends before encoder.finish().
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        // The room behind the table: a dark brown.
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.03,
                            g: 0.02,
                            b: 0.015,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                // Every frame the depth buffer starts at 1.0, the farthest possible.
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        // The depth values aren't needed after this frame.
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            // Blend letters only after the surface behind them has written its depth.
            for (blend, pipeline) in [(false, &self.pipeline), (true, &self.text_pipeline)] {
                pass.set_pipeline(pipeline);
                for object in objects {
                    let texture = &textures[object.texture.0];
                    if texture.blend != blend {
                        continue;
                    }
                    pass.set_bind_group(1, texture.bind_group(), &[]);
                    pass.set_immediates(0, bytemuck::bytes_of(&object.transform));
                    meshes[object.mesh.0].draw(&mut pass);
                }
            }
        }
        if let Some(scene) = &self.scene {
            scene.stretch(&mut encoder, &self.stretch, &view);
        }
        // Plates and labels come last, in a render pass of their own without a depth buffer.
        let area = self.area();
        self.overlay.draw(
            &self.device,
            &self.queue,
            &mut encoder,
            &view,
            (plates, labels),
            area,
        );
        self.queue.submit([encoder.finish()]);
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

/// Solid surfaces and text share the same vertex format and camera.
fn create_mesh_pipelines(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    camera_layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
) -> (wgpu::RenderPipeline, wgpu::RenderPipeline) {
    // include_wgsl! puts the shader file into the program when it is compiled.
    let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/mesh.wgsl"));
    // The layout lists the data the shader reads: bind group 0 is the camera, bind group 1
    // the object's texture, and the immediates hold the object's transform (see object.rs).
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("mesh layout"),
        bind_group_layouts: &[Some(camera_layout), Some(texture_layout)],
        immediate_size: IMMEDIATE_SIZE,
    });
    let build = |entry: &str, blend: wgpu::BlendState, write_depth: bool| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(entry),
            layout: Some(&layout),
            // The vertex shader reads the corners from one vertex buffer of `Vertex`.
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(Vertex::layout())], // new in wgpu 31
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
            // One sample per pixel, no smoothing of the edges.
            multisample: wgpu::MultisampleState::default(),
            // The fragment shader colors the pixels and writes into the surface's format.
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    (
        build("fs_main", wgpu::BlendState::REPLACE, true),
        build("fs_text", wgpu::BlendState::ALPHA_BLENDING, false),
    )
}

/// Puts the camera's matrix on the graphics card and describes how the shader reads it.
fn create_camera_binding(
    device: &wgpu::Device,
    camera: &Camera,
) -> (wgpu::Buffer, wgpu::BindGroupLayout, wgpu::BindGroup) {
    // UNIFORM: the shader reads it; COPY_DST: it can be overwritten when the window changes.
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("camera"),
        contents: bytemuck::bytes_of(&camera.view_projection()),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    // The layout is the socket: one uniform buffer at binding 0, read by the vertex shader.
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("camera layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX,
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

/// Creates the depth buffer for a picture of the given size.
fn create_depth_view(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("depth"),
        // Exactly as big as the picture: one depth value per pixel.
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        // Only the render pass uses it.
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    // The view keeps its texture alive, so the renderer only needs to keep the view.
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}
