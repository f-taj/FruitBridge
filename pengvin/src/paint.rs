//! Android on the in-game phone. The script draws a row of colours in the middle
//! of its screen, and PengVIn lays the picture over whatever screen shows them.
//! VISE's `picture_rgba`, the way of the Windows plugin, cannot be used here:
//! PengVIn goes on showing old pictures when a texture's memory is used again.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use pengvin_mod::Host;
use pengvin_mod::screens::{ScreenPoint, ScreenWatcher};

use crate::meeting::{HEIGHT, WIDTH};

/// The phone's screen, as `fruitbridge.luau` makes it.
pub const W: usize = 690;
pub const H: usize = 1206;
/// `markColors` in `fruitbridge.luau`.
const COLOURS: [[u8; 3]; 7] = [[250, 10, 10], [10, 250, 10], [10, 10, 250], [250, 250, 10], [10, 250, 250], [250, 10, 250], [130, 130, 130]];
const TOLERANCE: u8 = 24;

fn column(i: usize) -> usize {
    (2 * i + 1) * W / (2 * COLOURS.len())
}

static FOUND: AtomicU64 = AtomicU64::new(0);

unsafe extern "C" fn read(_: usize, screen: u64, row: *const u8, length: usize) {
    if screen == 0 || row.is_null() || length != W * 4 {
        return;
    }
    let row = unsafe { std::slice::from_raw_parts(row, length) };
    let ours = COLOURS.iter().enumerate().all(|(i, colour)| row[column(i) * 4..].iter().zip(colour).all(|(a, b)| a.abs_diff(*b) <= TOLERANCE));
    if ours {
        FOUND.store(screen, Relaxed);
    }
}

#[derive(Default)]
pub struct Painter {
    watch: Option<u64>,
    /// The screen that has the newest picture.
    painted: u64,
}

impl Painter {
    /// Looks for the phone's screen. False: this PengVIn cannot do it.
    pub fn open(&mut self, host: Host) -> bool {
        self.close(host);
        let watcher = ScreenWatcher {
            size: ScreenWatcher::SIZE_V1_4,
            width: W as u32,
            height: H as u32,
            read_x: 0,
            read_y: H as u32 / 2,
            read_width: W as u32,
            read_height: 1,
            read_every_ms: 100,
            on_read: Some(read),
        };
        self.watch = host.screens().watch(&watcher, 0);
        self.watch.is_some()
    }

    pub fn close(&mut self, host: Host) {
        if let Some(watch) = self.watch.take() {
            host.screens().unwatch(watch);
        }
        FOUND.store(0, Relaxed);
        self.painted = 0;
    }

    /// Whether the phone's screen is known and has no picture yet.
    pub fn waits(&self) -> bool {
        let found = FOUND.load(Relaxed);
        found != 0 && found != self.painted
    }

    pub fn paint(&mut self, host: Host, picture: &[u8]) -> bool {
        let (Some(watch), screen @ 1..) = (self.watch, FOUND.load(Relaxed)) else { return true };
        let points: Vec<_> = COLOURS.iter().enumerate()
            .map(|(i, &colour)| ScreenPoint { x: column(i) as u32, y: H as u32 / 2, colour, tolerance: TOLERANCE }).collect();
        self.painted = screen;
        host.screens().paint_when(watch, screen, (0, 0, W as u32, H as u32), picture, 0, &points, points.len() as u32)
    }
}

/// Makes Android's picture as large as the phone's screen.
pub struct Fit {
    /// For every point: the first of the two to mix, and how much of the second in 256.
    columns: Vec<(usize, u32)>,
    rows: Vec<(usize, u32)>,
}

impl Default for Fit {
    fn default() -> Self {
        let line = |to: usize, from: usize| (0..to).map(|i| {
            let at = ((i as f32 + 0.5) * from as f32 / to as f32 - 0.5).clamp(0.0, from as f32 - 1.001);
            (at as usize, (at.fract() * 256.0) as u32)
        }).collect();
        Self { columns: line(W, WIDTH), rows: line(H, HEIGHT) }
    }
}

impl Fit {
    pub fn convert(&self, from: &[u8], to: &mut Vec<u8>) {
        to.resize(W * H * 4, 255);
        let mut mixed = vec![0u8; WIDTH * 4];
        for (line, &(row, part)) in to.chunks_exact_mut(W * 4).zip(&self.rows) {
            let (above, below) = from[row * WIDTH * 4..][..WIDTH * 8].split_at(WIDTH * 4);
            for ((mixed, &a), &b) in mixed.iter_mut().zip(above).zip(below) {
                *mixed = ((u32::from(a) * (256 - part) + u32::from(b) * part + 128) >> 8) as u8;
            }
            for (point, &(x, part)) in line.chunks_exact_mut(4).zip(&self.columns) {
                let two = &mixed[x * 4..x * 4 + 8];
                for c in 0..3 {
                    point[c] = ((u32::from(two[c]) * (256 - part) + u32::from(two[c + 4]) * part + 128) >> 8) as u8;
                }
            }
        }
    }
}

/// Stands a landscape picture up: in the phone's picture it lies on its side.
pub fn upright(from: &[u8], to: &mut Vec<u8>, right: bool) {
    to.resize(from.len(), 255);
    for (v, line) in to.chunks_exact_mut(HEIGHT * 4).enumerate() {
        for (u, point) in line.chunks_exact_mut(4).enumerate() {
            let (x, y) = if right { (v, HEIGHT - 1 - u) } else { (WIDTH - 1 - v, u) };
            point.copy_from_slice(&from[(y * WIDTH + x) * 4..][..4]);
        }
    }
}

/// The touch cursor at a point of Android's screen, as the script draws it on Windows.
pub fn cursor(picture: &mut [u8], x: i32, y: i32, down: bool) {
    let (x, y) = (x * W as i32 / WIDTH as i32, y * H as i32 / HEIGHT as i32);
    let (radius, colour) = if down { (17, [255, 157, 11]) } else { (12, [200; 3]) };
    let edge = radius + 3;
    for py in (y - edge).max(0)..=(y + edge).min(H as i32 - 1) {
        for px in (x - edge).max(0)..=(x + edge).min(W as i32 - 1) {
            let away = (px - x).pow(2) + (py - y).pow(2);
            if away <= edge * edge {
                let at = (py as usize * W + px as usize) * 4;
                picture[at..at + 3].copy_from_slice(if away <= radius * radius { &colour } else { &[0; 3] });
            }
        }
    }
}

#[test]
fn the_picture_fills_the_phone() {
    let from: Vec<u8> = (0..HEIGHT).flat_map(|y| (0..WIDTH).flat_map(move |x| [(x * 255 / (WIDTH - 1)) as u8, (y * 255 / (HEIGHT - 1)) as u8, 7, 255])).collect();
    let mut to = Vec::new();
    Fit::default().convert(&from, &mut to);
    assert_eq!((to.len(), &to[..4], &to[to.len() - 4..]), (W * H * 4, &[0, 0, 7, 255][..], &[255, 255, 7, 255][..]));
    let middle = &to[(H / 2 * W + W / 2) * 4..][..2];
    assert!(middle.iter().all(|value| (126..=129).contains(value)));
    for at in [(0, 0), (575, 1023), (288, 512)] {
        cursor(&mut to, at.0, at.1, true);
    }
    assert_eq!(to[(H / 2 * W + W / 2) * 4..][..3], [255, 157, 11]);
}

#[test]
fn the_script_has_the_same_marks() {
    let script = include_str!("../../windows/scripts/fruitbridge.luau");
    let line = script.lines().find(|line| line.starts_with("local markColors")).unwrap();
    let numbers: Vec<u8> = line.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect();
    assert_eq!(numbers, COLOURS.iter().flat_map(|c| [c[0], c[1], c[2], 1]).collect::<Vec<_>>());
    assert!(script.contains(&format!("local WIDTH, HEIGHT = {W}, {H}")));
}

#[test]
fn a_landscape_picture_stands_up() {
    let from: Vec<u8> = (0..WIDTH * HEIGHT).flat_map(|i| [(i % WIDTH / 4) as u8, (i / WIDTH / 8) as u8, 0, 255]).collect();
    let mut to = Vec::new();
    // To the left: its left edge was at the top, its top at the right.
    upright(&from, &mut to, false);
    assert_eq!((&to[..2], &to[(HEIGHT - 1) * 4..][..2]), (&[143, 0][..], &[143, 127][..]));
    upright(&from, &mut to, true);
    assert_eq!((&to[..2], &to[(HEIGHT - 1) * 4..][..2]), (&[0, 127][..], &[0, 0][..]));
}
