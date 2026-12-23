//! Per-OS activity detection. Probes fail open when information is unavailable.
use farsight_core::model::Detection;

pub trait ActivitySource: Send {
    /// Cheap: called every second. Returns idle seconds since last keyboard/mouse input, None if unknown.
    fn idle_sec(&mut self) -> Option<u32>;
    /// Expensive probes: called every ~5 s from the engine thread. Fills fullscreen / microphone / camera.
    /// Implementations must bound their own runtime (< 500 ms) e.g. timeouts on child processes.
    fn probe(&mut self) -> Detection;
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod proc;
#[cfg(windows)]
mod windows;

/// The implementation for the current OS.
pub fn platform_source() -> Box<dyn ActivitySource> {
    #[cfg(windows)]
    {
        Box::new(windows::Source)
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::Source)
    }
    #[cfg(target_os = "linux")]
    {
        Box::new(linux::Source::default())
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        struct Unknown;
        impl ActivitySource for Unknown {
            fn idle_sec(&mut self) -> Option<u32> {
                None
            }
            fn probe(&mut self) -> Detection {
                Detection::default()
            }
        }
        Box::new(Unknown)
    }
}

#[cfg(any(windows, test))]
fn idle_ticks(now: u32, last: u32) -> u32 {
    now.wrapping_sub(last) / 1000
}

#[cfg(any(windows, test))]
fn own_exe(entry: &str, exe: &str) -> bool {
    entry
        .rsplit('#')
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case(exe))
}

#[cfg(any(windows, test))]
fn covers([l, t, r, b]: [i32; 4], [left, top, right, bottom]: [i32; 4]) -> bool {
    l <= left && t <= top && r >= right && b >= bottom
}

#[cfg(any(target_os = "linux", test))]
fn parse_gdbus_idletime(output: &str) -> Option<u32> {
    let ms = output
        .trim()
        .strip_prefix("(uint64 ")?
        .strip_suffix(",)")?
        .parse::<u64>()
        .ok()?;
    (ms / 1000).try_into().ok()
}

#[cfg(any(target_os = "linux", test))]
fn has_source_outputs(output: &str) -> bool {
    !output.trim().is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wraps_tick_counter() {
        assert_eq!(idle_ticks(500, u32::MAX - 1499), 2);
    }
    #[test]
    fn rounds_down() {
        assert_eq!(idle_ticks(2010, 11), 1);
    }
    #[test]
    fn matches_executable() {
        assert!(own_exe("C:#Apps#FarSight.EXE", "farsight.exe"));
    }
    #[test]
    fn rejects_suffix_collision() {
        assert!(!own_exe("C:#OtherFarSight.exe", "farsight.exe"));
    }
    #[test]
    fn covers_secondary_display() {
        assert!(covers([-1928, -8, 8, 1088], [-1920, 0, 0, 1080]));
    }
    #[test]
    fn excludes_work_area() {
        assert!(!covers([0, 0, 1920, 1040], [0, 0, 1920, 1080]));
    }
    #[test]
    fn parses_mutter() {
        assert_eq!(parse_gdbus_idletime("(uint64 12345,)\n"), Some(12));
    }
    #[test]
    fn rejects_bad_reply() {
        assert_eq!(parse_gdbus_idletime("(uint64 nope,)"), None);
    }
    #[test]
    fn detects_streams() {
        assert!(has_source_outputs("  12\t1\n"));
        assert!(!has_source_outputs(" \r\n"));
    }
}
