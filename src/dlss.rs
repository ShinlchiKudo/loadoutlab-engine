//! DLSS smooths edges like TAA, but a neural network from NVIDIA mixes the frames. It gets the same things:
//! the new frame, how far every pixel moved, and how far away everything is. It needs an RTX Card and Vulkan.
//! Without them the engine works as if this file didn't exist.

use std::sync::{Arc, Mutex};

use dlss_wgpu::super_resolution::{
    DlssSuperResolution, DlssSuperResolutionExposure, DlssSuperResolutionRenderParameters,
};
use dlss_wgpu::{DlssFeatureFlags, DlssPerfQualityMode, DlssSdk, FeatureSupport};
use uuid::Uuid;
use winit::window::Window;

use crate::renderer::Card;
use crate::scene::Scene;
use crate::smoothing::DlssQuality;
use crate::taa::Fresh;

/// The format of the finished picture. NVIDIA writes into it directly, and not every format allows that.
pub(crate) const RESULT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// NVIDIA's part of the graphics card. It is opened once, together with the card.
pub(crate) struct Nvidia {
    sdk: Arc<Mutex<DlssSdk>>,    // NVIDIA's library. Only one can use it at a time.
    adapter: wgpu::Adapter,     // The card itself; the library asks for it in every frame.
}

/// Opens the graphic card in a way that DLAA works on it. `id` is the number of the game.
/// Returns None if this computer can't do it; then the card has to be opened the usual way.
pub(crate) fn open(window: &Arc<Window>, id: u128) -> Option<(Card, Nvidia)> {
    let id = Uuid::from_u128(id);
    let mut support = FeatureSupport::default();
    let mut wishes = wgpu::InstanceDescriptor::new_without_display_handle();
    wishes.backends = wgpu::Backends::VULKAN;
    // NVIDIA needs a few extras from Vulkan. They have to be asked fot right at the start.
    let instance = dlss_wgpu::create_instance(id, &wishes, &mut support).ok()?;
    let card = Card::open(&instance, window, |adapter, wishes| {
        dlss_wgpu::request_device(id, adapter, wishes, &mut support, None).ok()
    })?;
    if !support.super_resolution_supported {
        return None;
    }
    let Ok(sdk) = DlssSdk::new(id, card.device.clone()) else {
        std::mem::forget(card.device);  // NVIDIA's file doesn't lie next to the game, or the driver is too old. The library still
        return None;                    // holds the card then. If we closed it, the game would crash at the end, so it stays open.
    };
    let adapter = card.adapter.clone();
    Some((card, Nvidia { sdk, adapter }))
}

/// What NVIDIA calls it. Without a quality the table is drawn an full size, and that is DLAA.
fn mode(quality: Option<DlssQuality>) -> DlssPerfQualityMode {
    match quality {
        None => DlssPerfQualityMode::Dlaa,
        Some(DlssQuality::Performance) => DlssPerfQualityMode::Performance,
        Some(DlssQuality::Balanced) => DlssPerfQualityMode::Balanced,
        Some(DlssQuality::Quality) => DlssPerfQualityMode::Quality,
    }
}

/// DLAA or DLSS for one size of the picture.
pub(crate) struct Dlss {
    mixer: DlssSuperResolution, // The network. If remembers the frames before by it self.
    result: Scene,              // The finished picture.
}

impl Dlss {
    /// `result` is an empty picture of this size in `RESULT_FORMAT`. Returns None if NVIDIA can't do
    /// this size, for example in a tiny window. DLSS has a `quality`, DLAA has none.
    pub(crate) fn new(
        nvidia: &Nvidia,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        result: Scene,
        (width, height): (u32, u32),
        quality: Option<DlssQuality>,
    ) -> Option<Self> {
        let mixer = DlssSuperResolution::new(
            [width, height],
            mode(quality),
            // The motion is as big as the frame, and the colors are not made for the eye yet.
            DlssFeatureFlags::LowResolutionMotionVectors
                | DlssFeatureFlags::HighDynamicRange
                | DlssFeatureFlags::AutoExposure,
            Arc::clone(&nvidia.sdk),
            device,
            queue,
        )
        .ok()?;
        Some(Self { mixer, result })
    }

    /// How big the table has to be drawn: for DLAA as big as the finished picture, for DLSS smaller.
    pub(crate) fn draw_size(&self) -> (u32, u32) {
        self.mixer.render_resolution().into()
    }

    /// How much sharper than usual the images in things have to be read. The smaller the table is draw, the more.
    pub(crate) fn sharper(&self) -> f32 {
        self.mixer.suggested_mip_bias(self.mixer.render_resolution())
    }

    /// Mixes the new frame with the ones before. NVIDIA writes commands of its onw: the have to
    /// go to the graphics card right after the ones in `encoder`.
    pub(crate) fn mix(
        &mut self,
        nvidia: &Nvidia,
        encoder: &mut wgpu::CommandEncoder,
        fresh: &Fresh,
    ) -> Option<wgpu::CommandBuffer> {
        let [color, motion] = fresh.targets();
        let size = self.mixer.render_resolution();
        let [width, height] = size.map(|pixels| pixels as f32);
        let shift = fresh.shift();
        self.mixer
            .render(
                DlssSuperResolutionRenderParameters {
                    color,
                    depth: fresh.depth(),
                    motion_vectors: motion,
                    exposure: DlssSuperResolutionExposure::Automatic,
                    bias: None,
                    dlss_output: self.result.view(),
                    reset: fresh.is_first(),
                    jitter_offset: [shift.x, -shift.y], // In the picture y points down, the camera up.
                    partial_texture_size: Some(size),
                    motion_vector_scale: Some([-width, -height]),
                },
                encoder,
                &nvidia.adapter,
            )
            .ok()
    }

    /// Puts the finished picture into the window.
    pub(crate) fn show(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        pipeline: &wgpu::RenderPipeline,
        window: &wgpu::TextureView,
    ) {
        self.result.stretch(encoder, pipeline, window);
    }
}
