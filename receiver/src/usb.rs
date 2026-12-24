//! A phone on USB, through scrcpy's own server and FFmpeg.
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crate::h264::{self, VIDEO_SIZE};
use crate::input::{ON_ITS_SIDE, Android, Button, Input, Touch};
use crate::inner;
use crate::os::{self, Game};
use crate::pictures::{self, Newest, SIZE};
use crate::{pause, stopping};

/// Must be the version of the server in the package: it accepts no other.
pub const VERSION: &str = "5.1";
pub const SERVER: &str = "tools/scrcpy/scrcpy-server";
pub const ON_PHONE: &str = "/data/local/tmp/fruitbridge-server.jar";

/// Connects again and again until the game ends.
pub fn run(game: &Game) -> io::Result<()> {
    std::env::set_current_dir(os::home()?)?;
    for tool in os::TOOLS.iter().chain(&[SERVER]) {
        std::fs::metadata(tool).map_err(|error| io::Error::new(error.kind(), format!("{tool} is missing: {error}")))?;
    }
    let mut last = String::new();
    while !stopping() {
        // A missing phone gives the same message every time: once is enough.
        if let Err(error) = session(game)
            && last != error.to_string()
        {
            last = error.to_string();
            println!("[USB] {last}");
        }
        pause(Duration::from_secs(2));
    }
    Ok(())
}

fn session(game: &Game) -> io::Result<()> {
    let mut phone = Phone::start(Tool::usb()?)?;
    println!("[USB] Connected");
    let mut screen = pictures::screen(game)?;
    let newest = Newest::default();
    let decoder = Decoder::start(phone.video.try_clone()?, &newest)?;
    let input = Input::start(game, Control(phone.control.try_clone()?))?;
    let sound = Sound::start(phone.adb.clone());
    let result = pictures::show(game, &mut screen, &newest, |picture| Some(picture), |_| {
        let size = VIDEO_SIZE.load(Ordering::Acquire);
        game.turn(u8::from(ON_ITS_SIDE && size >> 16 > size & 0xffff));
        Ok(input.working() && decoder.working() && phone.working())
    });
    // The sockets first: they end the threads that wait for them.
    phone.disconnect();
    drop((sound, input, decoder));
    println!("[USB] Disconnected");
    result
}

/// ADB for one phone.
#[derive(Clone)]
struct Tool {
    program: &'static str,
    serial: String,
}

impl Tool {
    /// ADB's own USB choice: emulators and phones on the network do not count.
    fn usb() -> io::Result<Self> {
        let mut tool = Self { program: os::ADB, serial: String::new() };
        let serial = tool.ask(&["-d", "get-serialno"])?;
        if serial.is_empty() || serial == "unknown" {
            return Err(io::Error::other("Waiting for one phone with USB debugging"));
        }
        tool.serial = serial;
        Ok(tool)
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
                    println!("[USB] No sound from the phone: {}", result.err().map_or("it ended".into(), |error| error.to_string()));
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
        adb.ask(&["push", SERVER, ON_PHONE])?;
        let options = format!("audio=false clipboard_autosync=false max_size={} max_fps=60 video_bit_rate=4000000", pictures::HEIGHT);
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
        // it. For a landscape one see `ON_ITS_SIDE`.
        let (w, h) = (pictures::WIDTH, pictures::HEIGHT);
        let fit = if ON_ITS_SIDE {
            format!("scale=w='if(gt(iw,ih),{h},{w})':h='if(gt(iw,ih),{w},{h})',format=rgba,transpose=clock:passthrough=portrait")
        } else {
            format!("scale=w={w}:h='if(gt(iw,ih),2*trunc({w}*ih/iw/2),{h})',pad={w}:{h}:0:(oh-ih)/2:black,format=rgba")
        };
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
                println!("[USB] Video: {error}");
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

/// scrcpy's control messages.
struct Control<W>(W);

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
        self.0.write_all(&message)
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
        self.0.write_all(&message)
    }
}

#[test]
fn messages_have_scrcpys_layout() {
    VIDEO_SIZE.store(464 << 16 | 1024, Ordering::Release);
    let mut control = Control(Vec::new());
    control.touch(Touch::Down, 232, 512).unwrap();
    let mut wanted = vec![2, 0, 255, 255, 255, 255, 255, 255, 255, 254, 0, 0, 0, 232, 0, 0, 2, 0, 1, 208, 4, 0, 255, 255];
    wanted.extend([0; 8]);
    assert_eq!(control.0, wanted);
    control.0.clear();
    control.press(Button::VolumeUp).unwrap();
    assert_eq!(control.0[..14], [0, 0, 0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!((control.0.len(), control.0[15]), (28, 1));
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
