//! TAA (temporal anti-aliasing) smooths edges with several frames instead of several samples. The
//! camera shifts by a part of a pixel in every frame, so every frame meets the edges at slightly
//! different places. Mixed together the frames show them smooth. For things that move, the engine
//! knows where they were in the last frame, so the mix finds them there.

use std::collections::{HashMap, VecDeque};

use glam::{Mat4, Vec2};

use crate::object::{Object, Thing};
use crate::shadow::{create_map, entry, layout_entry};

/// How far every pixel moved since the last frame: to the right and down, 1 is the whole picture.
pub(crate) const MOTION_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;

/// The mix has finer steps than the window. Otherwise the small share of a new frame would often
/// be rounded away.
const MIX_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// How much sharper than usual the images on things are read. The mix of many frames shows finer
/// details than a single one.
pub(crate) const SHARPER: f32 = -0.8;

/// After so many different shifts of the camera they start again.
const SHIFTS: u32 = 64;

/// How the frames are mixed and shown. It is made once, because it fits pictures of every size.
pub(crate) struct Recipes {
    mix_layout: wgpu::BindGroupLayout,      // The socket for everything the mix reads,
    mix: wgpu::RenderPipeline,              // and how it mixes the new frame with the ones before.
    show: wgpu::RenderPipeline,             // Sharpens the mix a little and puts it into the window.
}

impl Recipes {
    /// `format` is the one of the window and `texture_layout` the socket for a texture.
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let picture = |sample_type| wgpu::BindingType::Texture {
            sample_type,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let color = wgpu::TextureSampleType::Float { filterable: true };
        let mix_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("TAA mix layout"),
            entries: &[
                layout_entry(0, picture(color)),
                layout_entry(
                    1,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
                layout_entry(2, picture(color)),
                layout_entry(3, picture(color)),
                layout_entry(4, picture(wgpu::TextureSampleType::Depth)),
            ],
        });
        let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/taa.wgsl"));
        let build = |entry: &str, layout, immediate_size, format: wgpu::TextureFormat| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(entry),
                bind_group_layouts: &[Some(layout)],
                immediate_size,
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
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
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &[Some(format.into())],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let mix = build("fs_mix", &mix_layout, size_of::<f32>() as u32, MIX_FORMAT);
        let show = build("fs_show", texture_layout, 0, format);
        Self {
            mix_layout,
            mix,
            show,
        }
    }
}

/// The new frame in one size, and what is remembered of the last one. TAA, DLAA and DLSS (see
/// dlss.rs) all mix it with the frames before.
pub(crate) struct Fresh {
    size: Vec2,                         // Width and height of the pictures in pixels.
    color: wgpu::TextureView,           // The new frame,
    motion: wgpu::TextureView,          // how far every pixel in it moved,
    depth: wgpu::TextureView,           // and how far away it is.
    shift: Vec2,                        // How far the camera shifted for it, in pixels.
    past: Past,                         // The table in the last frame.
}

/// The mixes of TAA in one size.
pub(crate) struct Taa {
    mixes: [Mix; 2],                    // The mix so far and the next one. They take turns.
    latest: usize,                      // Which of the two is the mix so far.
}

/// A mix of many frames.
struct Mix {
    view: wgpu::TextureView,
    next: wgpu::BindGroup,              // Everything to make the other mix out of this one.
    show: wgpu::BindGroup,              // Only this one, to show it.
}

impl Fresh {
    /// Empty pictures of this size. `format` is the one of the window.
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        depth_format: wgpu::TextureFormat,
        size: (u32, u32),
    ) -> Self {
        Self {
            size: Vec2::new(size.0 as f32, size.1 as f32),
            color: create_map(device, "new frame", size, format),
            motion: create_map(device, "motion", size, MOTION_FORMAT),
            depth: create_map(device, "depth", size, depth_format),
            shift: Vec2::ZERO,
            past: Past::default(),
        }
    }

    /// Where the new frame is drawn into: its colors and how far every pixel moved.
    pub(crate) fn targets(&self) -> [&wgpu::TextureView; 2] {
        [&self.color, &self.motion]
    }

    /// The depth buffer of the new frame.
    pub(crate) fn depth(&self) -> &wgpu::TextureView {
        &self.depth
    }

    /// How far the camera shifted for the new frame, in pixels: to the right and up.
    #[cfg_attr(not(feature = "dlss"), allow(dead_code))] // Only NVIDIA asks for it.
    pub(crate) fn shift(&self) -> Vec2 {
        self.shift
    }

    /// Whether there was no frame before this one.
    #[cfg_attr(not(feature = "dlss"), allow(dead_code))] // Only NVIDIA asks for it.
    pub(crate) fn is_first(&self) -> bool {
        self.past.still < 0.0
    }

    /// Plans the next frame. `camera` is the camera's matrix.
    pub(crate) fn next(&mut self, camera: Mat4, objects: &[Object]) -> Plan {
        self.shift = shift(self.past.shift);
        self.past.next(camera, objects, self.size)
    }

    /// Something looks different from now on, although nothing moves: the light or a shine.
    pub(crate) fn changed(&mut self) {
        self.past.still = self.past.still.min(0.0);
    }
}

impl Taa {
    /// Empty mixes for frames of this size.
    pub(crate) fn new(
        device: &wgpu::Device,
        recipes: &Recipes,
        fresh: &Fresh,
        texture_layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        size: (u32, u32),
    ) -> Self {
        let mixes = ["TAA mix 1", "TAA mix 2"].map(|label| {
            let view = create_map(device, label, size, MIX_FORMAT);
            let sampler = wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            };
            let bind = |layout, entries: &[wgpu::BindGroupEntry]| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some(label),
                    layout,
                    entries,
                })
            };
            let show = bind(texture_layout, &[entry(0, &view), sampler.clone()]);
            let next = bind(
                &recipes.mix_layout,
                &[
                    entry(0, &view),
                    sampler,
                    entry(2, &fresh.color),
                    entry(3, &fresh.motion),
                    entry(4, &fresh.depth),
                ],
            );
            Mix { view, next, show }
        });
        Self { mixes, latest: 0 }
    }

    /// Mixes the new frame with the ones before and shows the result in the window.
    pub(crate) fn finish(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        recipes: &Recipes,
        fresh: &Fresh,
        window: &wgpu::TextureView,
    ) {
        let old = &self.mixes[self.latest];
        self.latest = 1 - self.latest;
        let new = &self.mixes[self.latest];
        let mut draw = |label, target, pipeline, bind_group, immediate: &[u8]| {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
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
            pass.set_bind_group(0, bind_group, &[]);
            if !immediate.is_empty() {
                pass.set_immediates(0, immediate);
            }
            pass.draw(0..3, 0..1);
        };
        let still = bytemuck::bytes_of(&fresh.past.still);
        draw("TAA mix", &new.view, &recipes.mix, &old.next, still);
        draw("TAA show", window, &recipes.show, &new.show, &[]);
    }
}

/// What a new frame needs to know.
pub(crate) struct Plan {
    pub(crate) shift: Vec2,         // How far the picture shifts. The whole picture is 2 wide and high.
    pub(crate) camera: Mat4,        // The camera's matrix in the last frame.
    pub(crate) places: Vec<Mat4>,   // The transform of every object in the last frame.
}

/// The table in the last frame.
#[derive(Default)]
struct Past {
    camera: Option<Mat4>,           // The camera's matrix; `None` before the first frame.
    objects: Vec<Object>,
    shift: u32,                     // The number of the next shift.
    still: f32,                     // For how many frames nothing has changed; below 0 there is no mix yet.
}

impl Past {
    /// Compares the table with the last frame and remembers it for the next one.
    fn next(&mut self, camera: Mat4, objects: &[Object], size: Vec2) -> Plan {
        let same = self.camera == Some(camera) && self.objects == objects;
        self.still = match self.camera {
            None => -1.0,
            Some(_) if same => self.still.max(0.0) + 1.0,
            Some(_) => 0.0,
        };
        let plan = Plan {
            shift: shift(self.shift) * 2.0 / size,
            camera: self.camera.unwrap_or(camera),
            places: places(&self.objects, objects),
        };
        self.shift = (self.shift + 1) % SHIFTS;
        self.camera = Some(camera);
        self.objects.clear();
        self.objects.extend_from_slice(objects);
        plan
    }
}

/// Where every one of the `new` objects was among the `old` ones. The parts of a thing are found by
/// their order. What wasn't there yet, or belongs to no thing, hasn't moved.
fn places(old: &[Object], new: &[Object]) -> Vec<Mat4> {
    let mut parts: HashMap<Thing, VecDeque<Mat4>> = HashMap::new();
    for object in old {
        if let Some(thing) = object.thing {
            parts.entry(thing).or_default().push_back(object.transform);
        }
    }
    let mut place = |object: &Object| parts.get_mut(&object.thing?)?.pop_front();
    new.iter()
        .map(|object| place(object).unwrap_or(object.transform))
        .collect()
}

/// Shift number `number` of the camera in pixels, at most half a one to every side. However many of
/// them are mixed, they are spread evenly over the pixel (a Halton sequence).
fn shift(number: u32) -> Vec2 {
    Vec2::new(mirrored(number + 1, 2), mirrored(number + 1, 3)) - 0.5
}

/// Mirrors the digits of `number` behind the point: in base 10 the number 12 gives 0.21.
fn mirrored(mut number: u32, base: u32) -> f32 {
    let (mut result, mut digit) = (0.0, 1.0);
    while number > 0 {
        digit /= base as f32;
        result += digit * (number % base) as f32;
        number /= base;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::MeshId;
    use crate::texture::TextureId;

    const SIZE: Vec2 = Vec2::new(200.0, 100.0);

    /// A part of a thing at this place.
    fn part(thing: Option<Thing>, x: f32) -> Object {
        Object {
            mesh: MeshId(0),
            texture: TextureId(0),
            transform: at(x),
            thing,
        }
    }

    fn at(x: f32) -> Mat4 {
        Mat4::from_translation(glam::Vec3::X * x)
    }

    #[test]
    fn the_shader_is_valid() {
        crate::shadow::tests::check(include_str!("shaders/taa.wgsl"));
    }

    #[test]
    fn a_finished_mix_has_every_shift_once() {
        // The frames from `SETTLED` to `DONE` in the shader.
        let shader = include_str!("shaders/taa.wgsl");
        assert!(shader.contains("SETTLED: f32 = 8.0;"));
        assert!(shader.contains(&format!("DONE: f32 = {}.0;", 8 + SHIFTS)));
    }

    #[test]
    fn the_camera_shifts_evenly_inside_a_pixel() {
        for some in [8, SHIFTS] {
            let shifts: Vec<Vec2> = (0..some).map(shift).collect();
            assert!(shifts.iter().all(|shift| shift.abs().max_element() <= 0.5));
            let middle = shifts.iter().sum::<Vec2>() / some as f32;
            assert!(middle.length() < 0.1);
        }
    }

    #[test]
    fn a_thing_is_found_again_when_others_come_and_go() {
        let (seven, eight) = (Some(("card", 7)), Some(("card", 8)));
        let old = [part(seven, 1.0), part(seven, 2.0), part(eight, 3.0)];
        // Card 7 is gone, card 8 has moved, and card 9 is new.
        let new = [part(eight, 4.0), part(Some(("card", 9)), 5.0)];
        assert_eq!(places(&old, &new), [at(3.0), at(5.0)]);
        // A chip with the same number is something else.
        assert_eq!(places(&old, &[part(Some(("chip", 7)), 6.0)]), [at(6.0)]);
    }

    #[test]
    fn the_parts_of_a_thing_keep_their_order() {
        let card = Some(("card", 7));
        let old = [part(card, 1.0), part(None, 9.0), part(card, 2.0)];
        let new = [part(card, 3.0), part(None, 8.0), part(card, 4.0)];
        assert_eq!(places(&old, &new), [at(1.0), at(8.0), at(2.0)]);
    }

    #[test]
    fn it_counts_the_frames_without_a_change() {
        let mut past = Past::default();
        let (here, there) = ([part(None, 1.0)], [part(None, 2.0)]);
        let mut still = |camera, objects: &[Object]| {
            past.next(camera, objects, SIZE);
            past.still
        };
        assert_eq!(still(at(0.0), &here), -1.0);
        assert_eq!(still(at(0.0), &here), 1.0);
        assert_eq!(still(at(0.0), &here), 2.0);
        assert_eq!(still(at(0.0), &there), 0.0);
        assert_eq!(still(at(0.0), &there), 1.0);
        assert_eq!(still(at(1.0), &there), 0.0);
    }

    #[test]
    fn a_frame_knows_the_camera_of_the_last_one() {
        let mut past = Past::default();
        assert_eq!(past.next(at(1.0), &[], SIZE).camera, at(1.0));
        assert_eq!(past.next(at(2.0), &[], SIZE).camera, at(1.0));
    }
}
