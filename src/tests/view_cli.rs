use std::fs::{self, File, FileTimes};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime};

const BIN: &str = env!("CARGO_BIN_EXE_foton-md-html-converter-x64");

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "foton-view-cli-test-{tag}-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempDir { path: dir }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn copy_bin(dir: &Path) -> PathBuf {
    let name = if cfg!(windows) {
        "foton-md-html-converter-x64.exe"
    } else {
        "foton-md-html-converter-x64"
    };
    let dest = dir.join(name);
    fs::copy(BIN, &dest).unwrap();
    dest
}

#[test]
fn marker_with_no_args_exits_two_and_converts_nothing() {
    let dir = TempDir::new("marker-noargs");
    let exe = copy_bin(dir.path());
    fs::write(dir.path().join("1.txt"), "content never read").unwrap();
    fs::write(dir.path().join("notes.md"), "# Notes\n").unwrap();

    let status = Command::new(&exe).current_dir(dir.path()).status().unwrap();

    assert_eq!(status.code(), Some(2));
    assert!(!dir.path().join("notes.html").exists());
    let view_files: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("foton-view-"))
        .collect();
    assert!(view_files.is_empty());
}

#[test]
fn view_usage_errors_exit_two() {
    let cases: [&[&str]; 5] = [
        &["--view"],
        &["--view", "--kicker", "K", "notes.md"],
        &["--view", "a.md", "b.md"],
        &["--view", "--target", "notes.md"],
        &["--view", "--nope", "notes.md"],
    ];
    for args in cases {
        let status = Command::new(BIN).args(args).status().unwrap();
        assert_eq!(status.code(), Some(2), "args {args:?}");
    }
}

#[test]
fn view_missing_path_exits_one_without_waiting() {
    let dir = TempDir::new("missing");
    let missing = dir.path().join("missing.md");
    let start = Instant::now();

    let status = Command::new(BIN)
        .arg("--view")
        .arg(&missing)
        .status()
        .unwrap();

    assert_eq!(status.code(), Some(1));
    assert!(start.elapsed() < Duration::from_secs(10));
}

#[test]
fn normal_run_sweeps_stale_view_files_and_converts_normally() {
    let dir = TempDir::new("normal-sweep");
    let exe = copy_bin(dir.path());
    let stale = dir.path().join("foton-view-old-999999-1.html");
    let fresh = dir.path().join("foton-view-fresh-999999-2.html");
    let stale_file = File::create(&stale).unwrap();
    stale_file
        .set_times(FileTimes::new().set_modified(SystemTime::now() - Duration::from_secs(120)))
        .unwrap();
    drop(stale_file);
    fs::write(&fresh, "fresh").unwrap();
    fs::write(dir.path().join("notes.md"), "# Notes\n\nBody.\n").unwrap();

    let status = Command::new(&exe)
        .arg("--target")
        .arg("notes.md")
        .current_dir(dir.path())
        .status()
        .unwrap();

    assert_eq!(status.code(), Some(0));
    assert!(dir.path().join("notes.html").exists());
    assert!(!stale.exists());
    assert!(fresh.exists());
}
