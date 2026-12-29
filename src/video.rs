//! Plays a video: which picture is on, and that it fits the sound.
//!
//! Unpacking a picture takes a few milliseconds, on a slow computer more. So a thread does it a few
//! pictures ahead, and drawing never has to wait. A computer that is too slow leaves pictures out, so
//! the video never gets longer than its sound.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::{io, thread};

use kira::Frame;
use vp9dec::{Decoder, PlaneData};

use crate::sound::{Playing, Speakers};
use crate::webm::{self, Packet, broken};

/// How many pictures wait for their turn. One in 2560 x 1440 takes 5.5 megabytes.
const AHEAD: usize = 8;

/// A picture may come this much too early, in seconds. That is half of its time at 60 pictures per
/// second. Without it, a tiny shift between screen and video would show one twice and skip the next.
const EARLY: f32 = 1.0 / 120.0;

/// How far sound and pictures may be apart before the pictures follow, in seconds. Nobody notices
/// less than this.
const APART: f32 = 0.04;

/// The longest time the pictures wait for the sound to start, in seconds.
const LONGEST_WAIT: f32 = 0.3;

/// One picture of a video. It is stored as brightness and two kinds of color, and the colors have
/// only half as many pixels in both directions: the eye doesn't notice, and it saves half the space.
pub(crate) struct VideoFrame {
    time: f32,                          // When it is shown, in seconds.
    pub(crate) size: (u32, u32),
    pub(crate) planes: [Vec<u8>; 3],    // Brightness, blue and red; one byte per pixel.
}

impl VideoFrame {
    /// How many pixels each of the planes has. In an odd size the last pixel gets a color, too.
    pub(crate) fn plane_sizes((width, height): (u32, u32)) -> [(u32, u32); 3] {
        let color = (width.div_ceil(2), height.div_ceil(2));
        [(width, height), color, color]
    }
}

/// A video that plays right now.
pub(crate) struct Video {
    pictures: Receiver<VideoFrame>,     // From the thread that unpacks them.
    next: Option<VideoFrame>,           // Waits for its time.
    now: Now,
    end: f32,                           // When the last picture has been on long enough.
    clock: Clock,
    waiting: Vec<Frame>,                // The sound until it starts; empty in a silent video.
    sound: Option<Playing>,             // `None` in a silent video or without loudspeakers.
}

impl Video {
    /// Opens the file. The first picture is unpacked right here, so a video the engine can't show is
    /// an error and not just black. It starts with the first `update`: a game may open it while it
    /// loads, and nobody should hear it before there is something to see.
    pub(crate) fn play(path: &Path) -> io::Result<Self> {
        let file = webm::read(path)?;
        let end = end(&file.pictures);
        let mut decoder = Decoder::new();
        let first = file.pictures.first();
        let first = first.ok_or_else(|| broken("no picture in it"))?;
        let first = unpack(&mut decoder, first)?;
        // The channel is full after a few pictures; then the thread waits until one is taken out.
        let (sender, pictures) = sync_channel(AHEAD);
        let now = Now::default();
        let clock = now.clone();
        thread::spawn(move || unpack_all(&mut decoder, &file.pictures, &clock, &sender));
        Ok(Self {
            pictures,
            next: first,
            now,
            end,
            clock: Clock::default(),
            waiting: file.sound,
            sound: None,
        })
    }

    /// Lets time pass. Returns the picture that is on from now on, if it is a new one.
    pub(crate) fn update(&mut self, seconds: f32, speakers: &mut Speakers) -> Option<VideoFrame> {
        if !self.waiting.is_empty() {
            let sound = std::mem::take(&mut self.waiting);
            self.sound = speakers.play(sound, webm::SAMPLE_RATE);
        }
        let sound = self.sound.as_ref().map(Playing::position);
        self.clock.advance(seconds, sound);
        self.now.set(self.clock.time);
        let mut due = None;
        loop {
            if self.next.is_none() {
                self.next = self.pictures.try_recv().ok();
            }
            // Several can be due after a slow frame; only the last one counts.
            let time = self.clock.time + EARLY;
            match self.next.take_if(|next| next.time <= time) {
                Some(frame) => due = Some(frame),
                None => return due,
            }
        }
    }

    /// True once the last picture has been on long enough.
    pub(crate) fn is_over(&self) -> bool {
        self.clock.time >= self.end
    }

    /// Ends the sound early. The thread stops by itself once nobody takes its pictures anymore.
    pub(crate) fn stop(mut self) {
        if let Some(sound) = &mut self.sound {
            sound.stop();
        }
    }
}

/// Where the video is, in seconds. The thread that unpacks the pictures reads it, too.
#[derive(Clone, Default)]
struct Now(Arc<AtomicU32>);

impl Now {
    fn set(&self, time: f32) {
        self.0.store(time.to_bits(), Ordering::Relaxed);
    }

    fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
}

/// Unpacks all pictures after the first one, a few ahead of their time.
fn unpack_all(
    decoder: &mut Decoder,
    packets: &[Packet],
    now: &Now,
    sender: &SyncSender<VideoFrame>,
) {
    let mut index = 1;
    while index < packets.len() {
        index = skip_late(packets, index, now.get());
        // Without this picture the rest makes no sense. The last good one stays on.
        let Ok(frame) = unpack(decoder, &packets[index]) else {
            return;
        };
        // Nobody takes it anymore: the video was stopped early.
        if let Some(frame) = frame
            && sender.send(frame).is_err()
        {
            return;
        }
        index += 1;
    }
}

/// The next picture to unpack. Most pictures only hold what is different from the one before, so
/// none of them can be left out. But every few seconds there is a complete one: whoever is too late
/// for it can go on right there.
fn skip_late(packets: &[Packet], next: usize, now: f32) -> usize {
    let late = |packet: &Packet| packet.complete && packet.time <= now;
    let last = packets[next..].iter().rposition(late);
    next + last.unwrap_or(0)
}

/// When a video with these pictures is over: the last one is on as long as the others.
fn end(pictures: &[Packet]) -> f32 {
    match pictures {
        [first, .., last] => {
            let length = (last.time - first.time) / (pictures.len() - 1) as f32;
            last.time + length
        }
        [only] => only.time,
        [] => 0.0,
    }
}

/// Unpacks one picture. `None` is a hidden one that only helps with the pictures after it.
fn unpack(decoder: &mut Decoder, packet: &Packet) -> io::Result<Option<VideoFrame>> {
    let frames = decoder.decode_frame(&packet.data).map_err(broken)?;
    let mut shown = frames.into_iter().filter_map(|frame| frame.frame);
    let Some(frame) = shown.next_back() else {
        return Ok(None);
    };
    match (frame.y, frame.u, frame.v) {
        (PlaneData::U8(y), PlaneData::U8(u), PlaneData::U8(v))
            if (frame.subsampling_x, frame.subsampling_y) == (1, 1) =>
        {
            Ok(Some(VideoFrame {
                time: packet.time,
                size: (frame.width, frame.height),
                planes: [y, u, v],
            }))
        }
        _ => Err(broken("its colors are not 8 bit in 4:2:0")),
    }
}

/// Knows where the video is. The sound sets the pace: ears notice every gap in it, but no eye
/// misses a single picture.
#[derive(Default)]
struct Clock {
    time: f32,                          // Where the pictures are, in seconds.
    heard: f32,                         // Where the sound was in the last frame.
    waited: f32,                        // How long the pictures have waited for it to start.
}

impl Clock {
    /// Goes on by this many seconds. `sound` is where the sound is, if there is one.
    fn advance(&mut self, seconds: f32, sound: Option<f32>) {
        // It moves in small jumps. When it stands still, because it is over or somebody pulled the
        // plug, the pictures go on without it. So a video always comes to its end.
        let moved = sound.filter(|&sound| sound != self.heard);
        if sound.is_some() && self.heard == 0.0 && moved.is_none() && self.waited < LONGEST_WAIT {
            self.waited += seconds;
            return;
        }
        self.time += seconds;
        if let Some(sound) = moved {
            self.heard = sound;
            if sound - self.time > APART {
                self.time = sound;
            } else if self.time - sound > APART {
                // They never go back, they only wait.
                self.time -= seconds;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn packet(time: f32, complete: bool) -> Packet {
        Packet {
            time,
            complete,
            data: Vec::new(),
        }
    }

    /// The sound after this many seconds: it moves in jumps of 10 milliseconds.
    fn sound(time: f32) -> Option<f32> {
        Some((time * 100.0).floor() / 100.0)
    }

    #[test]
    fn without_sound_every_second_counts() {
        let mut clock = Clock::default();
        for _ in 0..60 {
            clock.advance(FRAME, None);
        }
        assert!((clock.time - 1.0).abs() < 1e-4);
    }

    #[test]
    fn the_pictures_start_with_the_sound() {
        let mut clock = Clock::default();
        for _ in 0..5 {
            clock.advance(FRAME, Some(0.0));
        }
        assert_eq!(clock.time, 0.0);
        clock.advance(FRAME, Some(0.01));
        assert_eq!(clock.time, FRAME);
        // Loudspeakers that never start: after a moment it goes on without them.
        let mut clock = Clock::default();
        for _ in 0..60 {
            clock.advance(FRAME, Some(0.0));
        }
        assert!((0.65..0.75).contains(&clock.time), "{}", clock.time);
    }

    #[test]
    fn small_differences_never_shake_the_pictures() {
        let mut clock = Clock::default();
        // The sound is 20 milliseconds behind the whole time.
        for frame in 1..600 {
            let before = clock.time;
            clock.advance(FRAME, sound(frame as f32 * FRAME - 0.02));
            if before > 0.0 {
                assert_eq!(clock.time, before + FRAME);
            }
        }
    }

    #[test]
    fn the_pictures_follow_the_sound_but_never_go_back() {
        let mut clock = Clock::default();
        clock.advance(FRAME, Some(0.01));
        // The window stood still for two seconds, and the sound went on.
        clock.advance(0.1, Some(2.0));
        assert_eq!(clock.time, 2.0);
        // Now the sound is half a second behind: the pictures wait until it is there.
        let mut frames = 0;
        while clock.time == 2.0 {
            frames += 1;
            clock.advance(FRAME, sound(1.5 + frames as f32 * FRAME));
        }
        assert!((27..=31).contains(&frames), "{frames}");
    }

    #[test]
    fn a_video_ends_even_when_the_sound_stops() {
        let mut clock = Clock::default();
        clock.advance(FRAME, Some(0.01));
        for _ in 0..60 {
            clock.advance(FRAME, Some(0.5));
        }
        assert!(clock.time > 1.4, "{}", clock.time);
    }

    #[test]
    fn a_slow_computer_goes_on_with_the_last_complete_picture() {
        // One picture per second; number 0, 4 and 8 are complete.
        let packets = (0..10).map(|index| packet(index as f32, index % 4 == 0));
        let packets: Vec<Packet> = packets.collect();
        // In time, or late with nothing complete in between: the next one has its turn.
        assert_eq!(skip_late(&packets, 1, 0.0), 1);
        assert_eq!(skip_late(&packets, 1, 3.9), 1);
        assert_eq!(skip_late(&packets, 5, 7.0), 5);
        assert_eq!(skip_late(&packets, 1, 4.0), 4);
        assert_eq!(skip_late(&packets, 1, 9.5), 8);
        // It never goes back.
        assert_eq!(skip_late(&packets, 9, 9.5), 9);
    }

    #[test]
    fn the_last_picture_is_on_as_long_as_the_others() {
        let packets = |times: &[f32]| {
            let packet = |&time| packet(time, false);
            times.iter().map(packet).collect::<Vec<Packet>>()
        };
        assert_eq!(end(&packets(&[0.0, 0.5, 1.0])), 1.5);
        assert_eq!(end(&packets(&[2.0])), 2.0);
        assert_eq!(end(&[]), 0.0);
    }

    #[test]
    fn an_odd_size_has_a_color_for_its_last_pixel() {
        let sizes = VideoFrame::plane_sizes((1921, 1080));
        assert_eq!(sizes, [(1921, 1080), (961, 540), (961, 540)]);
    }
}
