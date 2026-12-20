use pengvin_mod::{Host, LogLevel, NativeMod};
use std::{
    fs::{File, OpenOptions},
    io::{self, PipeWriter},
    os::{fd::AsFd, unix::fs::OpenOptionsExt},
    path::Path,
    sync::Mutex,
    thread::JoinHandle,
};

struct Session {
    lifetime: PipeWriter,
    output: JoinHandle<()>,
    errors: JoinHandle<()>,
}

struct Supervisor(Mutex<Option<Session>>);

fn drain(mut input: File, mut log: File) {
    if io::copy(&mut input, &mut log).is_err() {
        let _ = io::copy(&mut input, &mut io::sink());
    }
}

impl NativeMod for Supervisor {
    fn init(host: Host) -> Result<Self, String> {
        // The desktop launcher already owns a supervisor for this game.
        if std::env::var_os("FRUITBRIDGE_PICKER_SOCKET").is_some() {
            return Ok(Self(Mutex::new(None)));
        }
        let start = || -> io::Result<Session> {
            let script = Path::new(host.mod_dir()).join("setup/runtime/poc/pengvin/launch.py");
            let pid = std::process::id().to_string();
            let (input, lifetime) = io::pipe()?;
            let logs = Path::new(host.data_dir());
            std::fs::create_dir_all(logs)?;
            let log = |name| {
                OpenOptions::new().create_new(true).write(true).mode(0o600)
                    .open(logs.join(format!("supervisor-{pid}-{name}.log")))
            };
            let output_log = log("stdout")?;
            let errors_log = log("stderr")?;
            let script = script.to_str().ok_or_else(|| io::Error::new(
                io::ErrorKind::InvalidInput, "Invalid supervisor path"))?;
            // The supported host helper can start a program with network access when its
            // manifest declares network = true. The title remains isolated.
            let program = host.programs().start(
                &["/usr/bin/python3", script, "--attached", &pid],
                Some(input.as_fd()), 0, true,
            )?;
            let output = std::thread::spawn(move || drain(program.output, output_log));
            let errors = std::thread::spawn(move || drain(program.errors, errors_log));
            host.log(LogLevel::Info, &format!("FruitBridge Supervisor: host helper started PID {}", program.pid));
            Ok(Session { lifetime, output, errors })
        };
        start().map(|session| Self(Mutex::new(Some(session))))
            .map_err(|err| format!("FruitBridge Supervisor: PengVIn program helper unavailable: {err}"))
    }

    fn shutdown(&self) {
        if let Some(session) = self.0.lock().unwrap().take() {
            // EOF also occurs if the title crashes. The helper unwinds its owned guest.
            drop(session.lifetime);
            let _ = session.output.join();
            let _ = session.errors.join();
        }
    }
}

pengvin_mod::declare_mod!(Supervisor);
