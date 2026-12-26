# HTML Style CSS Specsheet

Ten themes (nine shared names plus print), one compact toolbar, embedded Geist and Geist Mono with OS serif stacks, a font switch, brightness and adjust controls.
Toolbar: back at the far left, the other controls right-aligned, fixed 24px, wrapping at 780px and below.

---

## 1. Themes

A theme is a name, a mode and six values: page background, card fill, ink, muted text, line and accent. Five themes are dark and five are light. Dark opens on `harbor`, light on `vercel`, and the page follows the OS `prefers-color-scheme` until the reader picks a mode or theme or a valid mode/theme query opens the page.
`print friendly` is the light theme `print`, a normal theme with white paper and black ink; selecting it works like any other name.

| Theme | Mode | `bg` | `card` | `ink` | `muted` | `line` | `accent` |
|---|---|---|---|---|---|---|---|
| harbor | dark | `#0C192E` | `#143231` | `#C9C9C9` | `#999999` | `#737373` | `#4FD1C5` |
| github | dark | `#0D1117` | `#010409` | `#C9D1D9` | `#8B949E` | `#6E7681` | `#3B82F6` |
| solarized | dark | `#002B36` | `#073642` | `#9DB0B0` | `#8FA5AA` | `#93A1A1` | `#D96F3C` |
| oledblack | dark | `#000000` | `#1A1A1A` | `#EDEDED` | `#A8A8A8` | `#6E6E6E` | `#D4D4D4` |
| ayu | dark | `#0B0E14` | `#0F131A` | `#BFBDB6` | `#59C2FF` | `#6C7380` | `#E6B450` |
| vercel | light | `#F3F3F1` | `#FFFFFF` | `#20242A` | `#4E545C` | `#C9CCD1` | `#9A6400` |
| tokyonight | light | `#F3F3F1` | `#F0F4FC` | `#232A3D` | `#4B5468` | `#C6CEDF` | `#2F5BB7` |
| cursor | light | `#F3F3F1` | `#F0F7F1` | `#212A24` | `#4C5850` | `#C5D2C7` | `#2A6350` |
| orng | light | `#F3F3F1` | `#FFF6EE` | `#2A2420` | `#5C4F46` | `#DBC8B9` | `#B4471E` |
| print | light | `#FFFFFF` | `#FFFFFF` | `#000000` | `#333333` | `#9A9A9A` | `#000000` |

The six values are the whole theme. No theme changes a size, a weight, a rule or a font.

```js
dark:  harbor, github, solarized, oledblack, ayu
light: vercel, tokyonight, cursor, orng, print
```

The nine names from harbor through orng are shared with the simpleflow diagram skill for interoperability.
`print` is a converter-only tenth light theme; a page that does not know the name ignores it and falls back to its default.
A link carries the mode and both names, plus boldness and size, and each page resolves them through its own table, so a theme picked in one tool opens in the other when the name is shared.
The six values behind a name are tuned for the page itself; the converter table and the diagram table stay apart and are never aligned value by value.
The toolbars differ too: this page has a serif switch and sets running text, while a diagram page has no font control and carries cards and captions.

A query of the form `?mode=dark|light&dark=<name>&light=<name>&bold=<weight>&size=<px>` opens the page in that state and is carried into every local `.html` link; names outside the tables and invalid bold or size values are ignored. The query carries names and typography numbers, not colors, so each page resolves the names through its own table.

---

## 2. Tokens

`ThemeEngine.apply` writes these custom properties on `:root` and the state attributes on `<html>`.

| Token | Source | Use |
|---|---|---|
| `--page-bg` | `bg` | page background; also the toolbar fill |
| `--page-ink` | `ink` | body text, headings, table header text |
| `--page-muted` | `muted` | kicker, callout text, table header labels |
| `--page-line` | `line` | hairlines, table, code and chip borders |
| `--card` | `card` | table surface, callouts, code blocks |
| `--accent` | `accent` | links, emphasis, section number, markers, header rule |
| `--pick-ink` | black or white | text on an accent fill; chosen by luminance of `accent` |
| `--tb-ink` | `muted` | toolbar text and icons |
| `--tb-line` | `line` | toolbar borders, separators, slider track |
| `--thumb` | mode | switch thumb fill: `#2E2E2E` dark, `#CBCBCB` light |
| `--thumb-line` | mode | switch thumb border: `#777777` dark, `#888888` light |
| `--mock-weight` | `bold` | body and heading weight; default `400`, range 200-700, step 10 |
| `--mock-weight-strong` | `bold + 200` | `h3`, `strong` and `th` weight; capped at 900; default `600` |
| `--mock-scale` | `size / 16` | content type scale; default `1`, size range 12.25-20, step 0.25 |

`--pick-ink` is `#000000` when the relative luminance of `accent` is above 0.179, otherwise `#FFFFFF`.

`html[data-theme="dark"]` mirrors the `harbor` values and `html[data-theme="light"]` the `vercel` values, so the first paint is already correct. The boot script also writes the three typography tokens from the query before first paint. There is no print state attribute and no print palette token; `print` is an ordinary light theme.

Forced-dark opt-out: the head carries `<meta name="color-scheme" content="light dark">` and
`<meta name="darkreader-lock" content="">`; the boot script and `ThemeEngine.apply` narrow the
color-scheme meta to `only light` or `only dark` for the selected mode, and the theme CSS
declares the same `only` values on `:root` and `html[data-theme="dark"]`, so Dark Reader in its
default Dynamic mode and Chromium Auto Dark Theme leave the page to its own themes. Dark
Reader Filter modes do not check the lock.

---

## 3. Theme Engine

`ThemeEngine.apply(state)` takes `{mode, dark, light, font, brightness, saturation, bold, size}`.

- Sets `data-theme`, `data-font`, `data-dark` and `data-light` on `<html>`.
- Adjusts the six theme values with brightness and saturation, then writes the theme tokens and the three typography tokens as inline properties on `:root`.
- `dark` and `light` are remembered separately; `mode` picks which one is applied. Unknown theme names fall back to `harbor` and `vercel`.
- `parseWeight(v)` accepts an integer from 200 to 700 in steps of 10, else null; `parseSize(v)` accepts a number from 12.25 to 20 in steps of 0.25, else null. `apply` uses 400 and 16 when a value is missing or invalid.

**Brightness:** 8 percent per step, range -3..+3. `factor = 1 + step * 0.08; v = clamp(round(v * factor), 0, 255)`

**Saturation:** 15 percent per step, range -3..+3, applied in HSL. `newS = clamp(s * (1 + step * 0.15), 0, 1)`

Brightness runs before saturation. The sliders change the applied values only; the chosen names are untouched, and a reload starts both at 0. The print theme is adjusted by the same formula as every other theme.

---

## 4. Toolbar

Fixed, 24px high, 28px inset, fill `var(--page-bg)`, no bottom divider, 7px gap, 10px UI font. The back button sits at the left inset and takes `margin-right:auto`; the other controls pack to the right. Order: back, mode switch, font switch, theme foldout, `.brk` break, standalone brightness slider, adjust foldout. There are no divider bars.

| Control | Type | Behavior |
|---|---|---|
| Back | Button, thin left arrow plus `go back` label | Follows `window.history.back()`. Enabled when the Navigation API reports a same-origin entry behind, or on a local file reached through a generated link (`via=1`) with `history.length > 1`, or - when the Navigation API boolean is absent - whenever `history.length > 1`. Grey at opacity .4 otherwise. |
| Mode | 44x20px switch | Light or dark. Moon left, sun right, 16px thumb travels 17px. `aria-checked` true in light. |
| Font | 44x20px switch | Serif or sans. ON is sans; `aria-checked` true in sans. I/line SVG icons. |
| Theme foldout | Button `theme` plus one menu | Opens the combined theme menu: `print friendly`, a separator, the five dark names with a moon icon on harbor, a separator, the remaining four light names with a sun icon on vercel. |
| Brightness | Range input, 48px track | -3..+3, step 1, 16px thumb, readout. Standalone in the bar. |
| Adjust foldout | Button `adjust` plus one panel | Saturation (sat), boldness (bold) and size sliders. |

### Buttons and menus

Buttons `.tb-btn` are 21px high, 11px/600, padding 0 8px, 1px border, radius 2px, gap 4px and vertically centred. Fold buttons are 74px minimum with a 6x4px solid caret (3px transparent side borders, 4px top border) 4px from the label. Back stays weight 300, letter-spacing .2px, its arrow dropped 1px. There are no `.tb-btn` hover or active rules; `:disabled` greys to opacity .4, and the shared 2px `--tb-ink` `:focus-visible` ring sits at 1px offset; `prefers-reduced-motion` stops the 250ms transitions.

Menus and panels open at `top: 23px` (0.5px below the 24px bar) on desktop, background `--page-bg`, 1px `--tb-line` border, radius 2px.

### Theme foldout

`#theme-btn` reads `theme`, title `Dark and light themes`, with `aria-expanded`, `aria-haspopup` and `aria-controls="theme-menu"`. `#theme-menu` has `role="menu"` and `aria-label="Theme"`.

- Row order: static `#print` row (`role="menuitemradio"`, `data-mode="light"`, `data-name="print"`, printer SVG in `.menu-ico` left plus `print friendly`), `.menu-sep` (`role="separator"`), five generated dark rows, `.menu-sep`, four generated light rows. The dark first row harbor carries the moon SVG icon and the light first row vercel carries the sun SVG icon; all other rows have an empty 13px `.menu-ico` gutter so labels align.
- Rows are 18px high, 11px, flex aligned centre, gap 6px, padding 0 8px. Separators are 1px `--tb-line` with 3px vertical margin. Generated rows carry `data-mode` and `data-name`, `role="menuitemradio"`; only the active mode's selected theme has `aria-checked="true"`. `print friendly` is selected like any other row: it calls `setTheme('light','print')`, sets `manual`, closes the menu and returns focus to `#theme-btn`.
- Opening focuses the checked `menuitemradio` row (fall back to the first row). ArrowUp and ArrowDown wrap, Home and End jump, skipping separator divs because navigation queries buttons. Escape closes and focuses `#theme-btn`; outside click closes; clicking the theme button toggles the menu and clicking the adjust button closes it.
- The checked row takes `--accent` fill and `--pick-ink` text. A hovered or focused unchecked row takes `color-mix(in srgb,var(--accent) 20%,var(--page-bg))` and `--page-ink` text in both modes.

### Adjust foldout

`#adjust-btn` reads `adjust`, title `Saturation, boldness and size`, with `aria-expanded`, `aria-haspopup` and `aria-controls="adjust-panel"`. `#adjust-panel` has `role="group"`, `aria-label="Saturation, boldness and size"`.

Panel desktop: width 366px, padding 10px 8px, gap 10px, `display:none` and `display:flex` when open, absolute top 23px right 0, background `--page-bg`, 1px `--tb-line` border, radius 2px, z-index 20; height measured 90px. Rows are flex, gap 6px, min-height 16px. Icons are 15x15; labels 11px/700 width 42px; inputs flex 1 1 auto width auto min-width 0; readouts flex none min-width 48px, 10px, right aligned, tabular numerals.

- `sat`: label for `#saturation`; range min -3 max 3 step 1 value 0, aria-label `Saturation`; readout `#saturation-value`; three-dot icon.
- `bold`: label for `#mock-weight`; range min 200 max 700 step 10 value 400, aria-label `Boldness, font weight from 200 to 700`; readout `<output class="v" id="mock-weight-val" for="mock-weight">400</output>`; filled bold B SVG path (`fill-rule="evenodd"`, `fill="currentColor"`).
- `size`: label for `#mock-size`; range min 12.25 max 20 step 0.25 value 16, aria-label `Base text size from 12.25 to 20 pixels`; readout `<output class="v" id="mock-size-val" for="mock-size">16.00</output>`; double-A SVG icon.

Input on bold or size writes `--mock-weight`, `--mock-weight-strong` and `--mock-scale` on `:root` and updates the readouts (integer for bold, `toFixed(2)` without a unit for size). Opening the adjust panel closes the theme menu; opening the theme menu closes the adjust panel. Outside click outside `#adjust-group` closes the panel; Escape closes it and focuses `#adjust-btn`.

### Typography behavior

Boldness sets body and heading weight through `--mock-weight`; `h3`, `strong` and `th` use `--mock-weight-strong` (`bold + 200`, capped at 900). Size sets `--mock-scale` to `size / 16` and scales content font sizes with `calc(px * var(--mock-scale))`: kicker 12, lede 18, h1 38, h2 26, h2 `.num` 14, h3 19, th 12.5, td 14.5, code and pre 13, mobile h1 28. Body text and callouts inherit the scaled body size; the toolbar keeps its own sizes.

Font switch: ON = `var(--font-ui)`, OFF = `var(--font-serif)`, and it drives body text and headings only. Every theme opens sans; a theme pick keeps the current font. Lede, `em` and callouts are serif italic in both positions. Code stays monospace; table headers, table cells and `em` inside a table stay UI sans in both positions.

A control is a native `<button>` or `<input>`, so Enter and Space work without handlers.

### URL state

Nothing is stored. `ThemeEngine.THEMES` validates mode, dark and light; `ThemeEngine.parseWeight` and `parseSize` validate bold and size. Theme names are checked as own properties, so prototype names such as `constructor` are ignored.
`readParams` returns the valid fields from the query and ignores invalid values; the query is valid when at least one field is accepted.
`pickQuery(state)` returns `?mode=...&dark=...&light=...&bold=...&size=...`.
`syncLinks` rewrites every local `.html` link with that query plus `&via=1`, keeping any hash and skipping `#`, `//`, scheme URLs and non-`.html` paths.
`syncUrl` rewrites the current history entry after a manual mode or theme pick and after any bold or size change (and keeps `via=1` if the entry already had it).
A change that stays within the default typography still writes the entry once the URL carries `bold` or `size`.
Bold and size changes do not set the manual flag and do not stop OS mode following; a mode or theme pick does, and a valid query on load suppresses OS following when it names a mode or theme.

The boot script sets `data-theme`, `data-font` and the three typography tokens before paint. Font, brightness and saturation reset on load. At 780px and below the bar wraps to two rows and the foldouts open below it.

### Mobile

At 780px and below: bar height auto with a 44px minimum, 3px/10px padding, 4px gap, wraps; `.tb-btn span` labels are hidden (fold button text stays); back margin-right 0; `.brk` is block with flex-basis 100% and height 0, pushing the brightness slider and adjust button to the second row. Measured bar height is 56px at 375px and 320px wide. Both `#theme-menu` and `#adjust-panel` are `position: fixed; top: 62px; right: 10px; left: auto`; the menu gets `min-width: 0`; the panel gets `width: min(366px, calc(100vw - 20px))`.

---

## 5. Print

`print friendly` is the print theme, the light theme `print`; there is no `data-print` attribute, no print palette token, no print branch in the theme engine and no forced print colors. Brightness and saturation adjust the print theme like any other theme.

`@media print` applies to every theme and is layout-only: `@page { margin: 12mm }`, `#tb { display: none }`, `.wrap { max-width: none !important; padding: 0 !important }`, and `break-inside: avoid` on header, tables, pre blocks, callouts, kicker, lede and rules. Palette, color scheme and typography are not overridden and `print-color-adjust` is not set, so colors and typography print as currently selected for all themes.

---

## 6. Fonts and OS Stacks

Two upright variable fonts are embedded in each page as base64 WOFF2 data URIs inside inline CSS: Geist normal (`Geist[wght].woff2`, 69,764 bytes) for `--font-ui` and Geist Mono normal (`GeistMono[wght].woff2`, 71,196 bytes) for `--font-mono`. Both use `font-weight: 100 900`, `font-style: normal` and `font-display: swap`. No italic faces are embedded; the serif faces come from the OS. The data URI base64 is wrapped at 600 characters with CSS string line continuations so every line stays under 700 columns. No webfont is fetched over the network.

Each page carries one concise notice after `</title>`:
`<!-- Geist and Geist Mono fonts: Copyright 2026 The Geist Project Authors (https://github.com/vercel/geist-font), SIL Open Font License 1.1 (https://openfontlicense.org). -->`
The license text stays in `fonts/geist/OFL.txt`, `fonts/geist-mono/OFL.txt` and `src/assets/fonts/OFL.txt`.

`data-os` is stamped on `<html>` by an inline `<head>` script. `--font-ui` and `--font-mono` are the same Geist stacks on every OS; only `--font-serif` varies:

| OS | `--font-serif` |
|---|---|
| **windows** | `Georgia, "Times New Roman", serif` |
| **mac** | `"New York", "Times New Roman", Times, serif` |
| **ios** | `"New York", Georgia, "Times New Roman", serif` |
| **android** | `"Noto Serif", serif` |
| **linux** | `"Liberation Serif", "Noto Serif", serif` |
| **unknown** | `Georgia, 'Times New Roman', serif` |

`--font-ui` is `"Geist", ui-sans-serif, system-ui, sans-serif`. `--font-mono` is `"Geist Mono", ui-monospace, SFMono-Regular, "Roboto Mono", Menlo, Consolas, monospace`. A missing face falls through the stack to the OS default.

---

## 7. Content

The document uses the six theme values and the typography tokens.

| Element | Rule |
|---|---|
| Body | UI font, weight `var(--mock-weight)`, size `calc(16px * var(--mock-scale))`, line-height 1.6 |
| Header rule | 3px `--accent` top border, 28px top padding |
| Kicker | UI font, `calc(12px * var(--mock-scale))`, uppercase, 0.22em, `--page-muted` |
| h1 | `calc(38px * var(--mock-scale))`, weight `var(--mock-weight)`, `--page-ink`; `h1 em` italic `--accent` |
| Lede | serif italic, `calc(18px * var(--mock-scale))`, `--accent` |
| h2 | `calc(26px * var(--mock-scale))`, weight `var(--mock-weight)`, `--page-ink`, 56px top margin; `.num` `calc(14px * var(--mock-scale))` `--accent` superscript |
| Section rule | 1px `--page-line` |
| h3 | `calc(19px * var(--mock-scale))`, weight `var(--mock-weight-strong)`, `--page-ink` |
| Emphasis | `em` serif italic `--accent`; `strong` `--accent`, `var(--mock-weight-strong)` |
| Table | `--card` surface, 1px `--page-line` border |
| th | UI font, `calc(12.5px * var(--mock-scale))` uppercase `--page-muted` on `--card`; 2px `--accent` bottom rule; weight `var(--mock-weight-strong)` |
| td | UI font, `calc(14.5px * var(--mock-scale))` `--page-ink`, 1px `--page-line` bottom border; `em` inside a table inherits the UI face |
| Callout | 4px `--accent` left border, `--card` fill, serif italic `--page-muted`; inherits the scaled body size |
| Inline code | Mono `calc(13px * var(--mock-scale))`, transparent fill, 1px `--page-line` border |
| Code block | Mono `calc(13px * var(--mock-scale))`, `--card` fill, 1px `--page-line` border |
| Lists | 8px item gap; markers `--accent` |

All headings carry 36px `scroll-margin-top` under the fixed toolbar. Breakpoint 620px: 18px side padding, h1 drops to `calc(28px * var(--mock-scale))`.

---

## 8. The Converter

`foton-md-html-converter-x64` reads `.md`/`.txt` and writes one self-contained page beside each source in normal mode. `--view <path>`, or a plain `1.txt` beside the executable, opens the same page in the default browser instead and saves no page beside the source (the temporary view file goes in the executable folder, or the OS temp folder when that cannot be written).

```bash
foton-md-html-converter-x64 [--target <path>] [--kicker <text>] [PATH...]
foton-md-html-converter-x64 --view <path>
```

| Argument | Default | Meaning |
|---|---|---|
| `--target <path>` | cwd | Single `.md`/`.txt` file or directory. |
| `--kicker <text>` | empty | Small uppercase label above the body. Not accepted with `--view`. |
| `--view <path>` | off | View mode: one `.md`/`.txt` file or one directory, opened in the default browser. |
| `PATH...` | none | Bare paths (drag-and-drop). Mutually exclusive with `--target`; view mode takes exactly one path. |

**Output rules:** In normal mode, HTML next to source (no output-directory). `--target` file=folder=nonexistent/wrong-ext rules apply. Drag-and-drop: items processed in order; bad items skipped; exit 1 if any failed. Self-contained: all CSS/JS inline, embedded Geist and Geist Mono with the concise OFL notice, ten themes, toolbar, OS serif stacks, system preference detection, responsive (780px toolbar, 620px content), layout-only print CSS, query with mode, names, bold and size.

**View mode:** active with `--view <path>`, or with no flag when a plain `1.txt` sits beside the executable (presence only, content never read; the only config-like file, no settings, config or state files). Exactly one positional path; `--view` with `--target`, `--kicker`, more than one path, no path or unknown flags exits 2, and `1.txt` with no arguments is the same usage error with no current-folder fallback. A single file is one tab; a folder converts and opens pages in sorted order, one browser open per file, capped at 10 tabs per run, with files past the cap not converted and the run exiting 1. Browser launch uses the OS default: shell open on Windows, `xdg-open` on Linux, `open` on macOS; the page, parser, toolbar and themes are unchanged. View files are plain, written as `foton-view-<stem>-<pid>-<n>.html` in the executable folder or, if it cannot be created there, the OS temp folder, so a view file sits beside the source only when the executable itself does; the stem keeps ASCII letters and digits (case preserved), `-` and `_`, maps everything else to `-`, collapses dashes, trims ends, caps at 40 characters and becomes `note` when empty. The converter process stays alive about 20 seconds after the last page opens, then deletes the files it wrote (bounded retry, then left for a later sweep); files whose open failed are deleted at once, nothing waits when nothing opened, a moved or deleted view file is treated as already gone and never chased or recreated, and cleanup never changes the exit code. Every conversion run, normal or view, sweeps leftover `foton-view-*.html` regular files older than 60 seconds in the executable folder and OS temp folder, non-recursive, skipping symlinks and directories, best-effort. View-mode exit codes: 0 all inputs converted and opened, 1 any conversion or open failure, an unusable path (missing, wrong extension, empty or unreadable folder) or folder truncated by the cap (remaining inputs still processed), 2 usage error. Normal-mode conversion and exit codes are unchanged. Dropping onto an executable copy with `1.txt` beside it, or a shortcut carrying `--view`, uses view mode. Windows builds stay silent; Linux and macOS print error lines to stderr in view mode.

**Markdown:** the first `#` heading becomes the page title and is removed from the body; headings (ATX with closing `#` stripped, or `===`/`---` setext; h2 auto-numbered, every heading carries a GitHub-style slug id from its source text with `-1`/`-2` suffixes on repeats, plus 36px scroll margin under the toolbar), bold/italic/strikethrough/code inline (asterisk and underscore emphasis, backslash escapes, common named and numeric character references decoded in prose), links and images (including linked images, link titles, one level of balanced parentheses in URLs, angle autolinks; `javascript:`, `data:` or `vbscript:` URLs render as plain text or alt text), code blocks (fenced with backticks or tildes whose closing fence matches the opening character and is at least as long, escaped language, or 4-space indented), tables (alignment markers set `align`, escaped pipes stay in their cell, outer pipes are optional, a leading separator row is skipped and the next row is the header), lists (indented items nest inside the parent item; headings, paragraphs, code blocks and tables indented under an item render inside its `<li>`; blank lines between items keep one list; `- [ ]`/`- [x]` task checkboxes; first ordered number sets `<ol start>`), callout blockquotes, horizontal rules (consumed), and YAML front matter (YAML-shaped lines with at least one `key:` line, skipped; `lede:` becomes the lede; a leading BOM is ignored and CRLF input behaves like LF).

**Examples:**
```bash
foton-md-html-converter-x64
foton-md-html-converter-x64 --target C:\docs\notes.md
foton-md-html-converter-x64 --target C:\docs\ --kicker "Product Docs"
foton-md-html-converter-x64 "C:\docs\notes.md" "C:\docs\archive"
foton-md-html-converter-x64 --view C:\docs\notes.md
foton-md-html-converter-x64 --view C:\docs
```

---

## Appendix A. Toolbar markup (verbatim)

```html
<div id="tb" role="group" aria-label="Page controls">
  <button class="tb-btn back" id="back" type="button" disabled aria-label="Go back" title="Go back">
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M20 12H5M11 6l-6 6 6 6"/>
    </svg>
    <span>go back</span>
  </button>
  <button class="toggle on" id="mode" type="button" role="switch" aria-checked="true" aria-label="Light mode" title="Light or dark mode">
    <span class="toggle-thumb" aria-hidden="true"></span>
    <svg class="ico-l" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
      <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/>
    </svg>
    <svg class="ico-r" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
      <circle cx="12" cy="12" r="5"/>
      <line x1="12" y1="1" x2="12" y2="3"/><line x1="12" y1="21" x2="12" y2="23"/>
      <line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/>
      <line x1="1" y1="12" x2="3" y2="12"/><line x1="21" y1="12" x2="23" y2="12"/>
      <line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/>
    </svg>
  </button>
  <button class="toggle on" id="font" type="button" role="switch" aria-checked="true" aria-label="Sans-serif" title="Serif or sans-serif">
    <span class="toggle-thumb" aria-hidden="true"></span>
    <svg class="ico-l" viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.2" aria-hidden="true">
      <line x1="3" y1="3" x2="11" y2="3"/>
      <line x1="7" y1="3" x2="7" y2="11"/>
      <line x1="3" y1="11" x2="11" y2="11"/>
    </svg>
    <svg class="ico-r" viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.2" aria-hidden="true">
      <line x1="7" y1="3" x2="7" y2="11"/>
    </svg>
  </button>
  <div class="group">
    <button class="tb-btn fold" id="theme-btn" type="button" aria-expanded="false" aria-haspopup="true" aria-controls="theme-menu" title="Dark and light themes">theme</button>
    <div class="menu" id="theme-menu" role="menu" aria-label="Theme">
      <button id="print" type="button" role="menuitemradio" aria-checked="false" data-mode="light" data-name="print" title="Print friendly">
        <span class="menu-ico" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M6 9V3h12v6"/>
            <path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/>
            <rect x="6" y="14" width="12" height="8" rx="1"/>
          </svg>
        </span>
        <span>print friendly</span>
      </button>
      <div class="menu-sep" role="separator"></div>
    </div>
  </div>
  <span class="brk" aria-hidden="true"></span>
  <div class="sl">
    <svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1" aria-hidden="true">
      <rect x="1" y="1" width="10" height="10"/>
      <polygon points="1,1 11,1 1,11" fill="currentColor"/>
    </svg>
    <input type="range" id="brightness" min="-3" max="3" step="1" value="0" aria-label="Brightness">
    <span class="v" id="brightness-value" aria-hidden="true">0</span>
  </div>
  <div class="group" id="adjust-group">
    <button class="tb-btn fold" id="adjust-btn" type="button" aria-expanded="false" aria-haspopup="true" aria-controls="adjust-panel" title="Saturation, boldness and size">adjust</button>
    <div class="slider-panel" id="adjust-panel" role="group" aria-label="Saturation, boldness and size">
      <div class="sl">
        <svg viewBox="0 0 12 12" fill="currentColor" aria-hidden="true">
          <circle cx="6" cy="3" r="1.8"/>
          <circle cx="3.5" cy="7.5" r="1.8"/>
          <circle cx="8.5" cy="7.5" r="1.8"/>
        </svg>
        <label for="saturation">sat</label>
        <input type="range" id="saturation" min="-3" max="3" step="1" value="0" aria-label="Saturation">
        <span class="v" id="saturation-value" aria-hidden="true">0</span>
      </div>
      <div class="sl">
        <svg viewBox="0 0 12 12" fill="currentColor" aria-hidden="true">
          <path fill-rule="evenodd" clip-rule="evenodd" d="M2.5 1.5H6.4C8.2 1.5 9.4 2.4 9.4 3.8C9.4 4.8 8.9 5.4 8.1 5.8C9.2 6.2 9.9 7.1 9.9 8.3C9.9 9.7 8.6 10.5 6.8 10.5H2.5V1.5ZM4.5 3.1V5.5H6.1C6.8 5.5 7.3 5.2 7.3 4.4C7.3 3.6 6.8 3.1 6 3.1H4.5ZM4.5 6.9V8.9H6.3C7.1 8.9 7.6 8.5 7.6 7.9C7.6 7.2 7.1 6.9 6.3 6.9H4.5Z"/>
        </svg>
        <label for="mock-weight">bold</label>
        <input type="range" id="mock-weight" min="200" max="700" step="10" value="400" aria-label="Boldness, font weight from 200 to 700">
        <output class="v" id="mock-weight-val" for="mock-weight">400</output>
      </div>
      <div class="sl">
        <svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="M1 10 2.3 6l1.3 4M1.4 8.7h1.8"/>
          <path d="M5.6 10 8 2.5 10.4 10M6.4 7.8h3.2"/>
        </svg>
        <label for="mock-size">size</label>
        <input type="range" id="mock-size" min="12.25" max="20" step="0.25" value="16" aria-label="Base text size from 12.25 to 20 pixels">
        <output class="v" id="mock-size-val" for="mock-size">16.00</output>
      </div>
    </div>
  </div>
</div>
```

## Appendix B. Toolbar CSS (verbatim)

```css
#tb{
  position:fixed;top:0;left:0;right:0;height:24px;z-index:10;
  display:flex;align-items:center;justify-content:flex-end;gap:7px;
  padding:0 28px;background:var(--page-bg);color:var(--tb-ink);
  font:10px/1 var(--font-ui);
  user-select:none;transition:background .25s,color .25s;
}
#tb .tb-btn{
  display:inline-flex;align-items:center;justify-content:center;gap:4px;
  height:21px;padding:0 8px;cursor:pointer;
  font-size:11px;font-weight:600;
  color:inherit;background:transparent;
  border:1px solid var(--tb-line);border-radius:2px;
  white-space:nowrap;
}
#tb .tb-btn svg{width:13px;height:13px}
#tb .tb-btn:disabled{opacity:.4;cursor:default}
#tb .tb-btn.back{font-weight:300;letter-spacing:.2px;margin-right:auto}
#tb .tb-btn.back svg{transform:translateY(1px)}
#tb .brk{display:none}
#tb .tb-btn.fold{min-width:74px}
#tb .tb-btn.fold::after{
  content:"";width:0;height:0;margin-left:4px;
  border-left:3px solid transparent;border-right:3px solid transparent;
  border-top:4px solid currentColor;
}
#tb .group{position:relative;display:inline-flex}
#tb .menu{
  display:none;position:absolute;top:23px;right:0;z-index:20;
  flex-direction:column;min-width:100%;padding:2px;
  background:var(--page-bg);border:1px solid var(--tb-line);border-radius:2px;
}
#tb .menu.open{display:flex}
#tb .menu button{
  display:flex;align-items:center;gap:6px;
  height:18px;padding:0 8px;cursor:pointer;text-align:left;
  font:inherit;font-size:11px;color:inherit;background:transparent;border:0;border-radius:1px;
  white-space:nowrap;
}
#tb .menu .menu-sep{height:1px;margin:3px 0;background:var(--tb-line)}
#tb .menu-ico{display:inline-flex;align-items:center;justify-content:center;width:13px;height:13px;flex:none}
#tb .menu-ico svg{width:13px;height:13px;display:block}
#tb .menu button:hover:not([aria-checked="true"]),#tb .menu button:focus-visible:not([aria-checked="true"]){background:color-mix(in srgb,var(--accent) 20%,var(--page-bg));color:var(--page-ink)}
#tb .menu button[aria-checked="true"]{background:var(--accent);color:var(--pick-ink)}
#tb .toggle{
  position:relative;width:44px;height:20px;padding:0;cursor:pointer;
  background:transparent;border:0;color:inherit;
}
#tb .toggle-thumb{
  position:absolute;top:2px;left:5px;width:16px;height:16px;
  border-radius:2px;background:var(--thumb);border:1px solid var(--thumb-line);
  transition:transform .25s cubic-bezier(.4,0,.2,1),background .25s,border-color .25s;
}
#tb .toggle.on .toggle-thumb{transform:translateX(17px)}
#tb .toggle svg{
  position:absolute;top:50%;width:12px;height:12px;
  transform:translateY(-50%);pointer-events:none;
  transition:opacity .25s;
}
#tb .toggle .ico-l{left:7px;opacity:1}
#tb .toggle .ico-r{right:8px;opacity:.45}
#tb .toggle.on .ico-l{opacity:.45}
#tb .toggle.on .ico-r{opacity:1}
#tb .sl{display:inline-flex;align-items:center;gap:4px}
#tb .sl svg{width:10px;height:10px;flex-shrink:0}
#tb .sl input[type=range]{
  -webkit-appearance:none;appearance:none;width:48px;height:3px;
  padding:0;margin:0;cursor:pointer;outline:none;
  background:var(--tb-line);border:1px solid var(--tb-line);border-radius:2px;
}
#tb .sl input[type=range]::-webkit-slider-thumb{
  -webkit-appearance:none;appearance:none;width:16px;height:16px;
  background:var(--page-bg);border:1px solid var(--tb-ink);border-radius:2px;
  cursor:pointer;
}
#tb .sl input[type=range]::-moz-range-thumb{
  width:16px;height:16px;background:var(--page-bg);
  border:1px solid var(--tb-ink);border-radius:2px;cursor:pointer;
}
#tb .sl .v{min-width:14px;text-align:center;font-variant-numeric:tabular-nums}
#tb .slider-panel{
  display:none;position:absolute;top:23px;right:0;z-index:20;
  flex-direction:column;gap:10px;width:366px;padding:10px 8px;
  background:var(--page-bg);border:1px solid var(--tb-line);border-radius:2px;
}
#tb .slider-panel.open{display:flex}
#tb .slider-panel .sl{display:flex;align-items:center;gap:6px;min-height:16px}
#tb .slider-panel .sl svg{width:15px;height:15px}
#tb .slider-panel label{flex:none;width:42px;color:inherit;font-size:11px;font-weight:700}
#tb .slider-panel .sl input[type=range]{flex:1 1 auto;width:auto;min-width:0}
#tb .slider-panel .sl .v{flex:none;min-width:48px;font-size:10px;text-align:right;font-variant-numeric:tabular-nums}
#tb .tb-btn:focus-visible,#tb .toggle:focus-visible,#tb .sl input:focus-visible,#tb .menu button:focus-visible{
  outline:2px solid var(--tb-ink);outline-offset:1px;
}
@media(max-width:780px){
  #tb{height:auto;min-height:44px;flex-wrap:wrap;justify-content:flex-start;padding:3px 10px;gap:4px}
  #tb .tb-btn span{display:none}
  #tb .tb-btn.back{margin-right:0}
  #tb .brk{display:block;flex-basis:100%;height:0}
  #tb .menu{position:fixed;top:62px;right:10px;left:auto;min-width:0}
  #tb .slider-panel{position:fixed;top:62px;right:10px;left:auto;width:min(366px,calc(100vw - 20px))}
  #tb .slider-panel .sl input[type=range]{width:auto;flex:1 1 auto;min-width:0}
}
@media(prefers-reduced-motion:reduce){
  #tb *{transition:none!important}
}
```

## Appendix C. Scripts (verbatim)

### src/js/os_detect.rs (OS_DETECT_JS)

```js
(function(){
  var ua=navigator.userAgent;
  var os='unknown';
  if(/Android/i.test(ua))os='android';
  else if(/iPhone|iPad|iPod/i.test(ua))os='ios';
  else if(/Windows/i.test(ua))os='windows';
  else if(/Macintosh|Mac OS X/i.test(ua))os='mac';
  else if(/Linux/i.test(ua))os='linux';
  document.documentElement.dataset.os=os;
})();
```

### src/js/theme_boot.rs (THEME_BOOT_JS)

```js
(function(){
  var p=/[?&]mode=(dark|light)\b/.exec(window.location.search||'');
  var mq=window.matchMedia&&window.matchMedia('(prefers-color-scheme: dark)');
  var root=document.documentElement;
  var mode=p?p[1]:(mq&&mq.matches?'dark':'light');
  root.setAttribute('data-theme',mode);
  var scheme=document.querySelector('meta[name="color-scheme"]');
  if(scheme)scheme.setAttribute('content',mode==='dark'?'only dark':'only light');
  root.setAttribute('data-font','sans-serif');
  var s=window.location.search||'';
  var bm=/[?&]bold=(\d+)\b/.exec(s);
  var bold=bm?Number(bm[1]):400;
  if(!(bold>=200&&bold<=700&&bold%10===0))bold=400;
  var zm=/[?&]size=(\d+(?:\.\d+)?)\b/.exec(s);
  var size=zm?Number(zm[1]):16;
  var q=(size-12.25)*4;
  if(!(size>=12.25&&size<=20)||Math.abs(q-Math.round(q))>1e-9)size=16;
  root.style.setProperty('--mock-weight',String(bold));
  root.style.setProperty('--mock-weight-strong',String(Math.min(900,bold+200)));
  root.style.setProperty('--mock-scale',String(size/16));
})();
```

### src/js/theme_engine.rs (THEME_ENGINE_JS)

```js
const ThemeEngine=(function(){

  function hexToRgb(hex){
    if(typeof hex!=='string'||hex[0]!=='#'){
      throw new Error('hexToRgb: expected a hex color string starting with "#"');
    }
    const h=hex.substring(1);
    if(h.length!==6||!/^[0-9a-fA-F]{6}$/.test(h)){
      throw new Error('hexToRgb: expected 6 hex digits after "#" (got "'+hex+'")');
    }
    return[
      parseInt(h.substring(0,2),16),
      parseInt(h.substring(2,4),16),
      parseInt(h.substring(4,6),16)
    ];
  }

  function rgbToHex(r,g,b){
    const c=v=>Math.max(0,Math.min(255,Math.round(v)));
    return'#'+[c(r),c(g),c(b)].map(v=>v.toString(16).padStart(2,'0')).join('');
  }

  function rgbToHsl(r,g,b){
    r/=255;g/=255;b/=255;
    const max=Math.max(r,g,b),min=Math.min(r,g,b);
    let h,s;
    const l=(max+min)/2;
    if(max===min){
      h=s=0;
    }else{
      const d=max-min;
      s=l>0.5?d/(2-max-min):d/(max+min);
      switch(max){
        case r:h=((g-b)/d+(g<b?6:0))/6;break;
        case g:h=((b-r)/d+2)/6;break;
        case b:h=((r-g)/d+4)/6;break;
      }
    }
    return[h*360,s,l];
  }

  function hslToRgb(h,s,l){
    h/=360;
    let r,g,b;
    if(s===0){
      r=g=b=l;
    }else{
      const hue2rgb=(p,q,t)=>{
        if(t<0)t+=1;
        if(t>1)t-=1;
        if(t<1/6)return p+(q-p)*6*t;
        if(t<1/2)return q;
        if(t<2/3)return p+(q-p)*(2/3-t)*6;
        return p;
      };
      const q=l<0.5?l*(1+s):l+s-l*s;
      const p=2*l-q;
      r=hue2rgb(p,q,h+1/3);
      g=hue2rgb(p,q,h);
      b=hue2rgb(p,q,h-1/3);
    }
    return[Math.round(r*255),Math.round(g*255),Math.round(b*255)];
  }

  function clampStep(step){
    return Math.max(-3,Math.min(3,Number(step)||0));
  }

  function adjustBrightness(rgb,step){
    step=clampStep(step);
    if(!step)return rgb.slice();
    const factor=1+step*0.08;
    return rgb.map(v=>Math.max(0,Math.min(255,Math.round(v*factor))));
  }

  function adjustSaturation(rgb,step){
    step=clampStep(step);
    if(!step)return rgb.slice();
    const[h,s,l]=rgbToHsl(rgb[0],rgb[1],rgb[2]);
    const newS=Math.max(0,Math.min(1,s*(1+step*0.15)));
    return hslToRgb(h,newS,l);
  }

  function adjustColor(hex,brightness,saturation){
    let rgb=hexToRgb(hex);
    rgb=adjustBrightness(rgb,brightness);
    rgb=adjustSaturation(rgb,saturation);
    return rgbToHex(rgb[0],rgb[1],rgb[2]);
  }

  function inkOn(hex){
    const rgb=hexToRgb(hex);
    const c=rgb.map(v=>{
      const p=v/255;
      return p<=0.04045?p/12.92:Math.pow((p+0.055)/1.055,2.4);
    });
    const l=0.2126*c[0]+0.7152*c[1]+0.0722*c[2];
    return l>0.179?'#000000':'#FFFFFF';
  }

  function parseWeight(v){
    if(typeof v==='string'&&!/^\d+$/.test(v))return null;
    v=Number(v);
    return Number.isInteger(v)&&v>=200&&v<=700&&v%10===0?v:null;
  }

  function parseSize(v){
    if(typeof v==='string'&&!/^\d+(\.\d+)?$/.test(v))return null;
    v=Number(v);
    const q=(v-12.25)*4;
    return v>=12.25&&v<=20&&Math.abs(q-Math.round(q))<1e-9?v:null;
  }

  const THEMES={
    dark:{
      harbor:{bg:'#0C192E',card:'#143231',ink:'#C9C9C9',muted:'#999999',line:'#737373',accent:'#4FD1C5'},
      github:{bg:'#0D1117',card:'#010409',ink:'#C9D1D9',muted:'#8B949E',line:'#6E7681',accent:'#3B82F6'},
      solarized:{bg:'#002B36',card:'#073642',ink:'#9DB0B0',muted:'#8FA5AA',line:'#93A1A1',accent:'#D96F3C'},
      oledblack:{bg:'#000000',card:'#1A1A1A',ink:'#EDEDED',muted:'#A8A8A8',line:'#6E6E6E',accent:'#D4D4D4'},
      ayu:{bg:'#0B0E14',card:'#0F131A',ink:'#BFBDB6',muted:'#59C2FF',line:'#6C7380',accent:'#E6B450'}
    },
    light:{
      vercel:{bg:'#F3F3F1',card:'#FFFFFF',ink:'#20242A',muted:'#4E545C',line:'#C9CCD1',accent:'#9A6400'},
      tokyonight:{bg:'#F3F3F1',card:'#F0F4FC',ink:'#232A3D',muted:'#4B5468',line:'#C6CEDF',accent:'#2F5BB7'},
      cursor:{bg:'#F3F3F1',card:'#F0F7F1',ink:'#212A24',muted:'#4C5850',line:'#C5D2C7',accent:'#2A6350'},
      orng:{bg:'#F3F3F1',card:'#FFF6EE',ink:'#2A2420',muted:'#5C4F46',line:'#DBC8B9',accent:'#B4471E'},
      print:{bg:'#FFFFFF',card:'#FFFFFF',ink:'#000000',muted:'#333333',line:'#9A9A9A',accent:'#000000'}
    }
  };

  const THUMB={
    dark:{bg:'#2E2E2E',line:'#777777'},
    light:{bg:'#CBCBCB',line:'#888888'}
  };

  function apply(state){
    state=state||{};
    const mode=state.mode==='dark'?'dark':'light';
    const dark=Object.prototype.hasOwnProperty.call(THEMES.dark,state.dark)?state.dark:'harbor';
    const light=Object.prototype.hasOwnProperty.call(THEMES.light,state.light)?state.light:'vercel';
    const theme=THEMES[mode][mode==='dark'?dark:light];
    const font=state.font==='serif'?'serif':'sans-serif';
    const b=clampStep(state.brightness),s=clampStep(state.saturation);
    const bold=parseWeight(state.bold)||400;
    const size=parseSize(state.size)||16;

    const root=document.documentElement;
    const scheme=document.querySelector('meta[name="color-scheme"]');
    if(scheme)scheme.setAttribute('content',mode==='dark'?'only dark':'only light');
    root.setAttribute('data-theme',mode);
    root.setAttribute('data-font',font);
    root.setAttribute('data-dark',dark);
    root.setAttribute('data-light',light);

    const vars={};
    const bg=adjustColor(theme.bg,b,s);
    const card=adjustColor(theme.card,b,s);
    const ink=adjustColor(theme.ink,b,s);
    const muted=adjustColor(theme.muted,b,s);
    const line=adjustColor(theme.line,b,s);
    const accent=adjustColor(theme.accent,b,s);
    vars['--page-bg']=bg;
    vars['--page-ink']=ink;
    vars['--page-muted']=muted;
    vars['--page-line']=line;
    vars['--card']=card;
    vars['--accent']=accent;
    vars['--pick-ink']=inkOn(accent);
    vars['--tb-ink']=muted;
    vars['--tb-line']=line;
    vars['--thumb']=THUMB[mode].bg;
    vars['--thumb-line']=THUMB[mode].line;
    vars['--mock-weight']=String(bold);
    vars['--mock-weight-strong']=String(Math.min(900,bold+200));
    vars['--mock-scale']=String(size/16);
    for(const[prop,value]of Object.entries(vars)){
      root.style.setProperty(prop,value);
    }
  }

  return{apply,THEMES,inkOn,parseWeight,parseSize};
})();
```

### src/js/link_state.rs (LINK_STATE_JS)

```js
const LinkState=(function(){
  function readParams(){
    var s=(window.location&&window.location.search)||'';
    if(s.charAt(0)==='?')s=s.slice(1);
    if(!s)return null;
    var out={};
    s.split('&').forEach(function(p){
      var i=p.indexOf('=');
      if(i>0)out[p.slice(0,i)]=p.slice(i+1);
    });
    var mode=(out.mode==='dark'||out.mode==='light')?out.mode:null;
    var dark=Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES.dark,out.dark)?out.dark:null;
    var light=Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES.light,out.light)?out.light:null;
    var bold=ThemeEngine.parseWeight(out.bold);
    var size=ThemeEngine.parseSize(out.size);
    if(!mode&&!dark&&!light&&bold===null&&size===null)return null;
    return{mode:mode,dark:dark,light:light,bold:bold,size:size};
  }

  function pickQuery(state){
    return '?mode='+(state.mode==='dark'?'dark':'light')+
           '&dark='+state.dark+'&light='+state.light+
           '&bold='+state.bold+'&size='+state.size;
  }

  function syncLinks(state){
    var nodes=document.querySelectorAll?document.querySelectorAll('a[href]'):[];
    for(var i=0;i<nodes.length;i++){
      var a=nodes[i];
      var href=a.getAttribute('href')||'';
      if(href.charAt(0)==='#'||href.slice(0,2)==='//')continue;
      if(/^[a-z][a-z0-9+.-]*:/i.test(href))continue;
      var cut=href.search(/[?#]/);
      var path=cut<0?href:href.slice(0,cut);
      var hash=href.indexOf('#')<0?'':href.slice(href.indexOf('#'));
      if(!/\.html$/.test(path))continue;
      a.setAttribute('href',path+pickQuery(state)+'&via=1'+hash);
    }
  }

  function syncUrl(state){
    try{
      if(window.history&&window.history.replaceState){
        var via=/[?&]via=1\b/.test(window.location.search)?'&via=1':'';
        window.history.replaceState(null,'',pickQuery(state)+via+window.location.hash);
      }
    }catch(e){}
  }

  return{readParams:readParams,syncLinks:syncLinks,syncUrl:syncUrl};
})();
```

### src/js/menubar.rs (MENUBAR_JS)

```js
const MenuBar=(function(){
  let modeBtn,fontBtn,bri,sat,briOut,satOut,weight,size,wv,sv,adjustBtn,adjustPanel;
  let state={mode:'light',dark:'harbor',light:'vercel',font:'sans-serif',brightness:0,saturation:0,bold:400,size:16};
  let onChange=null,manual=false,mq=null;

  function init(opts){
    opts=opts||{};
    onChange=opts.onChange||null;
    mq=window.matchMedia?window.matchMedia('(prefers-color-scheme: dark)'):null;

    state.mode=opts.mode==='dark'||opts.mode==='light'
      ?opts.mode
      :(mq&&mq.matches?'dark':'light');
    if(opts.dark&&Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES.dark,opts.dark))state.dark=opts.dark;
    if(opts.light&&Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES.light,opts.light))state.light=opts.light;
    if(opts.manual)manual=true;
    if(opts.font)state.font=opts.font;
    const bw=ThemeEngine.parseWeight(opts.bold);
    const sz=ThemeEngine.parseSize(opts.size);
    if(bw!==null)state.bold=bw;
    if(sz!==null)state.size=sz;

    modeBtn=document.getElementById('mode');
    fontBtn=document.getElementById('font');
    bri=document.getElementById('brightness');
    briOut=document.getElementById('brightness-value');
    sat=document.getElementById('saturation');
    satOut=document.getElementById('saturation-value');
    weight=document.getElementById('mock-weight');
    size=document.getElementById('mock-size');
    wv=document.getElementById('mock-weight-val');
    sv=document.getElementById('mock-size-val');
    adjustBtn=document.getElementById('adjust-btn');
    adjustPanel=document.getElementById('adjust-panel');

    modeBtn.addEventListener('click',()=>{
      manual=true;
      setMode(state.mode==='dark'?'light':'dark');
    });
    fontBtn.addEventListener('click',()=>setFont(state.font==='serif'?'sans-serif':'serif'));
    bri.addEventListener('input',()=>{syncSliders();emit();});
    sat.addEventListener('input',()=>{syncSliders();emit();});
    weight.addEventListener('input',()=>{state.bold=Number(weight.value);syncSliders();emit();});
    size.addEventListener('input',()=>{state.size=Number(size.value);syncSliders();emit();});
    adjustBtn.addEventListener('click',e=>{
      e.stopPropagation();
      const open=!adjustPanel.classList.contains('open');
      closeMenus();
      adjustPanel.classList.toggle('open',open);
      adjustBtn.setAttribute('aria-expanded',String(open));
    });

    buildMenu('theme-menu');
    document.getElementById('theme-btn').addEventListener('click',e=>{
      e.stopPropagation();
      closeAdjust();
      toggleMenu('theme-btn','theme-menu');
    });
    document.getElementById('theme-menu').addEventListener('keydown',menuKey);
    document.addEventListener('click',e=>{
      if(!e.target.closest||!e.target.closest('.group'))closeMenus();
      if(!e.target.closest||!e.target.closest('#adjust-group'))closeAdjust();
    });
    document.addEventListener('keydown',e=>{
      if(e.key!=='Escape')return;
      const menu=document.getElementById('theme-menu');
      const openBtn=menu.classList.contains('open')?document.getElementById('theme-btn'):null;
      const adjustOpen=adjustPanel.classList.contains('open');
      closeMenus();
      if(openBtn)openBtn.focus();
      if(adjustOpen){closeAdjust();adjustBtn.focus();}
    });

    if(mq){
      const follow=e=>{if(!manual)setMode(e.matches?'dark':'light');};
      if(mq.addEventListener)mq.addEventListener('change',follow);
      else if(mq.addListener)mq.addListener(follow);
    }

    bri.value='0';
    sat.value='0';
    syncUI();
    emit();
  }

  function syncSliders(){
    const b=stepOf(bri),s=stepOf(sat);
    bri.value=String(b);
    sat.value=String(s);
    briOut.textContent=String(b);
    satOut.textContent=String(s);
    weight.value=String(state.bold);
    size.value=String(state.size);
    wv.textContent=String(state.bold);
    sv.textContent=Number(state.size).toFixed(2);
  }

  function syncMenus(){
    const menu=document.getElementById('theme-menu');
    if(!menu)return;
    Array.prototype.forEach.call(menu.querySelectorAll('button'),row=>{
      if(!row.dataset.mode)return;
      const mode=row.dataset.mode;
      row.setAttribute('aria-checked',String(mode===state.mode&&row.dataset.name===state[mode]));
    });
  }

  function syncUI(){
    const light=state.mode==='light';
    const sans=state.font==='sans-serif';
    modeBtn.classList.toggle('on',light);
    modeBtn.setAttribute('aria-checked',String(light));
    modeBtn.setAttribute('aria-label',light?'Light mode':'Dark mode');
    fontBtn.classList.toggle('on',sans);
    fontBtn.setAttribute('aria-checked',String(sans));
    fontBtn.setAttribute('aria-label',sans?'Sans-serif':'Serif');
    syncSliders();
    syncMenus();
  }

  function stepOf(el){
    const n=parseInt(el.value,10);
    return isNaN(n)?0:Math.max(-3,Math.min(3,n));
  }

  function copy(){
    return{
      mode:state.mode,
      dark:state.dark,
      light:state.light,
      font:state.font,
      brightness:stepOf(bri),
      saturation:stepOf(sat),
      bold:state.bold,
      size:state.size
    };
  }

  function emit(){
    if(onChange)onChange(copy());
  }

  function setMode(mode){
    state.mode=mode==='dark'?'dark':'light';
    syncUI();
    emit();
  }

  function setTheme(mode,name){
    if((mode!=='dark'&&mode!=='light')||!Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES[mode],name))return;
    manual=true;
    state[mode]=name;
    state.mode=mode;
    syncUI();
    emit();
  }

  function setFont(font){
    state.font=font==='serif'?'serif':'sans-serif';
    syncUI();
    emit();
  }

  const DARK_ICON='<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>';
  const LIGHT_ICON='<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><circle cx="12" cy="12" r="5"/><line x1="12" y1="1" x2="12" y2="3"/><line x1="12" y1="21" x2="12" y2="23"/><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/><line x1="1" y1="12" x2="3" y2="12"/><line x1="21" y1="12" x2="23" y2="12"/><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/></svg>';

  function buildMenu(id){
    const menu=document.getElementById(id);
    const printRow=document.getElementById('print');
    if(printRow){
      printRow.addEventListener('click',()=>{
        setTheme('light','print');
        closeMenus();
        document.getElementById('theme-btn').focus();
      });
    }
    ['dark','light'].forEach((mode,modeIndex)=>{
      if(modeIndex>0){
        const sep=document.createElement('div');
        sep.className='menu-sep';
        sep.setAttribute('role','separator');
        menu.appendChild(sep);
      }
      Object.keys(ThemeEngine.THEMES[mode]).forEach((name,index)=>{
        if(mode==='light'&&name==='print')return;
        const row=document.createElement('button');
        row.type='button';
        row.setAttribute('role','menuitemradio');
        row.dataset.mode=mode;
        row.dataset.name=name;
        row.setAttribute('aria-checked','false');
        const ico=document.createElement('span');
        ico.className='menu-ico';
        ico.setAttribute('aria-hidden','true');
        if(index===0)ico.innerHTML=mode==='dark'?DARK_ICON:LIGHT_ICON;
        row.appendChild(ico);
        const label=document.createElement('span');
        label.textContent=name;
        row.appendChild(label);
        row.addEventListener('click',()=>{
          setTheme(mode,name);
          closeMenus();
          document.getElementById('theme-btn').focus();
        });
        menu.appendChild(row);
      });
    });
  }

  function closeMenus(){
    const menu=document.getElementById('theme-menu');
    if(menu)menu.classList.remove('open');
    const btn=document.getElementById('theme-btn');
    if(btn)btn.setAttribute('aria-expanded','false');
  }

  function closeAdjust(){
    if(!adjustPanel)return;
    adjustPanel.classList.remove('open');
    adjustBtn.setAttribute('aria-expanded','false');
  }

  function toggleMenu(btnId,menuId){
    const btn=document.getElementById(btnId);
    const menu=document.getElementById(menuId);
    const open=!menu.classList.contains('open');
    closeMenus();
    if(open){
      menu.classList.add('open');
      btn.setAttribute('aria-expanded','true');
      const rows=Array.prototype.slice.call(menu.querySelectorAll('button'));
      const pick=rows.filter(row=>row.getAttribute('role')==='menuitemradio'&&row.getAttribute('aria-checked')==='true')[0]||rows[0];
      if(pick)pick.focus();
    }
  }

  function menuKey(e){
    const rows=Array.prototype.slice.call(this.querySelectorAll('button'));
    const n=rows.length;
    if(!n)return;
    const i=rows.indexOf(document.activeElement);
    if(e.key==='ArrowDown'||e.key==='ArrowUp'){
      e.preventDefault();
      rows[(i+(e.key==='ArrowDown'?1:-1)+n)%n].focus();
    }else if(e.key==='Home'||e.key==='End'){
      e.preventDefault();
      rows[e.key==='Home'?0:n-1].focus();
    }
  }

  function getValues(){
    return copy();
  }

  function setValues(opts){
    opts=opts||{};
    if(opts.mode==='dark'||opts.mode==='light')state.mode=opts.mode;
    if(opts.dark&&Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES.dark,opts.dark))state.dark=opts.dark;
    if(opts.light&&Object.prototype.hasOwnProperty.call(ThemeEngine.THEMES.light,opts.light))state.light=opts.light;
    if(opts.font)state.font=opts.font;
    if(opts.bold!==undefined){const w=ThemeEngine.parseWeight(opts.bold);if(w!==null)state.bold=w;}
    if(opts.size!==undefined){const s=ThemeEngine.parseSize(opts.size);if(s!==null)state.size=s;}
    if(opts.brightness!==undefined)bri.value=String(Math.max(-3,Math.min(3,Number(opts.brightness)||0)));
    if(opts.saturation!==undefined)sat.value=String(Math.max(-3,Math.min(3,Number(opts.saturation)||0)));
    syncUI();
    emit();
  }

  function isManual(){
    return manual;
  }

  return{init,getValues,setValues,setMode,setTheme,setFont,isManual};
})();
```

### src/js/init.rs (INIT_JS)

```js
(function(){
  var params=LinkState.readParams()||{};
  var manual=!!(params.mode||params.dark||params.light);
  MenuBar.init({
    mode:params.mode||undefined,
    dark:params.dark||undefined,
    light:params.light||undefined,
    bold:params.bold===null?undefined:params.bold,
    size:params.size===null?undefined:params.size,
    manual:manual,
    onChange:function(state){
      ThemeEngine.apply(state);
      LinkState.syncLinks(state);
      if(MenuBar.isManual()||state.bold!==400||state.size!==16||/[?&](bold|size)=/.test(window.location.search))LinkState.syncUrl(state);
    }
  });
  var backBtn=document.getElementById('back');
  if(backBtn){
    var syncBack=function(){
      var nav=window.navigation;
      var can;
      if(nav&&typeof nav.canGoBack==='boolean'){
        can=nav.canGoBack;
        // Firefox treats each file:// page as its own origin for the
        // Navigation API, so a page opened from a local link reports no
        // back entry. The via marker proves the link and history.length
        // proves it was not opened in a new tab.
        if(!can&&window.location.protocol==='file:'&&window.history.length>1&&/[?&]via=1\b/.test(window.location.search))can=true;
      }else{
        can=window.history.length>1;
      }
      backBtn.disabled=!can;
      backBtn.title=can?'Go back':'No earlier page';
      backBtn.setAttribute('aria-label',backBtn.title);
    };
    syncBack();
    if(window.addEventListener)window.addEventListener('pageshow',syncBack);
    backBtn.addEventListener('click',function(){window.history.back();});
  }
  LinkState.syncLinks(MenuBar.getValues());
})();
```

## Appendix D. Content CSS (verbatim)

```css
*{box-sizing:border-box}
.wrap{max-width:990px;margin:0 auto;padding:64px 32px 96px}
header{border-top:3px solid var(--accent);padding-top:28px;margin-bottom:8px;transition:border-color .25s}
.kicker{font-family:var(--font-ui);font-size:calc(12px * var(--mock-scale));letter-spacing:.22em;text-transform:uppercase;color:var(--page-muted);margin:0 0 14px;transition:color .25s}
h1{font-size:calc(38px * var(--mock-scale));font-weight:var(--mock-weight);line-height:1.2;color:var(--page-ink);margin:0 0 12px;letter-spacing:-.01em;transition:color .25s}
h1 em{font-style:italic;color:var(--accent);transition:color .25s}
.lede{font-family:var(--font-serif);font-size:calc(18px * var(--mock-scale));line-height:1.5;color:var(--accent);margin:0 0 4px;font-style:italic;transition:color .25s}
h2{font-size:calc(26px * var(--mock-scale));font-weight:var(--mock-weight);color:var(--page-ink);margin:56px 0 6px;letter-spacing:-.01em;transition:color .25s}
h2 .num{font-family:var(--font-ui);font-size:calc(14px * var(--mock-scale));color:var(--accent);vertical-align:super;margin-right:8px;transition:color .25s}
h2+.rule{height:1px;background:var(--page-line);margin:0 0 22px;transition:background .25s}
h3{font-weight:var(--mock-weight-strong);color:var(--page-ink);font-size:calc(19px * var(--mock-scale));margin:26px 0 6px;transition:color .25s}
h1,h2,h3,h4,h5,h6{scroll-margin-top:36px}
p{margin:0 0 16px}
em{font-family:var(--font-serif);color:var(--accent);transition:color .25s}
strong{color:var(--accent);font-weight:var(--mock-weight-strong);transition:color .25s}
table{width:100%;border-collapse:collapse;margin:20px 0 28px;background:var(--card);border:1px solid var(--page-line);transition:background .25s,border-color .25s}
th,td{text-align:left;padding:10px 14px;vertical-align:top}
th{font-family:var(--font-ui);font-size:calc(12.5px * var(--mock-scale));letter-spacing:.04em;text-transform:uppercase;color:var(--page-muted);background:var(--card);border-bottom:2px solid var(--accent);font-weight:var(--mock-weight-strong);transition:background .25s,color .25s,border-color .25s}
td{font-family:var(--font-ui);font-size:calc(14.5px * var(--mock-scale));border-bottom:1px solid var(--page-line);color:var(--page-ink);transition:background .25s,border-color .25s,color .25s}
table em{font-family:inherit}
tr:last-child td{border-bottom:none}
.callout{border-left:4px solid var(--accent);background:var(--card);padding:16px 20px;margin:22px 0;font-family:var(--font-serif);font-style:italic;color:var(--page-muted);transition:background .25s,border-color .25s,color .25s}
.callout strong{font-family:var(--font-ui);font-style:normal}
ul,ol{margin:0 0 18px;padding-left:26px}
li{margin:0 0 8px}
li::marker{color:var(--accent)}
code{font-family:var(--font-mono);font-size:calc(13px * var(--mock-scale));background:transparent;color:var(--page-ink);border:1px solid var(--page-line);padding:1px 5px;border-radius:3px;transition:background .25s,color .25s,border-color .25s}
pre{background:var(--card);color:var(--page-ink);border:1px solid var(--page-line);padding:16px 20px;border-radius:4px;overflow-x:auto;margin:18px 0 24px;font-family:var(--font-mono);font-size:calc(13px * var(--mock-scale));line-height:1.6;transition:background .25s,color .25s,border-color .25s}
pre code{background:none;color:inherit;border:0;padding:0}
@media(max-width:620px){.wrap{padding:66px 18px 72px}h1{font-size:calc(28px * var(--mock-scale))}}
```

## Appendix E. Theme CSS (verbatim, font bytes elided)

```css
@font-face{
  font-family:"Geist";
  src:url("data:font/woff2;base64,<Geist[wght].woff2 base64, 600-char CSS continuation lines>") format("woff2");
  font-weight:100 900;
  font-style:normal;
  font-display:swap;
}
@font-face{
  font-family:"Geist Mono";
  src:url("data:font/woff2;base64,<GeistMono[wght].woff2 base64, 600-char CSS continuation lines>") format("woff2");
  font-weight:100 900;
  font-style:normal;
  font-display:swap;
}
:root{
  color-scheme:only light;
  --page-bg:#F3F3F1;
  --page-ink:#20242A;
  --page-muted:#4E545C;
  --page-line:#C9CCD1;
  --card:#FFFFFF;
  --accent:#9A6400;
  --pick-ink:#FFFFFF;
  --tb-ink:#4E545C;
  --tb-line:#C9CCD1;
  --thumb:#CBCBCB;
  --thumb-line:#888888;
  --font-serif:Georgia,'Times New Roman',serif;
  --font-ui:"Geist",ui-sans-serif,system-ui,sans-serif;
  --font-mono:"Geist Mono",ui-monospace,SFMono-Regular,"Roboto Mono",Menlo,Consolas,monospace;
  --mock-weight:400;
  --mock-weight-strong:600;
  --mock-scale:1;
}
html[data-theme="dark"]{
  color-scheme:only dark;
  --page-bg:#0C192E;
  --page-ink:#C9C9C9;
  --page-muted:#999999;
  --page-line:#737373;
  --card:#143231;
  --accent:#4FD1C5;
  --pick-ink:#000000;
  --tb-ink:#999999;
  --tb-line:#737373;
  --thumb:#2E2E2E;
  --thumb-line:#777777;
}
[data-os="windows"]{--font-serif:Georgia,"Times New Roman",serif}
[data-os="mac"]{--font-serif:"New York","Times New Roman",Times,serif}
[data-os="ios"]{--font-serif:"New York",Georgia,"Times New Roman",serif}
[data-os="android"]{--font-serif:"Noto Serif",serif}
[data-os="linux"]{--font-serif:"Liberation Serif","Noto Serif",serif}
body{
  margin:0;
  background:var(--page-bg);
  color:var(--page-ink);
  font-family:var(--font-ui);
  font-weight:var(--mock-weight);
  font-size:calc(16px * var(--mock-scale));
  line-height:1.6;
  transition:background .25s,color .25s;
}
[data-font="serif"] body{font-family:var(--font-serif)}
h1,h2,h3,h4,h5,h6{
  color:var(--page-ink);
  font-family:inherit;
  font-weight:var(--mock-weight);
  line-height:1.3;
  margin:0 0 .5em;
  transition:color .25s;
}
a{color:var(--accent);text-decoration:none;transition:color .2s}
a:hover{text-decoration:underline}
@media(prefers-reduced-motion:reduce){*{transition:none!important}}
@media print{
  @page{margin:12mm}
  #tb{display:none}
  .wrap{max-width:none!important;padding:0!important}
  header,table,pre,.callout,.kicker,.lede,.rule{break-inside:avoid}
}
```
