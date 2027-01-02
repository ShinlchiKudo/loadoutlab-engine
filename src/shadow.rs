//! Shadows: the table is drawn a second time, as the lamp sees it. What the lamp doesn't see lies
//! in the shadow.

use crate::mesh::Mesh;

/// How many pixels the shadow map has.
const SIZE: (u32, u32) = (2048, 1216);

/// Pixels per block and side in the coarse map, the same as `BLOCK` in tops.wgsl.
const BLOCK: u32 = 32;

/// The map holds heights, so it is a depth buffer.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// The coarse map holds one height per block, as a single number.
const TOPS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

/// The two shadow maps on the graphics card, and how they are drawn.
pub(crate) struct ShadowMap {
    heights: wgpu::TextureView,             // The fine map.
    tops: wgpu::TextureView,                // The coarse map.
    pipeline: wgpu::RenderPipeline,         // Draws the objects into the fine map.
    tops_pipeline: wgpu::RenderPipeline,    // Makes the coarse map out of the fine one.
    tops_input: wgpu::BindGroup,            // The fine map, plugged in for the coarse one.
    layout: wgpu::BindGroupLayout,          // The socket for both maps in the shader (`@group(2)`),
    bind_group: wgpu::BindGroup,            // and the plug for it.
}

impl ShadowMap {
    /// Two empty maps. `shader` is the one for meshes. The bind groups 0 and 1 and the immediates
    /// are the same as when the objects are drawn for the player.
    pub(crate) fn new(
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        camera_layout: &wgpu::BindGroupLayout,
        texture_layout: &wgpu::BindGroupLayout,
        immediate_size: u32,
    ) -> Self {
        let heights = create_map(device, "shadow map", SIZE, FORMAT);
        let blocks = (SIZE.0 / BLOCK, SIZE.1 / BLOCK);
        let tops = create_map(device, "coarse shadow map", blocks, TOPS_FORMAT);

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shadow layout"),
            bind_group_layouts: &[Some(camera_layout), Some(texture_layout)],
            immediate_size,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_shadow"),
                compilation_options: Default::default(),
                buffers: &[Some(Mesh::layout())],
            },
            // Nothing is skipped here: a card throws a shadow from both sides.
            primitive: wgpu::PrimitiveState::default(),
            // The highest thing wins, because it is the nearest one to the lamp.
            depth_stencil: Some(wgpu::DepthStencilState {
                format: FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            // No targets: there are no colors, only heights.
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_shadow"),
                compilation_options: Default::default(),
                targets: &[],
            }),
            multiview_mask: None,
            cache: None,
        });

        let tops_shader = device.create_shader_module(wgpu::include_wgsl!("shaders/tops.wgsl"));
        let tops_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("coarse shadow map"),
            layout: None,       // wgpu reads from the shader what has to be plugged in.
            vertex: wgpu::VertexState {
                module: &tops_shader,
                entry_point: Some("vs_tops"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &tops_shader,
                entry_point: Some("fs_tops"),
                compilation_options: Default::default(),
                targets: &[Some(TOPS_FORMAT.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let plain = device.create_sampler(&wgpu::SamplerDescriptor::default());
        let tops_input = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow map for the coarse one"),
            layout: &tops_pipeline.get_bind_group_layout(0),
            entries: &[
                entry(0, &heights),
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&plain),
                },
            ],
        });

        // Reads four neighboring heights at once and says how many of them are lower.
        let compare = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow map"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let map = |sample_type| wgpu::BindingType::Texture {
            sample_type,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let float = wgpu::TextureSampleType::Float { filterable: false };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow maps layout"),
            entries: &[
                layout_entry(0, map(wgpu::TextureSampleType::Depth)),
                layout_entry(1, map(float)),
                layout_entry(
                    2,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                ),
            ],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow maps"),
            layout: &layout,
            entries: &[
                entry(0, &heights),
                entry(1, &tops),
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&compare),
                },
            ],
        });
        Self {
            heights,
            tops,
            pipeline,
            tops_pipeline,
            tops_input,
            layout,
            bind_group,
        }
    }

    /// The socket for the maps, for the pipelines that read them.
    pub(crate) fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    /// The maps, ready to be plugged in.
    pub(crate) fn bind_group(&self) -> &wgpu::BindGroup {
        &self.bind_group
    }

    /// Empties the fine map and starts drawing into it. The renderer then draws every object that
    /// throws a shadow.
    pub(crate) fn begin<'a>(&self, encoder: &'a mut wgpu::CommandEncoder) -> wgpu::RenderPass<'a> {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("shadow map"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.heights,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),     // Far below the table, so nothing is there.
                    store: wgpu::StoreOp::Store,        // The shader reads the map afterwards.
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass
    }

    /// Makes the coarse map, when all objects are in the fine one.
    pub(crate) fn finish(&self, encoder: &mut wgpu::CommandEncoder) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("coarse shadow map"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.tops,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.tops_pipeline);
        pass.set_bind_group(0, &self.tops_input, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// An empty map: first something is drawn into it, then a shader reads it.
pub(crate) fn create_map(
    device: &wgpu::Device,
    label: &str,
    (width, height): (u32, u32),
    format: wgpu::TextureFormat,
) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

/// One socket for the shader that colors the pixels.
pub(crate) fn layout_entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    }
}

/// The plug for a map.
pub(crate) fn entry(binding: u32, view: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: wgpu::BindingResource::TextureView(view),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use wgpu::naga::front::wgsl;
    use wgpu::naga::valid::{Capabilities, ValidationFlags, Validator};

    use super::{BLOCK, SIZE};

    /// Reads a shader and checks it as strictly as wgpu does when the game starts.
    pub(crate) fn check(shader: &str) {
        let module = match wgsl::parse_str(shader) {
            Ok(module) => module,
            Err(error) => panic!("{}", error.emit_to_string(shader)),
        };
        let mut validator = Validator::new(ValidationFlags::all(), Capabilities::all());
        if let Err(error) = validator.validate(&module) {
            panic!("{}", error.emit_to_string(shader));
        }
    }

    #[test]
    fn the_shader_for_meshes_is_valid() {
        check(crate::renderer::SHADER);
    }

    #[test]
    fn the_shader_for_the_coarse_map_is_valid() {
        check(include_str!("shaders/tops.wgsl"));
    }

    #[test]
    fn the_blocks_cover_the_whole_map() {
        assert_eq!((SIZE.0 % BLOCK, SIZE.1 % BLOCK), (0, 0));
        assert!(include_str!("shaders/tops.wgsl").contains(&format!("BLOCK: i32 = {BLOCK};")));
    }
}