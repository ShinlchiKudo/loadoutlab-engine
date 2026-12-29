//! The projector: shows the pictures of a video in the window, instead of the table.

use glam::Vec2;

use crate::video::VideoFrame;

/// Everything needed to show a video.
pub(crate) struct Projector {
    pipeline: wgpu::RenderPipeline,     // The recipe for drawing a picture.
    layout: wgpu::BindGroupLayout,      // The socket its three textures are plugged into.
    sampler: wgpu::Sampler,             // How the shader reads them: smooth between the pixels.
    film: Option<Film>,                 // The picture that is on; `None` before the first one.
}

/// The textures of a picture. The next one goes into the same textures.
struct Film {
    size: (u32, u32),
    textures: [wgpu::Texture; 3],       // Brightness, blue and red.
    bind_group: wgpu::BindGroup,
}

impl Projector {
    /// Prepares everything. The window stays black until the first picture.
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let layout = create_layout(device);
        Self {
            pipeline: create_pipeline(device, format, &layout),
            layout,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("video"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            film: None,
        }
    }

    /// Copies the picture to the graphics card. It is on until the next one comes.
    pub(crate) fn show(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, frame: &VideoFrame) {
        // All pictures of a video have the same size, so this happens only once.
        let size = self.film.as_ref().map(|film| film.size);
        if size != Some(frame.size) {
            self.film = Some(Film::new(device, &self.layout, &self.sampler, frame.size));
        }
        let Some(film) = &self.film else {
            return;
        };
        for (texture, pixels) in film.textures.iter().zip(&frame.planes) {
            queue.write_texture(
                texture.as_image_copy(),
                pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(texture.width()), // One byte per pixel.
                    rows_per_image: None,
                },
                texture.size(),
            );
        }
    }

    /// Draws the picture as big as it fits into the window, and black around it.
    pub(crate) fn draw(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        window: (u32, u32),
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("video"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        if let Some(film) = &self.film {
            let (corner, size) = fit(window, film.size);
            pass.set_viewport(corner.x, corner.y, size.x, size.y, 0.0, 1.0);
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &film.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

impl Film {
    /// Empty textures for pictures of this size.
    fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        size: (u32, u32),
    ) -> Self {
        let textures = VideoFrame::plane_sizes(size).map(|(width, height)| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("video"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm, // One value per pixel, exactly as it is.
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        });
        let views = textures
            .each_ref()
            .map(|texture| texture.create_view(&wgpu::TextureViewDescriptor::default()));
        let [brightness, blue, red] = views.each_ref().map(wgpu::BindingResource::TextureView);
        let sampler = wgpu::BindingResource::Sampler(sampler);
        let mut binding = 0;
        let entries = [brightness, blue, red, sampler].map(|resource| {
            binding += 1;
            wgpu::BindGroupEntry {
                binding: binding - 1,
                resource,
            }
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("video"),
            layout,
            entries: &entries,
        });
        Self {
            size,
            textures,
            bind_group,
        }
    }
}

/// Where a video lies in the window, in pixels: its top left corner and its size. All of it can be
/// seen, and it keeps its shape.
fn fit(window: (u32, u32), video: (u32, u32)) -> (Vec2, Vec2) {
    let window = Vec2::new(window.0 as f32, window.1 as f32);
    let video = Vec2::new(video.0 as f32, video.1 as f32);
    let mut size = video * (window / video).min_element();
    // 1366 x 768 isn't quite 16:9. A part of a pixel is no reason for a black line at the edge.
    if (window - size).max_element() < 1.0 {
        size = window;
    }
    // Rounded, so no edge lies between two pixels.
    let size = size.round();
    (((window - size) / 2.0).floor(), size)
}

/// The socket for a picture: its three textures and how to read them.
fn create_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let texture = wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    };
    let sampler = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
    let mut binding = 0;
    let entries = [texture, texture, texture, sampler].map(|ty| {
        binding += 1;
        wgpu::BindGroupLayoutEntry {
            binding: binding - 1,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        }
    });
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("video layout"),
        entries: &entries,
    })
}

/// The recipe for drawing a picture.
fn create_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/video.wgsl"));
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("video layout"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("video"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIDEO: (u32, u32) = (2560, 1440);

    #[test]
    fn the_whole_video_fits_into_every_window() {
        for (window, corner, size) in [
            ((2560, 1440), (0.0, 0.0), (2560.0, 1440.0)),
            ((1280, 720), (0.0, 0.0), (1280.0, 720.0)),
            // Not quite 16:9, but still without a black line at the edge.
            ((1366, 768), (0.0, 0.0), (1366.0, 768.0)),
            // A wide window has black edges at the sides, a high one above and below.
            ((3440, 1440), (440.0, 0.0), (2560.0, 1440.0)),
            ((1920, 1200), (0.0, 60.0), (1920.0, 1080.0)),
            ((1, 1), (0.0, 0.0), (1.0, 1.0)),
        ] {
            let place = (corner.into(), size.into());
            assert_eq!(fit(window, VIDEO), place, "{window:?}");
        }
    }
}
