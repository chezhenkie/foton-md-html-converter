# Build Plan: Geist Toolbar Integration, Docs, Audit and Release

## Goal

Integrate the prototype in root `mdconverter-mockup.html` into the converter source and output, finish the documentation, run the final audit and publish the next release.

Next session starts from this plan plus `mdconverter-mockup.html` (root, ignored by `/*.html`) and the existing handoff.

## Current State

- HEAD `eab6b7a` on `main`, equal to `origin/main`. It adds the complete `fonts/` folder: `fonts/geist/` and `fonts/geist-mono/` with official zips, `OFL.txt` copies, `fontsheet-*.html/png` and the research notes; root `fonts/` has `fontsheet-template.html/png`, `template-info.md` and `woff-fonts-readme.md`.
- `mdconverter-mockup.html` is the working prototype (230,889 bytes; Geist normal + Geist Mono normal only, both base64 WOFF2 `@font-face`). It is based on `docs/demo.html` with mockup content, the new toolbar and the typography controls.
- Uncommitted tracked doc edits from this session: `docs/html-style-css-specsheet.md`, `docs/foton-md-html-converter-user-manual.md`, `docs/md-to-styled-html-converter-expanded-manual.md`. Keep and finish them; they are not committed.
- Converter source `src/`, `docs/demo.html`, `docs/index.html`, `docs/about.html`, `installer/about.html`, README, CHANGELOG and screenshots still show the previous toolbar and OS font stacks.
- Binding rule: NEVER touch the user's installed app or installed copies. Release work builds and uploads assets only; the user updates their own install.

## Decisions Locked in the Mockup

### Fonts and Typography

- Embed Geist normal and Geist Mono normal as base64 WOFF2 data URIs inside inline CSS. Source files: `Geist[wght].woff2` (69,764 bytes) from `fonts/geist/geist.zip` and `GeistMono[wght].woff2` (71,196 bytes) from `fonts/geist-mono/geist-mono.zip`.
- No italic faces are embedded. `--font-ui: "Geist", ui-sans-serif, system-ui, sans-serif`; `--font-mono: "Geist Mono", ui-monospace, SFMono-Regular, "Roboto Mono", Menlo, Consolas, monospace`. `--font-serif` stays the OS stack; lede, `em` and callouts use `var(--font-serif)` italic; `em` inside a table stays UI sans and oblique.
- OFL 1.1 applies. Both `fonts/geist/OFL.txt` and `fonts/geist-mono/OFL.txt` exist and are identical. Integration must carry the copyright notice and license with the embedded font copies (for example an HTML comment and/or license credit in README/about pages) and keep the source license files beside the packaged font assets.
- Header top accent rule in mockup is 3px (halved from 6px); update specsheet/content CSS when porting.
- New typography state: defaults `--mock-weight: 400`, `--mock-weight-strong: 600`, `--mock-scale: 1`. Bold slider range 200-700 step 10 sets body and heading weight; `h3`, `strong` and `th` stay 200 heavier, capped at 900. Size slider range 12.25-20 step 0.25 sets scale = size/16 and scales content font sizes via `calc(px * var(--mock-scale))`: kicker 12, lede 18, lede small 12.5, h1 38, h2 26, h2 .num 14, h3 19, th 12.5, td 14.5, code/pre 13, mobile h1 28. Toolbar keeps its own sizes. Readouts: bold integer, size `toFixed(2)` with no unit. Reset on reload; nothing stored.

### Toolbar

- Fixed 24px bar, 28px inset, 7px gap, fill `var(--page-bg)`, no bottom divider, no vertical divider bars (`.s` markup and CSS removed). Order: back (left, `margin-right: auto`), mode toggle, font toggle, theme foldout, `.brk` break, standalone brightness slider, adjust foldout.
- Mode and font toggle switches and brightness slider styling are user-tuned: do not restyle them. Preserve 44x20 toggles, 16px thumbs, thumb travel 17px, brightness 48px track and its split-square icon. All range thumbs are 16x16 (was 10x10).
- Text buttons `.tb-btn`: 21px high, 11px/600, padding `0 8px`, border 1px, radius 2px, gap 4px, vertically centred. Back stays weight 300. Fold buttons `min-width: 74px`, caret 3x4px triangle. Hover/focus/active/disabled states and focus ring unchanged. On <=780px back/print label spans hide, layout wraps to two rows (toolbar height measured 56px), `.brk` forces the break.
- Menus and panels open at `top: 23px` (0.5px below the bar) desktop. On <=780px both are `position: fixed; top: 62px; right: 10px; left: auto`, theme menu `min-width: 0`, adjust panel width `min(366px, 100vw - 20px)`.

### Theme Foldout

- Button `#theme-btn` text `theme`, title `Dark and light themes`, `aria-expanded`, `aria-haspopup`, `aria-controls="theme-menu"`. Menu `#theme-menu` `role="menu"`, `aria-label="Theme"`.
- Row order: `#print` (`role="menuitemcheckbox"`, printer SVG in `.menu-ico` left + `print friendly`), `.menu-sep` separator, five dark rows, `.menu-sep` separator, four light rows (vercel, tokyonight, cursor, orng).
- Dark first row harbor carries the moon SVG icon; light first row vercel carries the sun SVG icon; other theme rows have an empty 13px `.menu-ico` gutter so labels align. Rows are 18px high, 11px font, flex align centre, gap 6px, padding `0 8px`; separators 1px `--tb-line`, 3px vertical margin.
- Print row toggles print state, sets `aria-checked`, closes the menu and focuses `#theme-btn`; selecting a theme ends print state. Theme rows are `menuitemradio`; only the active mode's selected theme is `aria-checked="true"`; picking calls `setTheme`, closes menu, returns focus.
- Opening focuses the checked `menuitemradio` row (fall back to first row). ArrowUp/Down wrap, Home/End jump, skipping separator divs; Escape closes and focuses `#theme-btn`; outside click closes; clicking adjust closes theme menu and vice versa.

### Adjust Foldout

- Button `#adjust-btn` text `adjust`, title `Saturation, boldness and size`, `aria-expanded`, `aria-haspopup`, `aria-controls="adjust-panel"`. Panel `#adjust-panel` `role="group"`, `aria-label="Saturation, boldness and size"`.
- Panel desktop: width 366px, padding `10px 8px`, gap 10px, display none/flex, absolute top 23px right 0, background page bg, border 1px, radius 2px, z-index 20. Rows flex, gap 6px, min-height 16px. Icons 15x15; labels 11px/700 width 42px; inputs flex 1 width auto min-width 0; readouts flex none min-width 48px, 10px, right aligned, tabular.
- Rows:
  - `sat`: label for `#saturation`; range min -3 max 3 step 1 value 0; readout `#saturation-value`; three-dot icon.
  - `bold`: label for `#mock-weight`; range min 200 max 700 step 10 value 400; readout `#mock-weight-val` (output for); filled bold B SVG path (`fill-rule="evenodd"`, `fill="currentColor"`).
  - `size`: label for `#mock-size`; range min 12.25 max 20 step 0.25 value 16; readout `#mock-size-val` (output for); double-A SVG icon.
- JS applies root CSS vars on input; mutual exclusion with theme menu; outside click not inside `#adjust-group` closes; Escape closes and focuses `#adjust-btn`. Panel height 90px desktop. No unit on size readout.

### Print Behaviour

- Print friendly lives only in the theme menu; there is no print button in the bar. Print state sets `data-print="on"`; clicking print closes the menu; picking a theme or toggling mode ends print state.
- On-screen print preview: print tokens are computed from base print colours (`#FFFFFF`, `#000000`, `#333333`, `#9A9A9A`) through `adjustColor(hex, brightness, saturation)`, so the brightness slider visibly shifts the preview; saturation has no visible effect on greyscale. Theme data attributes stay unchanged.
- `mdconverter-mockup.html` keeps the fixed base tokens in `:root` as `--print-bg`, `--print-ink`, `--print-muted`, `--print-line`.
- Actual print: `@media print` hides the whole `#tb` (all foldouts are children), `.wrap` fills page with no padding, and forces unadjusted print tokens with `!important`, so brightness/saturation preview shifts never print.
- Typography prints: boldness, size and font switch are content styles and are not reset by `@media print`; bold and size apply to actual print.
- Existing print break rules keep: `break-inside: avoid` on header, tables, pre, callouts, kicker, lede, rules; `print-color-adjust: exact`.

## Work Plan

### 1. Port Fonts and Toolbar into Source

- Add the two upright WOFF2 files (and OFL.txt) as crate assets under `src/` so the binary and output stay self-contained; base64-encode once at startup (or embedded const) and build the two `@font-face` rules in the theme CSS. Keep output page size near the mockup (~230KB).
- Update `src/css/theme.rs` with the two `@font-face` rules, Geist/Geist Mono variable overrides, 3px header rule and typography calc rules; preserve OS `--font-serif` stacks.
- Update `src/html/toolbar.rs` markup: remove print button and `.s` spans/dividers; add theme foldout with static print row + separator + empty menu; add adjust foldout with sat/bold/size rows and SVG icons; keep toggles and brightness markup/styles as tuned.
- Update `src/js/menubar.rs`: combined theme menu build (themes, icons, separators, `data-mode`/`data-name`), print row handling (`menuitemcheckbox`/`aria-checked`, close menu + focus), focus/arrow/Home/End/Escape/outside handling skipping separators, mutual close with adjust; keep back/mode/font/print/theme/linky behaviour.
- Update `src/js/theme_engine.rs`: print branch computes preview tokens via brightness/saturation and keeps base `--print-*` tokens; non-print path unchanged. Confirm `@media print` important overrides stay in theme CSS.
- Add/adjust typography slider JS (separate init script or MenuBar) with defaults 400/16.00, ranges, CSS vars, readouts, no storage; ensure font switch works with weight/size; ensure theme/mode picks keep typography state.
- Update tests in `src/html/builder.rs`, `src/css/toolbar.rs`, `src/js/menubar.rs`, parser unchanged; cover combined menu, print row, icon gutter, slider ranges/readouts, print token math, toolbar markup order, mobile CSS rules.
- Keep `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` clean; run from `src/`.

### 2. Documentation and Assets

- Finish `docs/html-style-css-specsheet.md`: replace old Section 4 toolbar table/descriptions with the final design; update Section 3/5 print rules (already partly edited); update Section 6 fonts and no-webfont line to embedded Geist/Geist Mono plus OS serif; update Section 7 header rule 3px and typography controls; rewrite Appendix A markup, Appendix B CSS, Appendix C scripts and Appendix D content CSS verbatim to match source; remove stale "Mockup toolbar prototype" placeholder after port or fold it into the main spec.
- Keep and verify this session's edits in `docs/foton-md-html-converter-user-manual.md` and `docs/md-to-styled-html-converter-expanded-manual.md`; align with final implementation details.
- Update `README.md`: toolbar and print paragraphs, feature list, fonts/license attribution (OFL 1.1 Geist/Geist Mono), limits/settings reset note, file list; refresh `docs/readme-*.png`, `docs/demo-*.png` from the rebuilt demo using the screenshot recipe.
- Rebuild `docs/demo.html` from the converter (must remain unmodified output); sync `docs/index.html`, `docs/about.html`, `installer/about.html` shells and offline wording (no network requests; embedded Geist/Geist Mono; no "no webfonts" claim); update `docs/index.html` docs table if files/pages change.
- Add OFL notice/credit in output/repo appropriate place; ensure `OFL.txt` files remain tracked with font assets.
- Add CHANGELOG entry; bump version in `src/Cargo.toml`, `src/Cargo.lock`, `src/build.rs` FileVersion/ProductVersion only after user chooses bump (suggest next minor, e.g. 1.10.0); no README version badge.

### 3. Final Audit

- Run browser probes/headless Chromium on mockup/demo and built page: faces load from file://, no network; Geist body/headings, Geist Mono code, serif italic lede/em/callout, table em UI sans; weights/size scaling and readouts at min/default/max; print preview brightness changes, print PDF excludes toolbar/foldouts and ignores brightness, bold/size print; print friendly row checked/focus/close; theme menu order/separator/icons/checked/arrows/Escape/outside; adjust foldout mutual close/Escape/outside; mobile <=780 flyouts below toolbar inside viewport at 320/375; dark and light themes, URL query reachability, back button `via`, no storage.
- Code: fmt, clippy, tests, output size, binary smoke conversions for targets, installers build/version checks; check docs consistency (specsheet, manuals, README, demo, about/index, screenshots).
- Confirm user-tuned toggles and brightness button appearance untouched.

### 4. Release

- Commit and push after user instruction; annotated tag; CI builds all five targets and both Windows installers; download assets into `releases/` replacing previous release files; verify checksums/sizes; publish release notes in established format; update handoff/board. Never modify the user's installed app or installed copies.

## Open Decisions Before Port

- Version bump number (minor release expected).
- OFL notice placement in generated HTML (full comment vs concise notice; source OFL.txt must ship).
- Whether header accent rule 3px is adopted in converter spec/content (mockup uses 3px; specsheet currently still says 6px).
- Confirm boldness/size reset on reload (mockup resets; existing rule says font and sliders reset, no storage).
- Confirm public README/screenshots are refreshed in the integration change rather than earlier.
