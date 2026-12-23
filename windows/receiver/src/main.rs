mod android;
mod config;
mod control;
mod decoder;
mod emulator;
mod framebuffer;
mod grpc;
mod ipc;
mod sound;
mod transport;

use std::io::{self, Read};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use android::AndroidSession;
use framebuffer::{FRAME_SIZE, Framebuffer, HEIGHT, WIDTH};

pub static STOP: AtomicBool = AtomicBool::new(false);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> isize;
    fn WaitForSingleObject(handle: isize, timeout: u32) -> u32;
    fn CloseHandle(handle: isize) -> i32;
    fn SetConsoleCtrlHandler(
        handler: Option<unsafe extern "system" fn(u32) -> i32>,
        add: i32,
    ) -> i32;
}

unsafe extern "system" fn console_handler(event: u32) -> i32 {
    if event == 0 || event == 1 {
        STOP.store(true, Ordering::Release);
        return 1;
    }

    0
}

#[link(name = "winmm")]
unsafe extern "system" {
    fn timeBeginPeriod(milliseconds: u32) -> u32;
}

fn main() -> io::Result<()> {
    // Short waits in the input loop otherwise last up to 16 ms.
    unsafe { timeBeginPeriod(1) };
    let managed = std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--managed"));
    let audio = managed && std::env::args_os().skip(3).any(|arg| arg == "--audio");
    if managed {
        let parent = std::env::args_os()
            .nth(2)
            .and_then(|v| v.to_str()?.parse::<u32>().ok())
            .ok_or_else(|| io::Error::other("Missing owner PID"))?;
        // --managed <game> --virtual <Android SDK folder> <data folder>
        let provider = std::env::args_os().nth(3).is_some_and(|arg| arg == "--virtual");
        let suffix = if provider { "Virtual" } else { "" };
        let name: Vec<_> = format!("Local\\FruitBridge_Stop{suffix}_{parent}\0")
            .encode_utf16()
            .collect();
        let event = unsafe { OpenEventW(0x00100000, 0, name.as_ptr()) };
        if event == 0 {
            return Err(io::Error::last_os_error());
        }
        thread::spawn(move || {
            unsafe {
                WaitForSingleObject(event, u32::MAX);
                CloseHandle(event);
            }
            STOP.store(true, Ordering::Release);
        });
        if provider {
            let mut folders = std::env::args_os().skip(4).map(std::path::PathBuf::from);
            let (Some(sdk), Some(home)) = (folders.next(), folders.next()) else {
                return Err(io::Error::other("Missing Android folders"));
            };
            return emulator::run(parent, &std::path::absolute(sdk)?, &std::path::absolute(home)?);
        }
        let path = std::env::current_exe()?;
        std::env::set_current_dir(
            path.parent()
                .ok_or_else(|| io::Error::other("Missing runtime directory"))?,
        )?;
        for tool in [config::ADB_PATH, config::SERVER_PATH, "ffmpeg.exe"] {
            std::fs::metadata(tool)?;
        }
    }
    println!("FruitBridge v{}", config::VERSION);
    println!("Automatic Android Live Mirroring");
    println!("Resolution: {}x{}", WIDTH, HEIGHT);
    println!("Format: BGRA");
    println!("Press Ctrl+C to disconnect");

    unsafe {
        if !managed && SetConsoleCtrlHandler(Some(console_handler), 1) == 0 {
            return Err(io::Error::last_os_error());
        }
    }

    let framebuffer = Framebuffer::new()?;
    let mut sequence = 0u32;

    let test_mode = std::env::args().any(|arg| {
        matches!(
            arg.as_str(),
            "--test-control" | "--test-touch" | "--test-tap"
        )
    });

    while !STOP.load(Ordering::Acquire) {
        framebuffer.invalidate();
        match run_session(&framebuffer, &mut sequence, managed, audio) {
            Ok(()) => {}
            Err(error) => {
                eprintln!("[Session] Error: {}", error);
            }
        }

        if STOP.load(Ordering::Acquire) || test_mode {
            break;
        }

        println!("[Reconnect] Waiting for Android...");

        for _ in 0..20 {
            if STOP.load(Ordering::Acquire) {
                break;
            }

            thread::sleep(Duration::from_millis(100));
        }
    }

    println!("[FruitBridge] Stopped");

    Ok(())
}

fn run_session(
    framebuffer: &Framebuffer,
    global_sequence: &mut u32,
    usb_only: bool,
    audio: bool,
) -> io::Result<()> {
    let android = AndroidSession::start(usb_only)?;

    if STOP.load(Ordering::Acquire) {
        return Ok(());
    }

    let latest = Arc::new(Mutex::new(None::<Vec<u8>>));
    let revision = Arc::new(AtomicU64::new(0));
    let decoded_revision = Arc::clone(&revision);
    let running = Arc::new(AtomicBool::new(true));

    println!("[FFmpeg] Connecting to Android stream...");

    let video_socket = transport::connect_video()?;
    let video_shutdown = video_socket.try_clone()?;

    let control = control::ControlChannel::connect()?;
    println!("[Control] Control socket connected");

    let mut ffmpeg = decoder::start()?;

    let decoder_input = ffmpeg.stdin.take().unwrap();

    let video_worker = transport::forward_video(video_socket, decoder_input);
    let mut stdout = ffmpeg.stdout.take().unwrap();

    let reader_latest = Arc::clone(&latest);
    let reader_running = Arc::clone(&running);

    let publisher = thread::current();
    let reader = thread::spawn(move || {
        let mut frame = vec![0u8; FRAME_SIZE];
        let mut decoded = 0u64;

        loop {
            match stdout.read_exact(&mut frame) {
                Ok(()) => {
                    decoded += 1;

                    {
                        let mut slot = reader_latest.lock().unwrap();

                        match slot.as_mut() {
                            Some(previous) => {
                                std::mem::swap(previous, &mut frame);
                            }
                            None => {
                                *slot = Some(frame.clone());
                            }
                        }
                    }

                    decoded_revision.store(decoded, Ordering::Release);
                    publisher.unpark();
                    if decoded == 1 {
                        println!("Android video connected");
                        println!("Status: READY");
                    }

                    if decoded % 120 == 0 {
                        println!("Decoded frames: {}", decoded);
                    }
                }

                Err(error) => {
                    if !STOP.load(Ordering::Acquire) {
                        eprintln!("Video stream ended: {}", error);
                    }

                    reader_running.store(false, Ordering::Release);
                    publisher.unpark();
                    break;
                }
            }
        }
    });

    let test_control = std::env::args().any(|arg| arg == "--test-control");

    let test_touch = std::env::args().any(|arg| arg == "--test-touch");

    let test_tap = std::env::args().any(|arg| arg == "--test-tap");

    let mut control = Some(control);

    let mut ipc_worker = None;

    if !test_control && !test_touch && !test_tap {
        match ipc::start(control.take().unwrap(), Arc::clone(&running)) {
            Ok(worker) => {
                ipc_worker = Some(worker);
            }

            Err(error) => {
                eprintln!("[IPC] Startup error: {}", error);
                running.store(false, Ordering::Release);
            }
        }
    }

    let mut tap_tested = false;
    let mut touch_tested = false;
    let mut control_tested = false;
    let mut sequence = 0u32;
    let mut last_revision = 0;
    let mut last_publish = Instant::now();
    let mut playback = audio.then(android::Playback::new);

    while running.load(Ordering::Acquire) && !STOP.load(Ordering::Acquire) {
        if let Some(playback) = playback.as_mut() {
            playback.poll(&android);
        }
        if ipc_worker
            .as_ref()
            .is_some_and(|worker| worker.is_finished())
        {
            eprintln!("[Session] Control channel ended");
            break;
        }

        if video_worker.is_finished() {
            eprintln!("[Session] Video transport ended");
            break;
        }
        let current = revision.load(Ordering::Acquire);
        if test_control
            || test_touch
            || test_tap
            || current != last_revision
            || last_publish.elapsed() >= Duration::from_millis(500)
        {
            let slot = latest.lock().unwrap();

            if let Some(frame) = slot.as_ref() {
                let next = global_sequence.wrapping_add(1).max(1);

                if framebuffer.publish(frame, next) {
                    last_revision = current;
                    last_publish = Instant::now();
                    *global_sequence = next;
                    sequence += 1;

                    if sequence % 300 == 0 {
                        println!("Published frames: {}", sequence);
                    }
                }
            }
        }

        if test_control && !control_tested && sequence >= 60 {
            control_tested = true;

            println!("[Control] Testing HOME key...");

            match control.as_mut().unwrap().press_key(3) {
                Ok(()) => println!("[Control] HOME event sent"),
                Err(error) => eprintln!("[Control] Error: {}", error),
            }
        }

        if test_touch && !touch_tested && sequence >= 90 {
            touch_tested = true;

            let result = (|| -> io::Result<()> {
                println!("[Control] Testing swipe...");

                control
                    .as_mut()
                    .unwrap()
                    .touch(control::ACTION_DOWN, 232, 5, 464, 1024)?;

                for step in 1..=30 {
                    let y = 5 + (695 * step / 30);

                    control
                        .as_mut()
                        .unwrap()
                        .touch(control::ACTION_MOVE, 232, y, 464, 1024)?;

                    thread::sleep(Duration::from_millis(12));
                }

                control
                    .as_mut()
                    .unwrap()
                    .touch(control::ACTION_UP, 232, 700, 464, 1024)?;

                println!("[Control] Swipe sent");

                Ok(())
            })();

            if let Err(error) = result {
                eprintln!("[Control] Touch error: {}", error);
            }
        }

        if test_tap && !tap_tested && sequence >= 90 {
            tap_tested = true;

            println!("[Control] Testing tap at 232, 512...");

            match control.as_mut().unwrap().tap(232, 512, 464, 1024) {
                Ok(()) => println!("[Control] Tap sent"),
                Err(error) => eprintln!("[Control] Tap error: {}", error),
            }
        }

        // The decoder wakes this thread for every picture.
        thread::park_timeout(Duration::from_millis(config::PUBLISH_INTERVAL_MS));
    }

    println!("[FruitBridge] Shutting down...");
    framebuffer.invalidate();

    running.store(false, Ordering::Release);

    if let Some(worker) = ipc_worker {
        match worker.join() {
            Ok(Ok(())) => {}
            Ok(Err(error)) => {
                eprintln!("[IPC] Error: {}", error);
            }
            Err(_) => {
                eprintln!("[IPC] Worker panicked");
            }
        }
    }

    drop(control);

    let _ = video_shutdown.shutdown(std::net::Shutdown::Both);

    let _ = ffmpeg.kill();
    let _ = ffmpeg.wait();
    let _ = reader.join();
    let _ = video_worker.join();

    drop(android);

    println!("FruitBridge disconnected");

    Ok(())
}
