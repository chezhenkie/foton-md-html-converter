# foton-md-html-converter - User Manual

This little tool turns Markdown (`.md`) and plain text (`.txt`) files into
finished HTML pages. Each page is a single self-contained file: the styling,
the color themes, and the toolbar are all inside it. No settings files and no
internet connection are needed; the Windows setup is optional. The generated
page always appears in the same folder as the source file, right next to it.

## Drag and drop (easiest way)

Select one or more `.md` / `.txt` files, or entire folders, in File Explorer
and drop them onto the converter executable.

- Every dropped file gets its own HTML page beside it.
- A dropped folder converts every `.md` / `.txt` file inside it (that folder
  only, no subfolders).
- A bad item (wrong file type, missing file, empty folder) is skipped; the
  rest still convert. On Windows no window or text appears; on Linux and
  macOS errors are printed to the terminal.
- The drag-and-drop mode cannot pass a kicker label; use the command line if
  you want one.

## Double-click

Double-clicking the exe converts every `.md` and `.txt` file sitting in the
same folder as the exe. Handy for keeping the exe in your documents folder
and dropping fresh notes next to it.

## Command line

The Windows builds are windowless GUI programs: they open no console and print
nothing in any mode. The Linux and macOS builds are normal terminal tools and
print progress and error lines. All set an exit code scripts can read: 0 when
everything converted, 1 when anything failed.

    foton-md-html-converter-x64 [--target <path>] [--kicker <text>] [PATH...]

| Argument | What it does |
|---|---|
| `PATH...` | One or more files and/or folders to convert (same as drag-and-drop). |
| `--target <path>` | Convert one file or one folder. Cannot be combined with `PATH...`. |
| `--kicker <text>` | Small label shown above the document body, e.g. `--kicker "Product Docs"`. |

With no arguments at all, the current folder is converted. Examples:

    foton-md-html-converter-x64 --target C:\docs\notes.md
    foton-md-html-converter-x64 --target C:\docs --kicker "Manual"
    foton-md-html-converter-x64 "C:\a.md" "C:\b.txt" "C:\archive"

## The page it produces

Open the generated `.html` file in any browser. The document's first `#`
heading becomes the page title and is removed from the body, so it appears
once. The page has a fixed toolbar: `go back` at the far left, the other
controls at the top right, with no divider bars between controls.

- **Back** - returns to the page you came from; grey when this tab has no
  earlier page.
- **Mode toggle** - switches the page between light and dark. On load the
  page follows your system preference, unless the address carries a theme
  query such as `?mode=dark&dark=harbor&light=orng`.
- **Font toggle** - switches body and headings between serif and sans-serif.
  Every theme starts sans; code stays monospace and tables stay sans-serif;
  lede, emphasis and callouts are serif italic.
- **Theme menu** - the `theme` foldout lists `print friendly` at the top with
  its printer icon, then harbor (moon icon), github, solarized, oledblack,
  ayu, a divider, then vercel (sun icon), tokyonight, cursor and orng. Dark
  opens on harbor and light on vercel. Picking a name applies it and switches
  to that mode.
- **Print friendly** - switches the page to a white print palette; the
  toolbar stays on screen but is left out of a real print. Selecting a theme
  or the mode switch ends the print state.
- **Brightness slider** - standalone in the bar, seven steps from -3 to +3.
  It also shifts the on-screen print preview, but a real print uses the fixed
  unadjusted palette.
- **Adjust foldout** - groups saturation (`sat`, -3 to +3), boldness (`bold`,
  200 to 700) and size (12.25 to 20 px, 0.25 px steps). Boldness and size
  change content typography and still apply when printed; the font switch
  prints as well.

These choices are per page view and reset when you reload; the page stores
nothing on your computer. A mode or theme pick rewrites the current history
entry, so Back and a reload keep it. A theme query in the address survives a
reload and is copied into every local `.html` link, so pages opened from one
link stay in that mode and theme; font, sliders and print reset. The address
carries theme names only, plus a small link marker used by the back button:
each page uses its own palette values, so a project can retune its colors
without breaking the choice, as long as the nine names stay.

## Shared theme names

Pages from the [simpleflow diagram skill](https://github.com/chezhenkie/simpleflow-diagram-skill)
use the same nine theme names. A link between a diagram page and a converted
page carries the mode and both names; each page uses its own palette, so a
theme picked in one tool opens in the other. The two toolbars differ: the
converter has a serif switch and sets running text, while a diagram page has no
font control and carries cards and captions. The names stay the same; the six
values and the two toolbars stay separate.

## Good to know

- Input formats: `.md` and `.txt` only, and only in the folder you point at;
  subfolders are not scanned.
- Markdown support includes headings (numbered sections; every heading carries
  a slug id, so contents and other in-page links resolve), bold, italic, code,
  links, tables, lists (indented items nest inside their parent item), quotes,
  and fenced code blocks.
- Output never overwrites anything except the `.html` file with the same name
  as its source.
- Pages are independent. A file converted later joins an existing folder
  without touching the rest; link it from the index or from another page and
  that link carries the theme state. A page converted before the theme query
  existed ignores it and needs one reconversion.
