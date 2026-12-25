// SPDX-License-Identifier: GPL-3.0-or-later
//! Brings Android to the game: a phone on USB, or our own Android on this PC.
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

use std::io;
use std::path::PathBuf;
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

/// fruitbridge --managed <game's process> [--virtual <Android SDK> <data folder> [--vulkan]]
/// fruitbridge --microphones: lists them, for the mod's menu.
fn main() -> io::Result<()> {
    let usage = || io::Error::other("FruitBridge is started by its mod");
    let mut args = std::env::args_os().skip(1);
    match args.next() {
        #[cfg(unix)]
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
