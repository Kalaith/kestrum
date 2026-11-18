# Responsive viewport

Verified 2026-11-18 on Windows and in headless Chromium. Kestrum uses
`ScreenFit::FULL_HD` for the atlas, HUD, title and management sheets. The map
camera and tap targets use the fitted logical bounds. Compact layouts dock
the inspector beside the map, move the notification rail clear of it and
paginate the longer inline orders. The minimum is 1088×612, which fits the
1280×720 management sheet at the toolkit's 85% floor.

## Browser checks

Used the release WASM from the shared build pool with the local WebGL shell,
real assets and Chromium's headless WebGL renderer. Measured the actual canvas
and inspected rendered interaction states.

| Canvas | What ran |
| --- | --- |
| 1920×1080 | Opened setup and started a campaign. End Turn rendered 184 pixels wide. |
| 1280×720 | Resized the running campaign, picked Riverfold Old Road and dismissed its inspector. Drag, wheel and the minus button each changed the visible terrain. Overview changed the framing and Return View restored the working view. End Turn stayed 184 pixels wide. |
| 1088×612 | Resized a touch-enabled Chromium profile to the minimum at device pixel ratio 2. Opened the setup keyboard, started a campaign, tapped Show Capital, opened Manage and returned to the map. Opened notification settings and closed the card. One-finger pan and two-finger pinch changed the map. In a separate profile, developed the capital and used Enter Region and Country Map. Started Observer, paused it and opened the event log with touch. |
| 1200×675 | Opened setup within the standard embedded page at its natural canvas size. |
| 1024×576 | The game displayed resize guidance. Enlarging the canvas returned to the existing campaign. |
| 3840×2160 | Resized the same running campaign to 4K and opened the centered Menu. End Turn rendered 368 pixels wide, twice its 1920×1080 width. |

At the minimum, a controlled checkpoint write failure opened the save recovery
sheet. Retry Save attempted another write and Continue Unsaved returned to
the advanced season in the same campaign.

Physical touch hardware and browser fullscreen transitions were outside this
pass. No deployment ran.

## Hidden Windows captures

| Client area | Fitted layout | Captures |
| --- | --- | --- |
| 1920×1080 | 1920×1080 at 1× | [Title](ui_title.png), [opening guide](ui_tutorial_headquarters.png), [selected place](ui_world_selected.png), [developed Overview](ui_spatial_overview.png) |
| 1088×612 | 1280×720 at 0.85× | [Setup](ui_production_setup_minimum.png), [opening guide](ui_tutorial_headquarters_minimum.png), [selected place](ui_world_selected_minimum.png) |

The Overview scene exercised setup and menu pointer mapping, Overview/Return
View, and independent country and regional camera positions. Its first run
found an outdated assertion about the tutorial progress of the developed
fixture. The assertion now includes the city-development receipt recorded
when the game sees the existing city. The scene passed on rerun.

## Engineering checks

```powershell
cargo fmt -p kestrum --check
& ..\rust_management\cargo.ps1 clippy --all-targets --all-features '--' -D warnings
& ..\rust_management\cargo.ps1 test --test code_standards --test asset_registry
& ..\rust_management\cargo.ps1 build --release --target wasm32-unknown-unknown
```

Formatting, strict Clippy, all four gate tests and the release WASM build
passed.
