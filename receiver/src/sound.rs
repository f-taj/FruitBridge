//! Plays Android's sound on the PC's usual output. The emulator sends the
//! sound over its local port and opens no audio device itself.
use std::fmt;
use std::io;
use std::time::{Duration, Instant};

use crate::grpc::{self, Subscription};
use crate::os::Speaker;

pub const RATE: u32 = 48_000;
pub const BYTES_PER_MS: usize = RATE as usize * 4 / 1000;
/// Collected before playing, and kept, so a late packet is not heard. Each time
/// that this was not enough it becomes more: how late packets are depends on the PC.
const START: usize = 50 * BYTES_PER_MS;
const MORE: usize = 20 * BYTES_PER_MS;
const MOST: usize = 130 * BYTES_PER_MS;
/// After this long without a gap it becomes a little less again: what a game does
/// while it loads does not make the sound late for the whole evening.
const CALM: Duration = Duration::from_secs(120);
const LESS: usize = 10 * BYTES_PER_MS;
/// No packets for this long: Android was silent, and nothing was late.
const PAUSE: Duration = Duration::from_millis(300);
/// This much more than usual waiting means that the sound is late: the newest is
/// dropped until only the usual amount waits, so it is not late for long.
const LATE: usize = 110 * BYTES_PER_MS;

/// Android's clock and the sound card's are never the same. This changes the
/// speed by up to 1 % to keep the same amount of sound waiting. In use it is a
/// small part of that, which cannot be heard.
struct Pace {
    /// The last frames of the previous packet, and the place between them.
    before: [[f32; 2]; 3],
    at: f64,
    waiting: f64,
    /// The amount to keep.
    keep: usize,
}

impl Pace {
    fn new() -> Self {
        Self { before: [[0.0; 2]; 3], at: 0.0, waiting: START as f64, keep: START }
    }

    /// Takes 16 bit stereo, and how many bytes wait to be played.
    fn fit(&mut self, sound: &[u8], waiting: usize) -> Vec<u8> {
        self.waiting += (waiting as f64 - self.waiting) * 0.02;
        let step = 1.0 + (self.waiting / self.keep as f64 - 1.0).clamp(-1.0, 1.0) * 0.01;
        let sample = |b: &[u8]| f32::from(i16::from_le_bytes([b[0], b[1]]));
        let mut frames = self.before.to_vec();
        frames.extend(sound.chunks_exact(4).map(|f| [sample(f), sample(&f[2..])]));
        let mut out = Vec::with_capacity(sound.len() + 64);
        while self.at + 3.0 < frames.len() as f64 {
            let (i, t) = (self.at as usize, self.at.fract() as f32);
            for side in 0..2 {
                let [a, b, c, d] = [0, 1, 2, 3].map(|k| frames[i + k][side]);
                // A smooth curve through the four nearest samples.
                let value = b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
                out.extend((value.round() as i16).to_le_bytes());
            }
            self.at += step;
        }
        self.at -= (frames.len() - 3) as f64;
        self.before.copy_from_slice(&frames[frames.len() - 3..]);
        out
    }
}

/// Counts the places where loud sound stops within a sample or two: Android
/// itself was late there.
fn cuts(sound: &[u8]) -> u32 {
    let left: Vec<i32> = sound.chunks_exact(4).map(|f| i32::from(i16::from_le_bytes([f[0], f[1]]))).collect();
    left.windows(20).filter(|w| w[0].abs() > 100 && w[4..].iter().all(|v| v.abs() < 5)).count().min(1) as u32
}

/// Whether sound is dropped now, for how much is waiting.
fn catch_up(late: bool, waiting: usize, keep: usize) -> bool {
    waiting > if late { keep } else { keep + LATE }
}

pub struct Output {
    speaker: Speaker,
    /// Collected here until there is enough to begin.
    first: Option<Vec<u8>>,
    pace: Pace,
    late: bool,
    /// How often everything was played before more came.
    empty: u32,
    /// When there was sound last, unless it was left out on purpose since.
    last: Option<Instant>,
    /// When the amount to keep was right last.
    changed: Instant,
}

impl fmt::Display for Output {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        let ms = |bytes: f64| bytes / BYTES_PER_MS as f64;
        write!(to, "ran empty {} times, {:.0} of {:.0} ms waiting", self.empty, ms(self.pace.waiting), ms(self.pace.keep as f64))
    }
}

impl Output {
    pub fn open() -> io::Result<Self> {
        Ok(Self { speaker: Speaker::open()?, first: Some(Vec::new()), pace: Pace::new(), late: false, empty: 0, last: None, changed: Instant::now() })
    }

    /// What comes now is silence and is not played.
    pub fn rest(&mut self) {
        self.last = None;
    }

    /// Returns false for sound that was dropped because too much was waiting.
    pub fn play(&mut self, sound: &[u8]) -> io::Result<bool> {
        let waiting = self.speaker.waiting();
        if self.first.is_none() && waiting == 0 {
            if self.last.is_some_and(|last| last.elapsed() < PAUSE) {
                self.empty += 1;
                self.pace.keep = (self.pace.keep + MORE).min(MOST);
                self.changed = Instant::now();
            }
            self.pace.waiting = self.pace.keep as f64;
            self.first = Some(Vec::new());
        }
        self.last = Some(Instant::now());
        if self.pace.keep > START && self.changed.elapsed() > CALM {
            self.pace.keep = (self.pace.keep - LESS).max(START);
            self.changed = Instant::now();
        }
        let keep = self.pace.keep;
        self.late = catch_up(self.late, waiting, keep);
        if self.late {
            self.pace.waiting = keep as f64;
            return Ok(false);
        }
        // While it collects, there is nothing to adjust to.
        let sound = self.pace.fit(sound, if self.first.is_some() { keep } else { waiting });
        let ready = match self.first.take() {
            Some(mut first) => {
                first.extend(sound);
                if first.len() < keep {
                    self.first = Some(first);
                    return Ok(true);
                }
                first
            }
            None => sound,
        };
        if !ready.is_empty() {
            self.speaker.write(ready)?;
        }
        Ok(true)
    }
}

/// Android's sound while the result exists. Without it, pictures and touch go on.
pub fn start(port: u16, token: String) -> Subscription {
    let mut format = Vec::new();
    grpc::number(&mut format, 1, RATE.into());
    grpc::number(&mut format, 2, 1); // Stereo.
    grpc::number(&mut format, 3, 1); // Signed 16 bit.
    let mut output: Option<Output> = None;
    let (mut packets, mut dropped, mut cut) = (0u32, 0u32, 0u32);
    let mut retry = Instant::now();
    Subscription::start(port, token, "streamAudio", format, move |packet| {
        let Some(sound) = grpc::find_bytes(&packet, 3).filter(|s| !s.is_empty() && s.len() % 4 == 0) else { return };
        if packets == 0 {
            println!("[Sound] Playing");
        }
        packets += 1;
        cut += cuts(sound);
        if output.is_none() && Instant::now() >= retry {
            retry = Instant::now() + Duration::from_secs(2);
            match Output::open() {
                Ok(opened) => output = Some(opened),
                Err(error) => println!("[Sound] {error}"),
            }
        }
        let Some(device) = output.as_mut() else { return };
        match device.play(sound) {
            Ok(played) => dropped += u32::from(!played),
            // The device went away: a later packet opens the one that is there.
            Err(error) => {
                println!("[Sound] {error}");
                output = None;
                return;
            }
        }
        if packets % 2000 == 0 {
            println!(
                "[Sound] {packets} packets, {dropped} dropped, {device}, {cut} cuts by Android"
            );
        }
    })
}

#[test]
fn the_pace_changes_without_breaking_the_sound() {
    for (waiting, wanted) in [(START, 1.0), (0, 1.0 / 0.99), (START * 2, 1.0 / 1.01)] {
        let mut pace = Pace::new();
        pace.waiting = waiting as f64;
        let tone = |i: usize| (8000.0 * (i as f64 * 0.0576).sin()) as i16;
        let mut out = Vec::new();
        for packet in 0..100 {
            let sound: Vec<u8> = (0..487).flat_map(|i| tone(packet * 487 + i).to_le_bytes().repeat(2)).collect();
            out.extend(pace.fit(&sound, waiting));
        }
        let left: Vec<i32> = out.chunks_exact(4).map(|f| i32::from(i16::from_le_bytes([f[0], f[1]]))).collect();
        assert!((left.len() as f64 / 48_700.0 - wanted).abs() < 0.0002, "{} {wanted}", left.len());
        // A tone has no sudden bends. The start is one.
        assert!(left[10..].windows(3).all(|w| (w[0] - 2 * w[1] + w[2]).abs() < 32));
    }
    let hole: Vec<u8> = (0..400).flat_map(|i| (if i < 200 { 900i16 } else { 1 }).to_le_bytes().repeat(2)).collect();
    assert_eq!((cuts(&hole), cuts(&[0; 1600])), (1, 0));
}

#[test]
fn late_sound_catches_up_at_once() {
    let ms = |ms: usize| ms * BYTES_PER_MS;
    assert!(!catch_up(false, ms(150), START) && catch_up(false, ms(170), START));
    assert!(catch_up(true, ms(200), START) && !catch_up(true, ms(40), START));
}
