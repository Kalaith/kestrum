# Capital fill and borders — 2026-10-03

Regional territory fill and colored borders now use each revealed site's
physical controller. World-scope regional fill still uses the known political
claim. The local renderer checks `known_sites`, so unknown sites remain hidden;
simulation ownership and political claims are unchanged. The map legend, Help,
README now describe the distinction. The completed capital border item is
removed from `todo.md`; outstanding catalogue verification and the unrelated
batched-capture failure remain there.

## Visual review

- [Fresh home region](ui_production_world.png): the Riverfold capital has pink
  local fill and a colored border against the neutral bridge; the surrounding
  fog remains in place.
- [Developed regional view](ui_overview_region.png): a post-season fixture
  shows the regional fill using local control. Its two visible sites belong to
  the same faction, so they do not form an internal border; the capital is out
  of frame. This is not a saved-campaign Continue capture.

Both scenes passed separately through the hidden shared capture wrapper at
1920×1080, with the game process exiting successfully.

## Native saved-campaign Continue — 2026-11-17

Started the release build from this checkout and selected Continue on the title
screen. It loaded the existing Briarhold campaign at Summer, Year 16, Round 62,
with Westmere open. The screenshots are direct captures of that native session:
each is 1906×1054 from the running Kestrum window.

- [Westmere's Country Map border](ui_saved_continue_political.jpg)
- [Loaded capital selection](ui_saved_continue_capital.jpg)
- [Developed Westmere regional view](ui_saved_continue_region.jpg)

On the Country Map, Westmere reported **Political claim: Briarhold** and
**Local control (10 sites): Briarhold 10**. Entering Westmere showed Westmere
Orchard, Westmere Bridge, and the capital's developed vicinity; selecting the
capital reported both local control and political claim as Briarhold. The
observed colours follow the documented layers: Country Map borders use political
claims, while regional borders use each revealed site's physical controller.
This save has matching claim and control owners for Westmere, so it does not
show a case where those colours differ. Continue and region navigation did not
invoke Save or End Turn; no campaign entry was created, overwritten, or edited.

## Validation

- `cargo fmt -p kestrum --check` and `git diff --check`: passed.
- `..\rust_management\cargo.ps1 clippy -p kestrum --all-targets --all-features '--' -D warnings`: passed.
- `..\rust_management\cargo.ps1 test -p kestrum --all-features --test code_standards --test content --test map_overview --test map_fog`: passed; source-size gate 1, content 5, map overview 5 and fog 5 tests.
- `..\rust_management\cargo.ps1 build -p kestrum`: native debug build passed.
- The existing capture harness was used without changes. No capture scene, test, campaign rule, or save data was added or modified.
