use super::{covers, idle_ticks, own_exe, ActivitySource, Detection};
use windows::Win32::{
    Foundation::RECT,
    Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST},
    System::SystemInformation::GetTickCount,
    UI::{
        Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
        Shell::{
            SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE,
            QUNS_RUNNING_D3D_FULL_SCREEN,
        },
        WindowsAndMessaging::{
            GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsZoomed,
        },
    },
};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

pub(super) struct Source;
impl ActivitySource for Source {
    fn idle_sec(&mut self) -> Option<u32> {
        let mut info = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        unsafe {
            GetLastInputInfo(&mut info).ok().ok()?;
            Some(idle_ticks(GetTickCount(), info.dwTime))
        }
    }
    fn probe(&mut self) -> Detection {
        Detection {
            idle_sec: self.idle_sec(),
            fullscreen: fullscreen(),
            microphone: in_use("microphone"),
            camera: in_use("webcam"),
            tray: false,
        }
    }
}

/// Foreground window classification.
enum Foreground {
    /// FarSight itself (our own break overlay is fullscreen and must never count as "busy").
    Own,
    Other { covers_monitor: bool },
}

fn fullscreen() -> Option<bool> {
    // Check the foreground window FIRST: while our own overlay is up, Windows reports QUNS_BUSY,
    // which would otherwise pause the scheduler in the middle of every break.
    let fg = foreground();
    if matches!(fg, Some(Foreground::Own)) {
        return Some(false);
    }
    let state = unsafe { SHQueryUserNotificationState() }.ok();
    if matches!(
        state,
        Some(QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE)
    ) {
        return Some(true);
    }
    match fg {
        Some(Foreground::Other { covers_monitor: true }) => Some(true),
        Some(_) => Some(false),
        None => state.map(|_| false),
    }
}

fn foreground() -> Option<Foreground> {
    fn coords(r: RECT) -> [i32; 4] {
        [r.left, r.top, r.right, r.bottom]
    }
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid() {
            return Some(Foreground::Other { covers_monitor: false });
        }
        let mut pid = 0;
        if GetWindowThreadProcessId(hwnd, Some(&mut pid)) == 0 {
            return None;
        }
        if pid == std::process::id() {
            return Some(Foreground::Own);
        }
        let mut class = [0; 256];
        let len = GetClassNameW(hwnd, &mut class);
        if len == 0 {
            return None;
        }
        let class = String::from_utf16(class.get(..len as usize)?).ok()?;
        // Desktop/shell windows, and ordinary maximized windows (which can cover the whole monitor when
        // the taskbar auto-hides) are not "fullscreen apps".
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") || IsZoomed(hwnd).as_bool() {
            return Some(Foreground::Other { covers_monitor: false });
        }
        let mut window = RECT::default();
        GetWindowRect(hwnd, &mut window).ok()?;
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(monitor, &mut info).ok().ok()?;
        Some(Foreground::Other {
            covers_monitor: covers(coords(window), coords(info.rcMonitor)),
        })
    }
}

fn in_use(capability: &str) -> Option<bool> {
    let path = format!(
        r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\{capability}"
    );
    let root = RegKey::predef(HKEY_CURRENT_USER).open_subkey(path).ok()?;
    let exe = std::env::current_exe().ok()?;
    let name = exe.file_name()?.to_str()?;
    scan(&root, name, false)
}

fn scan(root: &RegKey, exe: &str, nonpackaged: bool) -> Option<bool> {
    for entry in root.enum_keys() {
        let entry = entry.ok()?;
        if nonpackaged && own_exe(&entry, exe) {
            continue;
        }
        let key = root.open_subkey(&entry).ok()?;
        if !nonpackaged && entry.eq_ignore_ascii_case("NonPackaged") {
            if scan(&key, exe, true)? {
                return Some(true);
            }
        } else if timestamp(&key, "LastUsedTimeStart")?.is_some_and(|v| v > 0)
            && timestamp(&key, "LastUsedTimeStop")? == Some(0)
        {
            return Some(true);
        }
    }
    Some(false)
}

// Consent-only entries may have no usage history.
fn timestamp(key: &RegKey, value: &str) -> Option<Option<u64>> {
    match key.get_value(value) {
        Ok(time) => Some(Some(time)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(None),
        Err(_) => None,
    }
}
