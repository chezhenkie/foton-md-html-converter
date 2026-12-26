pub mod cleanup;
pub mod launch;
pub mod name;
pub mod sweep;

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use name::{source_stem, view_file_name};

pub const VIEW_TTL: Duration = Duration::from_secs(20);
pub const MAX_VIEW_TABS: usize = 10;

pub type LaunchFn = Box<dyn Fn(&Path) -> Result<(), String>>;
pub type SleepFn = Box<dyn Fn(Duration)>;
pub type RemoveFn = Box<dyn Fn(&Path) -> io::Result<()>>;

pub struct ViewEnv {
    pub exe_dir: Option<PathBuf>,
    pub temp_dir: PathBuf,
    pub pid: u32,
    pub launch: LaunchFn,
    pub sleep: SleepFn,
    pub remove: RemoveFn,
}

impl ViewEnv {
    pub fn production(exe_dir: Option<PathBuf>) -> Self {
        Self {
            exe_dir,
            temp_dir: std::env::temp_dir(),
            pid: std::process::id(),
            launch: Box::new(launch::open_in_browser),
            sleep: Box::new(std::thread::sleep),
            remove: Box::new(|p| fs::remove_file(p)),
        }
    }

    fn sweep_dirs(&self) -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        if let Some(dir) = &self.exe_dir {
            dirs.push(dir.clone());
        }
        dirs.push(self.temp_dir.clone());
        dirs
    }
}

pub fn marker_present(exe_dir: &Path) -> bool {
    exe_dir.join("1.txt").is_file()
}

pub fn run_view(path: &Path, env: &ViewEnv) -> i32 {
    sweep::sweep_dirs(&env.sweep_dirs(), SystemTime::now(), &[]);

    let (sources, truncated) = match collect_view_sources(path) {
        Ok(found) => found,
        Err(msg) => {
            crate::err!("{msg}");
            return 1;
        }
    };

    let mut failed = 0usize;
    let mut opened: Vec<PathBuf> = Vec::new();
    let mut counter: u32 = 1;
    for source in &sources {
        let html = match crate::io::convert::render_file(source, None) {
            Ok(html) => html,
            Err(e) => {
                crate::err!("{e}");
                failed += 1;
                continue;
            }
        };
        let view_path = match write_view_file(&html, source, &mut counter, env) {
            Ok(view_path) => view_path,
            Err(e) => {
                crate::err!("{e}");
                failed += 1;
                continue;
            }
        };
        match (env.launch)(&view_path) {
            Ok(()) => opened.push(view_path),
            Err(e) => {
                crate::err!("Failed to open browser for {}: {}", view_path.display(), e);
                failed += 1;
                cleanup::remove_with_retries(&view_path, &env.remove, &env.sleep);
            }
        }
    }

    if !opened.is_empty() {
        (env.sleep)(VIEW_TTL);
        for view_path in &opened {
            cleanup::remove_with_retries(view_path, &env.remove, &env.sleep);
        }
    }

    if failed > 0 || truncated { 1 } else { 0 }
}

fn is_markdown_or_text(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .as_deref(),
        Some("md" | "txt")
    )
}

fn collect_view_sources(path: &Path) -> Result<(Vec<PathBuf>, bool), String> {
    if path.is_dir() {
        let mut files = crate::io::files::collect_source_files(path)
            .map_err(|e| format!("Error: cannot read directory {}: {}", path.display(), e))?;
        if files.is_empty() {
            return Err(format!("No .md or .txt files found in {}", path.display()));
        }
        let truncated = files.len() > MAX_VIEW_TABS;
        files.truncate(MAX_VIEW_TABS);
        Ok((files, truncated))
    } else if path.is_file() {
        if !is_markdown_or_text(path) {
            return Err(format!("Error: not a .md or .txt file: {}", path.display()));
        }
        Ok((vec![path.to_path_buf()], false))
    } else {
        Err(format!("Error: path not found: {}", path.display()))
    }
}

fn write_view_file(
    html: &str,
    source: &Path,
    counter: &mut u32,
    env: &ViewEnv,
) -> Result<PathBuf, String> {
    let stem = source_stem(source);
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(exe_dir) = &env.exe_dir {
        candidates.push(exe_dir.clone());
    }
    candidates.push(env.temp_dir.clone());

    let mut last_error = String::new();
    for raw_dir in candidates {
        let dir = match std::path::absolute(&raw_dir) {
            Ok(dir) => dir,
            Err(e) => {
                last_error = format!("invalid directory {}: {}", raw_dir.display(), e);
                continue;
            }
        };
        match create_in_dir(&dir, &stem, html, counter, env.pid) {
            Ok(path) => return Ok(path),
            Err(e) => last_error = e,
        }
    }
    Err(format!(
        "Failed to write view file for {}: {}",
        source.display(),
        last_error
    ))
}

fn create_in_dir(
    dir: &Path,
    stem: &str,
    html: &str,
    counter: &mut u32,
    pid: u32,
) -> Result<PathBuf, String> {
    loop {
        let candidate = dir.join(view_file_name(stem, pid, *counter));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(mut file) => {
                if let Err(e) = file.write_all(html.as_bytes()) {
                    drop(file);
                    let _ = fs::remove_file(&candidate);
                    return Err(format!("Failed to write {}: {}", candidate.display(), e));
                }
                *counter = counter.wrapping_add(1);
                return Ok(candidate);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                *counter = counter.wrapping_add(1);
            }
            Err(e) => return Err(format!("Failed to create {}: {}", candidate.display(), e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(tag: &str) -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir()
                .join(format!("foton-view-test-{tag}-{}-{id}", std::process::id()));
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

    #[derive(Default)]
    struct Rec {
        launched: RefCell<Vec<PathBuf>>,
        contents: RefCell<Vec<String>>,
        slept: RefCell<Vec<Duration>>,
        removed: RefCell<Vec<PathBuf>>,
        events: RefCell<Vec<String>>,
        launch_fail: Cell<bool>,
        fail_launch_name: RefCell<Option<String>>,
        on_sleep: RefCell<Option<Rc<dyn Fn()>>>,
    }

    struct FakeEnv {
        env: ViewEnv,
        rec: Rc<Rec>,
    }

    impl FakeEnv {
        fn new(exe_dir: Option<PathBuf>, temp_dir: &Path, pid: u32) -> Self {
            let rec = Rc::new(Rec::default());
            let launch_rec = Rc::clone(&rec);
            let sleep_rec = Rc::clone(&rec);
            let remove_rec = Rc::clone(&rec);
            let env = ViewEnv {
                exe_dir,
                temp_dir: temp_dir.to_path_buf(),
                pid,
                launch: Box::new(move |path| {
                    launch_rec.events.borrow_mut().push("launch".to_string());
                    launch_rec.launched.borrow_mut().push(path.to_path_buf());
                    let content = fs::read_to_string(path).unwrap_or_default();
                    launch_rec.contents.borrow_mut().push(content);
                    let named_fail =
                        launch_rec
                            .fail_launch_name
                            .borrow()
                            .as_deref()
                            .is_some_and(|needle| {
                                path.file_name()
                                    .and_then(|n| n.to_str())
                                    .is_some_and(|name| name.contains(needle))
                            });
                    if launch_rec.launch_fail.get() || named_fail {
                        Err("fake launch failure".to_string())
                    } else {
                        Ok(())
                    }
                }),
                sleep: Box::new(move |d| {
                    sleep_rec
                        .events
                        .borrow_mut()
                        .push(format!("sleep:{}", d.as_millis()));
                    sleep_rec.slept.borrow_mut().push(d);
                    if let Some(cb) = sleep_rec.on_sleep.borrow().clone() {
                        cb();
                    }
                }),
                remove: Box::new(move |path| {
                    remove_rec.removed.borrow_mut().push(path.to_path_buf());
                    fs::remove_file(path)
                }),
            };
            FakeEnv { env, rec }
        }
    }

    fn write_source(dir: &TempDir, name: &str, body: &str) -> PathBuf {
        let path = dir.path().join(name);
        fs::write(&path, body).unwrap();
        path
    }

    #[test]
    fn marker_present_checks_regular_file_only() {
        let dir = TempDir::new("marker");
        assert!(!marker_present(dir.path()));
        fs::write(dir.path().join("1.txt"), "").unwrap();
        assert!(marker_present(dir.path()));

        let other = TempDir::new("marker-dir");
        fs::create_dir(other.path().join("1.txt")).unwrap();
        assert!(!marker_present(other.path()));
    }

    #[test]
    fn single_file_opens_in_exe_dir_and_cleans_up_after_ttl() {
        let src = TempDir::new("single-src");
        let exe = TempDir::new("single-exe");
        let tmp = TempDir::new("single-tmp");
        let file = write_source(&src, "My Notes.md", "# My Notes\n\nBody text.\n");
        let fake = FakeEnv::new(Some(exe.path().to_path_buf()), tmp.path(), 4242);

        let code = run_view(&file, &fake.env);

        assert_eq!(code, 0);
        let launched = fake.rec.launched.borrow();
        assert_eq!(launched.len(), 1);
        let expected = exe.path().join("foton-view-My-Notes-4242-1.html");
        assert_eq!(launched[0], expected);
        assert!(!expected.exists());
        assert!(fake.rec.contents.borrow()[0].contains("<!DOCTYPE html>"));
        assert!(fake.rec.contents.borrow()[0].contains("My Notes"));
        assert_eq!(*fake.rec.slept.borrow(), vec![VIEW_TTL]);
        assert_eq!(
            *fake.rec.events.borrow(),
            vec![
                "launch".to_string(),
                format!("sleep:{}", VIEW_TTL.as_millis())
            ]
        );
        assert_eq!(*fake.rec.removed.borrow(), vec![expected.clone()]);
        assert!(!src.path().join("My Notes.html").exists());
        assert!(!src.path().join("foton-view-My-Notes-4242-1.html").exists());
        assert!(!tmp.path().join("foton-view-My-Notes-4242-1.html").exists());
    }

    #[test]
    fn launch_failure_deletes_immediately_and_skips_ttl() {
        let src = TempDir::new("fail-src");
        let exe = TempDir::new("fail-exe");
        let tmp = TempDir::new("fail-tmp");
        let file = write_source(&src, "notes.md", "# Notes\n");
        let fake = FakeEnv::new(Some(exe.path().to_path_buf()), tmp.path(), 11);
        fake.rec.launch_fail.set(true);

        let code = run_view(&file, &fake.env);

        assert_eq!(code, 1);
        assert!(fake.rec.slept.borrow().is_empty());
        let expected = exe.path().join("foton-view-notes-11-1.html");
        assert_eq!(*fake.rec.removed.borrow(), vec![expected.clone()]);
        assert!(!expected.exists());
    }

    #[test]
    fn folder_is_sorted_and_capped_at_ten_tabs() {
        let src = TempDir::new("cap-src");
        let exe = TempDir::new("cap-exe");
        let tmp = TempDir::new("cap-tmp");
        for n in 1..=12 {
            write_source(&src, &format!("a{n:02}.md"), &format!("# File {n}\n"));
        }
        fs::write(src.path().join("ignored.rs"), "not markdown").unwrap();
        let fake = FakeEnv::new(Some(exe.path().to_path_buf()), tmp.path(), 99);

        let code = run_view(src.path(), &fake.env);

        assert_eq!(code, 1);
        let launched = fake.rec.launched.borrow();
        assert_eq!(launched.len(), 10);
        for (idx, path) in launched.iter().enumerate() {
            let expected =
                exe.path()
                    .join(format!("foton-view-a{:02}-99-{}.html", idx + 1, idx + 1));
            assert_eq!(path, &expected);
            assert!(!path.exists());
        }
        assert_eq!(*fake.rec.slept.borrow(), vec![VIEW_TTL]);
        assert_eq!(fake.rec.removed.borrow().len(), 10);
    }

    #[test]
    fn folder_within_cap_exits_zero() {
        let src = TempDir::new("small-src");
        let exe = TempDir::new("small-exe");
        let tmp = TempDir::new("small-tmp");
        write_source(&src, "b.md", "# B\n");
        write_source(&src, "a.txt", "# A\n");
        let fake = FakeEnv::new(Some(exe.path().to_path_buf()), tmp.path(), 5);

        let code = run_view(src.path(), &fake.env);

        assert_eq!(code, 0);
        let launched = fake.rec.launched.borrow();
        assert_eq!(launched.len(), 2);
        assert!(launched[0].ends_with("foton-view-a-5-1.html"));
        assert!(launched[1].ends_with("foton-view-b-5-2.html"));
        assert_eq!(*fake.rec.slept.borrow(), vec![VIEW_TTL]);
    }

    #[test]
    fn same_stem_sources_get_distinct_names() {
        let src = TempDir::new("twin-src");
        let exe = TempDir::new("twin-exe");
        let tmp = TempDir::new("twin-tmp");
        write_source(&src, "notes.md", "# Notes md\n");
        write_source(&src, "notes.txt", "# Notes txt\n");
        let fake = FakeEnv::new(Some(exe.path().to_path_buf()), tmp.path(), 7);

        let code = run_view(src.path(), &fake.env);

        assert_eq!(code, 0);
        let launched = fake.rec.launched.borrow();
        assert_eq!(launched.len(), 2);
        assert!(launched[0].ends_with("foton-view-notes-7-1.html"));
        assert!(launched[1].ends_with("foton-view-notes-7-2.html"));
        assert_ne!(launched[0], launched[1]);
    }

    #[test]
    fn existing_candidate_is_not_overwritten_or_deleted() {
        let src = TempDir::new("bump-src");
        let exe = TempDir::new("bump-exe");
        let tmp = TempDir::new("bump-tmp");
        let file = write_source(&src, "notes.md", "# Notes\n");
        let existing = exe.path().join("foton-view-notes-4242-1.html");
        fs::write(&existing, "old content").unwrap();
        let fake = FakeEnv::new(Some(exe.path().to_path_buf()), tmp.path(), 4242);

        let code = run_view(&file, &fake.env);

        assert_eq!(code, 0);
        assert_eq!(
            fake.rec.launched.borrow()[0],
            exe.path().join("foton-view-notes-4242-2.html")
        );
        assert_eq!(fs::read_to_string(&existing).unwrap(), "old content");
    }

    #[test]
    fn falls_back_to_temp_when_exe_dir_unusable() {
        let src = TempDir::new("fallback-src");
        let blocker = TempDir::new("fallback-blocker");
        let not_a_dir = blocker.path().join("iam-a-file");
        fs::write(&not_a_dir, "x").unwrap();
        let tmp = TempDir::new("fallback-tmp");
        let file = write_source(&src, "notes.md", "# Notes\n");
        let fake = FakeEnv::new(Some(not_a_dir), tmp.path(), 77);

        let code = run_view(&file, &fake.env);

        assert_eq!(code, 0);
        let launched = fake.rec.launched.borrow();
        assert_eq!(launched[0], tmp.path().join("foton-view-notes-77-1.html"));
        assert!(!launched[0].exists());
    }

    #[test]
    fn missing_exe_dir_uses_temp() {
        let src = TempDir::new("noexe-src");
        let tmp = TempDir::new("noexe-tmp");
        let file = write_source(&src, "notes.md", "# Notes\n");
        let fake = FakeEnv::new(None, tmp.path(), 8);

        let code = run_view(&file, &fake.env);

        assert_eq!(code, 0);
        assert_eq!(
            fake.rec.launched.borrow()[0],
            tmp.path().join("foton-view-notes-8-1.html")
        );
    }

    #[test]
    fn bad_inputs_exit_one_without_launching_or_waiting() {
        let src = TempDir::new("bad-src");
        let exe = TempDir::new("bad-exe");
        let tmp = TempDir::new("bad-tmp");
        let fake = FakeEnv::new(Some(exe.path().to_path_buf()), tmp.path(), 1);

        assert_eq!(run_view(&src.path().join("missing.md"), &fake.env), 1);
        let wrong = write_source(&src, "code.rs", "fn main() {}");
        assert_eq!(run_view(&wrong, &fake.env), 1);
        let empty = TempDir::new("bad-empty");
        assert_eq!(run_view(empty.path(), &fake.env), 1);
        assert!(fake.rec.launched.borrow().is_empty());
        assert!(fake.rec.slept.borrow().is_empty());
    }

    #[test]
    fn moved_during_ttl_is_not_chased_or_recreated() {
        let src = TempDir::new("moved-src");
        let exe = TempDir::new("moved-exe");
        let tmp = TempDir::new("moved-tmp");
        let file = write_source(&src, "notes.md", "# Notes\n\nBody.\n");
        let fake = FakeEnv::new(Some(exe.path().to_path_buf()), tmp.path(), 31);
        let expected = exe.path().join("foton-view-notes-31-1.html");
        let moved = tmp.path().join("moved-by-user.html");
        let on_sleep = {
            let expected = expected.clone();
            let moved = moved.clone();
            let cb: Rc<dyn Fn()> = Rc::new(move || {
                fs::rename(&expected, &moved).unwrap();
            });
            cb
        };
        *fake.rec.on_sleep.borrow_mut() = Some(on_sleep);

        let code = run_view(&file, &fake.env);

        assert_eq!(code, 0);
        assert!(!expected.exists());
        assert!(moved.exists());
        assert!(fs::read_to_string(&moved).unwrap().contains("Body."));
        assert_eq!(*fake.rec.slept.borrow(), vec![VIEW_TTL]);
        assert_eq!(*fake.rec.removed.borrow(), vec![expected]);
    }

    #[test]
    fn locked_file_retries_five_times_then_gives_up() {
        let src = TempDir::new("lock-src");
        let exe = TempDir::new("lock-exe");
        let tmp = TempDir::new("lock-tmp");
        let file = write_source(&src, "notes.md", "# Notes\n");

        let launched = Rc::new(RefCell::new(Vec::new()));
        let removed = Rc::new(RefCell::new(Vec::new()));
        let slept = Rc::new(RefCell::new(Vec::new()));
        let launch_rec = Rc::clone(&launched);
        let remove_rec = Rc::clone(&removed);
        let sleep_rec = Rc::clone(&slept);
        let env = ViewEnv {
            exe_dir: Some(exe.path().to_path_buf()),
            temp_dir: tmp.path().to_path_buf(),
            pid: 51,
            launch: Box::new(move |path| {
                launch_rec.borrow_mut().push(path.to_path_buf());
                Ok(())
            }),
            sleep: Box::new(move |d| sleep_rec.borrow_mut().push(d)),
            remove: Box::new(move |path| {
                remove_rec.borrow_mut().push(path.to_path_buf());
                Err(io::Error::new(io::ErrorKind::PermissionDenied, "locked"))
            }),
        };

        let code = run_view(&file, &env);

        assert_eq!(code, 0);
        assert_eq!(launched.borrow().len(), 1);
        assert_eq!(removed.borrow().len(), cleanup::CLEANUP_ATTEMPTS);
        let expected_sleeps = vec![
            VIEW_TTL,
            cleanup::CLEANUP_RETRY_DELAY,
            cleanup::CLEANUP_RETRY_DELAY,
            cleanup::CLEANUP_RETRY_DELAY,
            cleanup::CLEANUP_RETRY_DELAY,
        ];
        assert_eq!(*slept.borrow(), expected_sleeps);
        assert!(launched.borrow()[0].exists());
    }

    #[test]
    fn sweep_runs_at_start_of_view_mode() {
        use std::fs::{File, FileTimes};

        let src = TempDir::new("sweeprun-src");
        let exe = TempDir::new("sweeprun-exe");
        let tmp = TempDir::new("sweeprun-tmp");
        let stale = exe.path().join("foton-view-old-9-1.html");
        let file = File::create(&stale).unwrap();
        file.set_times(FileTimes::new().set_modified(SystemTime::now() - Duration::from_secs(120)))
            .unwrap();
        drop(file);
        let fresh = exe.path().join("foton-view-new-9-2.html");
        fs::write(&fresh, "fresh").unwrap();
        let source = write_source(&src, "notes.md", "# Notes\n");
        let fake = FakeEnv::new(Some(exe.path().to_path_buf()), tmp.path(), 60);

        let code = run_view(&source, &fake.env);

        assert_eq!(code, 0);
        assert!(!stale.exists());
        assert!(fresh.exists());
    }

    #[test]
    fn exe_in_source_folder_writes_temp_view_file_there_and_cleans_it() {
        let src = TempDir::new("exe-is-src");
        let tmp = TempDir::new("exe-is-src-tmp");
        let file = write_source(&src, "notes.md", "# Notes\n");
        let fake = FakeEnv::new(Some(src.path().to_path_buf()), tmp.path(), 21);

        let code = run_view(&file, &fake.env);

        assert_eq!(code, 0);
        let expected = src.path().join("foton-view-notes-21-1.html");
        assert_eq!(fake.rec.launched.borrow()[0], expected);
        assert!(!expected.exists());
        let entries: Vec<String> = fs::read_dir(src.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec!["notes.md".to_string()]);
    }

    #[test]
    fn launch_failure_retries_removal_without_ttl_wait() {
        let src = TempDir::new("launch-retry-src");
        let exe = TempDir::new("launch-retry-exe");
        let tmp = TempDir::new("launch-retry-tmp");
        let file = write_source(&src, "notes.md", "# Notes\n");

        let launched = Rc::new(RefCell::new(Vec::new()));
        let sleeps = Rc::new(RefCell::new(Vec::new()));
        let remove_calls = Rc::new(RefCell::new(0usize));
        let launch_rec = Rc::clone(&launched);
        let sleep_rec = Rc::clone(&sleeps);
        let remove_rec = Rc::clone(&remove_calls);
        let env = ViewEnv {
            exe_dir: Some(exe.path().to_path_buf()),
            temp_dir: tmp.path().to_path_buf(),
            pid: 23,
            launch: Box::new(move |path| {
                launch_rec.borrow_mut().push(path.to_path_buf());
                Err("fake launch failure".to_string())
            }),
            sleep: Box::new(move |d| sleep_rec.borrow_mut().push(d)),
            remove: Box::new(move |_| {
                let mut n = remove_rec.borrow_mut();
                *n += 1;
                if *n < 3 {
                    Err(io::Error::new(io::ErrorKind::PermissionDenied, "locked"))
                } else {
                    Ok(())
                }
            }),
        };

        let code = run_view(&file, &env);

        assert_eq!(code, 1);
        assert_eq!(launched.borrow().len(), 1);
        assert_eq!(*remove_calls.borrow(), 3);
        assert_eq!(
            *sleeps.borrow(),
            vec![cleanup::CLEANUP_RETRY_DELAY, cleanup::CLEANUP_RETRY_DELAY]
        );
    }

    #[test]
    fn folder_mixed_conversion_failure_processes_remaining() {
        let src = TempDir::new("mixed-src");
        let exe = TempDir::new("mixed-exe");
        let tmp = TempDir::new("mixed-tmp");
        write_source(&src, "a.md", "# A\n");
        fs::write(src.path().join("b.md"), [0xffu8, 0xfe, 0x80]).unwrap();
        write_source(&src, "c.md", "# C\n");
        let fake = FakeEnv::new(Some(exe.path().to_path_buf()), tmp.path(), 55);

        let code = run_view(src.path(), &fake.env);

        assert_eq!(code, 1);
        let launched = fake.rec.launched.borrow();
        assert_eq!(launched.len(), 2);
        assert_eq!(launched[0], exe.path().join("foton-view-a-55-1.html"));
        assert_eq!(launched[1], exe.path().join("foton-view-c-55-2.html"));
        assert!(!launched[0].exists());
        assert!(!launched[1].exists());
        assert_eq!(*fake.rec.slept.borrow(), vec![VIEW_TTL]);
    }

    #[test]
    fn folder_launch_failure_on_one_page_continues() {
        let src = TempDir::new("mixlaunch-src");
        let exe = TempDir::new("mixlaunch-exe");
        let tmp = TempDir::new("mixlaunch-tmp");
        write_source(&src, "a.md", "# A\n");
        write_source(&src, "b.md", "# B\n");
        let fake = FakeEnv::new(Some(exe.path().to_path_buf()), tmp.path(), 66);
        *fake.rec.fail_launch_name.borrow_mut() = Some("b-66".to_string());

        let code = run_view(src.path(), &fake.env);

        assert_eq!(code, 1);
        let a_view = exe.path().join("foton-view-a-66-1.html");
        let b_view = exe.path().join("foton-view-b-66-2.html");
        assert_eq!(
            *fake.rec.launched.borrow(),
            vec![a_view.clone(), b_view.clone()]
        );
        assert_eq!(*fake.rec.slept.borrow(), vec![VIEW_TTL]);
        assert_eq!(
            *fake.rec.removed.borrow(),
            vec![b_view.clone(), a_view.clone()]
        );
        assert!(!a_view.exists());
        assert!(!b_view.exists());
    }

    #[cfg(unix)]
    #[test]
    fn read_only_exe_folder_falls_back_to_temp() {
        use std::os::unix::fs::PermissionsExt;

        let src = TempDir::new("ro-src");
        let parent = TempDir::new("ro-parent");
        let ro = parent.path().join("ro");
        fs::create_dir(&ro).unwrap();
        fs::set_permissions(&ro, fs::Permissions::from_mode(0o555)).unwrap();
        let tmp = TempDir::new("ro-tmp");
        let file = write_source(&src, "notes.md", "# Notes\n");
        let fake = FakeEnv::new(Some(ro.clone()), tmp.path(), 88);

        let code = run_view(&file, &fake.env);

        fs::set_permissions(&ro, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(code, 0);
        assert_eq!(
            fake.rec.launched.borrow()[0],
            tmp.path().join("foton-view-notes-88-1.html")
        );
        assert!(!tmp.path().join("foton-view-notes-88-1.html").exists());
    }
}
