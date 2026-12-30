//! Textures: images on the graphics card that the shader paints onto meshes.

use image::RgbaImage;
use image::imageops::{self, FilterType};
use crate::light::Shine;

/// The number of a texture the engine keeps (from `Engine::load_texture` or `Engine::white`).
/// The default is the plain white one.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TextureId(pub(crate) usize);

/// How things with a texture are drawn, in this order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Layer {
    Solid,  // Hides everything behind it.
    Print,  // Letters and pictures on something solid. Their soft edges mix with what is below.
    Glass,  // What is behind it shines through, but the lamp still mirrors in it.
}

/// An image on the graphics card, ready for the shader.
pub struct Texture {
    /// How it is drawn: solid, as a print or as glass.
    pub(crate) layer: Layer,
    ///How the lamp mirrors in it.
    pub(crate) shine: Shine,
    /// The image and how to read it, plugged in the way the shader expects (`@group(1)`).
    bind_group: wgpu::BindGroup,
}

impl Texture {
    /// Copies the image to the graphics card, together with smaller copies of it (mipmaps).
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        label: &str,
        image: RgbaImage,
    ) -> Self {
        let (width, height) = image.dimensions();
        // Each mipmap level is half as big as the one before, down to 1 x 1 pixel.
        let levels = width.max(height).ilog2() + 1;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // Srgb: the colors are stored the way image files store them.
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            // The shader reads it; COPY_DST: the pixels are copied into it.
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let mut level_image = image;
        for level in 0..levels {
            if level > 0 {
                // The next level: half the size of the one before (at least 1 pixel).
                let (w, h) = level_image.dimensions();
                level_image = imageops::resize(
                    &level_image,
                    (w / 2).max(1),
                    (h / 2).max(1),
                    FilterType::Triangle,
                );
            }
            let (w, h) = level_image.dimensions();
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: level,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &level_image,
                // 4 bytes per pixel: red, green, blue, alpha.
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * w),
                    rows_per_image: Some(h),
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
        }
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        // The plug for the texture socket: the image at binding 0, the sampler at binding 1.
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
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
        Self {
            bind_group,
            layer: Layer::Solid,
            shine: Shine::MATTE,
        }
    }

    /// The texture, ready to be set with `set_bind_group(1, ...)`.
    pub fn bind_group(&self) -> &wgpu::BindGroup {
        &self.bind_group
    }
}

/// The socket for a texture: the image at binding 0 and its sampler at binding 1,
/// both read by the fragment shader.
pub fn create_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("texture layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    })
}

/// How the shader reads textures: smooth between the pixels and between the mipmap levels.
/// `edges` says what lies beyond the edges of the image: its last pixels, or the image again.
pub fn create_sampler(device: &wgpu::Device, edges: wgpu::AddressMode) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("texture sampler"),
        address_mode_u: edges,
        address_mode_v: edges,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        // Keeps the cards sharp when they are seen at a flat angle.
        anisotropy_clamp: 16,
        ..Default::default()
    })
}
