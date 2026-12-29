//! Unpacks video files: WebM with pictures in VP9 and sound in Opus. Everybody may use these
//! formats for free.
//!
//! Such a file is a long row of packets, some with a picture and some with a bit of sound. All of
//! the sound is small, so it is unpacked at once. The pictures are only sorted out here; that they
//! get unpacked while the video plays is the job of video.rs.

use std::io::{self, Cursor};
use std::path::Path;

use kira::Frame;
use matroska_demuxer::{MatroskaFile, TrackEntry, TrackType};
use opus_pure::OpusDecoder;

/// How many samples a second of sound has. Opus always uses this number.
pub(crate) const SAMPLE_RATE: u32 = 48_000;

/// The most samples a packet of sound can have: 120 milliseconds.
const LONGEST_PACKET: usize = 5760;

/// What is in a video file.
pub(crate) struct Webm {
    pub(crate) pictures: Vec<Packet>,   // Still packed, in their order.
    pub(crate) sound: Vec<Frame>,       // Ready to play; empty without sound.
}

/// One packed picture.
pub(crate) struct Packet {
    pub(crate) time: f32,               // When it is shown, in seconds.
    pub(crate) complete: bool,          // True if it doesn't need the pictures before it.
    pub(crate) data: Vec<u8>,
}

/// Reads the whole file.
pub(crate) fn read(path: &Path) -> io::Result<Webm> {
    sort(std::fs::read(path)?)
}

/// Sorts out what is in these bytes.
fn sort(bytes: Vec<u8>) -> io::Result<Webm> {
    let mut file = MatroskaFile::open(Cursor::new(bytes)).map_err(broken)?;
    let track = |kind, codec| {
        let fits = |track: &&TrackEntry| track.track_type() == kind && track.codec_id() == codec;
        file.tracks().iter().find(fits)
    };
    let pictures = track(TrackType::Video, "V_VP9").ok_or_else(|| broken("no VP9 video in it"))?;
    let pictures = pictures.track_number().get();
    let mut sound = match track(TrackType::Audio, "A_OPUS") {
        Some(track) => Some((track.track_number().get(), Sound::new(track)?)),
        None => None,
    };
    // The file counts the time in ticks and says how many nanoseconds one of them has.
    let tick = file.info().timestamp_scale().get() as f64 / 1e9;
    let mut packets = Vec::new();
    let mut packet = matroska_demuxer::Frame::default();
    while file.next_frame(&mut packet).map_err(broken)? {
        if packet.track == pictures {
            packets.push(Packet {
                time: (packet.timestamp as f64 * tick) as f32,
                complete: packet.is_keyframe == Some(true),
                data: std::mem::take(&mut packet.data),
            });
        } else if let Some((number, sound)) = &mut sound
            && packet.track == *number
        {
            sound.unpack(&packet.data)?;
        }
    }
    Ok(Webm {
        pictures: packets,
        sound: sound.map_or_else(Vec::new, |(_, sound)| sound.finish()),
    })
}

/// The error for a file that can be read but makes no sense.
pub(crate) fn broken(reason: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

/// The sound of a file while it gets unpacked.
struct Sound {
    decoder: OpusDecoder,
    skip: usize,                        // Opus needs a short run-up that nobody should hear.
    gain: f32,                          // How much louder the file wants to be played.
    block: Vec<f32>,                    // The samples of one packet: left, right, left, right…
    frames: Vec<Frame>,
}

impl Sound {
    fn new(track: &TrackEntry) -> io::Result<Self> {
        // The head of the sound: 8 letters, version, channels, run-up, sample rate, gain, layout.
        let head = track.codec_private().unwrap_or_default();
        if head.len() < 19 || !head.starts_with(b"OpusHead") {
            return Err(broken("the head of the sound is missing"));
        }
        if head[18] != 0 {
            return Err(broken("the sound has more than two channels"));
        }
        let decibels = f32::from(i16::from_le_bytes([head[16], head[17]])) / 256.0;
        Ok(Self {
            // With one channel Opus gives both sides the same.
            decoder: OpusDecoder::new(SAMPLE_RATE as i32, 2).map_err(broken)?,
            skip: u16::from_le_bytes([head[10], head[11]]).into(),
            gain: 10.0_f32.powf(decibels / 20.0),
            block: vec![0.0; 2 * LONGEST_PACKET],
            frames: Vec::new(),
        })
    }

    /// Adds the samples of the next packet.
    fn unpack(&mut self, packet: &[u8]) -> io::Result<()> {
        let count = self.decoder.decode(packet, LONGEST_PACKET, &mut self.block);
        let samples = &self.block[..2 * count.map_err(broken)?];
        let (pairs, _) = samples.as_chunks();
        self.frames.extend(pairs.iter().map(|[left, right]| Frame {
            left: left * self.gain,
            right: right * self.gain,
        }));
        Ok(())
    }

    /// All samples without the run-up.
    fn finish(mut self) -> Vec<Frame> {
        self.frames.drain(..self.skip.min(self.frames.len()));
        self.frames
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anything_else_than_a_video_is_an_error() {
        for bytes in [Vec::new(), vec![0; 1000], b"not a video".to_vec()] {
            assert!(sort(bytes).is_err());
        }
        // The first bytes of every WebM file, but nothing after them.
        assert!(sort(vec![0x1a, 0x45, 0xdf, 0xa3]).is_err());
        assert!(read(Path::new("no such file.webm")).is_err());
    }
}
