//! From whatever makes the pictures to the game. Both Androids share this.
use std::io;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::os::{Game, Screen};
use crate::{pause, stopping};

/// Android's upright screen as the game receives it.
pub const WIDTH: usize = 576;
pub const HEIGHT: usize = 1024;
/// RGBA, the order that both the emulator and the games' mods use.
pub const SIZE: usize = WIDTH * HEIGHT * 4;

/// Holds only the newest picture: a late one is replaced, never queued.
#[derive(Clone, Default)]
pub struct Newest(Arc<(Mutex<Option<Vec<u8>>>, Condvar)>);

impl Newest {
    /// Returns the picture that nobody took, to use its memory again.
    pub fn put(&self, picture: Vec<u8>) -> Option<Vec<u8>> {
        let old = self.0.0.lock().unwrap().replace(picture);
        self.0.1.notify_one();
        old
    }

    pub fn clear(&self) {
        *self.0.0.lock().unwrap() = None;
    }

    fn take(&self, wait: Duration) -> Option<Vec<u8>> {
        let slot = self.0.0.lock().unwrap();
        self.0.1.wait_timeout_while(slot, wait, |slot| slot.is_none()).unwrap().0.take()
    }
}

/// The previous owner of the screen may need a moment to let go of it.
pub fn screen(game: &Game) -> io::Result<Screen> {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        match Screen::new(game) {
            Err(_) if Instant::now() < until && !stopping() => pause(Duration::from_millis(100)),
            result => return result,
        }
    }
}

/// Shows pictures until `alive` ends. It gets whether the phone is out, so a
/// provider can rest meanwhile. `pixels` finds the RGBA bytes in what was put.
pub fn show(
    game: &Game,
    screen: &mut Screen,
    newest: &Newest,
    pixels: impl Fn(&[u8]) -> Option<&[u8]>,
    mut alive: impl FnMut(bool) -> io::Result<bool>,
) -> io::Result<()> {
    let mut last: Option<Vec<u8>> = None;
    let (mut waiting, mut repeated) = (false, Instant::now());
    let mut count = 0u32;
    while !stopping() {
        let visible = game.shown(Duration::ZERO);
        if !alive(visible)? {
            break;
        }
        if !visible {
            game.shown(Duration::from_millis(100));
            continue;
        }
        let wait = Duration::from_millis(if waiting { 2 } else { 100 });
        if let Some(picture) = newest.take(wait)
            && let Some(new) = pixels(&picture).filter(|new| new.len() == SIZE)
            && last.as_deref().and_then(&pixels) != Some(new)
        {
            last = Some(picture);
            waiting = true;
        }
        // A still picture is repeated, so the game knows that Android is there.
        if let Some(picture) = last.as_deref().and_then(&pixels)
            && (waiting || repeated.elapsed() >= Duration::from_millis(500))
            && screen.publish(picture)?
        {
            (waiting, repeated) = (false, Instant::now());
            count += 1;
            if count % 1000 == 1 {
                println!("[Pictures] {count} shown");
            }
        }
    }
    Ok(())
}
