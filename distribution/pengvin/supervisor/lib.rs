use pengvin_mod::{Host, LogLevel, NativeMod};
use std::{io::{self, PipeWriter}, os::fd::AsFd, path::Path, sync::Mutex};

struct Supervisor(Mutex<Option<PipeWriter>>);

impl NativeMod for Supervisor {
    fn init(host: Host) -> Result<Self, String> {
        if std::env::var_os("FRUITBRIDGE_PICKER_SOCKET").is_some() {
            return Ok(Self(Mutex::new(None)));
        }
        let start = || -> io::Result<PipeWriter> {
            let script = Path::new(host.mod_dir()).join("setup/runtime/poc/pengvin/launch.py");
            let pid = std::process::id().to_string();
            let (input, lifetime) = io::pipe()?;
            std::fs::create_dir_all(host.data_dir())?;
            let script = script.to_str().ok_or_else(|| io::Error::new(
                io::ErrorKind::InvalidInput, "Invalid supervisor path"))?;
            // The helper owns its logs and uses the lifetime pipe to observe title exit.
            // Do not join a child or drain its pipes on the title's shutdown thread.
            let program = host.programs().start(
                &["/usr/bin/python3", script, "--attached", &pid, "--log-dir", host.data_dir()],
                Some(input.as_fd()), 0, true,
            )?;
            host.log(LogLevel::Info, &format!("FruitBridge Supervisor: host helper started PID {}", program.pid));
            drop(program.output);
            drop(program.errors);
            Ok(lifetime)
        };
        start().map(|session| Self(Mutex::new(Some(session))))
            .map_err(|err| format!("FruitBridge Supervisor: PengVIn program helper unavailable: {err}"))
    }

    fn shutdown(&self) {
        // EOF also occurs if the title crashes.
        drop(self.0.lock().unwrap().take());
    }
}

pengvin_mod::declare_mod!(Supervisor);
