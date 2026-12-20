use pengvin_mod::{Host, NativeMod};
use std::{path::Path, process::{Child, Command, Stdio}, sync::Mutex};

struct Supervisor(Mutex<Option<Child>>);

impl NativeMod for Supervisor {
    fn init(host: Host) -> Result<Self, String> {
        // The desktop launcher already owns a supervisor for this game.
        let child = if std::env::var_os("FRUITBRIDGE_PICKER_SOCKET").is_some() {
            None
        } else {
            let script = Path::new(host.mod_dir()).join("setup/runtime/poc/pengvin/launch.py");
            Some(Command::new("/usr/bin/python3").arg(script).arg("--attached")
                .arg(std::process::id().to_string()).stdin(Stdio::piped())
                .spawn().map_err(|err| format!("FruitBridge Supervisor: {err}"))?)
        };
        Ok(Self(Mutex::new(child)))
    }

    fn shutdown(&self) {
        if let Some(mut child) = self.0.lock().unwrap().take() {
            // EOF also occurs if the title crashes. Python unwinds its owned guest.
            drop(child.stdin.take());
            let _ = child.wait();
        }
    }
}

pengvin_mod::declare_mod!(Supervisor);
