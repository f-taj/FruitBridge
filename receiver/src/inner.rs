//! Android's sound, taken inside Android by scrcpy's server. The emulator's own
//! output is about a tenth of a second late, and later by a millisecond with every
//! second that an app plays, which is heard in games. Apps that do not let their
//! sound be taken still come through that one (`sound::start`), and so does
//! everything when this cannot start.
use std::io::{self, BufRead, BufReader, Read};
use std::net::{Shutdown, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::mic::Mic;
use crate::notes::{shell, tool};
use crate::os::{self, Family};
use crate::sound::{BYTES_PER_MS, Output};
use crate::usb::{ON_PHONE, SERVER, VERSION, answer};

/// Silence for this long is not played: the PC's sound can rest.
const QUIET: usize = 1000 * BYTES_PER_MS;

/// What is taken has full loudness, whatever Android's volume is.
struct Volume {
    /// As the bits of a factor: media and calls. Half until Android has answered.
    now: [AtomicU32; 2],
    mic: Option<Arc<Mic>>,
}

impl Volume {
    fn set(&self, stream: usize, factor: f32) {
        self.now[stream].store(factor.to_bits(), Ordering::Relaxed);
    }

    /// Browsers and call apps play as a call while they record.
    fn factor(&self) -> f32 {
        let call = self.mic.as_ref().is_some_and(|mic| mic.state() != 0);
        f32::from_bits(self.now[usize::from(call)].load(Ordering::Relaxed))
    }

    /// Reads both from Android.
    fn ask(&self, adb: &Path) {
        for (stream, id) in [(0, 3), (1, 0)] {
            let answer = shell(adb, &format!("cmd media_session volume --stream {id} --get")).output();
            if let Some(factor) = answer.ok().and_then(|text| level(&String::from_utf8_lossy(&text.stdout), stream)) {
                self.set(stream, factor);
            }
        }
    }
}

/// From "volume is 5 in range [0..15]".
fn level(text: &str, stream: usize) -> Option<f32> {
    let (now, range) = text.split_once("volume is ")?.1.split_once(" in range [")?;
    let (low, high) = range.split_once(']')?.0.split_once("..")?;
    Some(factor(now.trim().parse().ok()?, low.parse().ok()?, high.parse().ok()?, stream))
}

/// Android's own curves for its speaker.
fn factor(now: f32, low: f32, high: f32, stream: usize) -> f32 {
    const MEDIA: [(f32, f32); 4] = [(1.0, -58.0), (20.0, -40.0), (60.0, -17.0), (100.0, 0.0)];
    const CALL: [(f32, f32); 4] = [(0.0, -24.0), (33.0, -16.0), (66.0, -8.0), (100.0, 0.0)];
    let place = 100.0 * (now - low) / (high - low).max(1.0);
    let curve = if stream == 0 { MEDIA } else { CALL };
    if place < curve[0].0 {
        return 0.0;
    }
    let decibels = curve.windows(2).find(|w| place <= w[1].0).map_or(0.0, |w| w[0].1 + (w[1].1 - w[0].1) * (place - w[0].0) / (w[1].0 - w[0].0));
    10f32.powf(decibels / 20.0)
}

/// From one factor to another within a packet: a step would click.
fn scale(sound: &mut [u8], from: f32, to: f32) {
    let frames = (sound.len() / 4).max(1) as f32;
    if from == 1.0 && to == 1.0 {
        return;
    }
    for (i, frame) in sound.chunks_exact_mut(4).enumerate() {
        let factor = from + (to - from) * (i as f32 + 1.0) / frames;
        for sample in frame.chunks_exact_mut(2) {
            let value = f32::from(i16::from_le_bytes([sample[0], sample[1]])) * factor;
            sample.copy_from_slice(&(value.round() as i16).to_le_bytes());
        }
    }
}

/// Plays what scrcpy's server sends, until the connection ends. `factor`: the loudness.
pub fn play(mut socket: TcpStream, name: &str, factor: impl Fn() -> f32) -> io::Result<()> {
    let mut output: Option<Output> = None;
    let mut retry = Instant::now();
    let (mut quiet, mut last, mut packets) = (QUIET, factor(), 0u32);
    let (mut head, mut sound) = ([0; 12], Vec::new());
    // Time and flags, the size, and 16 bit stereo.
    while socket.read_exact(&mut head).is_ok() {
        let size = u32::from_be_bytes(head[8..].try_into().unwrap()) as usize;
        if size == 0 || size % 4 != 0 || size > 1 << 20 {
            return Err(io::Error::other("unknown sound from Android"));
        }
        sound.resize(size, 0);
        if socket.read_exact(&mut sound).is_err() {
            break;
        }
        if packets == 0 {
            println!("[Sound] {name}");
        }
        packets += 1;
        quiet = if sound.iter().all(|byte| *byte == 0) { quiet.saturating_add(size) } else { 0 };
        let now = factor();
        scale(&mut sound, last, now);
        last = now;
        if quiet >= QUIET {
            output.iter_mut().for_each(Output::rest);
            continue;
        }
        if output.is_none() && Instant::now() >= retry {
            retry = Instant::now() + Duration::from_secs(2);
            output = Output::open().inspect_err(|error| println!("[Sound] {error}")).ok();
        }
        let Some(device) = output.as_mut() else { continue };
        if let Err(error) = device.play(&sound) {
            println!("[Sound] {error}");
            output = None;
        } else if packets % 1000 == 0 {
            println!("[Sound] {name}: {device}");
        }
    }
    Ok(())
}

struct Shared {
    adb: PathBuf,
    server: String,
    volume: Volume,
    stop: AtomicBool,
    socket: Mutex<Option<TcpStream>>,
    log: Mutex<Option<Family>>,
}

impl Shared {
    fn stopping(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// Until the connection ends. Returns how long there was sound.
    fn play(&self) -> io::Result<Duration> {
        tool(&self.adb, &["push", &self.server, ON_PHONE])?;
        let id = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos() & 0x7fff_ffff;
        let port = tool(&self.adb, &["forward", "tcp:0", &format!("localabstract:scrcpy_{id:08x}")])?;
        let port: u16 = port.parse().map_err(|_| io::Error::other("ADB gave no port"))?;
        let launch = format!(
            "CLASSPATH={ON_PHONE} app_process / com.genymobile.scrcpy.Server {VERSION} scid={id:08x} log_level=warn tunnel_forward=true \
             video=false control=false audio=true audio_source=playback audio_codec=raw cleanup=false \
             send_device_meta=false send_stream_meta=false send_dummy_byte=true send_frame_meta=true"
        );
        let result = shell(&self.adb, &launch).stdout(Stdio::inherit()).stderr(Stdio::inherit()).spawn().and_then(|mut server| {
            let result = self.listen(port, &mut server);
            let _ = server.kill();
            let _ = server.wait();
            result
        });
        self.socket.lock().unwrap().take();
        let _ = tool(&self.adb, &["forward", "--remove", &format!("tcp:{port}")]);
        result
    }

    fn listen(&self, port: u16, server: &mut Child) -> io::Result<Duration> {
        let socket = answer(port, server, || self.stopping())?;
        *self.socket.lock().unwrap() = Some(socket.try_clone()?);
        if self.stopping() {
            return Ok(Duration::ZERO);
        }
        let start = Instant::now();
        play(socket, "Taken inside Android", || self.volume.factor())?;
        Ok(start.elapsed())
    }

    /// Android's log says when the volume changes. The connection can be lost,
    /// above all right after Android's start: then all is asked again.
    fn follow(&self) {
        while !self.stopping() {
            let lines = {
                let mut log = self.log.lock().unwrap();
                *log = Family::start(shell(&self.adb, "logcat -T 1 -v raw -s vol.Events:I").stdout(Stdio::piped())).ok();
                log.as_mut().and_then(|log| log.child.stdout.take())
            };
            if self.stopping() {
                break; // Nobody else would end it.
            }
            self.volume.ask(&self.adb);
            for line in lines.into_iter().flat_map(|lines| BufReader::new(lines).split(b'\n').map_while(Result::ok)) {
                let line = String::from_utf8_lossy(&line);
                let words: Vec<&str> = line.split_whitespace().collect();
                if let ["writeEvent", "level_changed" | "mute_changed", "STREAM_MUSIC" | "STREAM_VOICE_CALL", _] = words[..] {
                    self.volume.ask(&self.adb);
                }
            }
            thread::park_timeout(Duration::from_secs(1));
        }
        self.log.lock().unwrap().take();
    }
}

pub struct Inner {
    shared: Arc<Shared>,
    workers: Vec<JoinHandle<()>>,
}

impl Inner {
    pub fn start(adb: PathBuf, mic: Option<Arc<Mic>>) -> Option<Self> {
        let server = os::home().ok()?.join(SERVER);
        if !server.exists() {
            println!("[Sound] {SERVER} is missing: sound has more delay");
            return None;
        }
        let volume = Volume { now: [const { AtomicU32::new(0x3f00_0000) }; 2], mic };
        let shared = Arc::new(Shared { adb, server: server.to_string_lossy().into_owned(), volume, stop: AtomicBool::new(false), socket: Mutex::default(), log: Mutex::default() });
        let this = Arc::clone(&shared);
        let volume = thread::spawn(move || this.follow());
        let this = Arc::clone(&shared);
        let sound = thread::spawn(move || {
            this.volume.ask(&this.adb);
            let mut failed = 0;
            while !this.stopping() && failed < 8 {
                let result = this.play();
                if this.stopping() {
                    break;
                }
                failed = if result.as_ref().is_ok_and(|time| time.as_secs() > 30) { 0 } else { failed + 1 };
                println!("[Sound] Inside Android it ended: {}", result.map_or_else(|error| error.to_string(), |time| format!("after {} s", time.as_secs())));
                thread::park_timeout(Duration::from_secs(1 << failed));
            }
        });
        Some(Self { shared, workers: vec![volume, sound] })
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(socket) = self.shared.socket.lock().unwrap().take() {
            let _ = socket.shutdown(Shutdown::Both);
        }
        self.shared.log.lock().unwrap().take(); // It ends with this.
        for worker in self.workers.drain(..) {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

#[test]
fn androids_volume_becomes_a_factor() {
    let near = |a: Option<f32>, b: f32| (a.unwrap() - b).abs() < 0.001;
    assert!(near(level("[V] volume is 15 in range [0..15]", 0), 1.0));
    assert!(near(level("[V] volume is 0 in range [0..15]", 0), 0.0));
    assert!(near(level("[V] volume is 9 in range [0..15]\n", 0), 10f32.powf(-17.0 / 20.0)));
    assert!(near(level("[V] volume is 1 in range [1..15]", 1), 10f32.powf(-24.0 / 20.0)));
    assert!(level("Error", 0).is_none());
    let mut before = 0.0;
    for step in 1..=15 {
        let now = factor(step as f32, 0.0, 15.0, 0);
        assert!(now > before && now <= 1.0);
        before = now;
    }
}

#[test]
fn loudness_changes_without_a_step() {
    let mut sound: Vec<u8> = 10_000i16.to_le_bytes().repeat(2000);
    scale(&mut sound, 1.0, 0.0);
    let left: Vec<i32> = sound.chunks_exact(4).map(|f| i32::from(i16::from_le_bytes([f[0], f[1]]))).collect();
    assert!(left[0] > 9_900 && left[999] == 0 && left.windows(2).all(|w| (w[0] - w[1]).abs() <= 11));
}
