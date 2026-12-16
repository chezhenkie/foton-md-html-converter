# HTML Style CSS Specsheet

Nine themes, one compact toolbar, OS-native fonts, a font switch. Toolbar: back at the far left, the other controls right-aligned, fixed 24px, wrapping below 780px.

---

## 1. Themes

A theme is a name, a mode and six values: page background, card fill, ink, muted text, line and accent. Five themes are dark and four are light. Light opens on `vercel`, dark on `harbor`, and the page follows the OS `prefers-color-scheme` until the reader picks. A query of the form `?mode=dark|light&dark=<name>&light=<name>` opens the page in that state and is carried into every local `.html` link; names outside the table and unknown values are ignored. The query carries names, not colors, and each page resolves them through its own table, so projects can keep separate palettes as long as the nine names match.

| Theme | Mode | `bg` | `card` | `ink` | `muted` | `line` | `accent` |
|---|---|---|---|---|---|---|---|
| harbor | dark | `#0F1A2B` | `#143231` | `#C9C9C9` | `#999999` | `#737373` | `#4FD1C5` |
| github | dark | `#0D1117` | `#010409` | `#C9D1D9` | `#8B949E` | `#6E7681` | `#3B82F6` |
| solarized | dark | `#002B36` | `#073642` | `#9DB0B0` | `#8FA5AA` | `#93A1A1` | `#D96F3C` |
| oledblack | dark | `#000000` | `#1A1A1A` | `#EDEDED` | `#A8A8A8` | `#6E6E6E` | `#D4D4D4` |
| ayu | dark | `#0B0E14` | `#0F131A` | `#BFBDB6` | `#59C2FF` | `#6C7380` | `#E6B450` |
| vercel | light | `#F3F3F1` | `#FFFFFF` | `#20242A` | `#4E545C` | `#C9CCD1` | `#9A6400` |
| tokyonight | light | `#F3F3F1` | `#F0F4FC` | `#232A3D` | `#4B5468` | `#C6CEDF` | `#2F5BB7` |
| cursor | light | `#F3F3F1` | `#F0F7F1` | `#212A24` | `#4C5850` | `#C5D2C7` | `#2A6350` |
| orng | light | `#F3F3F1` | `#FFF6EE` | `#2A2420` | `#5C4F46` | `#DBC8B9` | `#B4471E` |

The six values are the whole theme. No theme changes a size, a weight, a rule or a font.

```js
dark:  harbor, github, solarized, oledblack, ayu
light: vercel, tokyonight, cursor, orng
```

The nine names are shared with the simpleflow diagram skill for interoperability. A link carries the mode and both names, and each page resolves them through its own table, so a theme picked in one tool opens in the other. The six values behind a name are tuned for the page itself; the converter table and the diagram table stay apart and are never aligned value by value. The toolbars differ too: this page has a serif switch and sets running text, while a diagram page has no font control and carries cards and captions.

---

## 2. Tokens

`ThemeEngine.apply` writes these custom properties on `:root` and the state attributes on `<html>`.

| Token | Source | Use |
|---|---|---|
| `--page-bg` | `bg` | page background; also the toolbar fill |
| `--page-ink` | `ink` | body text, headings, table header text |
| `--page-muted` | `muted` | lede, kicker, callout text, table header labels |
| `--page-line` | `line` | hairlines, table, code and chip borders |
| `--card` | `card` | table surface, callouts, code blocks |
| `--accent` | `accent` | links, emphasis, section number, markers, header rule |
| `--pick-ink` | black or white | text on an accent fill; chosen by luminance of `accent` |
| `--tb-ink` | `muted` | toolbar text and icons |
| `--tb-line` | `line` | toolbar borders, separators, slider track |
| `--thumb` | mode | switch thumb fill: `#2E2E2E` dark, `#CBCBCB` light |
| `--thumb-line` | mode | switch thumb border: `#777777` dark, `#888888` light |

`--pick-ink` is `#000000` when the relative luminance of `accent` is above 0.179, otherwise `#FFFFFF`.

Print palette, written once on `:root` and used by the toggle and the print stylesheet:

| Token | Value |
|---|---|
| `--print-bg` | `#FFFFFF` |
| `--print-ink` | `#000000` |
| `--print-muted` | `#333333` |
| `--print-line` | `#9A9A9A` |

`html[data-theme="dark"]` mirrors the `harbor` values and `html[data-theme="light"]` the `vercel` values, so the first paint is already correct. `html[data-print="on"]` forces `color-scheme: light` and leaves `data-theme` untouched.

---

## 3. Theme Engine

`ThemeEngine.apply(state)` takes `{mode, dark, light, font, print, brightness, saturation}`.

- Sets `data-theme`, `data-font`, `data-print`, `data-dark` and `data-light` on `<html>`.
- Adjusts the six theme values, then writes the tokens above as inline properties on `:root`.
- `dark` and `light` are remembered separately; `mode` picks which one is applied.
- In print state the tokens are derived from the print palette instead of a theme; brightness is applied to the tokens for the on-screen preview and saturation has no visible effect on the greyscale palette. `@media print` forces the unadjusted print palette.
- Unknown theme names fall back to `harbor` and `vercel`.

**Brightness:** 8 percent per step, range -3..+3. `factor = 1 + step * 0.08; v = clamp(round(v * factor), 0, 255)`

**Saturation:** 15 percent per step, range -3..+3, applied in HSL. `newS = clamp(s * (1 + step * 0.15), 0, 1)`

Brightness runs before saturation. The sliders change the applied values only; the chosen names and the base print palette tokens are untouched, and a reload starts both at 0.

---

## 4. Toolbar

Fixed, 24px high, 28px inset, fill `var(--page-bg)`, no bottom divider, 7px gap, 10px UI font. The back button sits at the left inset and takes `margin-right:auto`; the other controls pack to the right.

| Control | Type | Behavior |
|---|---|---|
| Back | Button, thin left arrow plus `go back` label | Follows `window.history.back()`. Enabled when the Navigation API reports a same-origin entry behind, or on a local file reached through a generated link (`via=1`) with `history.length > 1`. Grey at opacity .4 otherwise. |
| Print friendly | Button, printer icon plus label | Forces the print tokens on screen. `aria-pressed` follows. |
| Mode | 44x20px switch | Light or dark. Moon left, sun right. Thumb 16px, travels 17px. `aria-checked` true in light. |
| Font | 44x20px switch | Serif or sans. ON is sans; `aria-checked` true in sans. I/line SVG icons. |
| Dark theme | Fold button, 68px minimum | Opens a menu of the five dark names. |
| Light theme | Fold button, 68px minimum | Opens a menu of the four light names. |
| Brightness | Range input, 48px track | -3..+3, step 1, 10px thumb, readout. |
| Saturation | Range input, 48px track | -3..+3, step 1, 10px thumb, readout. |

Button: 18px high, 1px border, radius 2px, padding 0 6px 3px. Fold caret: 3x4px solid triangle, 4px from the label. Menu: 21px below the button, 2px padding, same border, rows 16px high with 10px text; the checked row takes `--accent` fill and `--pick-ink` text. In dark mode a hovered or focused row takes the accent at 20 percent over the page fill and `--page-ink` text, so the label never reads grey on grey.

Back: weight 300, `letter-spacing:.2px`, arrow dropped 1px to sit on the label line; the disabled state is opacity .4 with the default cursor and the title `No earlier page`.

Font switch: ON = `var(--font-ui)`, OFF = `var(--font-serif)`, and it drives body text and headings only. Every theme opens sans; a theme pick keeps the current font. The lede, `em` and callouts are serif italic in both positions. Code stays monospace; table headers, table cells and `em` inside a table stay UI sans in both positions.

Menus: `role="menu"` with `menuitemradio` rows. Picking a name applies it, switches to that mode, closes the menu and returns focus to the button. Opening focuses the checked row; arrows move, Home and End jump, Escape closes, a click outside closes.

A control is a native `<button>` or `<input>`, so Enter and Space work without handlers. Focus ring: 2px `--tb-ink`, 1px offset. `prefers-reduced-motion` stops the 250ms transitions.

Below 780px the bar wraps to two rows: height auto with a 44px minimum, 3px/10px padding, 4px gap, labels and dividers hidden and the sliders pushed to the second row by `.brk`.

Nothing is stored. A user mode or theme change rewrites the current history entry, so browser Back and a reload keep the mode and both names. Without a query a fresh entry follows the OS mode and the default names. The query carries mode, dark and light; font, sliders and print are not in it. Every local `.html` link also carries `via=1`, a marker read only by the back button; pages written before the marker must be regenerated for the button to stay active in Firefox.

### Mockup toolbar prototype

`mdconverter-mockup.html` in the repository root (ignored) carries the prototype toolbar and typography controls; the converter source, `docs/demo.html` and the appendices below stay on the current release until ported.

- Bar order: back, mode switch, font switch, theme foldout, standalone brightness slider, adjust foldout. No vertical divider bars.
- Buttons: 21px high, 11px/600, padding 0 8px, fold buttons 74px minimum, text vertically centred. Menus and panels start 23px below the button box (0.5px below the 24px bar).
- Theme foldout: rows 18px high at 11px, icons 13px in a left column. Row order: print friendly menuitemcheckbox with printer icon, divider, five dark names with a moon icon left of harbor, divider, four light names with a sun icon left of vercel. Picking a theme switches mode, closes the menu and returns focus; opening focuses the checked theme; arrows skip dividers and wrap; Escape and outside click close. Choosing a theme or the mode switch ends the print state.
- Brightness: -3..+3, step 1, 48px track, 16px thumb, readout; standalone in the bar. It shifts the on-screen print palette too, but `@media print` forces the unadjusted palette with `!important`, so it never prints.
- Adjust foldout: sat (-3..+3, step 1), bold (200-700, step 10), size (12.25-20, step 0.25). Labels sat/bold/size are 11px/700, icons 15px, readouts 10px, size shows two decimals without a unit. Panel: 366px wide, 8px horizontal padding, 10px row gap, 6px column gap, 16px thumb; below 780px fixed at 62px from the top, 10px from the right, width `min(366px, 100vw - 20px)`. Print, Escape and outside click behaviour matches the theme foldout; opening one foldout closes the other.
- Typography: bold sets body and heading weight and keeps h3, strong and th 200 heavier capped at 900 (`--mock-weight`, `--mock-weight-strong`); size scales content type by size/16 (`--mock-scale`) and leaves the toolbar fixed. Both print as set.
- Fonts: Geist normal for `--font-ui` and Geist Mono normal for `--font-mono`, embedded as base64 WOFF2 data URIs; no italic faces. Lede, `em` and callouts use `var(--font-serif)` italic; `em` inside a table stays UI sans and oblique.

---

## 5. Print

The toggle and `@media print` share the print palette.

- On screen with the toggle on: white page, black ink, `#333333` muted, `#9A9A9A` line, black accent. Brightness still shifts these greyscale values in the on-screen preview; saturation has no visible effect on the greyscale palette. `data-theme` keeps its value; the mode switch stays where it was.
- Selecting a theme or the mode switch ends the print state.
- Under `@media print` the toolbar and flyouts are hidden, `.wrap` fills the page with no padding, and the unadjusted print palette is forced with `!important`, which beats the inline theme properties. Brightness and saturation preview shifts therefore do not print.
- Typography controls remain in print: boldness, size and the font switch are content styles, not palette tokens, and the print stylesheet does not reset them.
- `break-inside: avoid` on the header, tables, pre blocks, callouts, kicker, lede and rules. Body uses `print-color-adjust: exact`.

---

## 6. OS-Aware Font Stacks

`data-os` is stamped on `<html>` by an inline `<head>` script. Three properties per OS:

| OS | `--font-ui` | `--font-serif` | `--font-mono` |
|---|---|---|---|
| **windows** | `"Segoe UI Variable Text", "Segoe UI", sans-serif` | `Georgia, "Times New Roman", serif` | `"Cascadia Mono", "Cascadia Code", Consolas, monospace` |
| **mac** | `-apple-system, "SF Pro Text", "Helvetica Neue", sans-serif` | `"New York", "Times New Roman", Times, serif` | `"SF Mono", Menlo, Monaco, monospace` |
| **ios** | `-apple-system, "SF Pro Text", "Helvetica Neue", sans-serif` | `"New York", Georgia, "Times New Roman", serif` | `"SF Mono", Menlo, monospace` |
| **android** | `Roboto, "Noto Sans", sans-serif` | `"Noto Serif", serif` | `"Roboto Mono", "Droid Sans Mono", "Noto Sans Mono", monospace` |
| **linux** | `Ubuntu, "Cantarell", "Noto Sans", sans-serif` | `"Liberation Serif", "Noto Serif", serif` | `"Ubuntu Mono", "DejaVu Sans Mono", monospace` |
| **unknown** | `"Segoe UI", Helvetica, Arial, sans-serif` | `Georgia, "Times New Roman", serif` | `"Cascadia Code", Consolas, monospace` |

No webfont is fetched. A missing face falls through the stack to the OS default.

---

## 7. Content

The document uses the six theme values and nothing else.

| Element | Rule |
|---|---|
| Header rule | 6px `--accent` top border |
| Kicker | UI font, 12px, uppercase, 0.22em, `--page-muted` |
| h1 | 38px/400, `--page-ink`; `h1 em` italic `--accent` |
| Lede | 18px serif italic `--accent`; `small` 12.5px UI font |
| h2 | 26px/400 `--page-ink`, 56px top margin; `.num` 14px `--accent` superscript |
| Section rule | 1px `--page-line` |
| h3 | 19px/600 `--page-ink` |
| Emphasis | `em` serif italic `--accent`; `strong` `--accent` 600 |
| Table | `--card` surface, 1px `--page-line` border |
| th | UI font, 12.5px uppercase `--page-muted` on `--card`; 2px `--accent` bottom rule |
| td | UI font, 14.5px `--page-ink`, 1px `--page-line` bottom border; `em` inside a table inherits the UI face |
| Callout | 4px `--accent` left border, `--card` fill, serif italic `--page-muted` |
| Inline code | Mono 13px, transparent fill, 1px `--page-line` border |
| Code block | Mono 13px, `--card` fill, 1px `--page-line` border |
| Lists | 8px item gap; markers `--accent` |

Breakpoint 620px: 18px side padding, h1 drops to 28px.

---

## 8. The Converter

`foton-md-html-converter-x64` reads `.md`/`.txt`, writes one self-contained page beside each source.

```bash
foton-md-html-converter-x64 [--target <path>] [--kicker <text>] [PATH...]
```

| Argument | Default | Meaning |
|---|---|---|
| `--target <path>` | cwd | Single `.md`/`.txt` file or directory. |
| `--kicker <text>` | empty | Small uppercase label above the body. |
| `PATH...` | none | Bare paths (drag-and-drop). Mutually exclusive with `--target`. |

**Output rules:** HTML next to source (no output-directory). `--target` file=folder=nonexistent/wrong-ext rules apply. Drag-and-drop: items processed in order; bad items skipped; exit 1 if any failed. Self-contained: all CSS/JS inline, nine themes, toolbar, OS-aware fonts, system preference detection, responsive (620px).

**Markdown:** the first `#` heading becomes the page title and is removed from the body; headings (h2 auto-numbered, every heading carries a GitHub-style slug id from its source text with `-1`/`-2` suffixes on repeats, plus 36px scroll margin under the toolbar), bold/italic/code inline, links, fenced code blocks, tables (header row), lists (indented items nest inside the parent item), callout blockquotes, horizontal rules (consumed), YAML front matter (skipped; `lede:` becomes the lede).

**Examples:**
```bash
foton-md-html-converter-x64
foton-md-html-converter-x64 --target C:\docs\notes.md
foton-md-html-converter-x64 --target C:\docs\ --kicker "Product Docs"
foton-md-html-converter-x64 "C:\docs\notes.md" "C:\docs\archive"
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
  <button class="tb-btn" id="print" type="button" aria-pressed="false" aria-label="Print friendly" title="Print friendly">
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M6 9V3h12v6"/>
      <path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/>
      <rect x="6" y="14" width="12" height="8" rx="1"/>
    </svg>
    <span>print friendly</span>
  </button>
  <span class="s" aria-hidden="true"></span>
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
  <span class="s" aria-hidden="true"></span>
  <div class="group">
    <button class="tb-btn fold" id="dark-theme" type="button" aria-expanded="false" aria-haspopup="true" aria-controls="dark-menu" title="Dark theme">dark theme</button>
    <div class="menu" id="dark-menu" role="menu" aria-label="Dark theme"></div>
  </div>
  <div class="group">
    <button class="tb-btn fold" id="light-theme" type="button" aria-expanded="false" aria-haspopup="true" aria-controls="light-menu" title="Light theme">light theme</button>
    <div class="menu" id="light-menu" role="menu" aria-label="Light theme"></div>
  </div>
  <span class="s" aria-hidden="true"></span>
  <span class="brk" aria-hidden="true"></span>
  <div class="sl">
    <svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1" aria-hidden="true">
      <rect x="1" y="1" width="10" height="10"/>
      <polygon points="1,1 11,1 1,11" fill="currentColor"/>
    </svg>
    <input type="range" id="brightness" min="-3" max="3" step="1" value="0" aria-label="Brightness">
    <span class="v" id="brightness-value" aria-hidden="true">0</span>
  </div>
  <div class="sl">
    <svg viewBox="0 0 12 12" fill="currentColor" aria-hidden="true">
      <circle cx="6" cy="3" r="1.8"/>
      <circle cx="3.5" cy="7.5" r="1.8"/>
      <circle cx="8.5" cy="7.5" r="1.8"/>
    </svg>
    <input type="range" id="saturation" min="-3" max="3" step="1" value="0" aria-label="Saturation">
    <span class="v" id="saturation-value" aria-hidden="true">0</span>
  </div>
</div>
```

## Appendix B. Toolbar CSS (verbatim)

```css
#tb{position:fixed;top:0;left:0;right:0;height:24px;z-index:10;display:flex;align-items:center;justify-content:flex-end;gap:7px;padding:0 28px;background:var(--page-bg);color:var(--tb-ink);font:10px/1 var(--font-ui);user-select:none;transition:background .25s,color .25s}
#tb .s{width:1px;height:12px;background:var(--tb-line)}
#tb .tb-btn{display:inline-flex;align-items:center;justify-content:center;gap:4px;height:18px;padding:0 6px 3px;cursor:pointer;color:inherit;background:transparent;border:1px solid var(--tb-line);border-radius:2px;white-space:nowrap}
#tb .tb-btn svg{width:13px;height:13px}
#tb .tb-btn:disabled{opacity:.4;cursor:default}
#tb .tb-btn.back{font-weight:300;letter-spacing:.2px;margin-right:auto}
#tb .tb-btn.back svg{transform:translateY(1px)}
#tb .brk{display:none}
#tb .tb-btn.on{background:var(--tb-ink);color:var(--page-bg);border-color:var(--tb-ink)}
#tb .tb-btn.fold{min-width:68px}
#tb .tb-btn.fold::after{content:"";width:0;height:0;margin-left:4px;border-left:3px solid transparent;border-right:3px solid transparent;border-top:4px solid currentColor}
#tb .group{position:relative;display:inline-flex}
#tb .menu{display:none;position:absolute;top:21px;right:0;z-index:20;flex-direction:column;min-width:100%;padding:2px;background:var(--page-bg);border:1px solid var(--tb-line);border-radius:2px}
#tb .menu.open{display:flex}
#tb .menu button{height:16px;padding:0 6px;cursor:pointer;text-align:left;font:inherit;color:inherit;background:transparent;border:0;border-radius:1px;white-space:nowrap}
#tb .menu button:hover,#tb .menu button:focus-visible{background:var(--tb-line)}
html[data-theme="dark"] #tb .menu button:hover:not([aria-checked="true"]),
html[data-theme="dark"] #tb .menu button:focus-visible:not([aria-checked="true"]){background:color-mix(in srgb,var(--accent) 20%,var(--page-bg));color:var(--page-ink)}
#tb .menu button[aria-checked="true"]{background:var(--accent);color:var(--pick-ink)}
#tb .toggle{position:relative;width:44px;height:20px;padding:0;cursor:pointer;background:transparent;border:0;color:inherit}
#tb .toggle-thumb{position:absolute;top:2px;left:5px;width:16px;height:16px;border-radius:2px;background:var(--thumb);border:1px solid var(--thumb-line);transition:transform .25s cubic-bezier(.4,0,.2,1),background .25s,border-color .25s}
#tb .toggle.on .toggle-thumb{transform:translateX(17px)}
#tb .toggle svg{position:absolute;top:50%;width:12px;height:12px;transform:translateY(-50%);pointer-events:none;transition:opacity .25s}
#tb .toggle .ico-l{left:7px;opacity:1}
#tb .toggle .ico-r{right:8px;opacity:.45}
#tb .toggle.on .ico-l{opacity:.45}
#tb .toggle.on .ico-r{opacity:1}
#tb .sl{display:inline-flex;align-items:center;gap:4px}
#tb .sl svg{width:10px;height:10px;flex-shrink:0}
#tb .sl input[type=range]{-webkit-appearance:none;appearance:none;width:48px;height:3px;padding:0;margin:0;cursor:pointer;outline:none;background:var(--tb-line);border:1px solid var(--tb-line);border-radius:2px}
#tb .sl input[type=range]::-webkit-slider-thumb{-webkit-appearance:none;appearance:none;width:10px;height:10px;background:var(--page-bg);border:1px solid var(--tb-ink);border-radius:2px;cursor:pointer}
#tb .sl input[type=range]::-moz-range-thumb{width:10px;height:10px;background:var(--page-bg);border:1px solid var(--tb-ink);border-radius:2px;cursor:pointer}
#tb .sl .v{min-width:14px;text-align:center;font-variant-numeric:tabular-nums}
#tb .tb-btn:focus-visible,#tb .toggle:focus-visible,#tb .sl input:focus-visible,#tb .menu button:focus-visible{outline:2px solid var(--tb-ink);outline-offset:1px}
@media(max-width:780px){
  #tb{height:auto;min-height:44px;flex-wrap:wrap;justify-content:flex-start;padding:3px 10px;gap:4px}
  #tb .s{display:none}
  #tb .tb-btn span{display:none}
  #tb .tb-btn.back{margin-right:0}
  #tb .brk{display:block;flex-basis:100%;height:0}
}
@media(prefers-reduced-motion:reduce){#tb *{transition:none!important}}
```

## Appendix C. Scripts

The head boot script reads the mode query and sets the mode and the sans default before paint:

```js
(function(){
  var p=/[?&]mode=(dark|light)\b/.exec(window.location.search||'');
  var mq=window.matchMedia&&window.matchMedia('(prefers-color-scheme: dark)');
  var root=document.documentElement;
  root.setAttribute('data-theme',p?p[1]:(mq&&mq.matches?'dark':'light'));
  root.setAttribute('data-font','sans-serif');
  root.setAttribute('data-print','off');
})();
```

The init script passes the query names into the toolbar and follows the OS only without a query:

```js
(function(){
  var params=LinkState.readParams()||{};
  var manual=!!(params.mode||params.dark||params.light);
  MenuBar.init({
    mode:params.mode||undefined,
    dark:params.dark||undefined,
    light:params.light||undefined,
    manual:manual,
    onChange:function(state){
      ThemeEngine.apply(state);
      LinkState.syncLinks(state);
      if(MenuBar.isManual())LinkState.syncUrl(state);
    }
  });
  var backBtn=document.getElementById('back');
  if(backBtn){
    var syncBack=function(){
      var nav=window.navigation;
      var can;
      if(nav&&typeof nav.canGoBack==='boolean'){
        can=nav.canGoBack;
        // Firefox gives each file:// page its own origin, so a page opened
        // from a local link reports no back entry. The via marker proves the
        // link; history.length proves it did not open in a new tab.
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

`src/js/link_state.rs` reads `mode`, `dark` and `light` from the query, checks the names against `ThemeEngine.THEMES` and rewrites every local `.html` link on each mode or theme change with a theme query plus `&via=1`; `#`, `//`, scheme URLs and non-`.html` paths are left alone. `syncUrl` rewrites the current entry after a manual pick and keeps `via=1` if the entry had it. `src/js/theme_engine.rs` holds the theme table and the apply path; `src/js/menubar.rs` holds the controls, menus and sliders. All are embedded verbatim in every page.

## Appendix D. Content CSS (verbatim)

```css
*{box-sizing:border-box}
.wrap{max-width:990px;margin:0 auto;padding:64px 32px 96px}
header{border-top:6px solid var(--accent);padding-top:28px;margin-bottom:8px;transition:border-color .25s}
.kicker{font-family:var(--font-ui);font-size:12px;letter-spacing:.22em;text-transform:uppercase;color:var(--page-muted);margin:0 0 14px;transition:color .25s}
h1{font-size:38px;font-weight:400;line-height:1.2;color:var(--page-ink);margin:0 0 12px;letter-spacing:-.01em;transition:color .25s}
h1 em{font-style:italic;color:var(--accent);transition:color .25s}
.lede{font-family:var(--font-serif);font-size:18px;line-height:1.5;color:var(--accent);margin:0 0 4px;font-style:italic;transition:color .25s}
.lede small{display:block;font-style:normal;font-family:var(--font-ui);font-size:12.5px;color:var(--page-muted);margin-top:10px;transition:color .25s}
h2{font-size:26px;font-weight:400;color:var(--page-ink);margin:56px 0 6px;letter-spacing:-.01em;transition:color .25s}
h2 .num{font-family:var(--font-ui);font-size:14px;color:var(--accent);vertical-align:super;margin-right:8px;transition:color .25s}
h2+.rule{height:1px;background:var(--page-line);margin:0 0 22px;transition:background .25s}
h3{font-weight:600;color:var(--page-ink);font-size:19px;margin:26px 0 6px;transition:color .25s}
h1,h2,h3,h4,h5,h6{scroll-margin-top:36px}
p{margin:0 0 16px}
em{font-family:var(--font-serif);color:var(--accent);transition:color .25s}
strong{color:var(--accent);font-weight:600;transition:color .25s}
table{width:100%;border-collapse:collapse;margin:20px 0 28px;background:var(--card);border:1px solid var(--page-line);transition:background .25s,border-color .25s}
th,td{text-align:left;padding:10px 14px;vertical-align:top}
th{font-family:var(--font-ui);font-size:12.5px;letter-spacing:.04em;text-transform:uppercase;color:var(--page-muted);background:var(--card);border-bottom:2px solid var(--accent);font-weight:600;transition:background .25s,color .25s,border-color .25s}
td{font-family:var(--font-ui);font-size:14.5px;border-bottom:1px solid var(--page-line);color:var(--page-ink);transition:background .25s,border-color .25s,color .25s}
table em{font-family:inherit}
tr:last-child td{border-bottom:none}
.callout{border-left:4px solid var(--accent);background:var(--card);padding:16px 20px;margin:22px 0;font-family:var(--font-serif);font-style:italic;color:var(--page-muted);transition:background .25s,border-color .25s,color .25s}
.callout strong{font-family:var(--font-ui);font-style:normal}
ul,ol{margin:0 0 18px;padding-left:26px}
li{margin:0 0 8px}
li::marker{color:var(--accent)}
code{font-family:var(--font-mono);font-size:13px;background:transparent;color:var(--page-ink);border:1px solid var(--page-line);padding:1px 5px;border-radius:3px;transition:background .25s,color .25s,border-color .25s}
pre{background:var(--card);color:var(--page-ink);border:1px solid var(--page-line);padding:16px 20px;border-radius:4px;overflow-x:auto;margin:18px 0 24px;font-family:var(--font-mono);font-size:13px;line-height:1.6;transition:background .25s,color .25s,border-color .25s}
pre code{background:none;color:inherit;border:0;padding:0}
@media(max-width:620px){.wrap{padding:66px 18px 72px}h1{font-size:28px}}
```
