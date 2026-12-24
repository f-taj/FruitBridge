//! The game reads the phone's screen as linear light, so plain sRGB values come
//! out washed out. Undo the sRGB curve, with a little ordered noise because eight
//! linear bits are coarse in the shadows. The same as `Tone` in windows/plugin.

#[derive(Default)]
pub struct Tone {
    /// The finished byte for every one of the 16 steps of the noise.
    levels: Vec<[u8; 256]>,
    now: Option<(u32, bool)>,
}

impl Tone {
    /// `plain`: for the game's own screen, which takes sRGB as it is.
    pub fn set(&mut self, percent: u32, plain: bool) -> bool {
        if self.now.replace((percent, plain)) == Some((percent, plain)) {
            return false;
        }
        self.levels = vec![[0; 256]; 16];
        for i in 0..256usize {
            let v = i as f64 / 255.0 * f64::from(percent) / 100.0;
            let linear = if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
            let level = ((if plain { i as f64 / 255.0 } else { linear }) * 254.99 * 256.0) as usize;
            for (n, levels) in self.levels.iter_mut().enumerate() {
                levels[i] = ((level + n * 16 + 8) >> 8) as u8;
            }
        }
        true
    }

    pub fn convert(&self, from: &[u8], to: &mut [u8], width: usize) {
        const NOISE: [[usize; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
        for (y, (from, to)) in from.chunks_exact(width * 4).zip(to.chunks_exact_mut(width * 4)).enumerate() {
            let levels = NOISE[y & 3].map(|n| &self.levels[n]);
            for x in (0..width * 4).step_by(16) {
                // Plain areas repeat, and the noise repeats every four pixels.
                if x > 0 && from[x..x + 16] == from[x - 16..x] {
                    to.copy_within(x - 16..x, x);
                    continue;
                }
                for (i, level) in levels.iter().enumerate() {
                    let at = x + i * 4;
                    let [r, g, b] = [0, 1, 2].map(|c| u32::from(from[at + c]));
                    // The same mild desaturation everywhere.
                    let gray = ((54 * r + 183 * g + 19 * b + 128) >> 8) * 18 + 128;
                    to[at] = level[((238 * r + gray) >> 8) as usize];
                    to[at + 1] = level[((238 * g + gray) >> 8) as usize];
                    to[at + 2] = level[((238 * b + gray) >> 8) as usize];
                    to[at + 3] = 255;
                }
            }
        }
    }
}

#[test]
fn colours_stay_what_they_are() {
    let mut tone = Tone::default();
    assert!(tone.set(75, false) && !tone.set(75, false));
    let from: Vec<u8> = [255, 0, 0, 0].repeat(16);
    let mut to = vec![0; 64];
    tone.convert(&from, &mut to, 8);
    assert!(to.chunks_exact(4).all(|p| p[0] > 110 && p[0] < 135 && p[1] < 5 && p[2] < 5 && p[3] == 255));
    assert!(tone.set(75, true));
    tone.convert(&[255; 64], &mut to, 8);
    assert!(to.iter().all(|&byte| byte >= 254));
}
