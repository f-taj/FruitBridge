//! The player's own phone, on USB or on Wi-Fi, through scrcpy's own server and FFmpeg.
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crate::h264::{self, VIDEO_SIZE};
use crate::input::{Android, Answer, Button, Input, Touch};
use crate::inner;
use crate::notes::{Desk, Notes};
use crate::os::{self, Game};
use crate::pad::Pad;
use crate::pictures::{self, Newest, SIZE};
use crate::wireless::{Codes, Finder, Pulse, Step};
use crate::{pause, stopping};

/// Must be the version of the server in the package: it accepts no other.
pub const VERSION: &str = "5.1";
pub const SERVER: &str = "tools/scrcpy/scrcpy-server";
/// The longest text to paste.
const COPIED: usize = 16_000;
pub const ON_PHONE: &str = "/data/local/tmp/fruitbridge-server.jar";

/// Waits for a phone and shows it until it is gone. The mod starts this again then:
/// the end tells it that no phone is there, also while the game's one is put away.
pub fn run(game: &Game) -> io::Result<()> {
    std::env::set_current_dir(os::home()?)?;
    for tool in os::TOOLS.iter().chain(&[SERVER]) {
        std::fs::metadata(tool).map_err(|error| io::Error::new(error.kind(), format!("{tool} is missing: {error}")))?;
    }
    let mut last = String::new();
    let mut finder = Finder::default();
    let tell = game.teller();
    while !stopping() {
        let adb = wait(game, &mut finder, |step| if let Some(tell) = &tell { tell(&format!("\u{3}{}", step as u8)) })?;
        let Some(adb) = adb else { break };
        // The same message every time: once is enough.
        match session(game, adb) {
            Ok(()) => return Ok(()),
            Err(error) if last != error.to_string() => {
                last = error.to_string();
                println!("[Phone] {last}");
            }
            Err(_) => {}
        }
        pause(Duration::from_secs(2));
    }
    Ok(())
}

/// Until a phone is there. A cable goes first: it is faster. None: the game ended.
fn wait(game: &Game, finder: &mut Finder, tell: impl Fn(Step)) -> io::Result<Option<Tool>> {
    let (to, codes) = mpsc::channel();
    let _input = Input::start(game, Codes(to))?;
    let any = Tool { program: os::ADB, serial: String::new(), wireless: false };
    let mut told = false;
    while !stopping() {
        if let Some(serial) = any.usb() {
            return Ok(Some(Tool { serial, ..any }));
        }
        if let Some(serial) = finder.find(&any) {
            return Ok(Some(Tool { serial, wireless: true, ..any }));
        }
        if !std::mem::replace(&mut told, true) {
            println!("[Phone] Waiting for a phone on USB or Wi-Fi");
        }
        let end = Instant::now() + Duration::from_secs(2);
        while !stopping() && Instant::now() < end {
            if let Ok(code) = codes.recv_timeout(Duration::from_millis(50)) {
                tell(Step::Working);
                tell(finder.pair(&any, &code));
                break;
            }
        }
    }
    Ok(None)
}

/// An error: there was no connection.
fn session(game: &Game, adb: Tool) -> io::Result<()> {
    let mut phone = Phone::start(adb)?;
    println!("[Phone] Connected over {}", if phone.adb.wireless { "Wi-Fi" } else { "USB" });
    let pulse = phone.adb.wireless.then(|| Pulse::start(phone.adb.clone()));
    let mut screen = pictures::screen(game)?;
    let newest = Newest::default();
    let decoder = Decoder::start(phone.video.try_clone()?, &newest)?;
    let pad = Pad::new({
        let adb = phone.adb.clone();
        move |line| adb.command(&["shell", "-T", line])
    });
    let desk = Desk::new(0, {
        let adb = phone.adb.clone();
        move |line| {
            let mut command = adb.command(&["shell", "-T", line]);
            command.stderr(Stdio::null());
            command
        }
    });
    let input = Input::start(game, Control { to: phone.control.try_clone()?, pad: Some(pad), meta: 0, desk: Some(Arc::clone(&desk)) })?;
    let notes = game.teller().map(|tell| Notes::start(desk, tell));
    let (from, looked) = (phone.control.try_clone()?, Arc::new(AtomicBool::new(false)));
    let clips = thread::spawn({
        let looked = Arc::clone(&looked);
        move || copies(from, |text| {
            if looked.load(Ordering::Relaxed) && os::copied().as_deref() != Some(text) {
                os::copy(text);
            }
        })
    });
    let sound = Sound::start(phone.adb.clone());
    let result = pictures::show(game, &mut screen, &newest, |picture| Some(picture), |visible| {
        looked.store(visible, Ordering::Relaxed);
        let size = VIDEO_SIZE.load(Ordering::Acquire);
        game.turn(u8::from(size >> 16 > size & 0xffff));
        let lost = pulse.as_ref().is_some_and(|pulse| pulse.lost.load(Ordering::Acquire));
        Ok(input.working() && decoder.working() && phone.working() && !lost)
    });
    // The sockets first: they end the threads that wait for them.
    phone.disconnect();
    drop((sound, input, decoder, notes, pulse));
    let _ = clips.join();
    println!("[Phone] Disconnected{}", result.err().map_or(String::new(), |error| format!(": {error}")));
    Ok(())
}

/// ADB for one phone.
#[derive(Clone)]
pub struct Tool {
    program: &'static str,
    /// Empty: no phone is chosen yet.
    serial: String,
    wireless: bool,
}

impl Tool {
    /// ADB's own USB choice: emulators and phones on the network do not count.
    fn usb(&self) -> Option<String> {
        self.ask(&["-d", "get-serialno"]).ok().filter(|serial| !serial.is_empty() && serial != "unknown")
    }

    /// Gives up after this time: a phone on the network may never answer.
    pub fn ask_for(&self, args: &[&str], time: Duration) -> io::Result<String> {
        let mut program = self.command(args).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
        let end = Instant::now() + time;
        let mut from = program.stdout.take().unwrap();
        let reader = thread::spawn(move || {
            let mut text = Vec::new();
            let _ = from.read_to_end(&mut text);
            text
        });
        let status = loop {
            if let Some(status) = program.try_wait()? {
                break status;
            }
            if stopping() || Instant::now() > end {
                let _ = program.kill();
                let _ = program.wait();
                return Err(io::Error::new(io::ErrorKind::TimedOut, "The phone does not answer"));
            }
            thread::sleep(Duration::from_millis(20));
        };
        // A server that ADB has just started can keep the pipe open.
        while !reader.is_finished() && Instant::now() < end {
            thread::sleep(Duration::from_millis(5));
        }
        if !reader.is_finished() || !status.success() {
            return Err(io::Error::other("ADB did not succeed"));
        }
        Ok(String::from_utf8_lossy(&reader.join().unwrap_or_default()).trim().to_string())
    }

    /// Lets go of a phone on the network.
    pub fn drop_connection(&self) {
        let any = Self { serial: String::new(), ..self.clone() };
        let _ = any.ask_for(&["disconnect", &self.serial], Duration::from_secs(3));
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(self.program);
        os::quiet(&mut command);
        if !self.serial.is_empty() {
            command.args(["-s", &self.serial]);
        }
        command.args(args).stdin(Stdio::null());
        command
    }

    fn ask(&self, args: &[&str]) -> io::Result<String> {
        let output = self.command(args).output()?;
        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
            // The serial number of the phone stays out of the log.
            return Err(io::Error::other(if self.serial.is_empty() { error } else { error.replace(&self.serial, "phone") }));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}

impl Tool {
    /// Starts scrcpy's server, which is on the phone already, and connects to it.
    fn serve<T>(&self, options: &str, connect: impl FnOnce(u16, &mut Child) -> io::Result<T>) -> io::Result<(Child, u16, T)> {
        // A name of its own: an earlier server may still be on its way out.
        let id = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().subsec_nanos() & 0x7fff_ffff;
        // ADB chooses a port that is free and says which one.
        let port = self.ask(&["forward", "tcp:0", &format!("localabstract:scrcpy_{id:08x}")])?;
        let port = port.parse().map_err(|_| io::Error::other("ADB gave no port"))?;
        let launch = format!(
            "CLASSPATH={ON_PHONE} app_process / com.genymobile.scrcpy.Server {VERSION} scid={id:08x} tunnel_forward=true {options} \
             cleanup=false send_device_meta=false send_stream_meta=false send_dummy_byte=true send_frame_meta=true"
        );
        let mut server = self.command(&["shell", &launch]).stdout(Stdio::inherit()).stderr(Stdio::inherit()).spawn()?;
        match connect(port, &mut server) {
            Ok(sockets) => Ok((server, port, sockets)),
            Err(error) => {
                self.end(&mut server, port);
                Err(error)
            }
        }
    }

    fn end(&self, server: &mut Child, port: u16) {
        let _ = server.kill();
        let _ = server.wait();
        let _ = self.ask(&["forward", "--remove", &format!("tcp:{port}")]);
    }
}

/// The phone's sound on the PC, from Android 11 on. The phone itself is silent
/// meanwhile. A server of its own: without it, pictures and touch go on.
struct Sound {
    stop: Arc<AtomicBool>,
    socket: Arc<Mutex<Option<TcpStream>>>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Sound {
    fn start(adb: Tool) -> Self {
        let (stop, socket) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None::<TcpStream>)));
        let (over, open) = (Arc::clone(&stop), Arc::clone(&socket));
        let worker = thread::spawn(move || {
            let mut failed = 0;
            // Android 11 refuses while the phone is locked: later it can work.
            while !over.load(Ordering::Acquire) && failed < 20 {
                let start = Instant::now();
                let options = "video=false control=false log_level=warn audio=true audio_source=output audio_codec=raw";
                let result = adb.serve(options, |port, server| answer(port, server, || over.load(Ordering::Acquire))).and_then(|(mut server, port, sound)| {
                    *open.lock().unwrap() = Some(sound.try_clone()?);
                    // The phone may have gone between the two.
                    let result = if over.load(Ordering::Acquire) { Ok(()) } else { inner::play(sound, "From the phone", || 1.0) };
                    open.lock().unwrap().take();
                    adb.end(&mut server, port);
                    result
                });
                if over.load(Ordering::Acquire) {
                    break;
                }
                failed = if start.elapsed().as_secs() > 30 { 0 } else { failed + 1 };
                if failed < 2 {
                    println!("[Phone] No sound from the phone: {}", result.err().map_or("it ended".into(), |error| error.to_string()));
                }
                thread::park_timeout(Duration::from_secs(5));
            }
        });
        Self { stop, socket, worker: Some(worker) }
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(socket) = self.socket.lock().unwrap().take() {
            let _ = socket.shutdown(Shutdown::Both);
        }
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

struct Phone {
    adb: Tool,
    server: Child,
    port: u16,
    video: TcpStream,
    control: TcpStream,
}

impl Phone {
    fn start(adb: Tool) -> io::Result<Self> {
        let push = ["push", SERVER, ON_PHONE];
        // On a network it may go away meanwhile, and ADB would wait for many minutes.
        if adb.wireless { adb.ask_for(&push, Duration::from_secs(20))? } else { adb.ask(&push)? };
        let options = format!("audio=false max_size={} max_fps=60 video_bit_rate=4000000", pictures::HEIGHT);
        let (server, port, (video, control)) = adb.serve(&options, connect)?;
        Ok(Self { adb, server, port, video, control })
    }

    fn working(&mut self) -> bool {
        matches!(self.server.try_wait(), Ok(None))
    }

    fn disconnect(&self) {
        let _ = self.video.shutdown(Shutdown::Both);
        let _ = self.control.shutdown(Shutdown::Both);
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.disconnect();
        self.adb.end(&mut self.server, self.port);
    }
}

/// ADB accepts at once, also before the server listens. The server's first byte
/// says that it is there.
pub fn answer(port: u16, server: &mut Child, stopping: impl Fn() -> bool) -> io::Result<TcpStream> {
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        let mut first = [1];
        let attempt = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).and_then(|mut socket| {
            socket.set_read_timeout(Some(Duration::from_secs(5)))?;
            socket.read_exact(&mut first)?;
            socket.set_read_timeout(None)?;
            Ok(socket)
        });
        match attempt {
            Ok(socket) if first == [0] => return Ok(socket),
            Ok(_) => return Err(io::Error::other("Unexpected answer from the phone")),
            Err(error) if stopping() || Instant::now() > end => return Err(error),
            Err(_) => {}
        }
        if let Some(status) = server.try_wait()? {
            return Err(io::Error::other(format!("The phone's server ended: {status}")));
        }
        thread::sleep(Duration::from_millis(50));
    }
}

fn connect(port: u16, server: &mut Child) -> io::Result<(TcpStream, TcpStream)> {
    let video = answer(port, server, stopping)?;
    let control = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
    control.set_nodelay(true)?;
    control.set_write_timeout(Some(Duration::from_secs(2)))?;
    Ok((video, control))
}

/// FFmpeg between two threads: one feeds it, the other takes its pictures.
struct Decoder {
    ffmpeg: Child,
    workers: Vec<thread::JoinHandle<()>>,
}

impl Decoder {
    fn start(video: TcpStream, newest: &Newest) -> io::Result<Self> {
        // The in-game screen is wider than most phones: an upright picture fills
        // it. A landscape one lies on its side, and fills it too.
        let (w, h) = (pictures::WIDTH, pictures::HEIGHT);
        let fit = format!("scale=w='if(gt(iw,ih),{h},{w})':h='if(gt(iw,ih),{w},{h})',format=rgba,transpose=clock:passthrough=portrait");
        let mut command = Command::new(os::FFMPEG);
        let mut ffmpeg = os::quiet(&mut command)
            .args(["-hide_banner", "-loglevel", "warning", "-nostdin", "-flags", "low_delay", "-threads", "1"])
            .args(["-fpsprobesize", "0", "-probesize", "32768", "-analyzeduration", "0", "-f", "h264", "-i", "pipe:0"])
            .args(["-vf", &fit, "-fps_mode", "passthrough", "-c:v", "rawvideo", "-threads:v", "1", "-flush_packets", "1"])
            .args(["-f", "rawvideo", "pipe:1"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let (stdin, mut stdout) = (ffmpeg.stdin.take().unwrap(), ffmpeg.stdout.take().unwrap());
        let newest = newest.clone();
        let feed = thread::spawn(move || {
            if let Err(error) = h264::forward(io::BufReader::new(video), stdin)
                && !stopping()
            {
                println!("[Phone] Video: {error}");
            }
        });
        let take = thread::spawn(move || {
            let mut picture = vec![0; SIZE];
            while stdout.read_exact(&mut picture).is_ok() {
                // The one that nobody took is written over: no new memory.
                picture = newest.put(picture).unwrap_or_else(|| vec![0; SIZE]);
            }
        });
        Ok(Self { ffmpeg, workers: vec![feed, take] })
    }

    fn working(&self) -> bool {
        !self.workers.iter().any(|worker| worker.is_finished())
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        let _ = self.ffmpeg.kill();
        let _ = self.ffmpeg.wait();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

/// What was copied on the phone, until the connection ends. The server tells of nothing
/// that was copied before.
fn copies(mut from: impl Read, each: impl Fn(&str)) {
    let mut number = |size: usize| {
        let mut bytes = [0; 8];
        from.read_exact(&mut bytes[8 - size..]).ok().map(|()| u64::from_be_bytes(bytes))
    };
    // Written so that one reader is borrowed at a time.
    while let Some(kind) = number(1) {
        let size = match kind {
            0 => number(4),
            1 => Some(8), // It has taken ours.
            2 => number(2).and_then(|_| number(2)),
            _ => None,
        };
        let Some(size) = size.filter(|&size| size <= 1 << 20) else { return };
        let mut text = Vec::with_capacity(size as usize);
        for _ in 0..size {
            let Some(byte) = number(1) else { return };
            text.push(byte as u8);
        }
        if kind == 0 && let Ok(text) = std::str::from_utf8(&text) && !text.is_empty() {
            each(text);
        }
    }
}

/// Android's names for the keys of a PC's keyboard, by their Linux input codes from 1 on.
const KEYS: [u8; 111] = [
    111, 8, 9, 10, 11, 12, 13, 14, 15, 16, 7, 69, 70, 67, 61, // Escape, the numbers, backspace, tab.
    45, 51, 33, 46, 48, 53, 49, 37, 43, 44, 71, 72, 66, 113, // From Q to enter, control.
    29, 47, 32, 34, 35, 36, 38, 39, 40, 74, 75, 68, 59, 73, // From A, shift.
    54, 52, 31, 50, 30, 42, 41, 55, 56, 76, 60, 155, 57, 62, 115, // From Z, alt, space.
    131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 143, 116, // F1 to F10.
    151, 152, 153, 156, 148, 149, 150, 157, 145, 146, 147, 144, 158, // The number pad.
    0, 0, 73, 141, 142, 0, 0, 0, 0, 0, 0, 0, 160, 114, 154, 0, 58, 0, // F11, F12.
    122, 19, 92, 21, 22, 123, 20, 93, 124, 112, // Home and the arrows.
];

/// The bits that a held key adds to every other one: shift, control and alt.
fn held(code: u32) -> u32 {
    match code {
        42 => 0x41,
        54 => 0x81,
        29 => 0x3000,
        97 => 0x5000,
        56 => 0x12,
        100 => 0x22,
        _ => 0,
    }
}

/// scrcpy's control messages.
struct Control<W> {
    to: W,
    pad: Option<Pad>,
    /// Which of shift, control and alt are down.
    meta: u32,
    desk: Option<Arc<Desk>>,
}

impl<W: Write> Control<W> {
    fn press_key(&mut self, action: u8, code: u32) -> io::Result<()> {
        // The bits for "either side" stay while one of the two is down.
        let mut meta = self.meta;
        for (sides, either) in [(0xc0, 1), (0x6000, 0x1000), (0x30, 2)] {
            meta = if meta & sides == 0 { meta & !either } else { meta | either };
        }
        let mut message = vec![0, action];
        message.extend(code.to_be_bytes());
        message.extend([0; 4]); // No repeats.
        message.extend(meta.to_be_bytes());
        self.to.write_all(&message)
    }
}

impl<W: Write + Send + 'static> Android for Control<W> {
    /// Android drops touches that are meant for a picture of another size.
    fn size(&self) -> (i32, i32) {
        let size = VIDEO_SIZE.load(Ordering::Acquire);
        ((size >> 16) as i32, (size & 0xffff) as i32)
    }

    fn touch(&mut self, touch: Touch, x: i32, y: i32) -> io::Result<()> {
        let (width, height) = self.size();
        let (action, pressure) = match touch {
            Touch::Down => (0, u16::MAX),
            Touch::Up => (1, 0),
            Touch::Move => (2, u16::MAX),
        };
        let mut message = vec![2, action];
        message.extend((-2i64).to_be_bytes()); // A finger, not a mouse.
        message.extend(x.to_be_bytes());
        message.extend(y.to_be_bytes());
        message.extend((width as u16).to_be_bytes());
        message.extend((height as u16).to_be_bytes());
        message.extend(pressure.to_be_bytes());
        message.extend([0; 8]); // No buttons.
        self.to.write_all(&message)
    }

    fn press(&mut self, button: Button) -> io::Result<()> {
        let code: u32 = match button {
            Button::Home => 3,
            Button::Back => 4,
            Button::VolumeUp => 24,
            Button::VolumeDown => 25,
            Button::PlayPause => 85,
            Button::Next => 87,
            Button::Previous => 88,
        };
        let mut message = Vec::new();
        for action in [0, 1] {
            message.extend([0, action]);
            message.extend(code.to_be_bytes());
            message.extend([0; 8]); // No repeats, no other keys held.
        }
        self.to.write_all(&message)
    }

    /// The phone's own lock for its screen stays as the player has it.
    fn turn(&mut self, side: Option<bool>) {
        let (width, height) = self.size();
        // This only ever turns it the other way. An app that is always upright stays so.
        if side == Some(width > height) {
            return;
        }
        let _ = self.to.write_all(&[11]);
    }

    fn key(&mut self, code: u32, down: bool) -> io::Result<()> {
        let Some(&key) = KEYS.get(code.wrapping_sub(1) as usize).filter(|&&key| key != 0) else { return Ok(()) };
        self.meta = if down { self.meta | held(code) } else { self.meta & !(held(code) & 0x60f0) };
        self.press_key(u8::from(!down), key.into())
    }

    fn pad(&mut self, change: Option<(usize, i32)>) {
        if let Some(pad) = &self.pad {
            pad.change(change);
        }
    }

    fn answer(&mut self, answer: Answer) {
        if let Some(desk) = &self.desk {
            desk.answer(answer);
        }
    }

    /// Only now, so that nothing copied on the PC reaches the phone unasked.
    fn paste(&mut self) {
        let Some(copied) = os::copied().filter(|text| !text.is_empty() && text.len() <= COPIED) else { return };
        let mut message = vec![9];
        message.extend([0; 9]); // No answer is needed, and Ctrl+V comes by itself.
        message.extend((copied.len() as u32).to_be_bytes());
        message.extend(copied.as_bytes());
        let _ = self.to.write_all(&message);
    }
}

#[test]
fn messages_have_scrcpys_layout() {
    VIDEO_SIZE.store(464 << 16 | 1024, Ordering::Release);
    let mut control = Control { to: Vec::new(), pad: None, meta: 0, desk: None };
    control.touch(Touch::Down, 232, 512).unwrap();
    let mut wanted = vec![2, 0, 255, 255, 255, 255, 255, 255, 255, 254, 0, 0, 0, 232, 0, 0, 2, 0, 1, 208, 4, 0, 255, 255];
    wanted.extend([0; 8]);
    assert_eq!(control.to, wanted);
    control.to.clear();
    control.press(Button::VolumeUp).unwrap();
    assert_eq!(control.to[..14], [0, 0, 0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!((control.to.len(), control.to[15]), (28, 1));
    control.to.clear();
    control.turn(None);
    control.turn(Some(false)); // It is upright.
    assert_eq!(control.to, [11]);
    control.turn(Some(true));
    assert_eq!(control.to, [11, 11]);
    control.to.clear();
    // Both shifts and A: the letter stays a capital one until the second is up.
    for (code, down) in [(42, true), (54, true), (42, false), (30, true), (54, false), (30, false), (84, true), (0, true), (500, true)] {
        control.key(code, down).unwrap();
    }
    let sent: Vec<_> = control.to.chunks(14).map(|m| (m[1], m[5], u32::from_be_bytes(m[10..].try_into().unwrap()))).collect();
    assert_eq!(sent, [(0, 59, 0x41), (0, 60, 0xc1), (1, 59, 0x81), (0, 29, 0x81), (1, 60, 0), (1, 29, 0)]);
}

#[test]
fn the_keys_are_in_their_places() {
    let key = |code: usize| KEYS[code - 1];
    let same = [(1, 111), (11, 7), (16, 45), (28, 66), (30, 29), (44, 54), (57, 62), (59, 131), (71, 151), (83, 158), (88, 142), (96, 160), (100, 58), (103, 19), (108, 20), (111, 112)];
    assert!(same.into_iter().all(|(code, name)| key(code) == name));
}

#[test]
fn what_the_phone_copied_is_read() {
    let texts = std::cell::RefCell::new(Vec::new());
    let mut sent = vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3];
    sent.extend("sí".as_bytes());
    sent.extend([2, 0, 1, 0, 1, 7, 0, 0, 0, 0, 1, b'x', 0, 0, 0, 9, 9]);
    copies(&sent[..], |text| texts.borrow_mut().push(text.to_string()));
    assert_eq!(*texts.borrow(), ["sí", "x"]);
}

#[test]
fn the_server_is_found_as_soon_as_it_listens() {
    let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let phone = thread::spawn(move || {
        drop(listener.accept().unwrap()); // ADB without a server behind it.
        let (mut video, _) = listener.accept().unwrap();
        video.write_all(&[0, 7]).unwrap();
        let (mut control, _) = listener.accept().unwrap();
        let mut byte = [0];
        control.read_exact(&mut byte).unwrap();
        byte[0]
    });
    let mut server = if cfg!(windows) { Command::new("ping") } else { Command::new("sleep") };
    let mut server = server.args(if cfg!(windows) { &["-n", "20", "127.0.0.1"][..] } else { &["20"] }).stdout(Stdio::null()).spawn().unwrap();
    let (mut video, mut control) = connect(port, &mut server).unwrap();
    let mut byte = [0];
    video.read_exact(&mut byte).unwrap();
    control.write_all(&[9]).unwrap();
    assert_eq!((byte[0], phone.join().unwrap()), (7, 9));
    server.kill().unwrap();
    server.wait().unwrap();
}
