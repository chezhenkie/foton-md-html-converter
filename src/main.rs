#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use clap::Parser;
use foton_md_html_converter::{err, out, view};
use std::path::{Path, PathBuf};
use std::process;

#[derive(Parser)]
#[command(
    name = "foton-md-html-converter-x64",
    about = "Convert markdown to styled HTML",
    long_about = "HTML lands in the same directory as its source .md file, except in view mode (--view or 1.txt next to the exe) where pages open in the default browser from a temporary file."
)]
struct Args {
    #[arg(
        long,
        help = "Path to a single .md/.txt file OR a directory to convert. A directory (trailing slash optional) converts every .md/.txt inside it. Default: convert every .md/.txt in the current working directory."
    )]
    target: Option<PathBuf>,

    #[arg(long, help = "Kicker text shown above the title on each page")]
    kicker: Option<String>,

    #[arg(
        long,
        help = "View mode: convert ONE .md/.txt file or folder and open the pages in the default browser, saving no HTML beside the source. Also always on when 1.txt sits next to the exe."
    )]
    view: bool,

    /// Files and/or folders to convert (used by drag-and-drop onto the exe)
    #[arg(
        value_name = "PATH",
        help = "Files and/or folders to convert (drag-and-drop passes plain paths). Validated for .md/.txt; directories are scanned like --target."
    )]
    files: Vec<PathBuf>,
}

fn view_mode_active(explicit: bool, exe_dir: Option<&Path>) -> bool {
    explicit || exe_dir.is_some_and(view::marker_present)
}

fn view_usage_error(args: &Args) -> Option<&'static str> {
    if args.target.is_some() {
        return Some("view mode takes a single positional path, not --target");
    }
    if args.kicker.is_some() {
        return Some("--kicker cannot be used in view mode");
    }
    if args.files.len() != 1 {
        return Some("view mode requires exactly one path");
    }
    None
}

fn convert_directory(dir: &Path, kicker: Option<&str>) {
    let md_files = match foton_md_html_converter::io::files::collect_source_files(dir) {
        Ok(files) => files,
        Err(e) => {
            err!("Error: cannot read directory {}: {}", dir.display(), e);
            process::exit(1);
        }
    };
    if md_files.is_empty() {
        err!("No .md or .txt files found in {}", dir.display());
        process::exit(1);
    }
    out!(
        "Converting {} .md/.txt file(s) in {}",
        md_files.len(),
        dir.display()
    );
    let mut failed = 0usize;
    for md_file in md_files {
        if let Err(e) = foton_md_html_converter::io::convert::convert_file(&md_file, kicker) {
            err!("{}", e);
            failed += 1;
        }
    }
    if failed > 0 {
        err!("\nDone with {} error(s)", failed);
        process::exit(1);
    }
    out!("\nDone: {}", dir.display());
}

fn convert_paths(paths: &[PathBuf], kicker: Option<&str>) {
    let mut failed = 0usize;
    for raw in paths {
        let trimmed = raw
            .to_string_lossy()
            .trim_end_matches(['/', '\\'])
            .to_string();
        let path = PathBuf::from(&trimmed);

        if path.is_dir() {
            match foton_md_html_converter::io::files::collect_source_files(&path) {
                Ok(files) if !files.is_empty() => {
                    out!(
                        "Converting {} .md/.txt file(s) in {}",
                        files.len(),
                        path.display()
                    );
                    for md_file in files {
                        if let Err(e) =
                            foton_md_html_converter::io::convert::convert_file(&md_file, kicker)
                        {
                            err!("{}", e);
                            failed += 1;
                        }
                    }
                }
                Ok(_) => {
                    err!("No .md or .txt files found in {}", path.display());
                    failed += 1;
                }
                Err(e) => {
                    err!("Error: cannot read directory {}: {}", path.display(), e);
                    failed += 1;
                }
            }
        } else if path.is_file() {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_lowercase())
                .unwrap_or_default();
            if ext != "md" && ext != "txt" {
                err!("Error: not a .md or .txt file: {}", path.display());
                failed += 1;
                continue;
            }
            out!("Converting single file");
            if let Err(e) = foton_md_html_converter::io::convert::convert_file(&path, kicker) {
                err!("{}", e);
                failed += 1;
            }
        } else {
            err!("Error: path not found: {}", path.display());
            failed += 1;
        }
    }

    if failed > 0 {
        err!("\nDone with {} error(s)", failed);
        process::exit(1);
    }
    out!("\nDone: {} path(s)", paths.len());
}

fn main() {
    let args = Args::parse();

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    let view_mode = view_mode_active(args.view, exe_dir.as_deref());
    if view_mode {
        if let Some(message) = view_usage_error(&args) {
            err!("Error: {}", message);
            process::exit(2);
        }
        let code = view::run_view(&args.files[0], &view::ViewEnv::production(exe_dir));
        process::exit(code);
    }
    view::sweep::startup_sweep();

    let kicker = args.kicker.as_deref();

    if !args.files.is_empty() {
        if args.target.is_some() {
            err!("Error: give either positional paths or --target, not both");
            process::exit(1);
        }
        convert_paths(&args.files, kicker);
        return;
    }

    match args.target {
        Some(target) => {
            let trimmed = target
                .to_string_lossy()
                .trim_end_matches(['/', '\\'])
                .to_string();
            let target = PathBuf::from(&trimmed);

            if target.is_dir() {
                convert_directory(&target, kicker);
            } else if target.is_file() {
                let ext = target
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_lowercase())
                    .unwrap_or_default();
                if ext != "md" && ext != "txt" {
                    err!("Error: not a .md or .txt file: {}", target.display());
                    process::exit(1);
                }
                out!("Converting single file");
                if let Err(e) = foton_md_html_converter::io::convert::convert_file(&target, kicker)
                {
                    err!("{}", e);
                    process::exit(1);
                }
                out!("\nDone: 1 file");
            } else {
                err!("Error: path not found: {}", target.display());
                process::exit(1);
            }
        }
        None => {
            let cwd = std::env::current_dir().expect("Failed to get current directory");
            convert_directory(&cwd, kicker);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Args {
        Args::try_parse_from(
            std::iter::once("foton-md-html-converter-x64").chain(args.iter().copied()),
        )
        .unwrap()
    }

    #[test]
    fn view_accepts_exactly_one_path() {
        let file = parse(&["--view", "notes.md"]);
        assert!(file.view);
        assert_eq!(file.files, vec![PathBuf::from("notes.md")]);
        assert!(view_usage_error(&file).is_none());

        let folder = parse(&["--view", "docs/"]);
        assert!(view_usage_error(&folder).is_none());
    }

    #[test]
    fn view_rejects_missing_path_and_extra_configuration() {
        for argv in [
            vec!["--view"],
            vec!["--view", "--target", "notes.md"],
            vec!["--view", "--kicker", "K", "notes.md"],
            vec!["--view", "a.md", "b.md"],
        ] {
            let args = parse(&argv);
            assert!(
                view_usage_error(&args).is_some(),
                "expected usage error for {argv:?}"
            );
        }
    }

    #[test]
    fn normal_mode_parse_is_unchanged() {
        let args = parse(&["--target", "notes.md", "--kicker", "K"]);
        assert!(!args.view);
        assert_eq!(args.target, Some(PathBuf::from("notes.md")));
        assert_eq!(args.kicker.as_deref(), Some("K"));
        assert!(args.files.is_empty());
    }

    #[test]
    fn unknown_flag_is_rejected_by_clap() {
        assert!(Args::try_parse_from(["prog", "--nope"]).is_err());
    }

    #[test]
    fn view_mode_comes_from_flag_or_marker_beside_exe() {
        let dir = std::env::temp_dir().join(format!("foton-view-mode-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        assert!(!view_mode_active(false, Some(&dir)));
        assert!(!view_mode_active(false, None));
        assert!(view_mode_active(true, None));
        assert!(view_mode_active(true, Some(&dir)));

        std::fs::write(dir.join("1.txt"), "ignored content").unwrap();
        assert!(view_mode_active(false, Some(&dir)));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
