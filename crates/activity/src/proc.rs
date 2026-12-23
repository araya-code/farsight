use std::{
    io::Read,
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(super) fn run_with_timeout(cmd: &str, args: &[&str], timeout: Duration) -> Option<String> {
    let start = Instant::now();
    let mut child = Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    // Drain concurrently so a full pipe cannot stall the command.
    let (tx, rx) = mpsc::channel();
    let mut pipe = child.stdout.take();
    let reader = thread::Builder::new().spawn(move || {
        let mut output = String::new();
        if let Some(stdout) = pipe.as_mut() {
            if stdout.read_to_string(&mut output).is_ok() {
                let _ = tx.send(output);
            }
        }
    });
    if reader.is_ok() {
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    return if status.success() {
                        rx.recv_timeout(timeout.saturating_sub(start.elapsed()))
                            .ok()
                    } else {
                        None
                    }
                }
                Err(_) => break,
                Ok(None) => {}
            }
            let remaining = timeout.saturating_sub(start.elapsed());
            if remaining.is_zero() {
                break;
            }
            thread::sleep(remaining.min(Duration::from_millis(10)));
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_stdout() {
        #[cfg(windows)]
        let result = run_with_timeout(
            "cmd.exe",
            &["/d", "/c", "echo hello"],
            Duration::from_secs(2),
        );
        #[cfg(not(windows))]
        let result = run_with_timeout("echo", &["hello"], Duration::from_secs(2));
        assert_eq!(result.as_deref().map(str::trim), Some("hello"));
    }
    #[test]
    fn times_out() {
        #[cfg(windows)]
        let result = run_with_timeout(
            "ping.exe",
            &["-n", "5", "127.0.0.1"],
            Duration::from_millis(50),
        );
        #[cfg(not(windows))]
        let result = run_with_timeout("sleep", &["5"], Duration::from_millis(50));
        assert_eq!(result, None);
    }
}
