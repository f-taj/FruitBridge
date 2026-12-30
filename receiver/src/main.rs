// SPDX-License-Identifier: GPL-3.0-or-later
//! Brings Android to the game: the player's phone, or our own Android on this PC.
//! The mod starts one of these for its game and reads the pictures from it.
//! Everything that depends on the operating system is in `os`.
/// The usual one ends this program when nobody listens any more. The game may be
/// gone already while Android still has to power off.
macro_rules! println {
    ($($text:tt)*) => {{
        use std::io::Write as _;
        let _ = std::writeln!(std::io::stdout(), $($text)*);
    }};
}

mod camera;
mod emulator;
mod games;
mod grpc;
mod h264;
mod inner;
mod input;
mod meeting;
mod mic;
mod notes;
mod os;
mod pad;
mod pictures;
mod sound;
mod turn;
mod usb;
mod wireless;

use std::io::{self, Read};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// Set when the game ends or the player chooses another Android.
static STOP: AtomicBool = AtomicBool::new(false);

fn stopping() -> bool {
    STOP.load(Ordering::Acquire)
}

/// Waits without missing the end of the game.
fn pause(time: Duration) {
    let end = Instant::now() + time;
    while !stopping() && Instant::now() < end {
        thread::sleep(Duration::from_millis(50).min(end.saturating_duration_since(Instant::now())));
    }
}

/// What a program says, if it ends well and in time. `over` ends it early. A phone that
/// left the network never answers.
fn answer_of(command: &mut Command, time: Duration, over: impl Fn() -> bool) -> io::Result<Vec<u8>> {
    let mut program = command.stdout(Stdio::piped()).spawn()?;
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
        if over() || Instant::now() > end {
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
    Ok(reader.join().unwrap_or_default())
}

/// fruitbridge --managed <game's process> [--virtual <Android SDK> <data folder> [--vulkan]]
/// fruitbridge --microphones: lists them, for the mod's menu.
fn main() -> io::Result<()> {
    let usage = || io::Error::other("FruitBridge is started by its mod");
    let mut args = std::env::args_os().skip(1);
    match args.next() {
        Some(arg) if arg == "--microphones" => {
            for (name, text) in os::microphones()? {
                println!("{name}\t{text}");
            }
            return Ok(());
        }
        Some(arg) if arg == "--managed" => {}
        _ => return Err(usage()),
    }
    let game = args.next().and_then(|pid| pid.to_str()?.parse().ok()).ok_or_else(usage)?;
    match args.next() {
        Some(mode) if mode == "--virtual" => {
            let mut folder = || args.next().map(PathBuf::from).ok_or_else(usage).and_then(std::path::absolute);
            let (sdk, home) = (folder()?, folder()?);
            let vulkan = args.next().is_some_and(|arg| arg == "--vulkan") || os::setting("GameVulkan").as_deref() == Some("1");
            emulator::run(&os::Game::open(game, true)?, &sdk, &home, vulkan)
        }
        _ => usb::run(&os::Game::open(game, false)?),
    }
}

#[test]
fn nobody_waits_for_a_phone_that_is_gone() {
    let sleep = || {
        let mut command = Command::new(if cfg!(windows) { "ping" } else { "sleep" });
        command.args(if cfg!(windows) { &["-n", "6", "127.0.0.1"][..] } else { &["5"] });
        command
    };
    let start = Instant::now();
    assert!(answer_of(&mut sleep(), Duration::from_millis(100), || false).is_err());
    assert!(answer_of(&mut sleep(), Duration::from_secs(5), || true).is_err());
    assert!(start.elapsed() < Duration::from_secs(1));
    let mut echo = Command::new(if cfg!(windows) { "cmd" } else { "echo" });
    echo.args(if cfg!(windows) { &["/c", "echo hello"][..] } else { &["hello"] });
    assert_eq!(answer_of(&mut echo, Duration::from_secs(5), || false).unwrap().trim_ascii(), b"hello");
}
