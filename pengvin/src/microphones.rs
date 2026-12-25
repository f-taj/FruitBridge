//! The menu's list of the PC's microphones. The receiver finds them, and reads which
//! one was picked from a file when the player turns the microphone on.
use std::io::Read;
use std::path::PathBuf;

use pengvin_mod::{Host, LogLevel};

use crate::hotkeys::plain;
use crate::{APP, App, emit};

/// The name and the text of each. The first one: as the desktop has it.
#[derive(Default)]
pub struct List {
    found: Vec<(String, String)>,
    /// Not told to the script yet.
    new: bool,
}

/// More would not be a list any more.
const MOST: usize = 40;

fn file(app: &App) -> PathBuf {
    app.places.data.join("microphone")
}

fn parse(text: &str) -> Vec<(String, String)> {
    let lines = text.lines().filter_map(|line| line.split_once('\t')).filter(|(name, _)| !name.is_empty());
    let usual = [(String::new(), "System default".to_string())];
    usual.into_iter().chain(lines.map(|(name, text)| (name.into(), text.chars().take(60).collect()))).take(MOST).collect()
}

/// Asks for them, off the game's threads.
pub fn list(host: Host) {
    std::thread::spawn(move || {
        let Some(app) = APP.get() else { return };
        let Some(program) = app.places.program.to_str() else { return };
        match host.programs().start(&[program, "--microphones"], None, 0, true) {
            Ok(mut started) => {
                let mut text = String::new();
                let _ = started.output.read_to_string(&mut text);
                *app.microphones.lock().unwrap() = List { found: parse(&text), new: true };
            }
            Err(error) => host.log(LogLevel::Warn, &format!("FruitBridge: no list of microphones: {error}")),
        }
    });
}

/// On the thread of the scripts. The picked one is 0 when it is not connected.
pub fn tell(app: &App) {
    let Ok(mut list) = app.microphones.try_lock() else { return };
    if !std::mem::take(&mut list.new) {
        return;
    }
    let picked = std::fs::read_to_string(file(app)).unwrap_or_default();
    let at = list.found.iter().position(|(name, _)| name == picked.trim()).map_or(0, |at| at + 1);
    let texts: Vec<_> = list.found.iter().map(|(_, text)| plain(text)).collect();
    emit(c"fruitbridge.microphones.list", &format!(r#"{{"s":"{}","picked":{at}}}"#, texts.join("\\n")));
}

/// `at` counts from 1, as the script does. Returns whether it is kept.
pub fn pick(app: &App, at: usize) -> bool {
    let mut list = app.microphones.lock().unwrap();
    let Some((name, _)) = at.checked_sub(1).and_then(|at| list.found.get(at)) else { return false };
    let kept = std::fs::create_dir_all(&app.places.data).and_then(|()| std::fs::write(file(app), name));
    list.new = true;
    kept.is_ok()
}

#[test]
fn the_usual_one_comes_first() {
    let list = parse("in.usb\tHeadset \"A\"\nnothing\n\tx\n");
    assert_eq!(list, [("".into(), "System default".into()), ("in.usb".into(), "Headset \"A\"".into())]);
}
