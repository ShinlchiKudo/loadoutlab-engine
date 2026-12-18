//! Drawing with wgpu: talks to the graphics card and puts each frame on the screen.

use std::sync::Arc;

use wgpu::util::DeviceExt;
use winit::event_loop::OwnedDisplayHandle;
use winit::window::Window;

use crate::camera::Camera;
use crate::mesh::{Mesh, Vertex};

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

    /// The fixed camera at the player's seat.
    camera: Camera,

    /// The camera's matrix on the graphics card; the shader reads it.
    camera_buffer: wgpu::Buffer,

    /// Hands the camera buffer to the shader (`@group(0) @binding(0)` in mesh.wgsl).
    camera_bind_group: wgpu::BindGroup,

    /// The recipe for drawing meshes: which shader, which corner layout, which output format.
    pipeline: wgpu::RenderPipeline,

    /// The table top: a green rectangle, for now.
    table: Mesh,

    /// The card: for now a white rectangle in the middle of the table.
    card: Mesh,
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
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .expect("could not open the graphics card");
        // The default config uses VSync, so a frame waits for the screen's refresh.
        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("the surface does not fit this graphics card");
        surface.configure(&device, &config);
        let camera = Camera::new(config.width, config.height);
        let (camera_buffer, camera_layout, camera_bind_group) =
            create_camera_binding(&device, &camera);
        let pipeline = create_mesh_pipeline(&device, config.format, &camera_layout);
        // The table top: 1.6 × 0.9 m, in table green.
        let table = Mesh::rectangle(&device, "table", 1.6, 0.9, [0.05, 0.3, 0.15]);
        // A playing card: 63 × 88 mm.
        let card = Mesh::rectangle(&device, "card", 0.063, 0.088, [0.95, 0.95, 0.9]);
        Self {
            surface,
            device,
            queue,
            config,
            camera,
            camera_buffer,
            camera_bind_group,
            pipeline,
            table,
            card,
        }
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
        // The camera follows the window's new shape, so nothing gets stretched.
        self.camera.resize(width, height);
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::bytes_of(&self.camera.view_projection()),
        );
    }

    /// Draws one frame: fills the window with the room's color, draws the table, then the card.
    pub fn render(&mut self) {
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
        // The render pass lives in its own block, so it ends before encoder.finish().
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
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
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            // No depth yet (step 2e): what is drawn last lies on top, so the card comes last.
            self.table.draw(&mut pass);
            self.card.draw(&mut pass);
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
    }
}

/// Builds the render pipeline for the meshes: loads the shader and says how to draw.
fn create_mesh_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    camera_layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    // include_wgsl! puts the shader file into the program when it is compiled.
    let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/mesh.wgsl"));
    // The layout lists the data the shader reads (bind groups): group 0 is the camera.
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("mesh layout"),
        bind_group_layouts: &[Some(camera_layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("mesh"),
        layout: Some(&layout),
        // The vertex shader reads the corners from one vertex buffer of `Vertex`.
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(Vertex::layout())], // new in wgpu 31
        },
        // Every 3 corners make one triangle; the default does exactly that.
        primitive: wgpu::PrimitiveState::default(),
        // No depth yet; that comes in step 2e.
        depth_stencil: None,
        // One sample per pixel, no smoothing of the edges.
        multisample: wgpu::MultisampleState::default(),
        // The fragment shader colors the pixels and writes into the surface's format.
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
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
