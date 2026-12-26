# markdown-to-stylecss-html-translate -- v7 Reference

> Tool: `foton-md-html-converter-x64`
> Converts Markdown/text files into styled, self-contained HTML pages **in the same folder as each source**, or opens them in the default browser in view mode without saving beside the source.

## 1. Overview

A Rust CLI that reads Markdown (`.md`) or plain text (`.txt`) and writes a styled HTML page for each source. Each output page is fully self-contained (all CSS and JS inlined, no external dependencies) and embeds the **toolbar + theme engine** from `html-style-css-specsheet.md`:

- **Ten themes** -- five dark (harbor, github, solarized, oledblack, ayu), five light (vercel, tokyonight, cursor, orng, print), picked from one theme foldout with a divider between dark and light groups; `print friendly` is the light theme `print`
- **Compact toolbar** -- back button at the left, then mode toggle, font toggle, theme foldout (with print friendly at the top, moon icon on harbor and sun icon on vercel), standalone brightness slider and adjust foldout (sat, bold, size); no divider bars
- **ThemeEngine** -- writes the six theme values and typography variables as CSS tokens and adjusts them with the sliders
- **Geist and Geist Mono** embedded as WOFF2 data URIs and **responsive layout**

Pages open in **the OS mode, sans-serif type and the default theme names** (harbor for dark, vercel for light); readers can adjust color, font, brightness, saturation, boldness and size via the toolbar. Boldness and size travel in the theme query and local links.

> **v7 is the only current converter.** v6 (old 3-toggle system) and earlier versions are obsolete.

### hard rule: output placement
In normal mode every generated `.html` file **always** lands in the same directory as its source file. There is **no output-directory concept** in v7 -- no separate or overridable output folder exists. Point the script at a file or a folder, and the HTML appears right next to the sources. View mode (`--view <path>`, or a plain `1.txt` beside the executable) is the one exception: it saves no page beside the source, instead writing temporary `foton-view-<stem>-<pid>-<n>.html` files in the executable folder (falling back to the OS temp folder, so a view file sits beside the source only when the executable itself does), opening them in the default browser and deleting them after about 20 seconds.

## 2. Usage

```bash
foton-md-html-converter-x64 [--target <path>] [--kicker <text>] [PATH...]
foton-md-html-converter-x64 --view <path>
```

In normal mode all arguments are optional; view mode takes exactly one path.

| Argument | Default | Meaning |
|---|---|---|
| `--target <path>` | *(current directory)* | Path to a single `.md`/`.txt` file **or** a directory to convert. Trailing slashes are ignored. When absent, every `.md` and `.txt` in the current directory is converted. |
| `--kicker <text>` | *(empty)* | Small uppercase label shown above the body on every content page (e.g. "REST API", "Knowledge Base"). Omitted if empty. Not accepted with `--view`. |
| `--view <path>` | *(off)* | View mode: one `.md`/`.txt` file or one folder, converted and opened in the default browser without saving a page beside the source. |
| `PATH...` | *(none)* | One or more files and/or folders to convert, as bare paths. This is what Windows drag-and-drop onto the exe produces. Cannot be combined with `--target`; view mode takes exactly one path. |

**Normal mode writes each `.html` beside its source file.** There are no hardcoded paths and no output-directory argument. View mode writes temporary `foton-view-*.html` files in the executable folder (or the OS temp folder) and deletes them after the browser view; see section 3.

**No console output on Windows.** The Windows release exe is a GUI program: launching it opens no console window and it prints nothing, in any mode. The Linux and macOS builds print progress and error lines like normal terminal tools in normal mode, and error lines only in view mode. On every platform success and failure are signalled through the exit code (0 = all converted and, in view mode, opened; 1 = at least one conversion or browser-open failure, an unusable path (missing, wrong extension, empty or unreadable folder), or a folder cut at the 10-tab view limit; 2 = argument error) and, in normal mode, by the appearance of the `.html` files themselves.

## 3. Flags

| Flag | Type | Meaning |
|---|---|---|
| `--target <path>` | optional | Path to a single `.md`/`.txt` file **or** a directory. A directory (trailing slash optional) converts every `.md` and `.txt` inside it. Default: convert every `.md` and `.txt` in the current working directory. |
| `--kicker <text>` | optional | Kicker text shown above the body on each page. Omitted if empty. Not accepted with `--view`. |
| `--view <path>` | optional | View mode: convert one `.md`/`.txt` file or one folder and open each page in the default browser, saving no page beside the source. Takes exactly one path and cannot be combined with `--target`, `--kicker`, extra paths or unknown flags. |
| `PATH...` | optional | Files and/or folders to convert (drag-and-drop). Files are validated for `.md`/`.txt`; directories are scanned like `--target`. Single path in view mode. |

### View mode rules

View mode is active with `--view <path>`, or with no flag when a plain `1.txt` file sits beside the executable. `1.txt` works by presence only; its content is never read. It is the only config-like file: there are no settings, config or state files. Dropping onto a view-mode exe copy (exe plus `1.txt` in its folder) or onto a shortcut carrying `--view` uses view mode and accepts one dropped path per run.

- **Arguments:** exactly one positional path, a `.md`/`.txt` file or a folder. `--view` with `--target`, `--kicker`, more than one path, no path or an unknown flag is a usage error: exit 2, nothing converted or opened. With `1.txt` active and no arguments, the same exit 2 applies; there is no fallback to converting the current folder.
- **Browser:** the OS default browser through shell open on Windows, `xdg-open` on Linux and `open` on macOS. The page is the same self-contained HTML with the same parser, toolbar and themes. The Windows GUI exe stays silent; Linux and macOS print error lines to stderr in view mode.
- **Folder order and cap:** a single file is one tab. A folder converts and opens pages in sorted order (`collect_source_files` order), one browser open per file, capped at 10 tabs per run. Files past the cap are not converted and the run exits 1; the remaining inputs within the cap are still processed.
- **View files:** no saved page is written beside the source. Each page is written as `foton-view-<stem>-<pid>-<n>.html` in the executable folder; if that cannot be created, the same name is tried in the OS temp folder, so a view file sits beside the source only when the executable itself does. The sanitized stem keeps ASCII letters and digits (case preserved), `-` and `_`; every other character becomes `-`, dash runs collapse, ends are trimmed, length caps at 40 characters and an empty result becomes `note`. Files are plain, not hidden.
- **Lifetime:** the same converter process stays alive for about 20 seconds after the last page is opened, then deletes the view files it wrote, retrying briefly if a file is locked and then giving up silently for a later sweep. Files whose browser open failed are deleted immediately; if nothing opened, nothing waits. Moving, renaming, dragging out or deleting a view file during the wait is fine: the converter treats its original path as already gone and never chases, recreates or reports it. Cleanup never changes the exit code.
- **Sweep:** every conversion run, normal and view, sweeps leftover `foton-view-*.html` regular files older than 60 seconds from the executable folder and the OS temp folder, before conversion. It is non-recursive, skips symlinks and directories, is best-effort, and never touches fresh files or files with other names.
- **Exit codes:** 0 when every input converted and every browser open succeeded; 1 when any conversion or open failed, the path is missing, not `.md`/`.txt`, an empty or unreadable folder, or a folder was truncated by the 10-tab cap (remaining inputs still processed); 2 on a usage error. Normal-mode conversion and exit codes are unchanged.

### `--target` path rules

`--target` accepts either a **file** or a **folder**:

- **File** (e.g. `C:\docs\notes.md`) -> only that one file is converted; its HTML is written into the same folder.
- **Folder** (e.g. `C:\docs\` or `c:\docs`) -> every `.md` and `.txt` in that folder is converted, each HTML written beside its source.
- **Nonexistent path** -> clear error and the script exits without converting anything.
- **Existing file that is not `.md` or `.txt`** -> clear error and the script exits without converting anything.

### Drag-and-drop (`PATH...`) rules

Dropping files or folders onto the exe passes each item as a bare quoted path:

- In normal mode, every dropped item is processed in order; one bad item (wrong extension, missing path, empty folder) is skipped (silently on Windows; an error line is printed on Linux/macOS) and the rest still convert.
- The normal-mode exit code is 1 if any item failed to convert, 0 if all converted, 2 on an argument error.
- Combining dropped paths with `--target` is an error: pick one input mode.
- `--kicker` cannot be passed by drag-and-drop, but works from the normal-mode command line (`--target` or `PATH...`); view mode rejects `--kicker`.
- In view mode (an exe copy with `1.txt` beside it, or a shortcut carrying `--view`), dropping one file or folder converts and opens it; more than one dropped path is a usage error (exit 2).

## 4. Markdown features

| Syntax | Output |
|---|---|
| `# ... ######` / `===` / `---` underlines | Headings (h2 gets auto-numbered section counters; closing `#` markers are stripped) |
| `**bold**` / `*italic*` / `***both***` / `__bold__` / `_italic_` / `___both___` | `<strong>`, `<em>`, combined; underscore emphasis keeps snake_case literal |
| `~~strike~~` / `~strike~` | `<del>` |
| `` `code` `` / ```` ``code with ` tick`` ```` | Inline `<code>`; longer backtick runs wrap code containing backticks |
| ```` ```lang ... ``` ```` / `~~~lang ... ~~~` / 4-space indented block | Code block with optional escaped language class; closing fences match the opening character and are at least as long as the opening fence |
| `[text](url)` / `[text](url "title")` | Anchor link; one level of balanced parentheses in URLs works; titles in double or single quotes; `javascript:`, `data:` and `vbscript:` URLs render as plain text; code spans work in the label |
| `![alt](url)` / `[![alt](img)](target)` | Image scaled to the content width, linked image |
| `<https://example.com>` / `<user@example.com>` | Autolinks |
| `\*` and other `\` + punctuation | Escaped punctuation renders literally |
| `&amp;` / `&mdash;` / `&#169;` | Common named and numeric character references decoded in prose, literal in code spans |
| `\| ... \| ... \|`, outer pipes optional | Table; alignment markers set `align`; escaped `\|` stays in its cell; a leading separator row is skipped and the next row is the header |
| `- item` / `* item` / `+ item` / `1. item` / `1) item` | Unordered / ordered list; first number sets `<ol start>`; `- [ ]` / `- [x]` render checkboxes |
| `> quote` | Callout blockquote |
| `---` / `***` / `___` | Horizontal rule (consumed, not rendered) |
| `--- ... ---` at file start | YAML front matter (YAML-shaped lines with at least one `key:` line), skipped; a `lede:` line becomes the lede; a leading BOM is ignored and CRLF input behaves like LF |

## 5. Examples

```bash
# Convert every .md and .txt in the current directory (HTML beside each source)
foton-md-html-converter-x64

# Convert a single file (only it; HTML lands next to it)
foton-md-html-converter-x64 --target C:\docs\notes.md
foton-md-html-converter-x64 --target C:\docs\notes.txt

# Convert a whole folder (HTML beside each source), with or without trailing slash
foton-md-html-converter-x64 --target C:\docs\
foton-md-html-converter-x64 --target c:\docs

# With a kicker label on the generated pages
foton-md-html-converter-x64 --target C:\docs\ --kicker "Product Docs"

# Mixed files and folders as bare paths (what drag-and-drop produces)
foton-md-html-converter-x64 "C:\docs\notes.md" "C:\docs\archive" "C:\misc\readme.txt"

# View mode: open one file or one folder in the default browser, no saved page beside the source
foton-md-html-converter-x64 --view C:\docs\notes.md
foton-md-html-converter-x64 --view C:\docs
```

## 6. Output features

- **Same-folder output (normal mode)** -- each `.html` file is written next to its source file (`.md` or `.txt`); there is no output-directory option. View mode instead writes temporary `foton-view-<stem>-<pid>-<n>.html` files in the executable folder (or the OS temp folder when the view file cannot be created in the executable folder), opens them in the default browser and deletes them about 20 seconds after the last page opens; a view file sits beside the source only when the executable itself does.
- **View mode activation** -- `--view <path>`, or a plain `1.txt` beside the executable (presence only, content never read; the only config-like file, with no settings, config or state files). Exactly one path is accepted; folders open sorted pages up to 10 tabs per run, files past the cap are not converted and exit 1. Exit 0 when every input converted and opened, 1 on any conversion or open failure, an unusable path (missing, wrong extension, empty or unreadable folder) or the cap, 2 on a usage error. Leftover `foton-view-*.html` files older than 60 seconds in the executable folder and OS temp folder are swept best-effort on every conversion run.
- **Document title** -- a `#` heading that is the first non-empty line (after any front matter) becomes the `<title>` and the header `<h1>` and is removed from the body; without one the file stem is the tab title, except six hard-coded file names that carry their own titles (`title_for()` in `src/io/convert.rs`).
- **Heading anchors** -- every heading carries an `id` slug computed GitHub-style from its source text (lowercase, punctuation dropped so `5.1` becomes `51`, spaces become hyphens), excluding the injected section number; repeated headings get `-1`, `-2` suffixes and an explicit `id`/`name` attribute in the source heading wins. In-page `href="#..."` contents links therefore resolve, and headings keep 36px of scroll margin so a jump target clears the fixed toolbar.
- **Lists** -- indented items render as a nested list inside their parent item; flat lists keep their previous markup. Indented continuation lines belong to the item: a heading on the marker line (`- #### Title`), a paragraph or a fenced block after a blank line render inside the `<li>`, wrapped lines inside an item stay one paragraph, and blank lines between items keep one list.
- **Self-contained** -- each HTML file includes all CSS and JS inline; no external dependencies.
- **Ten themes** -- five dark and five light, picked by name from the single `theme` menu, which has a divider between the dark and light groups; print friendly is the light theme `print`. Harbor carries the moon icon and vercel the sun icon; picking a name applies it and switches to that mode.
- **Compact toolbar** -- 24px fixed bar with go back at the left, then mode switch, font switch, theme foldout, standalone brightness slider and adjust foldout (sat, bold, size). There are no divider bars. It wraps to two rows at 780px and below, where the foldouts open below the bar.
- **ThemeEngine** -- adjusts the six theme values with the sliders: brightness (-3 to +3, 8% per step), saturation (-3 to +3, 15% per step). It also writes the typography variables: boldness (200 to 700, step 10; body and heading weight, with h3, strong and th 200 heavier capped at 900) and size (12.25 to 20, step 0.25; content type scaled by size/16, toolbar fixed).
- **Print behavior** -- print friendly is a normal light theme, not a special state. `@media print` applies to every theme: it hides the toolbar, resets the wrap padding inside a 12mm page margin and keeps content breaks; colors and typography print as selected.
- **Font toggle** -- switches body/headings between serif and sans-serif; every theme opens sans, code stays monospace and tables stay sans-serif; lede, emphasis and callouts are serif italic. Geist and Geist Mono are embedded; the serif switch uses OS serif stacks.
- **System preference** -- detects `prefers-color-scheme` on load and applies matching mode until a manual mode or theme pick or a valid mode/theme query.
- **Theme query** -- `?mode=dark|light&dark=<name>&light=<name>&bold=<200-700>&size=<12.25-20>` opens the page in that state and is carried into every local `.html` link; unknown or invalid values are ignored. Boldness and size changes also rewrite the current history entry without stopping OS following.
- **Shared theme names** -- the nine names (five dark and four light) match the simpleflow diagram skill for links between the tools; the converter adds a tenth light theme, `print`, locally. A link carries the mode and both names, and each page resolves them through its own table; the six values and the two toolbars stay separate, and one index can list diagram pages and converted markdown pages together.
- **Page independence** -- each page is self-contained, so files converted at different times can share a folder; a page converted before the theme query existed ignores it and needs one reconversion.
- **Geist and Geist Mono** -- Geist normal for UI text and Geist Mono normal for code, embedded as base64 WOFF2 data URIs with no network requests and a concise SIL Open Font License 1.1 notice; serif accents use the OS serif italic, and `em` inside a table stays UI sans oblique.
- **Responsive** -- the toolbar wraps at 780px and below; content adapts at 620px and below.


## 7. Script structure

v7 is organized into four modules:

| Module | Contents |
|---|---|
| Module 1 | Toolbar/styling CSS -- `TOOLBAR_CSS`, `THEME_CSS` and `CONTENT_CSS` in `src/css/` |
| Module 2 | ThemeEngine, MenuBar, LinkState, OS-detect, theme-boot and init JS in `src/js/` |
| Module 3 | Converter logic -- `md_to_html`, `collect_source_files`, `title_for`, `convert_file`, `main` |
| Module 4 | `build_page` -- toolbar markup, OS detection, init script |

## 8. Rust Implementation

v7 is implemented in Rust. Same behavior as the original Python script, modular architecture, standalone binaries.

### Module mapping

| Rust module | Python equivalent | Contents |
|---|---|---|
| `src/js/theme_engine.rs` | Module 2 (THEME_ENGINE_JS) | ThemeEngine JS, typography vars |
| `src/js/link_state.rs` | Module 2 (LINK_STATE_JS) | Query read, link sync, history URL |
| `src/js/menubar.rs` | Module 2 (MENUBAR_JS) | MenuBar JS |
| `src/js/os_detect.rs` | Module 4 (OS_DETECT_JS) | OS detection JS |
| `src/js/theme_boot.rs` | Module 4 (THEME_BOOT_JS) | Pre-paint theme and typography state JS |
| `src/js/init.rs` | Module 4 (INIT_JS) | Bootstrap JS |
| `src/html/toolbar.rs` | Module 4 (TOOLBAR_HTML) | Toolbar markup |
| `src/html/builder.rs` | Module 4 (build_page) | Page assembly |
| `src/css/toolbar.rs` | Module 1 (TOOLBAR_CSS) | Static toolbar CSS |
| `src/css/theme.rs` | Module 1 (THEME_CSS) | Embedded fonts, theme tokens and print layout CSS |
| `src/css/content.rs` | Module 1 (CONTENT_CSS) | Static content CSS |
| `src/assets/fonts/` | - | Geist and Geist Mono WOFF2 and OFL.txt |
| `src/parser/markdown.rs` | Module 3 (md_to_html) | Markdown parser |
| `src/parser/inline.rs` | Module 3 (inline, escape_html, plain_text) | Inline formatting and plain text for heading slugs |
| `src/io/files.rs` | Module 3 (collect_source_files) | File discovery |
| `src/io/convert.rs` | Module 3 (convert_file, title_for) | Conversion loop and page render |
| `src/view/mod.rs` | - | View mode orchestration, 10-tab cap and TTL cleanup |
| `src/view/name.rs` | - | View file stem sanitizer and name counter |
| `src/view/sweep.rs` | - | Stale `foton-view-*.html` sweep |
| `src/view/launch.rs` | - | Default-browser launch per OS |
| `src/view/cleanup.rs` | - | View file deletion with bounded retry |
| `src/main.rs` | Module 3 (main) | CLI entry point, `--view` and `1.txt` mode selection |

### Build targets

Run these from the `src` directory.

| Target | Command | Binary |
|---|---|---|
| Windows x86_64 (MSVC) | `cargo build --release --target x86_64-pc-windows-msvc` | `src/target/x86_64-pc-windows-msvc/release/foton-md-html-converter-x64.exe` |
| Windows ARM64 (MSVC) | `cargo build --release --target aarch64-pc-windows-msvc` | `src/target/aarch64-pc-windows-msvc/release/foton-md-html-converter-x64.exe` |
| Linux x86_64 (musl, static) | `cargo build --release --target x86_64-unknown-linux-musl` | `src/target/x86_64-unknown-linux-musl/release/foton-md-html-converter-x64` |
| Linux ARM64 (musl, static) | `cargo build --release --target aarch64-unknown-linux-musl` | `src/target/aarch64-unknown-linux-musl/release/foton-md-html-converter-x64` |
| macOS Apple Silicon | `cargo build --release --target aarch64-apple-darwin` | `src/target/aarch64-apple-darwin/release/foton-md-html-converter-x64` |

### Current status

- Rust port complete and functional
- CI builds the five targets (Windows x64/ARM64, Linux x64/ARM64 musl, macOS ARM64); the macOS job can queue without a runner (v1.9.2 and the v1.10.0 run shipped without a macOS binary; v1.10.1 and v1.10.2 included one)
- Conversion tested; output matches the original Python v7 behavior
- View mode (`--view` or a plain `1.txt` beside the executable) opens pages in the default browser from temporary view files with 20 s cleanup and a stale-file sweep on every conversion run
- The ASCII diagram feature and the ` ```svg ` fence special case were removed;
  ` ```svg ` blocks render as plain escaped code blocks like any other language

### Windows exe metadata

The Windows `.exe` includes a VERSIONINFO resource that populates the Details tab in File Properties (company, product name, version, copyright, file description). This is a PE format feature -- Linux ELF binaries have no equivalent.

The resource is embedded at build time by `src/build.rs` using the `winresource` crate. On the Windows GNU target, `winresource` calls `x86_64-w64-mingw32-windres` from the MinGW toolchain in WSL; on the MSVC targets it uses the Windows SDK resource compiler, including the ARM64 build. The Linux and macOS builds skip this step, and the product and original filename follow the target architecture.

To update metadata: edit the `set()` calls in `src/build.rs`, rebuild from the `src` directory with `cargo build --release --target x86_64-pc-windows-gnu` inside WSL, and check the result with `(Get-Item <exe>).VersionInfo`.

### Linux musl build

The Linux binaries target `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, which produce fully static executables with no runtime dependencies. A glibc-linked binary built on Ubuntu will fail to run on Alpine or older CentOS if the system glibc version is lower than the one used at build time. A musl static binary has no such constraint -- it runs on any Linux distribution of that architecture regardless of installed system libraries. The trade-off is slightly larger binary size and no dynamic linking, which is acceptable for a single-file CLI tool.
