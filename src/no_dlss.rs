//! Stands in for dlss.rs when the engine is built without the feature `dlss`. Nothing here can
//! ever exist, so the renderer doesn't have to know which of the two files it got.

use std::sync::Arc;

use winit::window::Window;

use crate::renderer::Card;
use crate::scene::Scene;
use crate::smoothing::DlssQuality;
use crate::taa::Fresh;

pub(crate) const RESULT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

pub(crate) enum Nvidia {}

pub(crate) fn open(_window: &Arc<Window>, _id: u128) -> Option<(Card, Nvidia)> {
    None
}

pub(crate) enum Dlss {}

impl Dlss {
    pub(crate) fn new(
        nvidia: &Nvidia,
        _device: &wgpu::Device,
        _queue: &wgpu::Queue,
        _result: Scene,
        _size: (u32, u32),
        _quality: Option<DlssQuality>,
    ) -> Option<Self> {
        match *nvidia {}
    }

    pub(crate) fn draw_size(&self) -> (u32, u32) {
        match *self {}
    }

    pub(crate) fn sharper(&self) -> f32 {
        match *self {}
    }

    pub(crate) fn mix(
        &mut self,
        _nvidia: &Nvidia,
        _encoder: &mut wgpu::CommandEncoder,
        _fresh: &Fresh,
    ) -> Option<wgpu::CommandBuffer> {
        match *self {}
    }

    pub(crate) fn show(
        &self,
        _encoder: &mut wgpu::CommandEncoder,
        _pipeline: &wgpu::RenderPipeline,
        _window: &wgpu::TextureView,
    ) {
        match *self {}
    }
}
