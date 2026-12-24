//! Touches and keys, from the game to Android.
use std::io;
use std::thread::{self, JoinHandle};

use crate::os::{Closer, Game, Inbox};
use crate::pictures::{HEIGHT, WIDTH};

/// As the mod sends it: what happened, and where on the picture or which key.
#[derive(Clone, Copy, Debug)]
pub struct Packet {
    pub kind: u32,
    pub x: i32,
    pub y: i32,
}

/// What an inbox can bring.
pub enum Wait {
    Packet(Packet),
    /// The game let go of it: nothing may stay pressed.
    Left,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Back,
    Home,
    VolumeUp,
    VolumeDown,
    Previous,
    PlayPause,
    Next,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    Down,
    Move,
    Up,
}

/// An Android that can be touched.
pub trait Android: Send + 'static {
    /// The size of its picture. A landscape one sits in the middle of the screen.
    fn size(&self) -> (i32, i32);
    fn touch(&mut self, touch: Touch, x: i32, y: i32) -> io::Result<()>;
    fn press(&mut self, button: Button) -> io::Result<()>;
    /// A key of the PC's keyboard, as a Linux input code.
    fn key(&mut self, _code: u32, _down: bool) -> io::Result<()> {
        Ok(())
    }
    /// A field of the controller and its value, or None: it goes away.
    fn pad(&mut self, _change: Option<(usize, i32)>) {}
    /// Ctrl+V comes next: bring what the PC has copied.
    fn paste(&mut self) {}
    /// Something from the game's own phone.
    fn message(&mut self, _message: Message) {}
    /// Turns the microphone on or off.
    fn microphone(&mut self) {}
    /// Turns the screen by hand.
    fn turn(&mut self) {}
    /// Whether games may use Vulkan.
    fn vulkan(&mut self, _on: bool) {}
}

#[derive(Debug, PartialEq)]
pub enum Message {
    Text { from: String, text: String },
    Call { from: String },
    HangUp,
}

/// Longer texts are cut: nobody sends them.
const TEXT: usize = 1024;

impl Message {
    /// `code` says what the collected text is.
    fn new(code: i32, text: &[u8]) -> Option<Self> {
        let end = text.iter().rposition(|&byte| byte != 0).map_or(0, |at| at + 1);
        let text = String::from_utf8_lossy(&text[..end]);
        match code {
            1 => text.split_once('\n').map(|(from, text)| Self::Text { from: from.into(), text: text.into() }),
            2 => Some(Self::Call { from: text.into() }),
            3 => Some(Self::HangUp),
            _ => None,
        }
    }
}

/// Where the mod turns the phone, a landscape picture lies on its side and fills
/// it. Elsewhere it keeps its shape, in the middle of the upright one.
pub const ON_ITS_SIDE: bool = cfg!(unix);

fn point(size: (i32, i32), x: i32, y: i32, down: bool) -> Option<(i32, i32)> {
    place(size, x, y, down, ON_ITS_SIDE)
}

/// From the upright picture to Android's own. A finger that is already down may
/// leave a landscape one: it stays at the edge.
fn place((width, height): (i32, i32), x: i32, y: i32, down: bool, on_its_side: bool) -> Option<(i32, i32)> {
    let (across, tall) = (WIDTH as i32, HEIGHT as i32);
    if width <= 0 || height <= 0 || !(0..across).contains(&x) || !(0..tall).contains(&y) {
        return None;
    }
    if on_its_side && width > height {
        // Its left edge is at the top.
        return Some((y * width / tall, (across - 1 - x) * height / across));
    }
    let shown = if width > height { (across * height / width / 2 * 2).max(2) } else { tall };
    let y = y - (tall - shown) / 2;
    if !down && !(0..shown).contains(&y) {
        return None;
    }
    Some((x * width / across, y.clamp(0, shown - 1) * height / shown))
}

/// Remembers what is pressed, so it is always let go.
struct Hands<A> {
    android: A,
    finger: Option<(i32, i32)>,
    keys: Vec<u32>,
    /// A text on its way, eight bytes at a time.
    text: Vec<u8>,
}

impl<A: Android> Hands<A> {
    fn new(android: A) -> Self {
        Self { android, finger: None, keys: Vec::new(), text: Vec::new() }
    }

    fn lift(&mut self) -> io::Result<()> {
        self.finger.take().map_or(Ok(()), |(x, y)| self.android.touch(Touch::Up, x, y))
    }

    fn let_go(&mut self) -> io::Result<()> {
        self.lift()?;
        while let Some(code) = self.keys.pop() {
            self.android.key(code, false)?;
        }
        self.android.pad(None);
        self.text.clear();
        Ok(())
    }

    fn take(&mut self, Packet { kind, x, y }: Packet) -> io::Result<()> {
        let button = match kind {
            1 => {
                if let Some((x, y)) = point(self.android.size(), x, y, false) {
                    self.lift()?;
                    self.android.touch(Touch::Down, x, y)?;
                    self.finger = Some((x, y));
                }
                return Ok(());
            }
            2 | 3 if self.finger.is_some() => {
                let to = point(self.android.size(), x, y, true);
                if kind == 3 {
                    self.finger = to.or(self.finger);
                    return self.lift();
                }
                if let Some((x, y)) = to.filter(|to| self.finger != Some(*to)) {
                    self.android.touch(Touch::Move, x, y)?;
                    self.finger = to;
                }
                return Ok(());
            }
            6 => {
                self.text.clear();
                return self.lift();
            }
            12 if (1..128).contains(&x) && !self.keys.contains(&(x as u32)) => {
                if x == 47 && self.keys.iter().any(|&code| matches!(code, 29 | 97)) {
                    self.android.paste();
                }
                self.keys.push(x as u32);
                return self.android.key(x as u32, true);
            }
            13 => {
                let held = self.keys.iter().position(|&code| code as i32 == x);
                return held.map_or(Ok(()), |at| self.android.key(self.keys.swap_remove(at), false));
            }
            14 => {
                if let Some(field) = usize::try_from(x).ok().filter(|&field| field < crate::pad::FIELDS) {
                    self.android.pad(Some((field, y)));
                }
                return Ok(());
            }
            15 => {
                self.android.pad(None);
                return Ok(());
            }
            16 => {
                if self.text.len() < TEXT {
                    self.text.extend([x.to_le_bytes(), y.to_le_bytes()].concat());
                }
                return Ok(());
            }
            17 => {
                if let Some(message) = Message::new(x, &std::mem::take(&mut self.text)) {
                    self.android.message(message);
                }
                return Ok(());
            }
            18 => {
                self.android.microphone();
                return Ok(());
            }
            19 => {
                self.lift()?;
                self.android.turn();
                return Ok(());
            }
            20 => {
                self.android.vulkan(x != 0);
                return Ok(());
            }
            4 => Button::Back,
            5 => Button::Home,
            7 => Button::VolumeUp,
            8 => Button::VolumeDown,
            9 => Button::Previous,
            10 => Button::PlayPause,
            11 => Button::Next,
            _ => return Ok(()),
        };
        if matches!(button, Button::Back | Button::Home) {
            self.lift()?;
        }
        self.android.press(button)
    }
}

/// Runs until it is dropped, or until Android can no longer be reached.
pub struct Input {
    closer: Option<Closer>,
    worker: Option<JoinHandle<()>>,
}

impl Input {
    pub fn start(game: &Game, android: impl Android) -> io::Result<Self> {
        let (mut inbox, closer) = Inbox::new(game)?;
        let mut hands = Hands::new(android);
        let worker = thread::spawn(move || {
            let result = loop {
                let result = match inbox.next() {
                    Ok(Wait::Packet(packet)) => hands.take(packet),
                    Ok(Wait::Left) => hands.let_go(),
                    Ok(Wait::Closed) => break Ok(()),
                    Err(error) => Err(error),
                };
                if result.is_err() {
                    break result;
                }
            };
            if let Err(error) = result.and(hands.let_go()) {
                println!("[Input] {error}");
            }
        });
        Ok(Self { closer: Some(closer), worker: Some(worker) })
    }

    pub fn working(&self) -> bool {
        self.worker.as_ref().is_some_and(|worker| !worker.is_finished())
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        self.closer = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[test]
fn touches_follow_the_picture() {
    assert_eq!(place((464, 1024), 288, 512, false, false), Some((232, 512)));
    assert_eq!(place((464, 1024), 575, 1023, false, false), Some((463, 1023)));
    // Landscape: 576x260 in the middle, from row 382.
    assert_eq!(place((1024, 464), 288, 512, false, false), Some((512, 232)));
    assert_eq!(place((1024, 464), 288, 381, false, false), None);
    assert_eq!(place((1024, 464), 288, 381, true, false), Some((512, 0)));
    assert_eq!(place((1024, 464), 0, 900, true, false), Some((0, 462)));
    assert_eq!(place((0, 0), 5, 5, false, false), None);
    // On its side: the left edge at the top, the top at the right.
    assert_eq!(place((1024, 464), 575, 0, false, true), Some((0, 0)));
    assert_eq!(place((1024, 464), 0, 1023, false, true), Some((1023, 463)));
    assert_eq!(place((464, 1024), 575, 1023, false, true), Some((463, 1023)));
}

#[test]
fn nothing_stays_pressed() {
    #[derive(Default)]
    struct Log(Vec<String>);
    impl Android for Log {
        fn size(&self) -> (i32, i32) {
            (576, 1024)
        }
        fn touch(&mut self, touch: Touch, x: i32, y: i32) -> io::Result<()> {
            self.0.push(format!("{touch:?} {x} {y}"));
            Ok(())
        }
        fn press(&mut self, button: Button) -> io::Result<()> {
            self.0.push(format!("{button:?}"));
            Ok(())
        }
        fn key(&mut self, code: u32, down: bool) -> io::Result<()> {
            self.0.push(format!("{code} {down}"));
            Ok(())
        }
    }
    let mut hands = Hands::new(Log::default());
    for (kind, x, y) in [
        (2, 1, 1), (3, 1, 1), // No finger yet.
        (12, 17, 0), (12, 17, 0), (12, 30, 0), (13, 17, 0), (13, 99, 0), (12, 500, 0),
        (1, 5, 6), (2, 7, 8), (2, 7, 8), (4, 0, 0),
        (1, 5, 6), (3, 9, 9), (7, 0, 0), (1, 2, 2), (77, 0, 0),
    ] {
        hands.take(Packet { kind, x, y }).unwrap();
    }
    hands.let_go().unwrap();
    assert_eq!(hands.android.0, [
        "17 true", "30 true", "17 false", "Down 5 6", "Move 7 8", "Up 7 8", "Back",
        "Down 5 6", "Up 9 9", "VolumeUp", "Down 2 2", "Up 2 2", "30 false",
    ]);
}

#[test]
fn texts_arrive_whole() {
    assert_eq!(Message::new(1, "Ana\nHola ñ\0\0".as_bytes()), Some(Message::Text { from: "Ana".into(), text: "Hola ñ".into() }));
    assert_eq!(Message::new(2, b"Ana\0"), Some(Message::Call { from: "Ana".into() }));
    assert_eq!(Message::new(1, b"no text"), None);
    assert_eq!(Message::new(3, b""), Some(Message::HangUp));
}
