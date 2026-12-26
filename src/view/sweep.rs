use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::name::{VIEW_PREFIX, VIEW_SUFFIX};

pub const SWEEP_MIN_AGE: Duration = Duration::from_secs(60);

pub fn production_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        dirs.push(exe_dir);
    }
    dirs.push(std::env::temp_dir());
    dirs
}

pub fn startup_sweep() {
    sweep_dirs(&production_dirs(), SystemTime::now(), &[]);
}

pub fn sweep_dirs(folders: &[PathBuf], now: SystemTime, excluded: &[PathBuf]) {
    for folder in &unique_folders(folders) {
        sweep_one(folder, now, excluded);
    }
}

fn unique_folders(folders: &[PathBuf]) -> Vec<PathBuf> {
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut unique: Vec<PathBuf> = Vec::new();
    for folder in folders {
        let key = fs::canonicalize(folder).unwrap_or_else(|_| folder.clone());
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        unique.push(folder.clone());
    }
    unique
}

fn sweep_one(dir: &Path, now: SystemTime, excluded: &[PathBuf]) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.starts_with(VIEW_PREFIX) || !name.ends_with(VIEW_SUFFIX) {
            continue;
        }
        if excluded.iter().any(|p| p == &path) {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.file_type().is_file() {
            continue;
        }
        let Ok(modified) = meta.modified() else {
            continue;
        };
        let Ok(age) = now.duration_since(modified) else {
            continue;
        };
        if age < SWEEP_MIN_AGE {
            continue;
        }
        let _ = fs::remove_file(&path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{File, FileTimes};
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(tag: &str) -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "foton-view-sweep-test-{tag}-{}-{id}",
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

    fn touch(path: &Path, age: Duration) {
        let file = File::create(path).unwrap();
        let when = SystemTime::now() - age;
        file.set_times(FileTimes::new().set_modified(when)).unwrap();
    }

    #[test]
    fn removes_only_old_matching_regular_files() {
        let dir = TempDir::new("match");
        let old_match = dir.path().join("foton-view-notes-1-1.html");
        let fresh_match = dir.path().join("foton-view-notes-2-1.html");
        let old_wrong_suffix = dir.path().join("foton-view-notes-3-1.txt");
        let old_wrong_prefix = dir.path().join("other-foton-view-notes-4-1.html");
        let old_excluded = dir.path().join("foton-view-keep-5-1.html");
        let old_dir = dir.path().join("foton-view-dir-6-1.html");

        touch(&old_match, Duration::from_secs(120));
        touch(&fresh_match, Duration::from_secs(5));
        touch(&old_wrong_suffix, Duration::from_secs(120));
        touch(&old_wrong_prefix, Duration::from_secs(120));
        touch(&old_excluded, Duration::from_secs(120));
        fs::create_dir(&old_dir).unwrap();

        sweep_dirs(
            &[dir.path().to_path_buf()],
            SystemTime::now(),
            std::slice::from_ref(&old_excluded),
        );

        assert!(!old_match.exists());
        assert!(fresh_match.exists());
        assert!(old_wrong_suffix.exists());
        assert!(old_wrong_prefix.exists());
        assert!(old_excluded.exists());
        assert!(old_dir.is_dir());
    }

    #[test]
    fn missing_folder_is_ignored() {
        let dir = TempDir::new("missing");
        let missing = dir.path().join("no-such-folder");
        sweep_dirs(&[missing], SystemTime::now(), &[]);
    }

    #[test]
    fn duplicate_folders_are_deduped_and_scan_is_non_recursive() {
        let dir = TempDir::new("dedupe");
        let nested = dir.path().join("nested");
        fs::create_dir(&nested).unwrap();
        let outer = dir.path().join("foton-view-outer-1-1.html");
        let inner = nested.join("foton-view-inner-2-1.html");
        touch(&outer, Duration::from_secs(120));
        touch(&inner, Duration::from_secs(120));

        let same_dir_twice = dir.path().join(".").join(".");
        sweep_dirs(
            &[
                dir.path().to_path_buf(),
                dir.path().to_path_buf(),
                same_dir_twice,
            ],
            SystemTime::now(),
            &[],
        );

        assert!(!outer.exists());
        assert!(inner.exists());
    }

    #[test]
    fn unique_folders_dedupes_canonical_duplicates() {
        let dir = TempDir::new("unique");
        let nested = dir.path().join("nested");
        fs::create_dir(&nested).unwrap();
        let a = dir.path().to_path_buf();
        let b = dir.path().join(".");
        let c = nested.clone();

        let unique = unique_folders(&[a.clone(), b, a.clone(), c.clone(), c]);

        assert_eq!(unique, vec![a, nested]);
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_skipped_and_never_followed() {
        use std::os::unix::fs::symlink;

        let dir = TempDir::new("symlink");
        let target = dir.path().join("target.html");
        touch(&target, Duration::from_secs(120));
        let link = dir.path().join("foton-view-link-1-1.html");
        symlink(&target, &link).unwrap();

        sweep_dirs(&[dir.path().to_path_buf()], SystemTime::now(), &[]);

        assert!(fs::symlink_metadata(&link).is_ok());
        assert!(target.exists());
    }
}
