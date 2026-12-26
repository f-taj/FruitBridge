//! The game's picture for Android's cameras. PengVIn hands it over after the
//! frame is on its way: nothing here waits for the graphics card.
use std::sync::Mutex;
use std::time::{Duration, Instant};

use pengvin_mod::Host;

use crate::meeting::{SHOWN, crop, slots::Slots};

const FRONT: u8 = 2;
const ACROSS: usize = SHOWN.0 as usize;
const DOWN: usize = SHOWN.1 as usize;
const INTERVAL: Duration = Duration::from_millis(33);
/// How long to wait for a picture that was asked for.
const ABANDON: Duration = Duration::from_secs(1);
/// A picture comes some frames after it was asked for. Waiting for each before the
/// next one gave only 16 a second at 60 fps, and fewer in a slower game.
const ON_THE_WAY: usize = 4;

/// What was asked for: its number, when, and whether it is only for its size.
type Asked = (u32, Instant, bool);

/// The game's thread only asks. Another one takes the pictures and makes them
/// smaller: that needs some milliseconds, which the player would notice.
#[derive(Default)]
pub struct Film {
    plan: Mutex<Plan>,
}

#[derive(Default)]
struct Plan {
    asked: Vec<Asked>,
    /// When the next one is due.
    next: Option<Instant>,
    number: u32,
    /// The camera, and Android's quarter turns.
    now: (u8, u8),
}

/// The memory of the thread that takes them.
#[derive(Default)]
pub struct Desk {
    scaled: Vec<u8>,
    small: Vec<u8>,
}

struct Taken<'a> {
    number: u32,
    wanted: &'a [Asked],
    lens: u8,
    turn: u8,
    scaled: &'a mut Vec<u8>,
    small: &'a mut Vec<u8>,
    good: bool,
}

unsafe extern "C" fn take(
    user: usize, number: u32, width: u32, height: u32, _: bool, _: *const [u32; 4], rgba: *const u8, length: usize,
) {
    let taken = unsafe { &mut *(user as *mut Taken) };
    taken.number = number;
    // Other mods share the capture: only what was asked for is ours.
    if taken.wanted.iter().any(|&(wanted, _, only_size)| number == wanted && !only_size) && !rgba.is_null() {
        let from = unsafe { std::slice::from_raw_parts(rgba, length) };
        let shape = if taken.turn & 1 == 1 { (DOWN, ACROSS) } else { (ACROSS, DOWN) };
        taken.good = fit(from, (width as usize, height as usize), shape, taken.scaled);
        if taken.good {
            place(taken.scaled, taken.turn, taken.lens, taken.small);
        }
    }
}

/// Fits a picture inside another shape, with black bars where they differ. Four
/// samples for each point keep edges calm.
fn fit(from: &[u8], (width, height): (usize, usize), (across, down): (usize, usize), to: &mut Vec<u8>) -> bool {
    if width < 2 || height < 2 || from.len() < width * height * 4 {
        return false;
    }
    to.clear();
    to.resize(across * down * 4, 0);
    to.iter_mut().skip(3).step_by(4).for_each(|alpha| *alpha = 255);
    let (w, h) = if width * down >= height * across { (across, (height * across / width).max(1)) } else { ((width * down / height).max(1), down) };
    let columns: Vec<[usize; 2]> = (0..w).map(|x| [1, 3].map(|part| (4 * x + part) * width / (4 * w) * 4)).collect();
    for (y, line) in to.chunks_exact_mut(across * 4).skip((down - h) / 2).take(h).enumerate() {
        let rows = [1, 3].map(|part| (4 * y + part) * height / (4 * h) * width * 4);
        for (point, column) in line.chunks_exact_mut(4).skip((across - w) / 2).zip(&columns) {
            for c in 0..3 {
                let sum: u32 = rows.iter().flat_map(|row| column.iter().map(move |x| row + x + c)).map(|at| u32::from(from[at])).sum();
                point[c] = (sum / 4) as u8;
            }
        }
    }
    true
}

/// Where Android shows it upright. The emulator's camera stays fixed while Android
/// turns, so apps turn its picture: one way for the back camera, the other way for
/// the front one.
fn place(picture: &[u8], turn: u8, lens: u8, to: &mut Vec<u8>) {
    to.resize(ACROSS * DOWN * 4, 255);
    for (i, point) in to.chunks_exact_mut(4).enumerate() {
        let (x, y) = (i % ACROSS, i / ACROSS);
        let at = match (turn, lens) {
            (1, FRONT) | (3, 1) => x * DOWN + (DOWN - 1 - y),
            (1, _) | (3, _) => (ACROSS - 1 - x) * DOWN + y,
            _ => i,
        };
        point.copy_from_slice(&picture[at * 4..][..4]);
    }
}

impl Film {
    /// On the game's thread. `turn`: Android's quarter turns.
    pub fn ask(&self, host: Host, lens: u8, turn: u8) {
        let mut plan = self.plan.lock().unwrap();
        // What was asked for the back camera must never reach the front one.
        if std::mem::replace(&mut plan.now, (lens, turn)) != (lens, turn) {
            plan.asked.clear();
        }
        if lens == 0 {
            plan.next = None;
            return;
        }
        plan.asked.retain(|(_, since, _)| since.elapsed() < ABANDON);
        let now = Instant::now();
        let due = plan.next.unwrap_or(now);
        if plan.asked.len() >= ON_THE_WAY || now < due {
            return;
        }
        // At an even pace, whatever the game's own is.
        plan.next = Some(if now - due < INTERVAL { due + INTERVAL } else { now + INTERVAL });
        // Far from the numbers of other mods, which usually count from 1.
        plan.number = if plan.number == 0 { 0x4000_0000 | std::process::id() << 8 } else { plan.number.wrapping_add(1).max(1) };
        // The back camera shares the whole game. For the front one, the first
        // picture would show too much: it only tells how large it is.
        let gpu = host.gpu_ext();
        let part = (lens == FRONT).then(|| gpu.card_grab_last_extent().map(|(width, height)| crop(width, height, turn & 1 == 1)));
        let asked = (plan.number, now, part == Some(None));
        plan.asked.push(asked);
        drop(plan);
        gpu.card_grab_request_cropped(asked.0, part.flatten());
    }

    /// On a thread of its own. False: nothing is on its way.
    pub fn take(&self, host: Host, desk: &mut Desk, camera: &Slots) -> bool {
        let (wanted, now) = {
            let plan = self.plan.lock().unwrap();
            (plan.asked.clone(), plan.now)
        };
        if wanted.is_empty() {
            return false;
        }
        let mut taken = Taken { number: 0, wanted: &wanted, lens: now.0, turn: now.1, scaled: &mut desk.scaled, small: &mut desk.small, good: false };
        if !unsafe { host.gpu_ext().card_grab_take_cropped_raw(take, &raw mut taken as usize) } {
            return true;
        }
        let (number, good) = (taken.number, taken.good);
        let mut plan = self.plan.lock().unwrap();
        // They come in order: older ones that did not come were left out.
        if let Some(at) = plan.asked.iter().position(|asked| asked.0 == number) {
            plan.asked.drain(..=at);
            // Still the same camera: `ask` would have forgotten it otherwise.
            if good {
                camera.publish(&desk.small);
            }
        }
        true
    }
}

#[test]
fn a_picture_is_made_smaller() {
    let (w, h) = (1080, 1440);
    let from: Vec<u8> = (0..w * h).flat_map(|i| if i % w < w / 2 { [200, 0, 0, 255] } else { [0, 0, 100, 255] }).collect();
    let mut to = Vec::new();
    assert!(fit(&from, (w, h), (360, 480), &mut to) && to.len() == 360 * 480 * 4);
    assert_eq!((&to[..4], &to[359 * 4..360 * 4]), (&[200, 0, 0, 255][..], &[0, 0, 100, 255][..]));
    assert!(!fit(&from[..8], (w, h), (360, 480), &mut to));
    // The whole game: bars above and below.
    let from = vec![255; 1920 * 1080 * 4];
    for (across, down) in [(360, 480), (480, 360)] {
        assert!(fit(&from, (1920, 1080), (across, down), &mut to));
        let (at, bar) = (|x: usize, y: usize| to[(y * across + x) * 4], (down - across * 9 / 16) / 2);
        assert_eq!([at(0, bar - 1), at(0, bar + 1), at(across - 1, down / 2), at(0, down - bar + 1)], [0, 255, 255, 0]);
    }
}

#[test]
fn a_turned_camera_is_compensated() {
    // Where Android shows a point of the source, as measured with a test pattern.
    let shown = |turn: u8, lens: u8, x: usize, y: usize| match (turn, lens) {
        (1, FRONT) => (479 - y, x),
        (1, _) => (y, 359 - x),
        _ => (x, y),
    };
    for (turn, lens) in [(0, 1), (0, FRONT), (1, 1), (1, FRONT)] {
        let across = if turn == 1 { DOWN } else { ACROSS };
        let mut picture = vec![0; ACROSS * DOWN * 4];
        picture[(20 * across + 10) * 4] = 7;
        let mut to = Vec::new();
        place(&picture, turn, lens, &mut to);
        let at = to.iter().position(|&b| b == 7).unwrap() / 4;
        assert_eq!(shown(turn, lens, at % ACROSS, at / ACROSS), (10, 20));
    }
}
