//! Drawing with wgpu: talks to the graphics card and puts each frame on the screen.

use std::sync::Arc;

use winit::event_loop::OwnedDisplayHandle;
use winit::window::Window;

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

    /// The recipe for drawing the triangle: which shader, which output format.
    pipeline: wgpu::RenderPipeline,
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
        let pipeline = create_triangle_pipeline(&device, config.format);
        Self {
            surface,
            device,
            queue,
            config,
            pipeline,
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
    }

    /// Draws one frame: fills the window with table green and draws the triangle.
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
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.05,
                            g: 0.3,
                            b: 0.15,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            // 3 corners (vertex_index 0..3), 1 copy of the triangle.
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
    }
}

/// Builds the render pipeline for the triangle: loads the shader and says how to draw.
fn create_triangle_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    // include_wgsl! puts the shader file into the program when it is compiled.
    let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/triangle.wgsl"));
    // The layout lists the data the shader reads (bind groups); the triangle needs none yet.
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("triangle layout"),
        bind_group_layouts: &[],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("triangle"),
        layout: Some(&layout),
        // The vertex shader places the corners; no vertex buffers yet.
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        // Every 3 corners make one triangle; the default does exactly that.
        primitive: wgpu::PrimitiveState::default(),
        // No depth yet; that comes in step 2d.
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
