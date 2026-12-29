//! The sound: hands samples to the loudspeakers and knows how loud everything is.
//!
//! The library kira does the work in a thread of its own. A computer without loudspeakers just
//! stays silent.

use std::sync::Arc;
use std::time::Duration;

use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle, StaticSoundSettings};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Frame, Tween};

/// How long a sound fades out when it is stopped early. Cut off at once, it would click.
const FADE_OUT: Duration = Duration::from_millis(100);

/// The way to the loudspeakers.
pub(crate) struct Speakers {
    manager: Option<AudioManager>,      // `None` until the first sound, or without loudspeakers.
    volume: Decibels,                   // How loud everything is.
}

impl Speakers {
    /// They are opened with the first sound, so a game without any never needs them.
    pub(crate) fn new() -> Self {
        Self {
            manager: None,
            volume: Decibels::IDENTITY,
        }
    }

    /// How loud everything is: 0 is silent, 1 is as loud as the sounds are.
    pub(crate) fn set_volume(&mut self, volume: f32) {
        self.volume = decibels(volume);
        if let Some(manager) = &mut self.manager {
            let track = manager.main_track();
            track.set_volume(self.volume, Tween::default());
        }
    }

    /// Starts a sound. `None` means that nobody can hear it.
    pub(crate) fn play(&mut self, frames: Vec<Frame>, sample_rate: u32) -> Option<Playing> {
        if self.manager.is_none() {
            let mut settings = AudioManagerSettings::<DefaultBackend>::default();
            settings.main_track_builder = settings.main_track_builder.volume(self.volume);
            // Whoever plugs in headphones later gets the next sound: it tries again.
            self.manager = AudioManager::new(settings).ok();
        }
        let sound = StaticSoundData {
            sample_rate,
            frames: Arc::from(frames),
            settings: StaticSoundSettings::default(),
            slice: None,
        };
        let handle = self.manager.as_mut()?.play(sound).ok()?;
        Some(Playing { handle })
    }
}

/// A sound that has been started.
pub(crate) struct Playing {
    handle: StaticSoundHandle,
}

impl Playing {
    /// How far it has come, in seconds. It moves in small jumps.
    pub(crate) fn position(&self) -> f32 {
        self.handle.position() as f32
    }

    /// Ends it early.
    pub(crate) fn stop(&mut self) {
        self.handle.stop(Tween {
            duration: FADE_OUT,
            ..Tween::default()
        });
    }
}

/// A volume from 0 to 1 in the unit of the sound library. Ears notice changes better when it is
/// quiet, so half the volume is only a quarter of the strength. That makes even steps.
fn decibels(volume: f32) -> Decibels {
    let strength = volume.clamp(0.0, 1.0).powi(2);
    if strength == 0.0 {
        return Decibels::SILENCE;
    }
    Decibels((20.0 * strength.log10()).max(Decibels::SILENCE.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_volume_goes_from_silent_to_as_loud_as_the_sound_is() {
        let strength = |volume| decibels(volume).as_amplitude();
        assert_eq!((strength(0.0), strength(1.0)), (0.0, 1.0));
        assert!((strength(0.5) - 0.25).abs() < 1e-4);
        // More than everything isn't possible.
        assert_eq!((strength(-1.0), strength(7.0)), (0.0, 1.0));
        let steps = [0.0, 0.05, 0.1, 0.3, 0.6, 0.9, 1.0].map(strength);
        assert!(steps.is_sorted_by(|quiet, loud| quiet < loud), "{steps:?}");
    }
}
