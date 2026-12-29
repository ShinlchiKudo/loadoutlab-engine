//! Edge smoothing (anti-aliasing): without it every pixel shows either the card or the table, so
//! slanted edges get steps. With more samples per pixel the edge blend.


/// Lets a game use everything its graphics card can do. Without it wgpu only allows what every card
/// can, and thar is four samples.
pub(crate) const CARD_FORMATS: wgpu::Features =
    wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;

/// A kind of edge smoothing, see `Engine::set_smoothing`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum Smoothing {
    Off,    // One sample per pixel, no smoothing.
    Msaa2,  // Two samples per pixel: MSAA, short for multisample anti-aliasing.
    Msaa4,  // Four samples per pixel.
    Msaa8,  // Eight samples per pixel.
    Taa,    // One sample per pixel, mixed with the frames before (see taa.rs).
    Dlaa,   // The same, but NVIDIA mixes them (see dlss.rs).
    Dlss,   // The table is drawn smaller, and NVIDIA also makes it big again.
}

/// How small DLSS draws the table, see `Engine::set_dlss_quality`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DlssQuality {
    Performance,    // Half as wide and half as high: a quarter of the pixels.
    Balanced,       // In between.
    Quality,        // Two thirds as wide and as high. It looks best.
}

impl DlssQuality {
    /// All of them, from the fewest pixels to the most.
    pub const ALL: [DlssQuality; 3] = [
        DlssQuality::Performance,
        DlssQuality::Balanced,
        DlssQuality::Quality,
    ];
}

impl Smoothing {
    /// All of them, from the weakest to the strongest.
    pub const ALL: [Smoothing; 7] = [
        Smoothing::Off,
        Smoothing::Msaa2,
        Smoothing::Msaa4,
        Smoothing::Msaa8,
        Smoothing::Taa,
        Smoothing::Dlaa,
        Smoothing::Dlss,
    ];

    /// How many samples every pixel gets.
    pub(crate) fn samples(self) -> u32 {
        match self {
            Smoothing::Off | Smoothing::Taa | Smoothing::Dlaa | Smoothing::Dlss => 1,
            Smoothing::Msaa2 => 2,
            Smoothing::Msaa4 => 4,
            Smoothing::Msaa8 => 8,
        }
    }

    /// Whether it mixes the new frame with the ones before.
    pub(crate) fn mixes(self) -> bool {
        self >= Smoothing::Taa
    }

    /// The kind itself when it is one of the `possible` ones, otherwise the next weaker one.
    pub fn among(self, possible: &[Smoothing]) -> Smoothing {
        let mut best = Smoothing::Off;
        for &kind in possible {
            if kind <= self && kind > best {
                best = kind;
            }
        }
        best
    }
}

/// The kinds this graphics card can do, from the weakest to the strongest. It has to be able to 
/// do them with every one of the `formats`: the one for colors anf the one for depth. `nvidia`
/// says whether DLAA and DLSS work on it.
pub(crate) fn possible(
    adapter: &wgpu::Adapter,
    device: &wgpu::Device,
    formats: [wgpu::TextureFormat; 2],
    nvidia: bool,
) -> Vec<Smoothing> {
    let asks_card = device.features().contains(CARD_FORMATS);
    let can = |format: wgpu::TextureFormat, samples: u32| {
        let features = if asks_card {
            adapter.get_texture_format_features(format)
        } else {
            format.guaranteed_format_features(device.features())
        };
        features.flags.sample_count_supported(samples)
    };
    let mut kinds = Smoothing::ALL.to_vec();
    kinds.retain(|kind| formats.iter().all(|&format| can(format, kind.samples())));
    kinds.retain(|&kind| nvidia || kind < Smoothing::Dlaa);
    kinds
}

/// A picture that is only drawn into: the depth bufferm or the colors with all their samples.
pub(crate) fn create_target(
    device: &wgpu::Device,
    label: &str,
    (width, height): (u32, u32),
    samples: u32,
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
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    // The view keeps its texture alive, so nobody needs to keep the texture.
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

#[cfg(test)]
mod tests {
    use super::Smoothing::{self, Dlaa, Dlss, Msaa2, Msaa4, Msaa8, Off, Taa};

    #[test]
    fn every_msaa_has_more_samples_than_the_one_before() {
        // The others need only one, because they mix several frames.
        assert_eq!(Smoothing::ALL.map(Smoothing::samples), [1, 2, 4, 8, 1, 1, 1]);
        assert!(Smoothing::ALL.is_sorted());
    }

    #[test]
    fn a_kind_the_card_cannot_do_becomes_the_next_weaker_one() {
        assert_eq!(Msaa8.among(&Smoothing::ALL), Msaa8);
        assert_eq!(Msaa8.among(&[Off, Msaa4]), Msaa4);
        assert_eq!(Msaa2.among(&[Off, Msaa4]), Off);
        assert_eq!(Off.among(&Smoothing::ALL), Off);
        assert_eq!(Msaa4.among(&[]), Off);
        assert_eq!(Taa.among(&Smoothing::ALL), Taa);
        assert_eq!(Taa.among(&[Off, Msaa4]), Msaa4);
        // Without an NVIDIA card TAA does the work of DLAA and DLSS.
        assert_eq!(Dlaa.among(&[Off, Msaa4, Taa]), Taa);
        assert_eq!(Dlss.among(&[Off, Msaa4, Taa]), Taa);
    }
}
