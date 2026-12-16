# Audit record: foton-md-html-converter 1.10.0

The one living audit document for this audit (audit-process-manual.md step 0).
Findings from steps 1 and 2 land here, dispositions from step 3, fix commits
from step 4 ticked per batch. Immutable once closed at step 5.

## Scope header

- Component boundary: the converter binary and everything that ships and runs
  with it - src/ (Rust crate foton-md-html-converter, version 1.10.0),
  src/assets/fonts/ embedded in the page, installer/ (Inno Setup script and
  build-installers.ps1, including generated setup files), the built release
  binaries (five targets), the GitHub release assets for v1.10.0, and the
  tracked docs/ site (index, about, demo, screenshots) plus installer/about.html.
- Out of scope: fonts/ (root Geist source archives, font sheets and notes;
  user directive 2026-12-16), kanban/ (user directive 2026-12-16),
  my-machine-private.md (ignored machine facts), the user's installed app and
  local x64 copies (never touched, binding rule), .git/ internals.
- Passes: one pass over the whole component (step 1 fits one session);
  steps 0, 2, 3, 4 and 5 run once over the whole scope. Four lenses per pass:
  security, compliance, performance, quality (manual, Scope and passes).
- Freeze: between the start of step 1 and plan acceptance the tree is frozen;
  only reproduction tooling may be added, outside audit/.
- Baseline: main at a882c1c, annotated tag v1.10.0 on the same commit, even
  with origin/main; version 1.10.0 in src/Cargo.toml and src/build.rs
  (1.10.0.0); Cargo.lock committed. Next release after this audit bumps the
  version again and gives the macOS CI job its chance (user direction
  2026-12-16); v1.10.0 shipped six assets with no macOS binary.
- Pace: zippy (user direction 2026-12-16). Reduced lists, no gold-plating.

## Step 0 pre-prep checks (2026-12-16)

### Git and workspace

- HEAD a882c1c == origin/main == tag v1.10.0 target (verified with
  git fetch origin --tags, rev-list 0/0, ls-remote). Nothing uncommitted on
  tracked files; only untracked audit/ (the process manual and this record).
- Ignored items only: kanban/, my-machine-private.md, releases/. No
  src/target (absent since the 2026-12-16 cleanout), no scratch folders.
- Object store pruned: git count-objects -v shows 0 loose objects, 1 pack
  (19,363 KiB), garbage 0; git fsck --unreachable prints nothing. No prune
  action needed.
- Everything committed and pushed: yes for tracked files. This record and
  the manual stay untracked until the user asks for a commit.

### Shipped artifacts (prep inventory; step 1 runs the format checks)

- releases/ holds the six published v1.10.0 assets; every local SHA-256
  matches the GitHub release digest (gh release view v1.10.0 --json assets):
  foton-md-html-converter-x64.exe ca17e7a4...880, arm64.exe fe54657f...ec0,
  windows-x86_64-setup.exe 2ac3ef56...327, windows-aarch64-setup.exe
  e41298a1...59d, linux-x64 2504b157...9ed1, linux-arm64 10df26cc...6976.
  Sizes on disk equal the published asset sizes. No macOS asset in v1.10.0.
- GitHub Pages (main /docs) byte-identical to local for index.html,
  about.html, demo.html, readme-hero.png, readme-menu-dark.png,
  readme-sliders.png, readme-bar-dark.png, demo-print.png (SHA-256 compared
  2026-12-16).

### Documents matched to code

- README.md: themes (10, order, harbor/vercel defaults), toolbar claims
  (780px wrap, bold 200-700 step 10, size 12.25-20 step 0.25, query params,
  via marker, nothing stored), CLI table (--target/--kicker/PATH, exit 0/1,
  folder scan one level), markdown table, install table (five binaries,
  per-user setup facts), file table, check commands. Cross-checked against
  src/main.rs, src/io/files.rs, src/js/theme_engine.rs (THEMES at lines
  114-129), src/css/toolbar.rs (24px bar, 21px buttons, 74px fold min, 23px
  flyout top, 366px panel, 62px mobile flyouts, max-width 780px),
  src/css/content.rs (620px breakpoint). No discrepancy found in step 0.
- CHANGELOG.md: 1.10.0 section matches the code above; older entries are
  history and are not current-behavior claims. No stale version claim:
  versions present are the changelog headings 1.10.0 down to 1.4.0 only.
- docs/foton-md-html-converter-user-manual.md: foldout order, ranges, print
  behavior, per-view state, shared names. Matches code as checked for
  README.md. No discrepancy found in step 0.
- docs/demo.html: unmodified converter output, 229,120 bytes, 1,251 lines,
  SHA-256 9EE335953F34EBF4741F7C697097FE449461DC47318D23308676A3BC5F8C6F0C.
  21 docs PNGs on disk (11 readme-*, 10 demo-*); dimensions match the
  handoff/stated crops (readme 1200x820, demo 1200x1080, bars 1600x48,
  menu-dark 880x500, sliders 920x280). All 11 readme images referenced by
  docs/about.html (sibling paths) and installer/about.html (docs/ paths)
  exist; the two about pages differ only in the intended wording
  (repository-root vs install-folder line, checked by diff).
- src/assets/fonts/: Geist[wght].woff2 69,764 bytes, GeistMono[wght].woff2
  71,196 bytes, OFL.txt 4,384 bytes - sizes as stated in the handoff.
- Test count: 86 #[test] attributes across src/ (grep count per file sums
  to 86), matching the handoff; tracked docs state no test count.
- fonts/ and kanban/: excluded by user directive; not matched, not checked.

- docs/html-style-css-specsheet.md: appendices A-E are source-verbatim
  (exact-text extraction of each Rust raw-string const vs the doc fence;
  appendix E tail vs THEME_BASE and head vs the generated @font-face template
  in theme.rs, declared base64 elision excluded). Theme table (10 themes x 6
  values) matches THEMES in theme_engine.rs:114-129. Sections 1-3, 5-7 match
  (defaults, tokens, pick-ink 0.179, brightness/saturation formulas, print
  layout-only, fonts/OS stacks, content rules). Five prose discrepancies,
  each verified against source in step 0:
  1. specsheet:110 says "five generated light rows"; generation skips print
     (menubar.rs:185), so four generated light rows. The specsheet itself
     says "remaining four" at line 96.
  2. specsheet:93 back-button enable condition omits the third fallback:
     when the Navigation API canGoBack boolean is absent, enabled =
     history.length > 1 regardless of protocol/via (init.rs:29-31).
  3. specsheet:102 claims shared hover/focus/active/disabled states for
     .tb-btn; toolbar CSS defines :disabled (toolbar.rs:17) and
     :focus-visible (toolbar.rs:95) but no .tb-btn:hover or :active rule.
  4. specsheet:102 calls the fold caret "3x4px"; source borders are 3px
     transparent left/right plus 4px top (toolbar.rs:23-26), a 6x4px
     bounding triangle.
  5. specsheet:122-123 quote the bold/size readouts without class="v";
     source markup carries class="v" (html/toolbar.rs:76,85; appendix A
     has it, the prose snippets omit it).
  Section 8 converter claims: CLI, exit behavior and folder scan verified
  against main.rs and io/files.rs; heading slug, section numbering, callout
  and lede verified against parser/markdown.rs (heading_anchor line 60,
  split_title 234, extract_lede 264). simpleflow interoperability claims
  (specsheet:3,33-37) are not verifiable in this repo - that table lives in
  the other project by design.

- docs/md-to-styled-html-converter-expanded-manual.md. Verified against
  code in step 0 (main.rs, lib.rs, io/, parser/markdown.rs, css/theme.rs,
  build.rs, build.yml, gh run 49844154385):
  6. :61 drag-drop bad item "skipped silently" contradicts its own :38 and
     the code: err! prints on Linux/macOS (lib.rs:17-22); silent on Windows.
  7. :79 front matter "(skipped silently)" - a lede: line is extracted
     (markdown.rs:264-280), passed (convert.rs:36) and rendered (builder).
  8. :105 title rule oversimplified: only a `# ` line that is the first
     non-empty block after front matter becomes title/h1 (markdown.rs:
     248-259). Otherwise the file stem is the tab title - except six
     hard-coded file names whose tab title is overridden by title_for()
     (convert.rs:5-15,24-34). That override is undocumented in README.md:137
     and the user manual too.
  9. :112 print "strips the page margins" - @page{margin:12mm} remains
     (theme.rs:69); only .wrap padding resets. Same phrasing at README.md:61
     and user-manual:103.
  10. :130 and :155 place TITLE_MAP in src/io/files.rs - no such symbol
      exists; files.rs holds only collect_source_files (files.rs:6-23). The
      map is title_for() in src/io/convert.rs:5-15.
  11. :174 "All five target builds build clean in CI" is false for the
      v1.10.0 run 49844154385: macos-arm64 and windows-installers cancelled
      (gh run view), four of five targets built.
  12. Unverifiable from this repo: Python v7 equivalence (:135,:175), the
      windres-vs-SDK-rc distinction (:183; build.rs is one winresource path,
      build.rs:3-25) and the simpleflow nine-name match (:116; names do
      match theme_engine.rs:116-127 internally).
- docs/performance-benchmark-report.md: historical, reads as current.
  Dated 2026-09-04 (:3); old binary 87a89c0 is version 1.3.1 (git show),
  63 commits behind HEAD. Its "~21 KB" page shell (:17) predates the
  embedded Geist fonts (demo.html is now 229,120 bytes including both
  WOFF2). :25 medium total "4.90 MB" contradicts :26: 51.2 KB x 100 and
  512 KB x 10 are the same byte total, stated as 4.88 MB at :26.
  Methodology, corpus and raw timings (:5-9,:28,:32,:37) are not in this
  repo (SPEEDTEST-METHODOLOGY lives outside it), and :4 names a Windows GNU
  build while CI ships MSVC only (build.yml:57,63).
- installer/build-installers.ps1 and .iss: :3 comment demands Inno Setup
  6.3+ for arm64 but any Inno Setup 6 ISCC.exe is accepted (:33-42); CI
  installs unpinned innosetup via choco and only prints the version
  (build.yml:155-158). :26 default DistDir releases\v$Version does not
  match the flat releases/ folder on disk, so a bare run throws at :30;
  CI passes -DistDir releases (build.yml:162).
- .github/workflows: build.yml matches the handoff binding rules (check
  job, five-target matrix, smoke per target, 7-day retention, installers
  job needs build). Unverifiable/hygiene: cache-cleanup.yml:22-24 states an
  account-wide 500 MB quota as fact (external policy, not in repo);
  floating runner labels (windows-latest, macos-latest, ubuntu-latest)
  assume the arch mapping without assertion.

Step 0 complete 2026-12-16. Workspace clean, git pruned and pushed, this
record open. Step 1 (code-first pass) has not started; the tree freezes when
it does. Severity sections below stay empty until steps 1-2 record findings;
the numbered step 0 discrepancies above are the prep list for triage.

Doc fixes applied 2026-12-16, same day: items 1-5 and the section 5 tail
(specsheet); 6, 7, 10, 11 (expanded manual) plus the item 8 title rule and
item 9 print phrasing in README.md, the user manual and CHANGELOG.md;
performance report historical banner and the :25 total; installer comment
and default DistDir (flat releases/); cache-cleanup quota comment. Left for
steps 1-3: the title_for() hard-coding itself (item 8 code side), the
unverifiable Python v7 / windres / simpleflow claims (items 12, specsheet
interop), perf methodology records, and floating runner labels.

## Findings

### Critical

### High

### Medium

### Low

### Note
