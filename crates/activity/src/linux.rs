use super::{
    has_source_outputs, parse_gdbus_idletime, proc::run_with_timeout, ActivitySource, Detection,
};
use std::{
    env, fs,
    sync::mpsc::{self, Sender, SyncSender},
    thread,
    time::{Duration, Instant},
};
use x11rb::{
    connection::Connection,
    protocol::{
        screensaver,
        xproto::{AtomEnum, ConnectionExt},
    },
    rust_connection::RustConnection,
};

#[derive(Default)]
pub(super) struct Source {
    x: Option<SyncSender<Request>>,
    wayland: Option<(Instant, Option<u32>)>,
}

enum Request {
    Idle(Sender<Option<u32>>),
    Fullscreen(Sender<Option<bool>>),
}

struct Display {
    conn: RustConnection,
    root: u32,
}

impl Display {
    fn connect() -> Option<Self> {
        let (conn, screen) = x11rb::connect(None).ok()?;
        let root = conn.setup().roots.get(screen)?.root;
        Some(Self { conn, root })
    }

    fn idle(&self) -> Option<u32> {
        Some(
            screensaver::query_info(&self.conn, self.root)
                .ok()?
                .reply()
                .ok()?
                .ms_since_user_input
                / 1000,
        )
    }

    fn atom(&self, name: &[u8]) -> Option<u32> {
        let atom = self.conn.intern_atom(true, name).ok()?.reply().ok()?.atom;
        (atom != 0).then_some(atom)
    }

    fn fullscreen(&self) -> Option<bool> {
        let active = self
            .conn
            .get_property(
                false,
                self.root,
                self.atom(b"_NET_ACTIVE_WINDOW")?,
                AtomEnum::WINDOW,
                0,
                1,
            )
            .ok()?
            .reply()
            .ok()?;
        let window = active.value32()?.next()?;
        if window == 0 {
            return Some(false);
        }
        let pid = self
            .conn
            .get_property(
                false,
                window,
                self.atom(b"_NET_WM_PID")?,
                AtomEnum::CARDINAL,
                0,
                1,
            )
            .ok()?
            .reply()
            .ok()?;
        if pid.value32().and_then(|mut values| values.next()) == Some(std::process::id()) {
            return Some(false);
        }
        let fullscreen = self.atom(b"_NET_WM_STATE_FULLSCREEN")?;
        let state = self
            .conn
            .get_property(
                false,
                window,
                self.atom(b"_NET_WM_STATE")?,
                AtomEnum::ATOM,
                0,
                1024,
            )
            .ok()?
            .reply()
            .ok()?;
        if state.type_ == 0 {
            return Some(false);
        }
        let found = state.value32()?.any(|a| a == fullscreen);
        Some(found)
    }
}

// X11 replies can block indefinitely. Keep one connection on a worker
// with a bounded queue so a hung server cannot stall the break engine.
fn x_worker(requests: mpsc::Receiver<Request>) {
    let mut display = None;
    let mut failed: Option<Instant> = None;
    for request in requests {
        if display.is_none() {
            if failed.is_some_and(|t| t.elapsed() < Duration::from_secs(10)) {
                continue;
            }
            display = Display::connect();
        }
        let success = match request {
            Request::Idle(tx) => {
                let value = display.as_ref().and_then(Display::idle);
                let _ = tx.send(value);
                value.is_some()
            }
            Request::Fullscreen(tx) => {
                let value = display.as_ref().and_then(Display::fullscreen);
                let _ = tx.send(value);
                // An unsupported EWMH property need not disrupt idle polling.
                display.is_some()
            }
        };
        if !success {
            display = None;
            failed = Some(Instant::now());
        }
    }
}

impl Source {
    fn query<T>(&mut self, request: impl FnOnce(Sender<Option<T>>) -> Request) -> Option<T> {
        env::var_os("DISPLAY")?;
        if self.x.is_none() {
            let (tx, rx) = mpsc::sync_channel(1);
            thread::Builder::new().spawn(move || x_worker(rx)).ok()?;
            self.x = Some(tx);
        }
        let (tx, rx) = mpsc::channel();
        self.x.as_ref()?.try_send(request(tx)).ok()?;
        rx.recv_timeout(Duration::from_millis(100)).ok()?
    }
}

impl ActivitySource for Source {
    fn idle_sec(&mut self) -> Option<u32> {
        if env::var_os("DISPLAY").is_some() {
            return self.query(Request::Idle);
        }
        env::var_os("WAYLAND_DISPLAY")?;
        if let Some((time, value)) = self.wayland {
            if time.elapsed() < Duration::from_secs(1) {
                return value;
            }
        }
        let value = run_with_timeout(
            "gdbus",
            &[
                "call",
                "--session",
                "--dest",
                "org.gnome.Mutter.IdleMonitor",
                "--object-path",
                "/org/gnome/Mutter/IdleMonitor/Core",
                "--method",
                "org.gnome.Mutter.IdleMonitor.GetIdletime",
            ],
            Duration::from_millis(300),
        )
        .and_then(|s| parse_gdbus_idletime(&s));
        self.wayland = Some((Instant::now(), value));
        value
    }

    fn probe(&mut self) -> Detection {
        let start = Instant::now();
        let (tx, rx) = mpsc::channel();
        let _ = thread::Builder::new().spawn(move || {
            let value = run_with_timeout(
                "pactl",
                &["list", "short", "source-outputs"],
                Duration::from_millis(400),
            )
            .map(|s| has_source_outputs(&s));
            let _ = tx.send(value);
        });
        let idle_sec = self.idle_sec();
        let fullscreen = self.query(Request::Fullscreen);
        let remaining = || Duration::from_millis(450).saturating_sub(start.elapsed());
        let camera = camera(remaining().min(Duration::from_millis(300)));
        let microphone = rx.recv_timeout(remaining()).ok().flatten();
        Detection {
            idle_sec,
            fullscreen,
            microphone,
            camera,
            tray: false,
        }
    }
}

fn camera(timeout: Duration) -> Option<bool> {
    let start = Instant::now();
    for process in fs::read_dir("/proc").ok()?.flatten() {
        if start.elapsed() >= timeout {
            return None;
        }
        let Some(pid) = process
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        if pid == std::process::id() {
            continue;
        }
        let Ok(files) = fs::read_dir(process.path().join("fd")) else {
            continue;
        };
        for file in files.flatten() {
            if start.elapsed() >= timeout {
                return None;
            }
            if fs::read_link(file.path())
                .is_ok_and(|p| p.as_os_str().as_encoded_bytes().starts_with(b"/dev/video"))
            {
                return Some(true);
            }
        }
    }
    Some(false)
}
