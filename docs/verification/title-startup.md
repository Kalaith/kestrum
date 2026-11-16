# Title startup — 2026-10-03

Actual checkout: `D:\WebHatchery\RustGames\kestrum`, `master`, starting with
no working-tree changes. The branch was already eight commits ahead of
`origin/master`.

## Change

Native debug startup no longer loads the selected campaign when catalogue
storage becomes ready. Debug, release and browser startup therefore stay on the
title screen until the player chooses Continue. The existing Continue action
and explicit save/load paths are unchanged. The native midgame-save example and
README now describe the title-first flow, and the completed startup item was
removed from `todo.md`.

## Validation

- `cargo fmt -p kestrum --check` and `git diff --check`: passed.
- `..\rust_management\cargo.ps1 clippy -p kestrum --all-targets --all-features '--' -D warnings`: passed.
- `..\rust_management\cargo.ps1 test -p kestrum --all-features --test code_standards --test campaign --test persistence`: passed; source-size gate 1, campaign 5, persistence 8 tests.
- `..\rust_management\cargo.ps1 build -p kestrum`: native debug build passed.
- `scripts/capture_ui.ps1 -Scenes title -Frames 12 -WindowWidth 1920 -WindowHeight 1080 -SkipBuild`: passed and wrote [the title capture](ui_title.png). The hidden wrapper verified the game process exited.
- `scripts/capture_ui.ps1 -Scenes observer_world -Frames 12 -WindowWidth 1920 -WindowHeight 1080 -SkipBuild`: passed and wrote [the Observer capture](ui_observer_world.png). Its existing action assertions open Main Menu, select Continue, and restore the in-memory human campaign.

Running both capture scenes in one process exited 101 after the title image was
written, with a miniquad `graphics.rs:335` integer-overflow panic while moving
to the second scene. Each scene passed in its own wrapper run, so the combined
capture was not used as acceptance evidence. No harness changes were made.

Capture mode skips storage initialization and polling. These captures therefore
do not prove native startup against an existing on-disk catalogue. The source
change removes the only storage-ready auto-load path; the focused checks cover
title campaign state, persistence behavior, and the explicit Continue action.
No save catalogue entries were created or modified. Publishing was not run per
the project validation override.

## Native Continue follow-up — 2026-11-17

The release build remained on the title screen until Continue was selected.
That normal title action loaded an existing Summer, Year 16, Round 62 Briarhold
campaign at Westmere. This confirms the on-disk catalogue path that capture mode
skips. The Country Map, capital-selection, and developed regional captures and
the border-layer findings are recorded in
[capital-border-colours.md](capital-border-colours.md). No save action was
invoked and no campaign entry was created, overwritten, or edited.

## Batched title/Observer capture follow-up — 2026-11-17

Rechecked the earlier `title` then `observer_world` lifecycle failure with the
hidden shared wrapper and `RUST_BACKTRACE=1`:

```powershell
scripts/capture_ui.ps1 -Scenes title,observer_world -Frames 12 `
  -WindowWidth 1920 -WindowHeight 1080
```

The run built the debug executable, captured both stable PNGs, and exited with
code 0. `ui_title.png` was 3,594,624 bytes and `ui_observer_world.png` was
4,232,419 bytes; both were reviewed. The wrapper waited for PID 30436 to exit,
and a process check confirmed it was gone. The earlier panic was not reproduced,
so no lifecycle fault could be assigned to Kestrum or the toolkit. No source or
shared harness change was needed.
