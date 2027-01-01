# foton-md-html-converter - User Manual

This little tool turns Markdown (`.md`) and plain text (`.txt`) files into
finished HTML pages. Each page is a single self-contained file: the styling,
the color themes, and the toolbar are all inside it. No settings files and no
internet connection are needed; the Windows setup is optional. By default the
generated page appears in the same folder as the source file, right next to
it; view mode opens the page in your default browser instead and saves no
page beside the source: the temporary view file goes in the executable folder
(or the OS temp folder when that cannot be written), so it sits beside the
source only when the executable itself does. A plain `1.txt` beside the
executable is the only config-like file; the converter checks only that a
plain `1.txt` file exists and never reads its content.

## Drag and drop (easiest way)

Select one or more `.md` / `.txt` files, or entire folders, in File Explorer
and drop them onto the converter executable.

- In normal mode, every dropped file gets its own HTML page beside it.
- A dropped folder converts every `.md` / `.txt` file inside it (that folder
  only, no subfolders).
- A bad item (wrong file type, missing file, empty folder) is skipped; the
  rest still convert. On Windows no window or text appears; on Linux and
  macOS errors are printed to the terminal.
- The drag-and-drop mode cannot pass a kicker label; use the command line if
  you want one.

Dropping one file or folder onto a copy of the exe that has a plain `1.txt`
beside it, or onto a shortcut that carries `--view`, uses view mode instead:
the page opens in your default browser and no saved page is left beside the source.
View mode takes one path at a time, so drop one file or folder per run.

## View-mode shortcut (Windows)

A shortcut that carries `--view` in its Target opens dropped files in view
mode:

1. Right-click `foton-md-html-converter-x64.exe` and choose Create shortcut
   (Windows 11: Show more options > Create shortcut), or Send to > Desktop
   (create shortcut).
2. Right-click the shortcut, choose Properties, and append ` --view` to the
   Target field after the quoted executable path, for example
   `"C:\path\to\foton-md-html-converter-x64.exe" --view`. Click OK.
3. Drop one `.md`/`.txt` file or one folder onto the shortcut. The page opens
   in the default browser and no saved page is left beside the source.

Double-clicking the shortcut with no path is a usage error (exit 2). To open
one fixed file or folder on double-click, add its quoted path after `--view`
in the Target field.

## Double-click

Double-clicking the exe converts every `.md` and `.txt` file in the current
folder, which Explorer sets to the folder holding the exe. Handy for keeping
the exe in your documents folder and dropping fresh notes next to it. With
`1.txt` beside the exe, double-clicking starts view mode with no path, which
is a usage error and exits 2 without converting anything.

## Command line

The Windows builds are windowless GUI programs: they open no console and print
nothing in any mode. The Linux and macOS builds are normal terminal tools and
print progress and error lines in normal mode, and error lines only in view
mode. All set an exit code scripts can read: 0 when
everything converted (and, in view mode, opened), 1 when a conversion or
browser open failed, a path is missing, not `.md`/`.txt` or an empty or
unreadable folder, or a folder was cut at the 10-tab view limit, and 2 on an
argument error.

    foton-md-html-converter-x64 [--target <path>] [--kicker <text>] [PATH...]
    foton-md-html-converter-x64 --view <path>

| Argument | What it does |
|---|---|
| `PATH...` | One or more files and/or folders to convert (same as drag-and-drop); in view mode, exactly one path. |
| `--target <path>` | Convert one file or one folder. Cannot be combined with `PATH...`. |
| `--kicker <text>` | Small label shown above the document body, e.g. `--kicker "Product Docs"`. Not accepted with `--view`. |
| `--view <path>` | View mode: convert one file or one folder and open each page in the default browser, without saving a page beside the source. Takes one path and nothing else. |

With no arguments at all (and no `1.txt` beside the exe), the current folder is
converted. Examples:

    foton-md-html-converter-x64 --target C:\docs\notes.md
    foton-md-html-converter-x64 --target C:\docs --kicker "Manual"
    foton-md-html-converter-x64 "C:\a.md" "C:\b.txt" "C:\archive"
    foton-md-html-converter-x64 --view C:\docs\notes.md
    foton-md-html-converter-x64 --view C:\docs

### View mode

View mode converts with the same page, toolbar and themes and opens each page
in the OS default browser (Windows shell open, `xdg-open` on Linux, `open` on
macOS). It saves no page beside the source: the temporary view file goes in
the executable folder, or the OS temp folder when that cannot be written, so
it sits beside the source only when the executable itself does.

- Activation: `--view <path>`, or a plain `1.txt` beside the executable (then
  one path is still passed, without `--view`), or a drop onto a view-mode copy
  of the executable or a shortcut carrying `--view`. `1.txt` works by presence
  only; its content is never read. It is the only config-like file, and there
  are no settings, config or state files.
- Arguments: exactly one path, a `.md`/`.txt` file or a folder. `--view` with
  `--target`, `--kicker`, more than one path, no path or an unknown flag exits
  2 and converts nothing. With `1.txt` beside the executable and no arguments,
  the same exit 2 applies instead of converting the current folder.
- Folder pages: a single file opens one tab. A folder converts and opens pages
  in sorted order, one browser open per file, capped at 10 tabs per run; files
  past the cap are not converted and the run exits 1.
- View files: written as `foton-view-<stem>-<pid>-<n>.html` in the executable
  folder, or in the OS temp folder when the executable folder cannot be
  written. The stem keeps ASCII letters and digits (case preserved), `-` and
  `_`; other characters become `-`, dashes collapse, ends are trimmed, the
  length caps at 40 characters and an empty result becomes `note`. Files are
  plain, not hidden.
- Lifetime: the converter process stays alive for about 20 seconds after the
  last page opens, then deletes the view files it wrote, retrying briefly if a
  file is locked and then leaving it for a later sweep. Files whose browser
  open failed are deleted at once; if nothing opened, nothing waits. Moving,
  renaming, dragging out or deleting a view file during the wait is fine: the
  converter treats its original path as already gone and never recreates,
  chases or reports it. Cleanup never changes the exit code.
- Sweep: every conversion run, normal or view, removes leftover
  `foton-view-*.html` regular files older than 60 seconds from the executable
  folder and the OS temp folder, in those folders only, skipping symlinks and
  folders. Fresh files and files with other names are never touched.
- Exit codes: 0 when every input converted and every browser open succeeded;
  1 when any conversion or open failed, the path is missing, not `.md`/`.txt`,
  an empty or unreadable folder, or a folder was cut at the 10-tab cap
  (remaining inputs are still processed); 2 on a usage error.

## The page it produces

Open the generated `.html` file in any browser. A `#` heading that is the
document's first non-empty line (after any front matter) becomes the page
title and is removed from the body, so it appears once. Without
one, the tab shows the file stem, except six hard-coded file names that
carry their own titles. The page has a fixed toolbar: `go back` at the far left, the other controls
packed at the top right, with no divider bars between controls.

- **Back** - returns to the page you came from; grey when this tab has no
  earlier page.
- **Mode toggle** - switches the page between light and dark. On load the
  page follows your system preference, unless the address carries a theme
  query such as `?mode=dark&dark=harbor&light=orng`.
- **Font toggle** - switches body and headings between serif and sans-serif.
  Every theme starts sans; code stays monospace and tables stay sans-serif;
  lede, emphasis and callouts are serif italic. Geist and Geist Mono are
  embedded in the page; the serif switch uses the OS serif stack.
- **Theme foldout** - the `theme` menu lists `print friendly` at the top with
  its printer icon, a divider, then harbor (moon icon), github, solarized,
  oledblack, ayu, a divider, then vercel (sun icon), tokyonight, cursor and
  orng. Dark opens on harbor and light on vercel. Picking a name applies it
  and switches to that mode. `print friendly` is the light theme `print`, a
  normal theme with white paper and black ink.
- **Brightness slider** - standalone in the bar, seven steps from -3 to +3.
  It shifts the current palette only.
- **Adjust foldout** - groups saturation (`sat`, -3 to +3), boldness (`bold`,
  200 to 700, step 10) and size (12.25 to 20, step 0.25). Boldness sets body
  and heading weight while `h3`, `strong` and table headers stay 200 heavier
  (capped at 900); size scales content type and leaves the toolbar fixed.

These choices are per view; the page stores nothing on your computer. A mode
or theme pick rewrites the current history entry, so Back and a reload keep
it. Boldness and size also travel in the address and in every local `.html`
link, so a reload or bookmark keeps them; invalid values are ignored.
Changing boldness or size rewrites the current entry without stopping the
page from following the OS mode until a mode or theme is picked. Font,
brightness and saturation reset on load. The address carries theme names
only, plus the bold and size numbers and a small link marker used by the back
button: each page uses its own palette values, so a project can retune its
colors without breaking the choice, as long as the nine shared names stay.

## Shared theme names

Pages from the [simpleflow diagram skill](https://github.com/chezhenkie/simpleflow-diagram-skill)
use the same nine theme names. A link between a diagram page and a converted
page carries the mode and both names; each page uses its own palette, so a
theme picked in one tool opens in the other. The converter adds a tenth light
theme, `print`, which stays local to the converter. The two toolbars differ:
the converter has a serif switch and sets running text, while a diagram page
has no font control and carries cards and captions. The names stay the same;
the six values and the two toolbars stay separate.

## Printing

Printing any theme hides the toolbar and resets the wrap padding inside a
12mm page margin; colors and
typography print as selected. To print a white sheet with black ink, pick
`print friendly`, which is the light theme `print`, like any other theme.

## Good to know

- Input formats: `.md` and `.txt` only, and only in the folder you point at;
  subfolders are not scanned.
- Markdown support includes headings (numbered sections; every heading carries
  a slug id, so contents and other in-page links resolve), bold, italic,
  strikethrough, code, links, images, autolinks, tables, lists (indented items
  nest inside their parent item and keep their indented headings, paragraphs
  and code inside the item; blank lines between items keep one list), quotes,
  task checkboxes, backslash escapes, common named and numeric character references, and fenced or
  4-space indented code blocks (the fence language is escaped; `javascript:`, `data:` and `vbscript:` links render as plain text).
- In normal mode, output never overwrites anything except the `.html` file
  with the same name as its source. View mode writes fresh temporary view
  files and never overwrites an existing file.
- View mode takes one path per run, opens at most 10 tabs from a folder, and
  keeps the converter process alive for about 20 seconds after the last page
  opens before deleting its view files; files left by a killed run are removed
  by a later run's sweep once they are older than 60 seconds.
- Pages are independent. A file converted later joins an existing folder
  without touching the rest; link it from the index or from another page and
  that link carries the theme state plus boldness and size. A page converted
  before the theme query existed ignores it and needs one reconversion.
