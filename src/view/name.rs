use std::path::Path;

pub const VIEW_PREFIX: &str = "foton-view-";
pub const VIEW_SUFFIX: &str = ".html";

const MAX_STEM_CHARS: usize = 40;
const EMPTY_STEM: &str = "note";

pub fn sanitize_stem(stem: &str) -> String {
    let mut out = String::with_capacity(stem.len().min(MAX_STEM_CHARS * 2));
    let mut prev_dash = true;
    for ch in stem.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches(|c| c == '-' || c == '.');
    let capped: String = trimmed.chars().take(MAX_STEM_CHARS).collect();
    let final_trim = capped.trim_matches(|c| c == '-' || c == '.');
    if final_trim.is_empty() {
        EMPTY_STEM.to_string()
    } else {
        final_trim.to_string()
    }
}

pub fn source_stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn view_file_name(stem: &str, pid: u32, counter: u32) -> String {
    format!(
        "{VIEW_PREFIX}{}-{pid}-{counter}{VIEW_SUFFIX}",
        sanitize_stem(stem)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_simple_stems_and_case() {
        assert_eq!(sanitize_stem("notes"), "notes");
        assert_eq!(sanitize_stem("My_Notes-2026"), "My_Notes-2026");
    }

    #[test]
    fn maps_everything_else_to_single_dash() {
        assert_eq!(sanitize_stem("My Notes (v2)"), "My-Notes-v2");
        assert_eq!(sanitize_stem("a/b\\c:d*e?f"), "a-b-c-d-e-f");
        assert_eq!(sanitize_stem("caf\u{e9} r\u{e9}sum\u{e9}"), "caf-r-sum");
        assert_eq!(sanitize_stem(" ..hidden.. "), "hidden");
    }

    #[test]
    fn trims_and_caps_at_forty_chars() {
        let long = "a".repeat(60);
        assert_eq!(sanitize_stem(&long).chars().count(), 40);
        assert_eq!(sanitize_stem(&long), "a".repeat(40));

        let dash_at_cap = format!("{}{}", "a".repeat(39), " b");
        assert_eq!(sanitize_stem(&dash_at_cap), "a".repeat(39));
    }

    #[test]
    fn empty_or_symbol_only_stems_become_note() {
        for weird in ["", "---", "...", "   ", "///", "€€"] {
            assert_eq!(sanitize_stem(weird), "note");
        }
    }

    #[test]
    fn view_file_name_shape() {
        assert_eq!(
            view_file_name("My Notes", 42, 3),
            "foton-view-My-Notes-42-3.html"
        );
        assert_eq!(view_file_name("", 7, 1), "foton-view-note-7-1.html");
    }

    #[test]
    fn source_stem_uses_file_stem() {
        assert_eq!(source_stem(Path::new("/tmp/notes.md")), "notes");
        assert_eq!(source_stem(Path::new("/tmp/My Notes.txt")), "My Notes");
    }
}
