// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys that the player can change in PengVIn's settings. PengVIn says which one
//! was pressed, the script does the rest. The names and keys are those of version 0.1,
//! so that what the player chose there stays.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, AtomicU16, Ordering::Relaxed};

use pengvin_mod::Host;
use pengvin_mod::actions::{ActionId, KeyChord, PadChord};
use pengvin_mod::input::PAD_DPAD_UP;

pub const LARGE: usize = 0;
pub const MICROPHONE: usize = 1;
pub const MENU: usize = 2;
pub const TOUCH: usize = 3;
pub const ROTATE: usize = 4;
pub const ANSWER: usize = 10;
pub const DECLINE: usize = 11;
const COUNT: usize = 12;

/// PengVIn's name for it, the player's, the script's, and the usual key.
const ALL: [(&str, &str, &str, u8); COUNT] = [
    ("large-window", "Large Android window with controls", "large", 0x7B),
    ("microphone", "Virtual Android microphone", "microphone", 0x74),
    ("mode-menu", "Return to FruitBridge mode menu", "menu", 0x09),
    ("touch-cursor", "Toggle Android touch cursor", "touch", 0x38),
    ("rotate", "Rotate Android screen", "rotate", 0x39),
    ("volume-down", "Android volume down", "volume_down", 0x33),
    ("volume-up", "Android volume up", "volume_up", 0x34),
    ("previous", "Android previous track", "previous", 0x35),
    ("play-pause", "Android play / pause", "play_pause", 0x36),
    ("next", "Android next track", "next", 0x37),
    ("answer", "Open Android notification / answer call", "answer", 0x21),
    ("decline", "Decline Android call", "decline", 0x22),
];

#[derive(Default)]
pub struct Hotkeys {
    ids: OnceLock<[ActionId; COUNT]>,
    /// One bit for each that was pressed and not told yet.
    pressed: AtomicU16,
    /// Who made the controller, as PengVIn counts them.
    vendor: AtomicU8,
}

unsafe extern "C" fn pressed(user: usize, id: ActionId) {
    // The mod's own, which lives as long as the game.
    let keys = unsafe { &*(user as *const Hotkeys) };
    if let Some(at) = keys.ids.get().and_then(|ids| ids.iter().position(|one| *one == id)) {
        keys.pressed.fetch_or(1 << at, Relaxed);
    }
}

impl Hotkeys {
    pub fn register(&'static self, host: Host) -> Result<(), String> {
        let mut ids = [0; COUNT];
        for (id, (name, label, _, key)) in ids.iter_mut().zip(ALL) {
            let pad = if name == "mode-menu" { PadChord::new(PAD_DPAD_UP) } else { PadChord::UNBOUND };
            *id = host.actions().action(name, label).default_key(KeyChord::key(key)).default_pad(pad)
                .consume(false).on_trigger(pressed, self as *const Self as usize)
                .ok_or_else(|| format!("FruitBridge: PengVIn refused the hotkey {name}"))?;
        }
        self.ids.set(ids).map_err(|_| "FruitBridge is loaded twice".into())
    }

    /// Which one this key is, as the player has set it.
    pub fn find(&self, host: Host, vk: u8, modifiers: u8) -> Option<usize> {
        let chord = KeyChord::new(vk, modifiers);
        self.ids.get()?.iter().position(|id| host.actions_ext().get_binding(*id).is_some_and(|(key, _)| key == chord))
    }

    /// Takes those that were pressed.
    pub fn take(&self) -> impl Iterator<Item = (usize, &'static str)> + use<> {
        let pressed = self.pressed.swap(0, Relaxed);
        (0..COUNT).filter(move |at| pressed & 1 << at != 0).map(|at| (at, ALL[at].2))
    }

    /// For the script, one in each line, as text for JSON: "name=key" in PengVIn's words, and
    /// "name#=key:modifiers:buttons" in numbers, to draw them. "controller" says whose
    /// buttons: 2 for PlayStation's.
    pub fn list(&self, host: Host) -> String {
        let ids = self.ids.get().into_iter().flatten();
        let lines = ids.zip(ALL).map(|(id, all)| {
            let actions = host.actions_ext();
            let (key, pad) = actions.get_binding(*id).unwrap_or((KeyChord::UNBOUND, PadChord::UNBOUND));
            let words = plain(&actions.format_binding(*id).unwrap_or_default());
            format!("{0}={words}\\n{0}#={1}:{2}:{3}", all.2, key.vk, key.modifiers, pad.buttons)
        });
        // Known from its first button on, and not while it sleeps: the last one counts.
        if let Some(slot) = (0..4).find(|&slot| host.input().pad_state(slot).is_some()) {
            self.vendor.store(host.input().pad_vendor(slot) as u8, Relaxed);
        }
        let vendor = self.vendor.load(Relaxed);
        lines.chain([format!("controller={vendor}")]).collect::<Vec<_>>().join("\\n")
    }
}

/// Text that is safe in JSON.
pub fn plain(text: &str) -> String {
    let text: String = text.chars().filter(|c| !c.is_control()).collect();
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

#[test]
fn names_of_keys_are_safe_in_json() {
    assert_eq!(plain("Ctrl+\\\n"), "Ctrl+\\\\");
    assert_eq!(plain("\""), "\\\"");
}

#[test]
fn each_press_is_told_once() {
    let keys = Hotkeys::default();
    keys.pressed.store(1 << MICROPHONE | 1 << 9, Relaxed);
    assert_eq!(keys.take().collect::<Vec<_>>(), [(MICROPHONE, "microphone"), (9, "next")]);
    assert_eq!(keys.take().count(), 0);
}
