# Changelog

All notable changes to this project are documented in this file. The format follows Keep a Changelog and the project uses semantic versioning.

## [1.11.0]

### Added

- View mode: `--view <path>` opens one converted `.md`/`.txt` file or one
  folder in the OS default browser (shell open on Windows, `xdg-open` on Linux,
  `open` on macOS) without saving the page beside the source; the temporary
  view file goes in the executable folder, or the OS temp folder when that
  cannot be written. A plain `1.txt` next to the executable turns view mode on
  by default; its content is never read, and it is the only config-like file
  (no settings, config or state files).
- View files are written as `foton-view-<stem>-<pid>-<n>.html` in the
  executable folder, or the OS temp folder when the executable folder cannot
  be written, with the source stem sanitized to ASCII letters, digits, `-` and
  `_` (40 characters max, `note` when empty). The converter process stays
  alive for about 20 seconds after the last page opens, then deletes the view
  files it wrote; files whose open failed are deleted at once, a moved or
  deleted view file is left alone, and cleanup never changes the exit code.
- Leftover `foton-view-*.html` regular files older than 60 seconds in the
  executable folder and OS temp folder are swept on every conversion run,
  normal or view, one folder level deep and best-effort; fresh files and files
  with other names stay.
- View mode rules: one positional path only, so `--view` with `--target`,
  `--kicker`, extra paths, no path or unknown flags exits 2, and `1.txt` with
  no arguments is the same usage error with no current-folder fallback. A
  folder opens pages in sorted order, one open per file, capped at 10 tabs per
  run; files past the cap are not converted and the run exits 1. Exit 0 when
  every input converts and opens, 1 on any conversion or open failure, an
  unusable path (missing, not `.md`/`.txt`, empty or unreadable folder) or the
  cap, 2 on a usage error. Dropping onto a view-mode executable copy (with
  `1.txt` beside it) or a shortcut carrying `--view` uses view mode.

## [1.10.3]

### Added

- Inline parsing: underscore emphasis and strong (`_em_`, `__strong__`) with
  word boundaries, strikethrough (`~~x~~`, `~x~`), backslash escapes,
  common named and numeric character references decoded in prose,
  multi-backtick code spans, formatting and links wrapping code spans, images
  and linked images, angle autolinks, link titles, and one level of balanced
  parentheses in URLs.
- Headings: setext headings (`===` and `---` underlines) are supported.
- Code blocks: tilde fences, the first word of the info string as the language
  class, and 4-space indented blocks.
- Lists: `+` bullets, `1)` ordered markers, `<ol start>` from the first number,
  `- [ ]` / `- [x]` task checkboxes.
- Tables: alignment markers set `align`, escaped `\|` stays in its cell, and
  outer pipes are optional.

### Fixed

- List items with block content: a heading on the marker line (`- #### Title`),
  paragraphs, fenced code and nested lists indented under an item render inside
  the `<li>` instead of printing the markers raw or splitting the list; blank
  lines between items keep one list, wrapped lines inside an item form one
  paragraph, and indented nested lists no longer drop later items.
- Headings: closing ATX `#` markers are stripped from text and slug; explicit
  anchor attributes inside inline code are ignored, and slugs strip underscore
  emphasis and follow multi-backtick code spans.
- Inline formatting: angle autolinks never rewrite generated link or image
  attributes and stay literal inside a link label; private-use characters and
  character references no longer collide with internal placeholders; long
  lines no longer hit quadratic underscore or plain-text scans.
- Code blocks: closing fences match the opening character and must be at least
  as long as the opening fence; CRLF fenced code keeps no carriage returns.
- Lists: marker changes start a new list and lazy continuation lines stay in
  the item; escaped brackets and character references no longer become task
  checkboxes.
- Tables: `\\|` keeps the escaped backslash before the cell delimiter.
- Blockquotes: consecutive `>` lines form one callout, with blank `>` lines
  separating paragraphs.
- Front matter: every line between the fences must be YAML-shaped with at least
  one `key:` line, so a leading `---` around `https://...` or prose is a
  horizontal rule instead of swallowing the content.
- Lists: nested list parsing and rendering no longer scale cubically or recurse
  by nesting depth, so deeply nested lists stay fast.
- Inline formatting: emphasis and strikethrough markers in link and image URLs,
  titles and alt text stay literal instead of rendering markup into
  attributes.
- Inline formatting: angle autolinks containing `*` or `~` stay links, with
  emphasis characters protected before emphasis and scriptable schemes still
  refused.
- Headings: plain-text extraction and heading slugs match rendered inline
  output for empty-label links and reference-style link forms.

## [1.10.2]

### Fixed

- Theme foldout hover and focus in light mode: unchecked rows now use the accent
  tint with page ink in both modes instead of grey line fill with grey text
  (contrast rises from roughly 4.5-4.9:1 to 9.7-13.1:1 across the light themes).
- Forced-dark opt-out: pages carry a `darkreader-lock` meta and narrow the
  `color-scheme` meta to `only light` or `only dark` for the selected mode (the
  theme CSS declares the same values), so Dark Reader in its default Dynamic
  mode and Chromium Auto Dark Theme leave generated pages to their own themes.

## [1.10.1]

### Fixed

- Fenced code blocks: the language tag is escaped, so a crafted fence line can no
  longer break out of the class attribute and inject markup into the page.
- Links with `javascript:`, `data:` or `vbscript:` URLs render as plain text (the
  link text is kept); http, https, mailto, relative and anchor links are unchanged.
- Files saved with CRLF line endings keep their front matter: the title and lede
  are found exactly as in LF files instead of falling back to the file stem.
- Theme names from a URL query are checked as own properties, so names like
  `constructor` or `__proto__` are ignored instead of breaking the toolbar.
- Folder conversion continues past a file that fails to convert and exits 1 at
  the end, matching drag-and-drop mode.
- An empty `--kicker ""` no longer emits an empty kicker element, and three dead
  CSS rules are removed.
- The Windows uninstaller now also deletes its own PATH marker registry key, not
  only the value inside it.

### Changed

- Binary FileVersion and ProductVersion are read from the crate version at build
  time instead of a second hand-kept copy.
- Documentation corrections: the x64 setup filename, exit codes (0 success, 1
  conversion failure, 2 argument error), print padding inside the 12mm margin,
  and table header rows after a leading separator row.

## [1.10.0]

### Added

- Embedded Geist and Geist Mono normal WOFF2 fonts inside every page, with
  a concise SIL Open Font License 1.1 notice; OS serif stacks still set the
  serif switch and italic accents.
- One theme foldout carrying `print friendly` (the fifth light name), the five
  dark names and the other four light names, with a moon icon on harbor and a
  sun icon on vercel.
- An adjust foldout with saturation, boldness (200 to 700) and size (12.25 to
  20) sliders; boldness sets body and heading weight while h3, strong and th
  stay 200 heavier, and size scales content type without touching the toolbar.
- Boldness and size travel in the URL query (`bold`, `size`) and in local
  `.html` links, so bookmarks and reloads keep them; invalid values are
  ignored.
- `print` joins the light themes as a normal tenth theme, selected by the
  `print friendly` row and carried in the query like any other theme name.

### Changed

- Toolbar: no divider bars; buttons are 21px high at 11px/600, fold buttons
  are 74px minimum, menus and panels open 23px below the top edge, and all
  range thumbs are 16px. Brightness stands alone in the bar.
- At 780px and below the bar wraps to two rows with labels hidden, and the
  theme menu and adjust panel open fixed 62px from the top inside the viewport.
- Header top accent rule is 3px.
- The old print state is gone: no `data-print` attribute, no print tokens or
  preview branch in the theme engine, and no forced print palette. Printing
  any theme hides the toolbar, resets the wrap padding inside a 12mm page
  margin and keeps colors and
  typography as selected.

## [1.9.3]

### Fixed

- The Windows installers now include the README pictures under `docs\` and an illustrated `about.html` overview page in the install folder, with an About Start Menu entry, so the installed README no longer has broken images.

## [1.9.2]

### Fixed

- Table cell text, including emphasis inside a table, stays sans-serif in both font positions instead of turning serif when the serif font switch is on. Code stays monospace.

## [1.9.1]

### Fixed

- Headings carry GitHub-style slug ids, so table-of-contents and other in-page
  `href="#..."` links resolve. Repeated headings get `-1`, `-2` suffixes, and
  headings keep 36px of scroll margin so a jump target clears the toolbar.
- Indented list items render as nested lists inside their parent item instead
  of as flat siblings.

## [1.9.0]

### Added

- Native Windows ARM64 and Linux ARM64 builds, plus a macOS Apple Silicon build.
- Per-user Windows installers for x64 and ARM64: no admin prompt, Start Menu entry, optional PATH entry and an uninstaller registered in Settings.

### Changed

- CI builds the five binaries and both installers from a matrix of Linux, Windows and macOS runners.

## [1.8.0]

### Changed

- Dark mode opens on harbor, which is also the first name in the dark theme menu. Light mode still opens on vercel.

### Fixed

- Theme menu rows in dark mode no longer show grey text on the grey hover fill: a hovered row takes the accent at 20 percent over the page fill and page ink for the label. The checked row keeps its accent fill.

## [1.7.2]

### Changed

- The harbor card fill is teal, restoring the 1.7.0 palette.

## [1.7.1]

### Changed

- The harbor card fill returns to the document palette. Theme names are shared with the simpleflow diagram skill; palette values are not.

## [1.7.0]

### Changed

- The harbor theme card fill is teal instead of neutral grey, so the card sits in the navy and teal palette.
- The README states that the nine theme names are shared with the simpleflow diagram skill, so a theme chosen in either tool carries into the other through a link.
- The crate root moved into `src/`: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and `.cargo/config.toml` sit beside the sources, and cargo commands run from `src`. CI uses `src` as its working directory.

## [1.6.0]

### Added

- A back button at the far left of the toolbar, greyed out when the tab has no earlier page.

### Changed

- Table rows share one background: the zebra striping on the page fill is gone, so a table reads as one card surface.

### Fixed

- Browser Back and a reload keep the user's mode and both theme names: a user change rewrites the current history entry instead of leaving the URL without a query.
- The back button greys out on a local page with no earlier entry in Firefox, where each `file://` page is a separate origin for the Navigation API. Local links carry a `via` marker so a page opened from another page stays active.

## [1.5.0]

### Added

- URL theme state: a `?mode=dark|light&dark=<name>&light=<name>` query opens the page in that mode and theme, suppresses OS following, and is carried into every local `.html` link. The names travel, not the colors; each page resolves them through its own table.
- Ten demo screenshots in `docs/`, one per theme and one of the print state, captured from the current page.
- Both release binaries sit in `dist/`.

### Changed

- Rust code and build inputs live under `src/`: `src/build.rs`, `src/icon.ico`, and `src/target` for build output through `[build] target-dir`. The README, expanded manual and CI artifact paths follow.

### Fixed

- The repository About text and the release notes described three palettes and named the wrong build commit; they now name the nine themes and 53dbc66.

## [1.4.0]

First GitHub release.

### Added

- Nine six-value themes, five dark (github, harbor, solarized, oledblack, ayu) and four light (vercel, tokyonight, cursor, orng), in two keyboard-navigable menus.
- A sans/serif font switch for body and headings.
- A print state that aliases a fixed white palette on screen and in the print stylesheet.
- Brightness and saturation sliders, seven steps each, applied to the theme colours.
- The first `#` heading in a document titles the page and becomes the header, and is removed from the body; the file name stays the tab fallback.
- The page follows the OS colour preference on load until a manual mode or theme pick.

### Changed

- The toolbar is rebuilt from the simple-diagram template with a font switch added, replacing the three palettes.
- Light themes share one near-white paper; the accent, the card tint and the serif italic lede carry the theme.
- Tables, table headers, callouts and code blocks use the card surface, with zebra rows on the page fill.
