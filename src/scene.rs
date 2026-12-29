//! The scene: the 3D picture in another resolution than the window's.
//!
//! In fullscreen the player can choose a resolution. The screen itself never changes; the 3D
//! picture is calculated with fewer pixels and then stretched over the window. Plates and
//! labels are drawn afterwards in the resolution of the window, so texts always stay sharp.

/// How many pixels the 3D picture gets in a window of this size. It keeps the shape of the
/// window, so nothing gets squeezed, and covers at least the chosen resolution. More pixels
/// than the window has would only cost time.
pub(crate) fn size(window: (u32, u32), resolution: Option<(u32, u32)>) -> (u32, u32) {
    let Some((width, height)) = resolution else {
        return window;
    };
    let part = (width as f32 / window.0 as f32).max(height as f32 / window.1 as f32);
    if part >= 1.0 {
        return window;
    }
    let shrink = |pixels: u32| ((pixels as f32 * part).round() as u32).max(1);
    (shrink(window.0), shrink(window.1))
}

/// The picture between the two steps: first the objects are drawn into it, then it is
/// stretched over the window.
pub(crate) struct Scene {
    /// Where the objects are drawn into.
    view: wgpu::TextureView,
    /// The same picture as a texture for the shader (`@group(0)` in scene.wgsl).
    bind_group: wgpu::BindGroup,
}

impl Scene {
    /// An empty picture of this size. `usage` is what else happens to it.
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        (width, height): (u32, u32),
        usage: wgpu::TextureUsages,
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("scene"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            // First something is drawn into it, then the shader reads it.
            usage: usage | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        Self { view, bind_group }
    }

    /// Where the objects are drawn into.
    pub(crate) fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// Stretches the picture over the whole window.
    pub(crate) fn stretch(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        pipeline: &wgpu::RenderPipeline,
        window: &wgpu::TextureView,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stretch"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: window,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    // Every pixel gets a new color, so it doesn't matter what was there.
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        // One triangle that is bigger than the window; the shader makes up its corners.
        pass.draw(0..3, 0..1);
    }
}

/// The recipe for stretching the picture.
pub(crate) fn create_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    texture_layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/scene.wgsl"));
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stretch layout"),
        bind_group_layouts: &[Some(texture_layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("stretch"),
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

    const SCREEN: (u32, u32) = (2560, 1440);

    #[test]
    fn the_picture_has_the_chosen_resolution_but_never_more_than_the_window() {
        assert_eq!(size(SCREEN, None), SCREEN);
        assert_eq!(size(SCREEN, Some((1920, 1080))), (1920, 1080));
        assert_eq!(size(SCREEN, Some((1366, 768))), (1366, 768));
        assert_eq!(size(SCREEN, Some(SCREEN)), SCREEN);
        assert_eq!(size(SCREEN, Some((3840, 2160))), SCREEN);
    }

    #[test]
    fn the_picture_keeps_the_shape_of_the_window() {
        // A wide screen and a high one: both get at least the chosen resolution.
        assert_eq!(size((3440, 1440), Some((1720, 720))), (1720, 720));
        assert_eq!(size((3440, 1440), Some((1280, 720))), (1720, 720));
        assert_eq!(size((1920, 1200), Some((1280, 720))), (1280, 800));
        assert_eq!(size((1, 1), Some((1280, 720))), (1, 1));
    }
}
