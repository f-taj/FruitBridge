//! Plays Android's sound on the PC's usual output. The emulator sends the
//! sound over its local port and opens no audio device itself.
use std::ffi::c_void;
use std::io;
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::grpc::{self, Client};

const RATE: u32 = 48_000;
const BYTES_PER_MS: usize = RATE as usize * 4 / 1000;
/// Collected before playing, so a late packet is not heard.
const START: usize = 60 * BYTES_PER_MS;
/// More than this waiting means that the sound is late: the newest is dropped.
const LATE: usize = 240 * BYTES_PER_MS;
const DONE: u32 = 1;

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
}

impl Output {
    fn open() -> io::Result<Self> {
        let format = Format { tag: 1, channels: 2, rate: RATE, bytes_per_second: RATE * 4, block: 4, bits: 16, extra: 0 };
        let mut device = 0;
        // The default device, also after the user chooses another one.
        check(unsafe { waveOutOpen(&mut device, u32::MAX, &format, 0, 0, 0) })?;
        let output = Self { device, queue: Vec::new(), playing: false };
        check(unsafe { waveOutPause(device) })?;
        Ok(output)
    }

    /// Returns false for sound that was dropped because too much was waiting.
    fn play(&mut self, sound: Vec<u8>) -> io::Result<bool> {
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
            check(unsafe { waveOutPause(device) })?;
        }
        let waiting: usize = self.queue.iter().map(|(_, sound)| sound.len()).sum();
        if waiting > LATE {
            return Ok(false);
        }
        let mut sound = sound;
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
    let (mut packets, mut dropped, mut gaps) = (0u32, 0u32, 0u32);
    let mut last = Instant::now();
    while let Some(packet) = client.next()? {
        let Some(sound) = grpc::find_bytes(&packet, 3).filter(|s| !s.is_empty() && s.len() % 4 == 0) else { continue };
        if packets == 0 {
            println!("[Sound] Playing");
        }
        packets += 1;
        gaps += u32::from(last.elapsed() > Duration::from_millis(100));
        last = Instant::now();
        if output.is_none() {
            output = Some(Output::open()?);
        }
        match output.as_mut().unwrap().play(sound.to_vec()) {
            Ok(played) => dropped += u32::from(!played),
            // The device went away: the next packet opens the one that is there.
            Err(error) => {
                println!("[Sound] {error}");
                output = None;
            }
        }
        if packets % 2000 == 0 {
            println!("[Sound] {packets} packets, {dropped} dropped, {gaps} pauses");
        }
    }
    Ok(())
}
