# Build plan: browser view mode (`--view`)

Status: implemented and released as v1.11.0 on 2026-12-26 (tag `v1.11.0` on
`21decf6`); kept in the repo alongside the implementation.
Baseline: foton-md-html-converter v1.10.3, released 2026-12-26, main at `af99280`.

## Goal

Convert as usual, then show the generated single-file HTML in the OS default
browser without leaving an `.html` file beside the source.

## Confirmed decisions (discussion 2026-12-26)

- Activation:
  - `--view` flag/argument on the CLI.
  - Always on when a plain text file named `1` (`1.txt`) sits next to the
    executable. Presence only; content ignored. `1.txt` is the only
    config-like file; no settings, config, state or journal files anywhere.
- HTML location:
  - No saved `<name>.html` page beside the source. The temporary view file is
    written in the exe folder; if that folder cannot be used, fall back to the
    OS temp folder. All platforms: Windows, Linux, macOS. A view file therefore
    sits beside the source only when the exe itself is there (the exe folder
    wins; clarified after the G4 scan, 2026-12-26).
  - Unique filename scheme (decided 2026-12-26):
    `foton-view-<sanitized source stem>-<unique>.html`, e.g.
    `foton-view-notes-<token>.html`. The source stem is sanitized for path
    separators, reserved characters and length; the unique suffix keeps
    parallel runs and same-named sources from colliding. The sweep matches
    `foton-view-*.html`.
- Browser launch:
  - Open with the OS default browser: Windows shell open (ShellExecute-style,
    no console), `xdg-open` on Linux, `open` on macOS.
  - One open call per converted page; folder order and 10-tab cap under
    "CLI and multi-input".
- Lifetime and deletion:
  - Keep the same exe process alive for a 20 second TTL in view mode, then
    delete the view HTML normally (best-effort retry if locked). Normal
    conversion still exits immediately.
  - No config/state tracking for deletions. On every new run, best-effort sweep
    leftover `foton-view-*` files from the exe folder and the OS temp folder,
    age-guarded (older than the TTL margin, e.g. 1 minute) so parallel live runs
    are untouched.
  - If the process is killed during the TTL, the file can remain until a later
    run's sweep.
  - User may move, rename, drag out or delete the temp HTML during the 20
    seconds. Cleanup must treat the original path being gone as already
    deleted (ignore NotFound on delete/retry), never chase or delete the moved
    file, never recreate it, never treat it as an error, and still exit
    cleanly after the TTL. Only the exact path the converter wrote is ours to
    delete.
- Drag/drop:
  - Dropping files/folders onto a view-mode exe copy (exe plus `1.txt` in its
    own folder) uses view mode.
  - A shortcut carrying `--view` gives the same behavior; verify Windows
    shortcut drop argument handling on a real desktop.
  - No saved HTML in the source folder for drag/drop either.
- CLI and multi-input (decided 2026-12-26):
  - View mode takes exactly one positional path: `--view <PATH>`; file or
    folder. Nothing else is configurable in view mode.
  - `--view` with `--target`, `--kicker`, extra positional paths, or no path
    is an argument error: exit 2, nothing converted or opened. Silent on the
    Windows GUI exe, accepted.
  - `1.txt` active with no arguments is the same no-path argument error; no
    fallback to normal cwd conversion.
  - A folder path converts and opens pages in `collect_source_files` order
    (sorted), one browser-open call per file, capped at 10 tabs per run.
    Files past the cap are not converted; truncation exits 1. Single file is
    always 1 tab.
  - `1.txt` lookup settled: `std::env::current_exe()` parent + `1.txt`,
    `is_file()` only, content never opened or read.
- Temp naming and placement (decided 2026-12-26):
  - Unique suffix `<pid>-<counter>`: `foton-view-<stem>-<pid>-<n>.html`.
    PID separates parallel runs; counter separates files within a run (also
    covers `notes.md` + `notes.txt`). `create_new(true)`, bump `n` on
    existing path. No clock, deterministic tests.
  - Stem sanitization: keep ASCII letters and digits (case preserved),
    `-` and `_`; map everything else to `-`; collapse `-` runs; trim
    leading/trailing `-` and `.`; cap 40 chars; empty result → `note`. The
    fixed `foton-view-` prefix keeps Windows device names safe.
  - Placement: exe folder from `std::env::current_exe()` parent; create the
    final file there directly with `create_new`; any create error → same in
    `std::env::temp_dir()`; `current_exe` failure → temp. No separate probe.
    Temp create failure → that file fails, exit 1. Files plain, not hidden.
    Candidate folders are absolutized before writing so the launcher always
    gets an absolute path; view input paths are used as-is (no lossy string
    trimming).
- Sweep rules (decided 2026-12-26):
  - Match: direct children only, no recursion; name starts `foton-view-` and
    ends `.html`; regular files only (`symlink_metadata().file_type().is_file()`,
    symlinks and directories skipped, never followed).
  - Folders: exe folder and OS temp folder, deduplicated when the same.
  - Age guard: mtime older than 60 s. Missing/unreadable metadata → skip.
    Files created by this run are excluded explicitly too.
  - When: at startup of every run, normal and view mode, before conversion.
    Best-effort: one delete attempt per file, errors ignored (locked,
    permission) and retried on a later run.
  - Own cleanup is separate: exact paths this run wrote, retried within the
    20 s TTL; the sweep never touches fresh files.
- Own cleanup edge cases (decided 2026-12-26):
  - TTL clock: one wait per run, started after the last browser open call
    returns; then delete each written path. Files whose open failed are
    deleted immediately with the same bounded retry (no TTL wait). Sleep is a
    monotonic OS timer (`thread::sleep`), not wall-clock arithmetic.
  - NotFound at delete/retry is a clean no-op: user moved, renamed, dragged
    out or deleted it; never recreate, chase or report it.
  - Viewer lock: bounded retry, 5 attempts with 200 ms between, then give up
    silently and leave the file for a later sweep. Cleanup never changes the
    exit code.
  - Path reuse: no identity check; `create_new` + `<pid>-<counter>` suffix
    makes exact-path reuse within 20 s practically impossible. Delete only
    the exact path written.
- Browser launch (decided 2026-12-26):
  - Windows: direct `ShellExecuteW` FFI (`shell32`, verb `open`, absolute
    UTF-16 path, normal window). Return ≤ 32 is failure. Silent on GUI exe;
    failure surfaces only as exit 1.
  - Linux: `Command::new("xdg-open").arg(path)`, stdio null; spawn error →
    failure; bounded `try_wait` poll ~2 s: non-zero exit → failure, 0 →
    success, still running → success and left running (reaped at exit).
  - macOS: same as Linux with `open`.
  - Absolute view-file path passed as a separate argv entry (no shell
    quoting); one `open_in_browser(&Path) -> Result<(), String>` seam under
    `cfg`, faked in unit tests, real launches checked manually per OS.
- Docs and version (decided 2026-12-26):
  - Bump to 1.11.0 (`src/Cargo.toml`, `src/Cargo.lock`). README CLI/usage,
    user manual, expanded manual, specsheet section 8 "The Converter",
    regenerate the four `docs/*.md` HTML companions, CHANGELOG, handoff.
    Appendices untouched (no CSS/JS const changes).
  - Cut and publish release v1.11.0 at the end via the normal flow: tests,
    fmt, clippy, verify-docs, tagged release, seven assets, releases/
    refresh, scripts exe refresh per the Binding Rule.
- View-mode exit codes (decided 2026-12-26):
  - 0: every input converted and every browser-open call succeeded. Cleanup
    is best-effort and never changes the exit code.
  - 1: at least one conversion or open failed (conversion error, bad/missing
    path, wrong extension, empty/unreadable folder, missing `xdg-open`,
    non-zero launch, shell open error), or a folder was truncated by the
    10-tab cap. Remaining inputs are still processed like normal folder mode.
  - 2: usage error (`--view` with no path, with `--target`/`--kicker`, with
    more than one path, unknown flags).
  - No 20 second wait when nothing opened: delete any written view file
    immediately and exit 1. A successful call still waits the TTL, so agent
    callers need a timeout above 20 s. Normal-mode error quirks unchanged.
- Existing behavior preserved:
  - Normal conversion is unchanged (HTML beside source, same exit codes).
  - No new runtime dependencies or config files; parser, shell output and
    themes untouched (reuse existing page generation).
  - Windows GUI exe stays silent; other OSes keep out!/err!.

## Code layout (planned)

- `src/io/convert.rs`: extract `render_file(md, kicker) -> Result<String, String>`
  (read, parse, build page, no write). `convert_file` calls it and writes
  beside the source exactly as today (same messages, same behavior).
- `src/view/mod.rs`: orchestration `run_view` plus a production environment
  struct (exe dir, temp dir, pid, launcher, sleeper, remover) with test fakes;
  `sweep_stale` entry used by every run (normal and view).
- `src/view/name.rs`: stem sanitizer and `create_new` candidate creation with
  counter bump.
- `src/view/sweep.rs`: prefix/suffix match, regular-file check, 60 s mtime
  guard, folder dedupe.
- `src/view/launch.rs`: `open_in_browser(&Path) -> Result<(), String>` per
  `cfg` (ShellExecuteW FFI on Windows, `xdg-open` Linux, `open` macOS) with
  bounded poll; test fake.
- `src/view/cleanup.rs`: TTL wait, exact-path delete with 5 x 200 ms retry,
  NotFound no-op.
- `src/main.rs`: `--view` flag, validation and exit 2 rules, mode resolution
  (`--view` or `1.txt` beside `current_exe`), sweep call on every run, view
  dispatch and exit code mapping.
- Docs/version: `src/Cargo.toml` + `src/Cargo.lock` (1.11.0), `README.md`,
  `docs/foton-md-html-converter-user-manual.md`,
  `docs/md-to-styled-html-converter-expanded-manual.md`,
  `docs/html-style-css-specsheet.md` (section 8 only, appendices untouched),
  `CHANGELOG.md`, four regenerated `docs/*.html` companions.

## Implementation phases, substeps and gates

Phase 0 - Kickoff and baseline (main agent):
- Claim board #45 (backlog -> todo, claim), milestone note.
- Confirm working tree holds only the expected pre-existing entries.
- Baseline in WSL Ubuntu: `cargo test` (131), `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`; `bash tools/run-checks.sh` and
  `python3 tools/verify-docs.py`.
- Gate G0: baseline green and recorded.

Phase 1 - Core code (main agent only; `src/` is one coherent change, no
parallel edits):
- 1.1 `io/convert.rs` render/write split; existing tests stay green.
- 1.2 `src/view/*` modules per decided rules; unit tests colocated
  (`#[cfg(test)]`) for naming, placement/fallback, sweep (std `File::set_times`
  for old mtime; symlink case on unix), cleanup (fake sleeper/remover;
  NotFound; retry give-up), launch fake, orchestration (cap 10, truncation
  exit 1, open failure, no-wait-when-nothing-opened, TTL start after last
  open).
- 1.3 `main.rs`: `--view`, validation (exit 2) tested through
  `try_parse_from`, `1.txt` resolution from injected exe dir, sweep on every
  run, view dispatch, exit codes.
- Gate G1: cargo test (old 131 + new), fmt, clippy green on Windows; normal
  conversion sample set byte-identical to the v1.10.3 scripts exe output.

Phase 2 - Cross-platform tests and manual desktop checks (main agent; user
eyeballs for desktop items):
- 2.1 WSL Ubuntu: `cargo test`, `fmt --check`, clippy (Linux cfg paths).
- 2.2 Windows release build (`x86_64-pc-windows-gnu`), then checklist:
  `--view file.md` opens Firefox, no `.html` in source folder, view file gone
  after ~20 s; `1.txt` copy next to exe (no args -> silent exit 2; with path
  -> opens); view-mode exe copy drag/drop file and folder; shortcut with
  `--view` drop; folder > 10 files -> 10 tabs, exit 1; unwritable exe folder
  -> temp fallback; move/rename/delete view file during TTL -> moved file
  untouched, clean exit; stale `foton-view-*.html` (old mtime) swept next run,
  fresh kept; exit codes 0/1/2 via `Start-Process -Wait -PassThru`.
- 2.3 User checks: browser pages look right, drag/drop and shortcut work on
  the real desktop.
- Gate G2: Linux tests green; Windows checklist signed off; defects fixed and
  rechecked (loop back to Phase 1 if code changes).

Phase 3 - Docs, version, companions (after G1, parallel subagent task):
- 3.1 Docs subagent (general, limited to `README.md`, `CHANGELOG.md`,
  `docs/*.md`; no `src/` edits): README view-mode usage/CLI, user manual,
  expanded manual, specsheet section 8, CHANGELOG entry (what changed, no
  dates/version narrative, no machine specifics).
- 3.2 Main: bump 1.11.0 in `src/Cargo.toml` and `src/Cargo.lock`.
- 3.3 Main: regenerate four `docs/*.html` companions with the built converter.
- Gate G3: docs reviewed after G2 (behavior matches), `verify-docs.py` ALL
  PASS, appendices diff empty, no machine specifics.

Phase 4 - Review scans (two read-only subagents in parallel, after G2/G3):
- 4.1 Code-scan subagent: diff vs decisions (cleanup safety, sweep scope,
  platform cfg, FFI signature, error paths, no state files, exit codes, test
  gaps).
- 4.2 Docs-scan subagent: docs vs code claims, machine neutrality, links,
  appendices untouched, changelog format.
- Main fixes findings; re-run tests and verify-docs.
- Gate G4: findings fixed or recorded as rejected; all checks green again
  (Windows + WSL).

Phase 5 - Commit, CI, release v1.11.0 (main; go-ahead given for the cut):
- 5.1 Commit feature + docs + version on main; verify diff holds only
  intended tracked files (no plan file, no kanban, no machine facts).
- 5.2 Push main; watch CI matrix (macOS job may need rerun when unassigned);
  Pages success.
- 5.3 Annotated tag v1.11.0, push tag; draft release with seven assets,
  verify sizes/digests, publish; refresh `releases/`; `verify-release.py`
  ALL PASS.
- 5.4 Refresh scripts-folder exe to the released x64 asset: SHA-256 match,
  FileVersion 1.11.0.0, smoke conversion exit 0 (Binding Rule).
- 5.5 Update audit note if needed, handoff, board #45 done; keep the committed
  plan in sync with any decision change during the build.
- Gate G5: release published 7/7 verified, scripts exe hash matches, Pages
  success, board clean, handoff updated, working tree holds only pre-existing
  local entries.

## Subagent splits

- Main agent owns all `src/` edits and the release steps.
- Docs subagent: Phase 3.1, started after G1 while Phase 2 manual checks run;
  touches only README, CHANGELOG and `docs/*.md` (main regenerates companions
  and reviews after G2).
- Two read-only scan subagents in Phase 4 (code scan, docs scan) in parallel.
- User gates: Phase 2 desktop checks (browser, drag/drop, shortcut).

## Verification / definition of done

- Existing conversion behavior and 131 tests unchanged; new tests green;
  fmt and clippy clean on Windows and WSL; CI matrix tests green;
  `tools/verify-docs.py` ALL PASS.
- `--view file.md` opens the default browser, leaves no `.html` in the source
  folder, removes the view file after 20 s; moving or deleting it during the
  TTL leaves the moved file alone and exits cleanly.
- `1.txt` next to the exe gives the same behavior with a path; no args -> exit
  2 silent. Exit codes 0/1/2 as decided, including folder truncation at 10.
- Non-writable exe folder falls back to the OS temp folder.
- Drag/drop onto a view-mode exe copy and shortcut `--view` open the pages;
  stale view files are swept on a later run; fresh and foreign files are not.
- Docs, companions, CHANGELOG updated; v1.11.0 released with seven assets;
  `releases/` and the scripts exe refreshed per the Binding Rule.

## Outcome (2026-12-26)

- Implemented in `81f8bce` (view mode, 161 lib + 4 bin tests), documented and
  bumped to 1.11.0 in `111eeae`, G4 fixes in `21decf6` (178 tests: 169 lib,
  5 CLI unit, 4 integration in `src/tests/view_cli.rs`).
- G4 scans: code scan and docs scan; source-folder conflict resolved as
  exe-folder-first (a temporary view file sits beside the source only when the
  exe itself is there); view paths are used as-is (no lossy trimming); view
  candidate folders are absolutized before write/launch; failed-open deletion
  uses the bounded retry; added launch timeout/arg tests, sweep dedupe proof,
  mixed-failure tests, read-only exe folder fallback test, and CLI integration
  tests. Docs updated incl. about pages and index.
- Verified manually on Windows (usage 2, exit 1 cases, single file, 1.txt copy,
  move/delete during TTL, stale sweep, 3-tab and 12-file cap 10/exit 1,
  ACL-denied exe folder fallback, drag/drop and --view shortcut, silent
  no-args) and in WSL Linux (xdg-open arg, read-only exe folder fallback to
  OS temp).
- CI run `52002523543` on `21decf6`: check and all five builds green first try
  (macOS 1m15s), windows-installers green; Pages run `52002522522` success.
- Release v1.11.0 published 2026-12-26 with seven assets, 7/7 verified,
  `releases/` replaced (verify-release.py ALL PASS), scripts-folder exe
  refreshed to the x64 asset (SHA-256 E5202669D167AC0532899B3ABE8944E46163BA114442D9015C0F378A445D0BE4,
  FileVersion 1.11.0.0, smoke probe exit 0).
