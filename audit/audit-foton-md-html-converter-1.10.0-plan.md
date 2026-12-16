# Audit plan: foton-md-html-converter 1.10.0 (Step 3 triage)

Status: triage complete 2026-12-16, awaiting user acceptance. This document becomes immutable at acceptance. Source of findings: audit/records/foton-md-html-converter-1.10.0-record.md (Steps 1-2, scope header binding). Every Step 1+2 finding maps to exactly one item below, one rejected line, or one recorded-risk line. Step 0 items 1-12 were closed by the document fixes in commit b37c5d4 and are not re-opened; their leftovers appear as findings in the record and are mapped here. Dispositions are ticked in the record; accepted findings stay unticked there until Step 4 ticks them with fix commits.

Totals: 27 findings = 13 accepted (8 items) + 3 rejected + 11 recorded risk.

## Trust-boundary decisions (govern all items)

- Markdown content is untrusted input to the generated page. The author of a .md file and the reader of the .html file can differ, so every sink that splices source text into HTML is in scope (P-01, P-03).
- The converter process itself, run by the user on the user's machine, is not a security boundary. Resource exhaustion by a huge input file the user chose to convert is recorded risk (RR-03), not a fix item.
- The silent Windows GUI is a documented product design (README.md:13,139; expanded manual:38), not a defect to engineer around in this audit (RR-01).
- Effects needing write access to the user's own config, temp, or install folders do not cross a boundary. No finding needed that precondition except where stated; the same-stem overwrite is documented intended behavior (R-01).

## Accepted items

### P-01 - Sanitize generated-HTML injection sinks (parser)

- Severity: High. Closes: Step 1 High fence-language injection; Step 1 Medium link-scheme passthrough.
- Trigger/precondition: victim converts an untrusted .md and opens the .html (fence language executes on open; scriptable link schemes on click).
- Change: escape or restrict the fence language string at emission so it cannot leave the class attribute, and refuse scriptable URL schemes (javascript:, data:, vbscript:) in inline links under case/space variation, leaving the link text as plain text. Normal languages and http/https/mailto/relative/anchor links unchanged.
- Files: src/parser/markdown.rs, src/parser/inline.rs (tests inline).
- Document sentences: none; README.md:148-149 remain true.
- Proof: targeted tests (fence language containing quote, angle brackets, and a script tag; link URLs with javascript:/data:/vbscript: in mixed case and leading space) plus batch cargo test. Tier: targeted test + batch suite.
- Risk: an exotic legitimate URL scheme beyond the refused set still passes by design; a refused link loses its href but keeps its text.
- Decision: accepted.

### P-02 - CRLF front matter, title, and lede (parser)

- Severity: Medium. Closes: Step 1 Medium CRLF item.
- Trigger: any .md saved with CRLF line endings (Windows editor default), converted normally. Today the tab title falls back to the file stem, no lede renders, and front-matter lines leak into the body.
- Change: treat a trailing carriage return as line-ending noise at the three opening-front-matter sites and in title/lede extraction, so CRLF files behave exactly like the LF control.
- Files: src/parser/markdown.rs (tests inline).
- Document sentences: none; README.md:137,154 and expanded:79,105 become true for CRLF without wording changes.
- Proof: targeted tests feeding CRLF input to split_title, extract_lede, and md_to_html; batch cargo test. Tier: targeted test + batch suite.
- Risk: a deliberate trailing CR inside a code block line is untouched; only structural line checks change.
- Decision: accepted.

### P-03 - Theme-name validation must ignore inherited keys (js)

- Severity: Medium. Closes: Step 1 Medium prototype-key item.
- Trigger/precondition: victim opens a shared .html link whose dark/light name is an Object.prototype member (constructor, toString, __proto__); validation passes on inherited truthiness, apply() throws, and all JS chrome dies while content stays readable.
- Change: validate theme names with own-property checks at every site that indexes THEMES by an external name: link_state readParams, theme_engine apply, menubar init/setValues/setTheme. Specsheet:139 "names outside the tables are ignored" then holds literally.
- Files: src/js/link_state.rs, src/js/theme_engine.rs, src/js/menubar.rs (const-string tests in the same files updated to the new snippets).
- Document sentences: none.
- Proof: scratch node run replaying the Step 1 probe against the patched JS strings (crafted names ignored, valid names OK), grep that no bare THEMES[...] truthiness-index remains, batch cargo test. Tier: scratch run + grep + batch suite.
- Risk: negligible; own-property semantics match the intended tables.
- Decision: accepted.

### P-04 - Single-source the binary version (build)

- Severity: Low. Closes: Step 1 Low duplicate-version item.
- Trigger: a future release bumps src/Cargo.toml only; a plain local build would embed stale FileVersion/ProductVersion (CI and the installer script catch it loudly, a direct cargo build does not).
- Change: build.rs reads the crate version from the build environment (CARGO_PKG_VERSION) instead of the hard-coded "1.10.0.0".
- Files: src/build.rs.
- Document sentences: none (handoff wording only, updated in Step 5).
- Proof: build check - scratch build and confirm the artifact FileVersion/ProductVersion equals Cargo.toml version + ".0". Tier: build check.
- Risk: none identified; the value moves from one constant to the authoritative one.
- Decision: accepted (cost is one line; break-even at Low).

### P-05 - Remove dead styles and the empty kicker element (css/html)

- Severity: Low. Closes: Step 1 Low dead-CSS bundle; Step 2 Low empty kicker.
- Trigger: --kicker "" emits an empty <p class="kicker"> with header margins despite three manuals promising omission; the three dead rules (var(--line) hr, .lede small, .tb-btn.on) have no emitted elements.
- Change: omit the kicker paragraph when the rendered kicker text is empty; delete the three dead CSS rules. Sync specsheet Appendix B/D/E deletions and the lede-small prose rows in the same commit.
- Files: src/html/builder.rs, src/css/theme.rs, src/css/content.rs, src/css/toolbar.rs, docs/html-style-css-specsheet.md.
- Document sentences: specsheet:51 (--page-muted "lede small" use), :129 (lede small in the scale list), :194 (lede small row), and the Appendix B/D/E verbatim blocks.
- Proof: targeted builder test for empty kicker (extends the existing empty-kicker test), grep absence of var(--line)/.lede small/.tb-btn.on in src and specsheet, appendix re-verification script, batch cargo test. Tier: targeted test + grep + batch suite.
- Risk: a page style that secretly targeted .lede small or .tb-btn.on from outside the generated shell loses nothing, because the converter never emits those elements.
- Decision: accepted (empty element is user-visible and document-contradicted; dead rules ride at near-zero marginal cost).

### P-06 - Directory mode continues past a bad file (cli)

- Severity: Low. Closes: Step 1 Low directory-abort item.
- Trigger: --target <folder> containing one unreadable .md (invalid UTF-8 reproduced in scratch): preceding files convert, the rest never do, exit 1. Positional/drag-drop mode already continues and tallies.
- Change: convert_directory tallies failures and continues like convert_paths, exiting 1 at the end if any file failed.
- Files: src/main.rs.
- Document sentences: README.md:119 gains the folder-mode continuation wording (bad target itself still exits before converting).
- Proof: scratch run on a rebuilt Linux binary against the dirbad fixture (all readable files converted, bad file reported, exit 1), batch cargo test. Tier: scratch run + batch suite.
- Risk: low; output set for mixed folders grows to match drop mode.
- Decision: accepted (mode consistency at small cost).

### P-07 - Installer removes its PATH marker key (installer)

- Severity: Low. Closes: Step 1 Low leftover-key item.
- Trigger: every uninstall after a PATH-adding install leaves the empty HKCU\Software\foton-md-html-converter key; only the value is deleted.
- Change: delete the marker key itself in both uninstall branches that currently delete just the PathAdded value.
- Files: installer/foton-md-html-converter.iss.
- Document sentences: none.
- Proof: grep for the key deletion at both sites plus a scratch build-installers.ps1 compile (the .iss must still compile clean). Tier: grep + build check.
- Risk: RegDeleteKey on a key this installer owns; if a future version stores more values there, deletion semantics change - accepted now.
- Decision: accepted (two-line break-even at Low).

### P-08 - Documentation corrections (docs)

- Severity: Medium. Closes: Step 2 Medium setup-filename item; Step 2 Low exit-code, margins-wording, and table-header items.
- Trigger: readers and scripts following the manuals literally.
- Change: correct the x64 setup filename; state exit codes as 0 success / 1 conversion failure / 2 argument error; reword README.md:7 to the padding-inside-12mm-margin truth already at README.md:61; reword the table rows so a leading separator row is skipped and the next row is the header.
- Files: README.md, docs/md-to-styled-html-converter-expanded-manual.md, docs/foton-md-html-converter-user-manual.md, docs/html-style-css-specsheet.md.
- Document sentences: README.md:7,77,139,150; expanded:38,75; user-manual:31-34; specsheet:227.
- Proof: grep that the wrong strings are absent and corrections present; link check unaffected. Tier: grep.
- Risk: none.
- Decision: accepted.

## Rejected lines

- R-01 (Step 1 Low, same-stem overwrite): rejected - documented intended behavior (README.md:10 "An existing page is replaced"; user manual:118 "never overwrites anything except the .html file with the same name"). The source .md/.txt is never the overwrite target.
- R-02 (Step 1 Low, reference links/images): rejected - documented limitation (README.md:191 "Images, reference links ... are outside the parser"); implementing reference definitions is feature work, not an audit fix.
- R-03 (Step 1 Low, brightness/saturation not carried): rejected - documented design (README.md:57,193; specsheet:145; font, brightness, and saturation reset on load by intent).

## Recorded-risk lines

- RR-01 (Step 1 Medium, Windows silent output): recorded risk - documented silent-GUI design; exit code, output-file presence, and (for terminal launches) clap's own stderr are the signals. Fix cost (console attach or blocking dialogs in a deliberately silent tool) exceeds the effect.
- RR-02 (Step 1 Low, JS zero-execution tests): recorded risk - the suite is cargo-only by design; JS logic is asserted as strings. P-03 is proved by a scratch node run for this audit; a permanent JS harness is new infrastructure beyond this audit's cost break-even.
- RR-03 (Step 1 Low, input size / quadratic anchors): recorded risk - boundary decision 2. No input cap exists by compatibility design; files are processed sequentially and freed per file; the quadratic case needs many identical headings in one crafted document.
- RR-04 (Step 1 Low, title_for hard-coding): recorded risk - documented in README.md:137, user manual:55-56, expanded:105 after Step 0; cosmetic tab-title effect only when no leading heading exists. Removing six names is a product decision, not an audit fix.
- RR-05 (Step 1 Low, workflow hygiene): recorded risk - CI-side only. Floating action tags and runner labels are caught loudly by smoke runs and compile failures; toolchain (1.98.0) and Cargo.lock are pinned; the cache-cleanup false success line is cosmetic logging.
- RR-06 (Step 2 Medium, macOS availability wording): recorded risk - known and directed: the next release bumps the version and retries the macOS job. Rewriting install docs now would be stale on that release.
- RR-07 (Step 1 Note, artifact check): recorded - hashes, formats, and subsystems stand as measured; no action.
- RR-08 (Step 1 Note, layer map): recorded - writer/consumer map stands; its one exception is the accepted P-07.
- RR-09 (Step 1 Note, verified-clean surfaces): recorded - stands as the do-not-re-raise list for triage history.
- RR-10 (Step 2 Note, unverifiable claims): recorded risk - Python v7 equivalence, the MSVC rc leg, the simpleflow other-tool side, the macOS signature, and the perf corpus live outside this repo; claims are neither confirmed nor contradicted here.
- RR-11 (Step 2 Note, cross-reference index): recorded - pointer note; each referenced behavior is governed by its Step 1 finding above.

## Closure table

| Severity (record) | Findings | Accepted | Rejected | Recorded risk |
|---|---|---|---|---|
| Critical | 0 | 0 | 0 | 0 |
| High | 1 | 1 (P-01) | 0 | 0 |
| Medium | 6 | 4 (P-01, P-02, P-03, P-08) | 0 | 2 (RR-01, RR-06) |
| Low | 15 | 8 (P-04, P-05 x2, P-06, P-07, P-08 x3) | 3 (R-01..R-03) | 4 (RR-02..RR-05) |
| Note | 5 | 0 | 0 | 5 (RR-07..RR-11) |
| Total | 27 | 13 | 3 | 11 |

Accepted detail: P-01 closes 2, P-02 1, P-03 1, P-04 1, P-05 2, P-06 1, P-07 1, P-08 4 = 13. Recorded detail: 2 Medium (RR-01, RR-06) + 4 Low (RR-02..RR-05) + 5 Note (RR-07..RR-11) = 11. 13 + 3 + 11 = 27.

Suggested Step 4 batches (executor confirms at execution): batch A = P-01, P-02, P-03 (parser/js sinks); batch B = P-04, P-05, P-06, P-07 (build/css/cli/installer, touches specsheet appendices); batch C = P-08 (docs last, after behavior settles).
