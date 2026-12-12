# Kestrum agent rules

These add to the shared [AGENTS.md](AGENTS.md) and win where they differ. They apply only
to Kestrum. The current work is in the [redesign plan](docs/campaign-redesign-plan.md).

## Validation (authorized 2026-10-03)

This replaces the shared full-suite and publish-per-slice gate.

- **Rust changes:** formatting, strict Clippy, the source-size test, and any existing test
  that covers the area. Commands are in the [technical guide](docs/technical.md#checks).
- **Gameplay changes:** run the feature and use it. **UI changes:** capture the affected
  scenes at 1920×1080 and look at them. **Documents:** check links and commands.
- Run the whole suite for changes to content loading, saves, world generation, route planning
  or portraits. Otherwise reuse unchanged results.
- Do not write new tests or restore deleted ones. If a test asserts behaviour you are
  deliberately changing, delete it.
- Saves need not stay compatible, but an unsupported save must fail clearly, not crash.
- Do not run `publish.ps1`; it changes deployments and trackers. Say it was not run.
- Report failures and unrun checks honestly, with the command.

## Documents

- `docs/verification/` holds screenshots only. Put results and known issues in the plan.
- Keep one current document per subject. Update it with the change and delete what is finished.

## Keep verification hidden

Never take over the user's display unless they ask. Use the capture script or a headless
browser. Do not trigger browser fullscreen, even in a hidden tab.

## Commits

Commit each useful, checked part before starting the next. Do not wait for a whole feature.

## Delegation

Where Luna (`gpt-6-luna`) is available, use it at extra-high effort for implementation and
validation. The primary agent plans, integrates and reviews. Freeze source edits while
checks run.
