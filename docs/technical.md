# Technical guide

Shared rules are in [AGENTS.md](../AGENTS.md) and [CODE_STANDARDS.md](../CODE_STANDARDS.md).
Kestrum's exceptions are in [PROJECT_AGENTS.md](../PROJECT_AGENTS.md).

## Code map

| Path | Owns |
| --- | --- |
| `src/data/` | Typed content and its validation |
| `src/state/` | Campaign state, invariants and saves |
| `src/engine/` | Commands, the season, AI, battles, and what each kingdom may see |
| `src/landscape.rs` | Generated ground, rivers, roads and bridges |
| `src/scenery.rs` | Generated settlements, trees, fields and heraldry |
| `src/sound/` | Generated cues and music. `src/game/audio.rs` decides when they play |
| `src/navigation/` | Cameras, picking, grouping and labels |
| `src/game/` | Input, storage, and `*_capture.rs` screenshot scenes |
| `src/ui/` | Drawing, and the actions it returns |
| `examples/` | `landscape_review`, `observe_campaign`, `opening_report`, `prepare_midgame`, `sound_review` |

## Rules that must hold

- The UI reads a filtered view and returns actions. Only engine commands change a campaign.
- A rejected command changes nothing and says why. A preview changes nothing.
- A season, a battle and its rewards apply once, however often a save is retried, a
  report reopened or a battle replayed.
- Campaign randomness comes from saved streams. Drawing, frame rate and the guide never use them.
- Places, routes, armies, formations and people keep their IDs for life.
- Anything that depends on a place's state is drawn from the filtered view. Landforms are
  drawn from the static layout.

## Geography and saves

Moving a place or route needs a new layout revision in `src/data/production_topology.rs`.
New campaigns use topology 3 with layout 5. Older supported saves keep their own map, and
an unknown revision is refused. Saves need not stay compatible, but an unsupported one must
fail with a clear message and leave the open campaign alone.

Windows saves and Observer logs are under `%LOCALAPPDATA%\kestrum`. Never use the player's
saves as test data.

## Checks

```powershell
cargo fmt -p kestrum -- --check
..\rust_management\cargo.ps1 clippy -p kestrum --all-targets --all-features '--' -D warnings
..\rust_management\cargo.ps1 test -p kestrum --locked --test code_standards
```

Add other `--test` targets when they cover the change. Run the whole suite for changes to
content loading, saves, world generation, route planning or portraits.

## Screenshots

```powershell
.\scripts\capture_ui.ps1                    # tour: 40 screens, all of docs/verification
.\scripts\capture_ui.ps1 -Scenes title,menu # only these
```

The tour stops with an error if it runs past 60 seconds, not counting the build. It normally
takes 30 to 45. When it succeeds it deletes every other `ui_*` file, so the folder always
shows the current game. To add a screen, add its scene to the list in the script and time it.

- `-SkipBuild` reuses the last build made by this script, not one made by `cargo.ps1`.
  After changing code, run without it or the pictures will be of the old game.
- `midgame_*`, `observer_developed`, `observer_log` and `diplomacy_relations` play out a long
  campaign first. The `midgame_*` scenes take about two minutes each. Run them by name.

`landscape_review` has its own captures and prints an audit of roads and places in water.

## Sound

`cargo.ps1 run -p kestrum --example sound_review '--' --out <folder>` prints the length, level and build
time of every sound, and writes them as WAV files if given an existing folder. Captures,
benchmarks and playback builds are silent.

## Scripted play

`--features playback` builds a game that another program can step, film and play through
`KESTRUM_PLAYBACK=host:port`. The commands are listed in `src/playback.rs`. That build keeps
its saves in `%LOCALAPPDATA%\kestrum_playback` and sends no analytics while it is driven.
Kiyru's let's plays (`D:\Kiyru\letsplay`) use it. Never publish with this feature.
