//! The game's picture for Android's cameras. PengVIn hands it over after the
//! frame is on its way: nothing here waits for the graphics card.
use std::time::{Duration, Instant};

use pengvin_mod::Host;

use crate::meeting::{SHOWN, crop, slots::Slots};

const FRONT: u8 = 2;
const ACROSS: usize = SHOWN.0 as usize;
const DOWN: usize = SHOWN.1 as usize;
const INTERVAL: Duration = Duration::from_millis(33);
/// How long to wait for a picture that was asked for.
const ABANDON: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Film {
    /// The one picture that is asked for, and whether it is only for its size.
    asked: Option<(u32, Instant, bool)>,
    last: Option<Instant>,
    number: u32,
    scaled: Vec<u8>,
    small: Vec<u8>,
    /// The camera, and whether Android is in landscape.
    now: (u8, bool),
}

struct Taken<'a> {
    number: u32,
    wanted: u32,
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
    if number == taken.wanted && !rgba.is_null() {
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
    /// `turn`: Android's quarter turns.
    pub fn tick(&mut self, host: Host, lens: u8, turn: u8, camera: &Slots) {
        // What was asked for the back camera must never reach the front one.
        if std::mem::replace(&mut self.now, (lens, turn & 1 == 1)) != self.now {
            self.asked = None;
        }
        if lens == 0 {
            self.asked = None;
            return;
        }
        let gpu = host.gpu_ext();
        if let Some((wanted, since, only_size)) = self.asked {
            let mut taken = Taken { number: 0, wanted, lens, turn, scaled: &mut self.scaled, small: &mut self.small, good: false };
            let any = unsafe { gpu.card_grab_take_cropped_raw(take, &raw mut taken as usize) };
            let (number, good) = (taken.number, taken.good);
            if any && good && !only_size {
                camera.publish(&self.small);
            }
            if (any && number == wanted) || since.elapsed() > ABANDON {
                self.asked = None;
            }
        }
        if self.asked.is_none() && self.last.is_none_or(|last| last.elapsed() >= INTERVAL) {
            // Far from the numbers of other mods, which usually count from 1.
            self.number = if self.number == 0 { 0x4000_0000 | std::process::id() << 8 } else { self.number.wrapping_add(1).max(1) };
            // The back camera shares the whole game. For the front one, the first
            // picture would show too much: it only tells how large it is.
            let part = (lens == FRONT).then(|| gpu.card_grab_last_extent().map(|(width, height)| crop(width, height, turn & 1 == 1)));
            gpu.card_grab_request_cropped(self.number, part.flatten());
            let now = Instant::now();
            (self.asked, self.last) = (Some((self.number, now, part == Some(None))), Some(now));
        }
    }

    pub fn close(&mut self, _: Host) {
        self.asked = None;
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
