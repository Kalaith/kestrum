# Kestrum TODO

Only agent-owned, unfinished work belongs here. P1 blocks a current feature or
acceptance; P2 is a needed gameplay or milestone improvement; P3 is nonblocking
investigation or hygiene.

## P1 — Settings blockers

- [ ] **Make the Web Fullscreen choice enter browser fullscreen.** In
  `src/game/display.rs`, WASM startup forces the loaded fullscreen choice off,
  and `begin_preview` only changes local state; `set_fullscreen` is native-only.
  `src/game/actions.rs` routes Fullscreen, Keep and Revert through that state,
  so the current Web choice cannot change browser display. Keep startup
  windowed, request fullscreen directly from the user's click, preserve the
  saved choice separately from active fullscreen, and handle a rejected request.
  Keep saves only on Keep; Revert, timeout and rejection restore windowed state.
  Verify accepted/rejected requests, Keep, Revert, timeout and reload persistence
  with a browser shim that stubs `requestFullscreen` and cannot take over the
  desktop.

- [ ] **Recheck the production start validation blocking Settings capture.**
  The latest recorded M03 run in commit `0e3f7e0` still failed startup with
  `headquarters SiteId(1005) needs accessible WoodSource`. The current
  start validator is in `src/data/regional_geography/country.rs`; authored
  starts and resources are in `assets/data/regional_geography.json`. Reproduce
  against the current checkout before changing content. If it persists, repair
  the affected start, tags or routes without weakening validation. Close when
  the Settings capture starts and all eight production starts pass the
  three-route wood and stone checks; if it no longer reproduces, record the
  current passing evidence and retire this item.

## P2 — Gameplay and milestone work

- [ ] **Complete M03 country-expansion acceptance and reconcile its status.**
  The five additional landscapes, all eight country sectors and branches
  207–222 are already authored in `assets/data/regional_geography.json`;
  `src/data/production_topology.rs` sets topology 3/layout 5, and
  `src/game/m03_expansion_capture.rs` has expansion capture scenes. The indexed
  `docs/verification/regional-geography.md` has no record of the latest
  expansion beyond the earlier three-city prototype. README and map plan still
  describe topology 2 and the three-landscape/five-route prototype. Verify
  Riverfold, Lakeward, Rosevale, Eastfold and Southplain,
  including routes, crossings, city views and browser rendering at 1920×1080;
  check all eight starts and a supported older save. Record the results and
  update `README.md`, `docs/map-playability-plan.md` and
  `docs/verification/README.md`; the README also still calls deferred portrait
  catalog expansion active agent work. Do not re-author sectors already
  present or reopen that deferred catalog scope.

- [ ] **Audit and close the remaining M04 opening-loop requirements.** The
  2026-10-08 `docs/verification/opening-guide.md` records the movement, threat,
  second-army and first-rival-turn lessons. The broader acceptance in
  `docs/map-playability-plan.md` still calls for a useful contextual choice and
  consequence, alternate legal actions, blocked-action recovery, dismiss/resume
  and old-guide compatibility, plus a second starting region. Compare that scope
  with `src/game/tutorial.rs`, `src/state/tutorial.rs` and
  `src/game/tutorial_capture.rs`; implement only gaps confirmed by the audit.
  Close with an agent walkthrough of two production starts and a current
  verification record.

- [ ] **Investigate AI conquests that leave disconnected holdings.** The last
  recorded Observer evidence was seed 4242 at round 120: Balanced Hesta Evers
  held 42 sites, 20 disconnected after eliminating a rival. Expansion in
  `src/engine/ai/expansion.rs` prices detached claims, while wartime targets in
  `src/engine/ai/military.rs` are ranked by `src/engine/ai/travel.rs` travel and
  strategic priority, without a supply-connection preference. Re-run that
  production replay and a second seed; if the pattern persists, adjust attack
  ranking or reconnection priorities while preserving legitimate tactical
  targets. Record supplied/disconnected counts and the resulting recovery in
  `docs/verification/ai-recovery.md` or a follow-up report.

- [ ] **Investigate the Defensive and Peaceful city-development balance report.**
  The seed-777 observation that army upkeep prevents these temperaments from
  investing in cities is not yet established across production runs. Compare
  city counts, upkeep and recruitment decisions in deterministic Observer runs
  across seeds using `assets/data/ai.json`, `src/engine/ai/economy.rs` and
  `src/engine/ai/expansion.rs`. If repeated, tune profiles while preserving
  distinct temperaments; capture the Kingdom screen from a production campaign
  with a non-Balanced ruler (`src/game/kingdom_capture.rs` currently uses an
  authored prototype for `diplomacy_relations`). Close with recorded results
  whether or not a balance change is justified.

- [ ] **Verify title Continue and capital border colours with a saved campaign.**
  `docs/verification/title-startup.md` and
  `docs/verification/capital-border-colours.md` cover title, in-memory Continue,
  fresh capital and regional rendering, but capture mode skips catalogue
  polling. Use an existing native save read-only through the normal title
  Continue path in `src/game/storage.rs`; capture the loaded capital and a
  developed regional view. Do not create, overwrite or alter entries in the
  user's catalogue. Record whether political and local-control colours match
  their documented layers.

## P3 — Capture follow-up

- [ ] **Isolate the batched title/Observer capture panic.** The recorded
  `title` then `observer_world` batch exited 101 in miniquad `graphics.rs:335`,
  while each scene passed separately (`docs/verification/title-startup.md`).
  Recheck `scripts/capture_ui.ps1` with `src/game/observer_capture.rs`; identify
  whether the lifecycle fault is in Kestrum or the shared toolkit before
  changing code. Close when the combined batch passes or a minimal reproduction
  and owning component are recorded.

- [ ] **Remove the four stale failed-capture logs** from `docs/verification/`:
  `.capture_stdout_32012.log`, `.capture_stderr_32012.log`,
  `.capture_stdout_404.log` and `.capture_stderr_404.log`. First confirm their
  contents are only failure diagnostics already summarized in
  `docs/verification/city-regions.md` and that the capture processes exited;
  preserve that written report.
