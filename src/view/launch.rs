use std::path::Path;

#[cfg(windows)]
fn shell_result(result: isize) -> Result<(), String> {
    if result > 32 {
        Ok(())
    } else {
        Err(format!("ShellExecuteW failed with code {result}"))
    }
}

#[cfg(windows)]
fn wide_os(text: &std::ffi::OsStr) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;

    text.encode_wide().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
pub fn open_in_browser(path: &Path) -> Result<(), String> {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: *mut core::ffi::c_void,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> *mut core::ffi::c_void;
    }

    let wide = wide_os(path.as_os_str());
    let verb = wide_os(std::ffi::OsStr::new("open"));
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            wide.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    } as isize;
    shell_result(result)
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn open_in_browser(path: &Path) -> Result<(), String> {
    open_with("xdg-open", path)
}

#[cfg(target_os = "macos")]
pub fn open_in_browser(path: &Path) -> Result<(), String> {
    open_with("open", path)
}

#[cfg(unix)]
fn open_with(command: &str, path: &Path) -> Result<(), String> {
    open_with_timeout(command, path, std::time::Duration::from_secs(2))
}

#[cfg(unix)]
fn open_with_timeout(
    command: &str,
    path: &Path,
    timeout: std::time::Duration,
) -> Result<(), String> {
    use std::process::{Command, Stdio};
    use std::time::Instant;

    let mut child = Command::new(command)
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("failed to start {command}: {e}"))?;
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("{command} exited with {status}")),
            Ok(None) if Instant::now() >= deadline => return Ok(()),
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(25)),
            Err(e) => return Err(format!("failed to wait for {command}: {e}")),
        }
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;

    #[test]
    fn shell_result_maps_success_threshold() {
        assert!(shell_result(33).is_ok());
        assert!(shell_result(42).is_ok());
        for code in [-1, 0, 2, 31, 32] {
            assert!(shell_result(code).is_err(), "code {code} should fail");
        }
    }

    #[test]
    fn wide_os_is_nul_terminated_utf16() {
        let wide = wide_os(std::ffi::OsStr::new("a b"));
        assert_eq!(wide, vec![b'a' as u16, b' ' as u16, b'b' as u16, 0]);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(tag: &str) -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "foton-view-launch-test-{tag}-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            TempDir { path: dir }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn script(dir: &TempDir, name: &str, body: &str) -> PathBuf {
        let path = dir.path.join(name);
        fs::write(&path, body).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    fn missing_command_is_an_error() {
        assert!(open_with("foton-no-such-command-xyz", Path::new("/tmp/x")).is_err());
    }

    #[test]
    fn zero_exit_command_is_ok() {
        assert!(open_with("true", Path::new("/tmp/x")).is_ok());
    }

    #[test]
    fn nonzero_exit_command_is_an_error() {
        assert!(open_with("false", Path::new("/tmp/x")).is_err());
    }

    #[test]
    fn argument_is_passed_verbatim_as_single_argv() {
        let dir = TempDir::new("arg");
        let record = dir.path.join("record.txt");
        let script_path = script(
            &dir,
            "fake-open",
            &format!(
                "#!/bin/sh\nprintf '%s' \"$1\" > \"{}\"\nexit 0\n",
                record.display()
            ),
        );
        let target = Path::new("/tmp/odd path/with $chars & spaces.html");

        assert!(
            open_with_timeout(
                script_path.to_str().unwrap(),
                target,
                Duration::from_secs(2)
            )
            .is_ok()
        );
        assert_eq!(
            fs::read_to_string(&record).unwrap(),
            target.to_str().unwrap()
        );
    }

    #[test]
    fn still_running_command_returns_ok_at_timeout() {
        let dir = TempDir::new("slow");
        let script_path = script(&dir, "slow-open", "#!/bin/sh\nsleep 2\nexit 0\n");

        let start = Instant::now();
        let result = open_with_timeout(
            script_path.to_str().unwrap(),
            Path::new("/tmp/x.html"),
            Duration::from_millis(50),
        );

        assert!(result.is_ok());
        assert!(start.elapsed() < Duration::from_millis(1500));
    }
}
