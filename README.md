### *[Open the foton markdown converter index page](https://chezhenkie.github.io/foton-md-html-converter/)*

<a href="https://chezhenkie.github.io/foton-md-html-converter/"><img src="docs/readme-hero.png" alt="Field Notes page split diagonally between the vercel light theme and the harbor dark theme"></a>

# foton markdown converter

`foton-md-html-converter` turns Markdown and plain text files into styled HTML pages. A page is one file: its CSS, scripts, toolbar and themes are inline, so it opens from a folder, a share or a USB drive and makes no network requests. The converter is a native binary; there is no runtime, package manager or configuration file. `print friendly` turns any page into a white sheet with black text and rules, and the printout leaves the toolbar out.

- Input: dropped files and folders, one `--target` path, or the current folder.
- Output: `<name>.html` beside the source. An existing page is replaced; the source is never modified.
- Page: nine themes, light and dark modes, print colors, a serif/sans switch, a back button, brightness and saturation.
- Markdown: headings, emphasis, inline code, links, tables, lists, callouts and fenced blocks.
- Platforms: Windows x86_64 and ARM64, Linux x86_64 and ARM64, macOS Apple Silicon. The Windows builds are silent GUI programs.

## Themes

Nine themes ship. Five are dark and four are light; dark opens on harbor and light on vercel. The page follows the OS `prefers-color-scheme` until the reader picks a mode or theme.

- Dark: harbor, github, solarized, oledblack, ayu.
- Light: vercel, tokyonight, cursor, orng.

The same Field Notes page in four states:

<img src="docs/readme-vercel.png" width="400" alt="Field Notes in the vercel light theme"> <img src="docs/readme-github.png" width="400" alt="Field Notes in the github dark theme"><br>
<img src="docs/readme-ayu.png" width="400" alt="Field Notes in the ayu dark theme"> <img src="docs/readme-print.png" width="400" alt="Field Notes in the print friendly palette">

`docs/demo.html` is the page in these images. Open it in a browser to try the toolbar and the theme menus. The GitHub Pages index at [chezhenkie.github.io/foton-md-html-converter](https://chezhenkie.github.io/foton-md-html-converter/) lists the sample pages and project docs.

## Shared theme names

The [simpleflow diagram skill](https://github.com/chezhenkie/simpleflow-diagram-skill) is a separate program with the same nine theme names. The names are shared for interoperability: a link carries the mode and both names, and each page resolves them through its own table, so a theme picked in one tool opens in the other. The six values behind a name are tuned and applied for the page itself, and the two toolbars differ: the converter has a serif switch and sets running text, while a diagram page has no font control and carries cards and captions. The two tables stay apart; they are never copied into each other or aligned value by value. One index can list diagram pages and converted markdown pages together.

## Toolbar

The bar is fixed to the top of every page. `go back` sits at the left, follows browser history and greys out when the tab has no earlier page. `print friendly` switches the page to the print palette. The mode switch picks light or dark. The font switch sets serif or sans for body text and headings; code stays monospace and tables stay UI sans. The two theme menus list five dark and four light names, and each mode keeps its own pick. Brightness and saturation have seven steps each and shift the current palette only. At 780 px or narrower the bar wraps to two rows.

<img src="docs/readme-bar-light.png" width="800" alt="Toolbar in light mode">
<img src="docs/readme-bar-dark.png" width="800" alt="Toolbar in dark mode">

The dark theme menu marks the current name on the accent fill and tints the row under the pointer:

<img src="docs/readme-menu-dark.png" width="600" alt="Dark theme menu open on harbor, with github under the pointer">

Brightness at +2 and saturation at -1:

<img src="docs/readme-sliders.png" width="360" alt="Brightness at 2 and saturation at -1">

Nothing is stored. A mode or theme pick rewrites the current history entry, so Back and a reload keep the choice. Every local `.html` link carries the mode and both theme names plus a `via` marker; font, sliders and print reset on load. A page opened without a query follows the OS mode. A URL query `?mode=dark&dark=harbor&light=orng` opens a page in that state.

### Print

`print friendly` replaces the current theme with a fixed print palette: white paper, black text and rules. The control stays on screen; a real print uses the same palette and leaves the toolbar out.

<img src="docs/readme-bar-print.png" width="800" alt="Toolbar with print friendly switched on">

## Install

Download the binary from the [latest release](https://github.com/chezhenkie/foton-md-html-converter/releases/latest). Copy it anywhere; there is nothing else to install.

| Platform | File | Notes |
|---|---|---|
| Windows x86_64 | `foton-md-html-converter-x64.exe` | GUI subsystem, no console window |
| Windows ARM64 | `foton-md-html-converter-arm64.exe` | native ARM64, same GUI behavior |
| Linux x86_64 | `foton-md-html-converter-linux-x64` | static musl, no glibc dependency |
| Linux ARM64 | `foton-md-html-converter-linux-arm64` | static musl ARM64 |
| macOS Apple Silicon | `foton-md-html-converter-macos-arm64` | ad-hoc signed, not notarized |

The Windows setup executables install per-user, without an admin prompt, to `%LOCALAPPDATA%\Programs\foton-md-html-converter`. The folder holds the binary, `LICENSE`, `README.md`, an illustrated `about.html` page with its pictures under `docs\`, and an uninstaller; the Start Menu gets the converter, the about page and the uninstaller, and the setup optionally adds the folder to the user PATH. `foton-md-html-converter-windows-x64-setup.exe` and `foton-md-html-converter-windows-aarch64-setup.exe` share one AppId, so a change of architecture upgrades in place. For a silent install run the setup with `/VERYSILENT`; add `/TASKS=` to skip the PATH entry.

On Linux, mark the downloaded file executable:

```sh
chmod +x foton-md-html-converter-linux-x64 foton-md-html-converter-linux-arm64
```

The macOS binary is ad-hoc signed and not notarized. On first launch, right-click the file and choose Open, or remove the quarantine flag:

```sh
xattr -d com.apple.quarantine foton-md-html-converter-macos-arm64
```

Building from source needs Rust 1.98.0. Add the target with `rustup target add <target>`; the pinned local targets are in `rust-toolchain.toml`. Run cargo from `src`:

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
| Drop files or folders onto the exe | every dropped item, in order |
| Double-click the exe | the current folder, which Explorer sets to the folder holding the exe |
| `--target <path>` | one `.md` or `.txt` file, or one folder |
| `PATH...` | bare paths, the same input a drop produces |

A folder is scanned one level deep for `.md` and `.txt`, case-insensitive. A dropped item that is missing, has another extension or is an empty folder counts as a failure; the remaining items still convert.

```text
foton-md-html-converter-x64 [--target <path>] [--kicker <text>] [PATH...]
```

| Argument | Meaning |
|---|---|
| `--target <path>` | One `.md`/`.txt` file or one folder. A bad target exits 1 before anything is converted. |
| `--kicker <text>` | Label above the document body, for example `--kicker "Product Docs"`. Omitted when empty. A drop cannot pass it. |
| `PATH...` | One or more files or folders. Mutually exclusive with `--target`; combining them exits 1. |

```sh
# every .md and .txt in the current folder
foton-md-html-converter-x64

# one file, HTML beside it
foton-md-html-converter-x64 --target C:\docs\notes.md

# one folder with a kicker
foton-md-html-converter-x64 --target C:\docs --kicker "Product Docs"

# mixed files and folders, as produced by a drop
foton-md-html-converter-x64 "C:\docs\notes.md" "C:\docs\archive" "C:\misc\readme.txt"
```

A source keeps its name and gets a `.html` beside it: `notes.md` becomes `notes.html`. The first `#` heading becomes the page title and is removed from the body, so it appears once. A document without a leading heading gets no injected heading; the tab uses the file name. A `lede:` line in YAML front matter becomes the italic line under the kicker, and `--kicker` adds the label above it.

The Windows builds open no console and print nothing. The Linux and macOS builds print the folder, one line per converted file and an error line per failure. All return 0 when every input converted and 1 when any failed.

## Markdown

| Syntax | Result |
|---|---|
| `#` to `######` | Heading with a GitHub-style slug `id`, so `#anchor` links resolve; `##` gets an automatic section number |
| `**bold**`, `*italic*`, `***both***` | `<strong>`, `<em>`, combined |
| `` `code` `` | Inline `<code>` |
| Fenced block, optional language tag | Escaped code in `<pre><code>`, language kept as a class |
| `[text](url)` | Link |
| `\| ... \|` | Table; the first row is the header, a separator row is dropped |
| `- item`, `* item`, `1. item` | Unordered or ordered list; indented items nest inside the parent item |
| `> text` | Callout box |
| `---`, `***`, `___` | Horizontal rule, consumed |
| `--- ... ---` at the start | YAML front matter, skipped; `lede:` becomes the lede |

## Files

| Path | Purpose |
|---|---|
| `src/main.rs` | Command line, input modes, exit codes |
| `src/lib.rs` | Module tree and the per-platform output macros |
| `src/parser/` | Block parser and inline formatting |
| `src/html/` | Page assembly and toolbar markup |
| `src/css/`, `src/js/` | Embedded page styles and scripts |
| `src/io/` | Folder scan and per-file conversion |
| `src/build.rs` | Windows version resource and icon |
| `installer/` | Inno Setup script and the per-user setup builder |
| `docs/` | Specsheet, manuals, benchmark and demo |
| `.github/workflows/build.yml` | Format, lint, test and both builds |

## Check

Run from the `src` directory:

```sh
cd src
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The suite has 55 tests covering the parser, escaping, page assembly, toolbar controls, the back button, the theme query and folder scan. CI runs the checks, builds the five targets, and builds both Windows installers; every artifact is kept for seven days.

## Limits

- Output is always beside the source. There is no output directory.
- One folder level is scanned; subfolders are ignored.
- A paragraph is one source line. Hard-wrapped text becomes a series of paragraphs.
- Images, reference links, footnotes and underscore emphasis are outside the parser.
- Fenced blocks render as escaped code; there is no diagram rendering.
- Settings are per view and reset on reload, except the mode and both theme names: a user change keeps them in the current history entry, and a query carries them to linked pages. Font, sliders and print reset. The page stores nothing.
- Prebuilt files cover Windows x86_64 and ARM64, Linux x86_64 and ARM64, and macOS Apple Silicon. There is no macOS Intel or 32-bit build.
- The macOS binary is ad-hoc signed and not notarized, so Gatekeeper asks for approval on first launch.
- A Windows shell does not wait for a GUI program. Scripts start the exe with `Start-Process -Wait` or `start /wait` before reading the exit code.

## License

MIT. See [LICENSE](LICENSE).
