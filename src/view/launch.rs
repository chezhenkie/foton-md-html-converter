use std::path::Path;

#[cfg(windows)]
pub fn open_in_browser(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;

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

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let verb: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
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
    if result > 32 {
        Ok(())
    } else {
        Err(format!("ShellExecuteW failed with code {result}"))
    }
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
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let mut child = Command::new(command)
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("failed to start {command}: {e}"))?;
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("{command} exited with {status}")),
            Ok(None) if Instant::now() >= deadline => return Ok(()),
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
            Err(e) => return Err(format!("failed to wait for {command}: {e}")),
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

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
}
