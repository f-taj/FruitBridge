//! Plays Android's sound on the PC's usual output. The emulator sends the
//! sound over its local port and opens no audio device itself.
use std::ffi::c_void;
use std::io;
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::grpc::{self, Client};

const RATE: u32 = 48_000;
const BYTES_PER_MS: usize = RATE as usize * 4 / 1000;
/// Collected before playing, and kept, so a late packet is not heard.
const START: usize = 80 * BYTES_PER_MS;
/// More than this waiting means that the sound is late: the newest is dropped.
const LATE: usize = 240 * BYTES_PER_MS;
const DONE: u32 = 1;

/// Android's clock and the sound card's are never the same. This changes the
/// speed by up to 1 % to keep the same amount of sound waiting. In use it is a
/// small part of that, which cannot be heard.
struct Pace {
    /// The last frames of the previous packet, and the place between them.
    before: [[f32; 2]; 3],
    at: f64,
    waiting: f64,
}

impl Pace {
    fn new() -> Self {
        Self { before: [[0.0; 2]; 3], at: 0.0, waiting: START as f64 }
    }

    /// Takes 16 bit stereo, and how many bytes wait to be played.
    fn fit(&mut self, sound: &[u8], waiting: usize) -> Vec<u8> {
        self.waiting += (waiting as f64 - self.waiting) * 0.02;
        let step = 1.0 + (self.waiting / START as f64 - 1.0).clamp(-1.0, 1.0) * 0.01;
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

#[repr(C, packed)]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes_per_second: u32,
    block: u16,
    bits: u16,
    extra: u16,
}

#[repr(C)]
struct Header {
    data: *mut u8,
    length: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut c_void,
    reserved: usize,
}

#[link(name = "winmm")]
unsafe extern "system" {
    fn waveOutOpen(out: *mut isize, device: u32, format: *const Format, callback: usize, user: usize, flags: u32) -> u32;
    fn waveOutPrepareHeader(out: isize, header: *mut Header, size: u32) -> u32;
    fn waveOutUnprepareHeader(out: isize, header: *mut Header, size: u32) -> u32;
    fn waveOutWrite(out: isize, header: *mut Header, size: u32) -> u32;
    fn waveOutPause(out: isize) -> u32;
    fn waveOutRestart(out: isize) -> u32;
    fn waveOutReset(out: isize) -> u32;
    fn waveOutClose(out: isize) -> u32;
}

const HEADER: u32 = size_of::<Header>() as u32;

fn check(code: u32) -> io::Result<()> {
    if code == 0 { Ok(()) } else { Err(io::Error::other(format!("audio output error {code}"))) }
}

/// The buffers stay at their address until Windows has finished with them.
struct Output {
    device: isize,
    queue: Vec<(Box<Header>, Vec<u8>)>,
    playing: bool,
    pace: Pace,
    /// How often everything was played before more came.
    empty: u32,
}

impl Output {
    fn open() -> io::Result<Self> {
        let format = Format { tag: 1, channels: 2, rate: RATE, bytes_per_second: RATE * 4, block: 4, bits: 16, extra: 0 };
        let mut device = 0;
        // The default device, also after the user chooses another one.
        check(unsafe { waveOutOpen(&mut device, u32::MAX, &format, 0, 0, 0) })?;
        let output = Self { device, queue: Vec::new(), playing: false, pace: Pace::new(), empty: 0 };
        check(unsafe { waveOutPause(device) })?;
        Ok(output)
    }

    /// Returns false for sound that was dropped because too much was waiting.
    fn play(&mut self, sound: &[u8]) -> io::Result<bool> {
        let device = self.device;
        self.queue.retain_mut(|(header, _)| {
            let done = unsafe { (&raw const header.flags).read_volatile() } & DONE != 0;
            if done {
                unsafe { waveOutUnprepareHeader(device, &mut **header, HEADER) };
            }
            !done
        });
        if self.playing && self.queue.is_empty() {
            self.playing = false;
            self.empty += 1;
            check(unsafe { waveOutPause(device) })?;
        }
        let waiting: usize = self.queue.iter().map(|(_, sound)| sound.len()).sum();
        if waiting > LATE {
            return Ok(false);
        }
        // While it collects, there is nothing to adjust to.
        let mut sound = self.pace.fit(sound, if self.playing { waiting } else { START });
        if sound.is_empty() {
            return Ok(true);
        }
        let mut header = Box::new(Header {
            data: sound.as_mut_ptr(),
            length: sound.len() as u32,
            recorded: 0,
            user: 0,
            flags: 0,
            loops: 0,
            next: std::ptr::null_mut(),
            reserved: 0,
        });
        check(unsafe { waveOutPrepareHeader(device, &mut *header, HEADER) })?;
        let written = check(unsafe { waveOutWrite(device, &mut *header, HEADER) });
        if written.is_err() {
            unsafe { waveOutUnprepareHeader(device, &mut *header, HEADER) };
            return written.map(|()| false);
        }
        let ready = waiting + sound.len() >= START;
        self.queue.push((header, sound));
        if !self.playing && ready {
            self.playing = true;
            check(unsafe { waveOutRestart(device) })?;
        }
        Ok(true)
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.device);
            for (header, _) in &mut self.queue {
                waveOutUnprepareHeader(self.device, &mut **header, HEADER);
            }
            waveOutClose(self.device);
        }
    }
}

/// Android's sound while this exists. An open stream would keep the emulator
/// from powering off, so it is closed first.
pub struct Sound {
    /// The open connection, and whether to go on.
    state: Arc<Mutex<(Option<TcpStream>, bool)>>,
    worker: Option<JoinHandle<()>>,
}

impl Sound {
    /// Without sound, pictures and touch still go on.
    pub fn start(port: u16, token: String) -> Self {
        let state = Arc::new(Mutex::new((None, true)));
        let shared = Arc::clone(&state);
        let worker = thread::spawn(move || {
            while shared.lock().unwrap().1 {
                let result = listen(port, &token, &shared);
                if !shared.lock().unwrap().1 {
                    break;
                }
                if let Err(error) = result {
                    println!("[Sound] {error}");
                }
                thread::park_timeout(Duration::from_secs(2));
            }
        });
        Self { state, worker: Some(worker) }
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        let mut state = self.state.lock().unwrap();
        state.1 = false;
        if let Some(mut socket) = state.0.take() {
            // Cancelled first: the emulator then ends its side at once.
            let _ = grpc::cancel(&mut socket);
            thread::sleep(Duration::from_millis(300));
            let _ = socket.shutdown(Shutdown::Both);
        }
        drop(state);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

fn listen(port: u16, token: &str, state: &Mutex<(Option<TcpStream>, bool)>) -> io::Result<()> {
    let mut format = Vec::new();
    grpc::number(&mut format, 1, RATE.into());
    grpc::number(&mut format, 2, 1); // Stereo.
    grpc::number(&mut format, 3, 1); // Signed 16 bit.
    let mut client = Client::connect(port, token)?;
    {
        let mut state = state.lock().unwrap();
        if !state.1 {
            return Ok(());
        }
        state.0 = Some(client.wait_forever()?); // Nothing arrives while Android is silent.
    }
    client.open("streamAudio", &format)?;
    let mut output = None;
    let (mut packets, mut dropped, mut cut) = (0u32, 0u32, 0u32);
    while let Some(packet) = client.next()? {
        let Some(sound) = grpc::find_bytes(&packet, 3).filter(|s| !s.is_empty() && s.len() % 4 == 0) else { continue };
        if packets == 0 {
            println!("[Sound] Playing");
        }
        packets += 1;
        cut += cuts(sound);
        if output.is_none() {
            output = Some(Output::open()?);
        }
        match output.as_mut().unwrap().play(sound) {
            Ok(played) => dropped += u32::from(!played),
            // The device went away: the next packet opens the one that is there.
            Err(error) => {
                println!("[Sound] {error}");
                output = None;
            }
        }
        if packets % 2000 == 0 {
            let (empty, waiting) = output.as_ref().map_or((0, 0.0), |o| (o.empty, o.pace.waiting / BYTES_PER_MS as f64));
            println!("[Sound] {packets} packets, {dropped} dropped, ran empty {empty} times, {waiting:.0} ms waiting, {cut} cuts by Android");
        }
    }
    Ok(())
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
