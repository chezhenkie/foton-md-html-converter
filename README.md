### *[Open the foton markdown converter index page](https://chezhenkie.github.io/foton-md-html-converter/)*

<a href="https://chezhenkie.github.io/foton-md-html-converter/"><img src="docs/readme-hero.png" alt="Field Notes page split diagonally between the vercel light theme and the harbor dark theme"></a>

# foton markdown converter

`foton-md-html-converter` turns Markdown and plain text files into styled HTML pages. A page is one file: its CSS, scripts, embedded Geist and Geist Mono fonts, toolbar and themes are inline, so it opens from a folder, a share or a USB drive and makes no network requests. The converter is a native binary with no runtime or package manager, and no settings, config or state files. A plain `1.txt` beside the executable is the only config-like file; it only switches on browser view mode and its content is never read. `print friendly` is a normal light theme with white paper and black ink; printing any theme leaves the toolbar out and resets the wrap padding inside a 12mm page margin.

- **Normal mode (default)**: converts and saves each page as `<name>.html` beside its source. An existing page is replaced; the source is never modified. Input is dropped files and folders, one `--target` path, or the current folder.
- **View mode**: `--view <path>`, a path passed while a plain `1.txt` sits beside the executable, dropping one path on a view-mode exe copy, or a shortcut carrying `--view`. Converts with the same parser, page and themes, opens the page in the default browser, and saves no page beside the source; the temporary view file goes in the executable folder (or OS temp when that cannot be written) and is removed after about 20 seconds.
- Page: ten themes (nine shared names plus print), light and dark modes, a serif/sans switch, a back button, brightness, saturation, boldness and size.
- Markdown: headings, emphasis, inline code, links, tables, lists, callouts and fenced blocks.
- Platforms: Windows x86_64 and ARM64, Linux x86_64 and ARM64, macOS Apple Silicon. The Windows builds are silent GUI programs.

## Modes

The converter has two modes. Both use the same parser, page shell and themes; only where the converted page goes differs.

| Mode | Starts with | What you get |
|---|---|---|
| **Normal mode** (default) | Dropping files or folders on the exe, double-clicking it, `--target <path>`, or bare `PATH...` | Saved `<name>.html` pages beside each source. An existing page is replaced; the source is never modified. |
| **View mode** | `--view <path>`, a path passed while a plain `1.txt` sits beside the executable, dropping one path on a view-mode exe copy, or a shortcut carrying `--view` | The same page opened in the OS default browser. No page is saved beside the source; a temporary `foton-view-*.html` file goes in the executable folder (or the OS temp folder when that cannot be written) and is removed about 20 seconds later. |

Normal mode accepts several files and folders per run. View mode takes exactly one path, a single file or one folder, and opens at most 10 tabs from a folder. The full rules are in [View mode](#view-mode) below.

## View mode

View mode converts with the same parser, page and themes, then opens each page in the OS default browser (Windows shell open, `xdg-open` on Linux, `open` on macOS). It saves no page beside the source: the temporary `foton-view-*.html` file goes in the executable folder, or in the OS temp folder when that cannot be written, so it sits beside the source only when the executable itself does.

```sh
# one file in the default browser, no saved page beside it
foton-md-html-converter-x64 --view C:\docs\notes.md

# one folder in the default browser, up to 10 tabs
foton-md-html-converter-x64 --view C:\docs
```

- Activation: `--view <path>`, or dropping onto an executable copy that has a plain `1.txt` beside it, or onto a shortcut that carries `--view`. With `1.txt` beside the executable, one path is passed on its own without `--view`. `1.txt` works by presence only and is never read; it is the only config-like file, and there are no settings, config or state files.
- Arguments: exactly one path, a `.md`/`.txt` file or a folder. `--view` with `--target`, `--kicker`, more than one path, no path or an unknown flag is a usage error: exit 2, nothing converted or opened. With `1.txt` beside the executable and no arguments, the same exit 2 applies instead of converting the current folder. View mode accepts one path per run, so drop one file or folder at a time.
- Folder order: a single file is one tab. A folder converts and opens pages in sorted order, one browser open per file, capped at 10 tabs per run; files past the cap are not converted and the run exits 1.
- View files: written as `foton-view-<stem>-<pid>-<n>.html` in the executable folder, or in the OS temp folder when the executable folder cannot be written. The stem keeps ASCII letters and digits (case preserved), `-` and `_`; every other character becomes `-`, dashes are collapsed, ends are trimmed, the length is capped at 40 characters, and an empty result becomes `note`. Files are plain, not hidden.
- Lifetime: the converter process stays alive for about 20 seconds after the last page is opened, then deletes the view files it wrote, retrying briefly if a file is locked and then leaving it for a later sweep. Files whose browser open failed are deleted immediately. If nothing opened, nothing waits. Moving, renaming, dragging out or deleting a view file during the wait is fine: the converter treats its original path as already gone and never recreates, chases or reports it. Cleanup never changes the exit code.
- Sweep: every conversion run, normal or view, removes leftover `foton-view-*.html` regular files older than 60 seconds from the executable folder and the OS temp folder, in those folders only, skipping symlinks and folders. Fresh files and files with other names are never touched.
- Exit codes: 0 when every input converted and every browser open succeeded; 1 when any conversion or open failed, the path is missing, not `.md`/`.txt`, an empty or unreadable folder, or a folder was cut at the 10-tab cap (remaining inputs are still processed); 2 on a usage error.

### View-mode shortcut (Windows)

To open files in view mode from a shortcut without typing the flag:

1. Right-click `foton-md-html-converter-x64.exe` and choose **Create shortcut** (Windows 11: **Show more options** > **Create shortcut**), or **Send to** > **Desktop (create shortcut)**; keep the shortcut on the desktop or anywhere convenient.
2. Right-click the shortcut, choose **Properties**, and in the **Target** field append ` --view` after the quoted executable path, for example `"C:\path\to\foton-md-html-converter-x64.exe" --view`. Click **OK**.
3. Drop a `.md`/`.txt` file or a folder onto the shortcut. Windows appends the dropped path after `--view`; the page opens in the default browser and no page is saved beside the source.

Double-clicking the shortcut with no path is a usage error (exit 2). To open one fixed file or folder on double-click, append its quoted path after `--view` in the Target field.

## Themes

Ten themes ship. Five are dark and five are light; dark opens on harbor and light on vercel. The page follows the OS `prefers-color-scheme` until the reader picks a mode or theme or opens a query naming a mode or theme.

- Dark: harbor, github, solarized, oledblack, ayu.
- Light: vercel, tokyonight, cursor, orng, print (the `print friendly` white sheet).

The same Field Notes page in four states:

<img src="docs/readme-vercel.png" width="400" alt="Field Notes in the vercel light theme"> <img src="docs/readme-github.png" width="400" alt="Field Notes in the github dark theme"><br>
<img src="docs/readme-ayu.png" width="400" alt="Field Notes in the ayu dark theme"> <img src="docs/readme-print.png" width="400" alt="Field Notes in the print friendly palette">

`docs/demo.html` is the page in these images. Open it in a browser to try the toolbar and the theme foldout. The GitHub Pages index at [chezhenkie.github.io/foton-md-html-converter](https://chezhenkie.github.io/foton-md-html-converter/) lists the sample pages and project docs.

## Shared theme names

The [simpleflow diagram skill](https://github.com/chezhenkie/simpleflow-diagram-skill) is a separate program with the same nine theme names.
The names are shared for interoperability: a link carries the mode and both names, and each page resolves them through its own table, so a theme picked in one tool opens in the other.
The six values behind a name are tuned and applied for the page itself, and the two toolbars differ: the converter has a serif switch and sets running text, while a diagram page has no font control and carries cards and captions.
The converter adds a tenth light theme, `print` (the `print friendly` row), which stays local to the converter.
The two tables stay apart; they are never copied into each other or aligned value by value.
One index can list diagram pages and converted markdown pages together.

## Toolbar

The bar is fixed to the top of every page. `go back` sits at the left, follows browser history and greys out when the tab has no earlier page.
The mode switch picks light or dark. The font switch sets serif or sans for body text and headings; code stays monospace and tables stay UI sans.
The theme foldout lists `print friendly` at the top, then the five dark names with a moon icon on harbor and a divider, then the remaining four light names with a sun icon on vercel.
Each mode keeps its own pick. Brightness stands alone on its slider; the adjust foldout carries saturation, boldness (200 to 700, step 10) and size (12.25 to 20, step 0.25).
At 780 px or narrower the bar wraps to two rows with labels hidden, and the foldouts open below it.

<img src="docs/readme-bar-light.png" width="800" alt="Toolbar in light mode">
<img src="docs/readme-bar-dark.png" width="800" alt="Toolbar in dark mode">

The theme foldout marks the current name on the accent fill and tints the row under the pointer:

<img src="docs/readme-menu-dark.png" width="600" alt="Theme foldout open on harbor, with github under the pointer">

Brightness at +2 and the adjust foldout:

<img src="docs/readme-sliders.png" width="360" alt="Brightness at 2 and the adjust foldout">

Nothing is stored. A mode or theme pick rewrites the current history entry, so Back and a reload keep the choice. Every local `.html` link carries the mode, both theme names, boldness and size plus a `via` marker; font, brightness and saturation reset on load. Changing boldness or size also rewrites the current entry, without stopping the page from following the OS mode. A URL query `?mode=dark&dark=harbor&light=orng&bold=600&size=18` opens a page in that state; invalid values are ignored. A page opened without a query follows the OS mode.

### Bookmark the current look

Set the mode, theme names, boldness and size how you want them, then bookmark the page or copy the address bar URL.
The toolbar writes those picks into the URL as they change, so opening the bookmark restores that look instead of the default.
Nothing is stored anywhere else; the URL is the memory.
If you change the look again later, update the bookmark or it keeps opening the saved look.

Carried in the URL:

- `mode` - light or dark.
- `dark` and `light` - the theme name picked for each mode.
- `bold` - text weight, 200 to 700.
- `size` - base text size, 12.25 to 20.

Not carried (reset on every load):

- The font switch - serif or sans always starts at sans.
- Brightness - always starts at 0.
- Saturation - always starts at 0.

To go back to the default, cut the query part of the URL: in the address bar, delete everything from the `?` to the end and press Enter.
The page then opens with no saved settings, follows the OS light or dark mode, and uses harbor in dark mode, vercel in light mode, sans text, boldness 400 and size 16.
The `via=1` marker on links from another page is not a setting; it only marks the visit for the back button.

### Print

`print friendly` is the print theme: a normal light theme with white paper, black ink and grey rules, selected like any other theme name. Printing any theme hides the toolbar, resets the wrap padding inside a 12mm page margin and keeps colors and typography as selected.

<img src="docs/readme-bar-print.png" width="800" alt="Toolbar with the print theme selected">

## Install

Download the binary from the [latest release](https://github.com/chezhenkie/foton-md-html-converter/releases/latest). Copy it anywhere; there is nothing else to install.

| Platform | File | Notes |
|---|---|---|
| Windows x86_64 | `foton-md-html-converter-x64.exe` | GUI subsystem, no console window |
| Windows ARM64 | `foton-md-html-converter-arm64.exe` | native ARM64, same GUI behavior |
| Linux x86_64 | `foton-md-html-converter-linux-x64` | static musl, no glibc dependency |
| Linux ARM64 | `foton-md-html-converter-linux-arm64` | static musl ARM64 |
| macOS Apple Silicon | `foton-md-html-converter-macos-arm64` | ad-hoc signed, not notarized |

The Windows setup executables install per-user, without an admin prompt, to `%LOCALAPPDATA%\Programs\foton-md-html-converter`. The folder holds the binary, `LICENSE`, `README.md`, an illustrated `about.html` page with its pictures under `docs\`, and an uninstaller; the Start Menu gets the converter, the about page and the uninstaller, and the setup optionally adds the folder to the user PATH. `foton-md-html-converter-windows-x86_64-setup.exe` and `foton-md-html-converter-windows-aarch64-setup.exe` share one AppId, so a change of architecture upgrades in place. For a silent install run the setup with `/VERYSILENT`; add `/TASKS=` to skip the PATH entry.

On Linux, mark the downloaded file executable:

```sh
chmod +x foton-md-html-converter-linux-x64 foton-md-html-converter-linux-arm64
```

The macOS binary is ad-hoc signed and not notarized. On first launch, right-click the file and choose Open, or remove the quarantine flag:

```sh
xattr -d com.apple.quarantine foton-md-html-converter-macos-arm64
```

Building from source needs stable Rust. Add the target with `rustup target add <target>`; the pinned local targets are in `rust-toolchain.toml`. Run cargo from `src`:

```sh
cd src
cargo build --release --target x86_64-pc-windows-gnu
cargo build --release --target x86_64-unknown-linux-musl
cargo build --release --target aarch64-unknown-linux-musl
```

The Windows ARM64 build needs the ARM64 MSVC tools and `--target aarch64-pc-windows-msvc`; the macOS build needs a macOS host and `--target aarch64-apple-darwin`. CI builds all five targets and both installers.

## Use

| Launch | Scope |
|---|---|
| Drop files or folders onto the exe | normal mode: every dropped item, in order; with `1.txt` beside the exe, view mode takes one path |
| Double-click the exe | normal mode: the current folder, which Explorer sets to the folder holding the exe; with `1.txt` beside it, view mode has no path and exits 2 |
| `--target <path>` | one `.md` or `.txt` file, or one folder |
| `--view <path>` | view mode: one `.md` or `.txt` file, or one folder, opened in the default browser |
| `PATH...` | bare paths, the same input a drop produces |

A folder is scanned one level deep for `.md` and `.txt`, case-insensitive. A dropped item that is missing, has another extension or is an empty folder counts as a failure; the remaining items still convert. View mode is on with `--view`, or with no flag when a plain `1.txt` sits beside the executable; a path is still required, so no arguments with `1.txt` present is a usage error.

```text
foton-md-html-converter-x64 [--target <path>] [--kicker <text>] [PATH...]
foton-md-html-converter-x64 --view <path>
```

| Argument | Meaning |
|---|---|
| `--target <path>` | One `.md`/`.txt` file or one folder. In a folder, a file that fails to convert is reported and the rest still convert, then the run exits 1. A bad target itself exits 1 before anything is converted. |
| `--kicker <text>` | Label above the document body, for example `--kicker "Product Docs"`. Omitted when empty. A drop cannot pass it. Not accepted with `--view`. |
| `--view <path>` | View mode: one `.md`/`.txt` file or one folder, opened in the default browser with no saved page beside the source. Takes one path and nothing else; combining it with `--target`, `--kicker`, more than one path or an unknown flag, or giving no path, exits 2. |
| `PATH...` | One or more files or folders. Mutually exclusive with `--target`; combining them exits 1. View mode takes exactly one path, given with `--view` or on its own when `1.txt` is beside the executable; combining it with `--target` or `--kicker` exits 2. |

```sh
# every .md and .txt in the current folder (normal mode)
foton-md-html-converter-x64

# one file, HTML beside it
foton-md-html-converter-x64 --target C:\docs\notes.md

# one folder with a kicker
foton-md-html-converter-x64 --target C:\docs --kicker "Product Docs"

# mixed files and folders, as produced by a drop
foton-md-html-converter-x64 "C:\docs\notes.md" "C:\docs\archive" "C:\misc\readme.txt"
```

In normal mode a source keeps its name and gets a `.html` beside it: `notes.md` becomes `notes.html`. A `#` heading that is the first non-empty line (after any front matter) becomes the page title and is removed from the body, so it appears once. A document without a leading heading gets no injected heading; the tab uses the file stem, except six hard-coded file names that carry their own titles. A `lede:` line in YAML front matter becomes the italic line under the kicker, and `--kicker` adds the label above it.

The Windows builds open no console and print nothing in any mode. The Linux and macOS builds print the folder, one line per converted file and an error line per failure in normal mode, and error lines only in view mode. Normal mode returns 0 when every input converted, 1 when any conversion failed and 2 on an argument error.

View mode is the other mode: pass one path with `--view <path>`, or rely on `1.txt` beside the exe / a view-mode exe copy / a `--view` shortcut. Its activation, examples, folder cap, temporary files, sweep and exit codes are in [View mode](#view-mode) above.

## Markdown

| Syntax | Result |
|---|---|
| `#` to `######`, or `===` / `---` underlines | Heading with a GitHub-style slug `id`, so `#anchor` links resolve; closing `#` markers are stripped; `##` gets an automatic section number |
| `**bold**`, `*italic*`, `***both***`, `__bold__`, `_italic_`, `___both___` | `<strong>`, `<em>`, combined; underscore emphasis respects word boundaries, so snake_case stays literal |
| `~~strike~~`, `~strike~` | `<del>` |
| `` `code` ``, ```` ``code with ` tick`` ```` | Inline `<code>`; longer backtick runs wrap code that contains backticks |
| Fenced block (```` ``` ```` or `~~~`), optional language tag; or a 4-space indented block | Escaped code in `<pre><code>`, first language word kept as an escaped class; closing fences match the opening character and are at least as long |
| `[text](url)`, `[text](url "title")` | Link; one level of balanced parentheses in URLs works; titles in double or single quotes; `javascript:`, `data:` and `vbscript:` URLs render as plain text; code spans and formatting work inside the label |
| `![alt](url)`, `[![alt](img)](target)` | Image, scaled to the content width; linked images wrap the image in the link; scriptable image URLs render as alt text |
| `<https://example.com>`, `<user@example.com>` | Autolinks |
| `\*`, `\_`, `` \` `` and other `\` + punctuation | Escaped punctuation renders literally |
| `&amp;`, `&mdash;`, `&#169;` and other common named or numeric character references | Decoded in prose; code spans keep them literal |
| `\| ... \|`, with or without outer pipes | Table; alignment markers (`:---`, `:---:`, `---:`) set `align`; escaped `\|` stays in its cell; a leading separator row is skipped and the next row is the header, later separator rows are dropped |
| `- item`, `* item`, `+ item`, `1. item`, `1) item` | Unordered or ordered list; the first number sets `<ol start>`; indented items nest inside the parent item, and headings, paragraphs, code blocks and tables indented under an item render inside its `<li>`; blank lines between items keep one list |
| `- [ ] item`, `- [x] item` | Task list checkbox |
| `> text` | Callout box |
| `---`, `***`, `___` | Horizontal rule, consumed |
| `--- ... ---` at the start | YAML front matter (at least one `key:` line), skipped; `lede:` becomes the lede; a leading BOM is ignored and CRLF input behaves like LF |

## Files

| Path | Purpose |
|---|---|
| `src/main.rs` | Command line, input modes, exit codes |
| `src/lib.rs` | Module tree and the per-platform output macros |
| `src/parser/` | Block parser and inline formatting |
| `src/html/` | Page assembly and toolbar markup |
| `src/css/`, `src/js/` | Embedded page styles and scripts |
| `src/io/` | Folder scan and per-file conversion |
| `src/view/` | View mode: temporary view files, browser launch, cleanup and sweep |
| `src/build.rs` | Windows version resource and icon |
| `src/assets/fonts/` | Embedded Geist and Geist Mono WOFF2 files and OFL.txt |
| `fonts/` | Geist source archives, license copies, font sheets and notes |
| `installer/` | Inno Setup script and the per-user setup builder |
| `docs/` | Specsheet, manuals, demo, index, about and screenshots |
| `.github/workflows/build.yml` | Format, lint, test, five builds and both installers |

## Check

Run from the `src` directory:

```sh
cd src
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The suite covers the parser, escaping, page assembly, toolbar controls, the back button, the theme and typography query, embedded fonts, folder scan and view mode (naming, sweep, cleanup, launching and the CLI rules). CI runs the checks, builds the five targets, and builds both Windows installers; every artifact is kept for seven days.

## Limits

- Output is beside the source in normal mode. View mode writes temporary `foton-view-*.html` files in the executable folder (or the OS temp folder) and deletes them after the browser view, so a view file sits beside the source only when the executable itself does. There is no output directory.
- View mode takes one path per run, opens at most 10 tabs from a folder, and keeps the converter process alive for about 20 seconds after the last page opens before deleting its temporary files.
- One folder level is scanned; subfolders are ignored.
- A top-level paragraph is one source line. Hard-wrapped top-level text becomes a series of paragraphs; wrapped lines inside a list item stay one paragraph.
- Reference links, footnotes, bare-URL autolinking and raw HTML pass-through are outside the parser; raw HTML is escaped.
- Only common named character references and numeric references decode; other named references stay literal.
- Fenced blocks render as escaped code; there is no diagram rendering.
- Settings are per view: font, brightness and saturation reset on reload, while mode, both theme names, boldness and size travel in the address and local links; invalid query values are ignored. The page stores nothing.
- Prebuilt files cover Windows x86_64 and ARM64, Linux x86_64 and ARM64, and macOS Apple Silicon. There is no macOS Intel or 32-bit build.
- The macOS binary is ad-hoc signed and not notarized, so Gatekeeper asks for approval on first launch.
- A Windows shell does not wait for a GUI program. Scripts start the exe with `Start-Process -Wait` or `start /wait` before reading the exit code.

## License

MIT. See [LICENSE](LICENSE). Generated pages embed Geist and Geist Mono (Copyright 2026 The Geist Project Authors, SIL Open Font License 1.1) and carry a concise notice; the license texts ship in `fonts/geist/OFL.txt` and `fonts/geist-mono/OFL.txt`.
