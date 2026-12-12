# Campaign redesign plan: procedural map, contextual interface

Written 2026-12-12. **Status: R0 was approved, R1 and R2 are done; the land, places,
roads and armies are all generated. R3 onward is not started.**

Source brief: `docs/kestrum-ui-report.html` ("Grand Strategy UI Design Report").
That report says it was written without reading the source or any screenshots.
This plan checks it against the checkout, and adds the user's decision to
replace the painted map image with procedurally generated art.

## Summary

1. Replace `kestrum_atlas.png` with terrain generated from Kestrum's own
   geography. Do this first: the painting and the game data disagree, and no
   interface work can hide it.
2. Replace node discs and straight lines with generated settlements, roads and
   army banners.
3. Replace the side inspector and spread-out controls with one bottom panel
   shared by armies and settlements.
4. Add map modes, notification priorities and final polish.

The simulation, saves, route graph and costs do not change.

## Review

### Why the painted map has to go

| Finding | Evidence |
| --- | --- |
| The painting does not match the map. 10 of the 72 authored country-sector sites fall in painted water: one in Northwatch, all six lower Lakeward sites, three in Rosevale. | Site positions in `regional_geography.json` tested against the `land`/`water` polygons in `map_presentation.json` |
| Two geographies are drawn at once. Authored forests, ridges, coasts and a river are translucent ribbons over a different painted landscape. | [Country capture](verification/ui_m03_country.png), `src/ui/world/terrain.rs` |
| The image is stretched. It is about 1672 pixels wide and drawn across 5280 at normal zoom, then up to 2.4 times larger again. | `src/ui/atlas.rs`, camera settings |
| Entering a city leaves the painting for flat green with rectangles. Country and region look like different games. | [Region capture](verification/ui_m03_riverfold.png), `src/ui/world/local_terrain.rs` |
| Borders are visible 8-pixel steps, recomputed every frame. | `src/ui/world/territory.rs` |

A generator that reads the same sites, routes and features fixes the first four
together. It can also draw the same land at both scales.

### What to take from the report

**Adopt:** map-first hierarchy, physical settlements, roads that follow terrain,
portrait-led army cards, one contextual bottom panel, one overlay at a time,
notification priorities, the charcoal/gold/parchment palette, and "do not simply
reskin".

**Already present; restyle or move, do not rebuild:** full-screen map, three zoom
bands with stable thresholds, pan/zoom/Overview, route preview, saved multi-season
routes, collapsible Attention, notification rail, Records (the report's
Chronicle), person career/history screens, portraits, and Enter Region (the
report's Enter Settlement).

**Correct, because the report's mockups do not match Kestrum:**

| Report | Kestrum | Plan |
| --- | --- | --- |
| Gold, Food, Influence | Gold, Wood, Stone | Show the real three |
| Character level | Class, career and service tier | Show class; tier on inspection |
| Supply 84% | Supplied or cut off | Two-state mark, no percentage |
| Army morale | Morale exists only inside battles | Omit from campaign cards |
| Stance, Encamp, Defend buttons | No such orders | Omit; do not add rules for the UI |
| Right-click orders, hover details | Touch must be able to do everything | Mouse shortcuts in addition to visible controls |
| Minimap | Overview already fits known land | Defer until play shows a need |

**Where the report is too optimistic:** it treats terrain as one phase of five
equal checklists. The generator is the main visual risk, so it gets a prototype
and a go/no-go review before anything depends on it.

## Scope decisions

| Decision | Reason |
| --- | --- |
| "2D image" means the atlas, on both the campaign map and title screen. | It is the only full-scene picture and the one in conflict with the data. |
| Layered character portraits stay. | They are already assembled per person from parts, and the anime style was chosen on 2026-10-03. Replacing them is a separate project. |
| Generation happens in the game at load, not as exported PNGs. | One source of truth, no image to drift, and 3.3 MB less to download. |
| 2.5D: shaded ground plus upright generated sprites. No 3D renderer. | Matches the report and the current flat camera and picking. |
| The landscape is the same in every campaign. The seed comes from the layout, not the campaign. | "Fixed geography" is a [confirmed decision](13-decisions-and-open-questions.md#confirmed-decisions). |
| Site positions, routes and authored features stay untouched. | Saves are validated against them; moving one needs a new layout revision. |

Some country sectors are laid out as near-regular grids. Curved roads and terrain
will soften this but may not hide it. If it still reads as a grid after R2,
propose layout revision 6 separately.

## Procedural art design

### Landscape generator

A new `src/landscape.rs` with submodules in the library crate, with no drawing
calls. It takes the complete static layout and answers, for any normalized point:
height, land or water, moisture, and ground type. Country and region views both
sample it. Region views apply the existing 8× transform and add finer noise.

Constraints are applied in this order, so the data always wins:

1. Every site sits on land. Roads cross water only on bridges, placed after the rivers.
2. Authored features set the landform: ridges raise height, forests and marshes
   set cover, coasts pull the shoreline, rivers cut a channel.
3. `geography` and resource tags shape the ground near each site.
4. The broad coast outline comes from the existing `land` polygons, roughened by
   noise. The `water` polygons trace the old painting and are removed.
5. Layered noise fills everything else.

Rivers need care. The authored segments are short, and one is a straight vertical
strip. Extend each end through low ground without crossing a road, stopping at
the sea or a small lake. If no such path exists, end in a spring or lake.

`is_atlas_land` becomes the generator's land test, so territory and labels use
the same shoreline as the picture. Older layouts and the Rosemarch scenario have
few or no authored features and must still generate from sites and tags alone.

### Rendering layers

| Layer | Method | Refresh |
| --- | --- | --- |
| Ground: colour, hill shading, water depth, shoreline | Generated image uploaded as a texture | Once per layout; once per region entered |
| Roads and rivers | Smoothed meshes following authored waypoints | When routes change |
| Territory tint and borders | World-space ownership grid with smoothed outlines | When control or knowledge changes |
| Mountains, trees, fields, buildings | Generated sprite sheet, batched and sorted top to bottom | Visible area only |
| Armies, labels, badges, fog | Drawn live | Every frame |

Start with a 2640×1485 ground texture (about 16 MB in memory) and let sprites
carry close-up detail. Generate it in row batches behind the title so the browser
build, which is single-threaded, stays responsive. Shader-generated terrain is
rejected: land tests need the same values on the CPU.

Toolkit `noise`, `raster` and `image_composition` cover the basics. Add layered
noise to the toolkit `noise` module, because other games can use it.

### Generated objects

- **Settlements:** one recognisable silhouette for each habitation stage from
  camp to major city, plus outpost, fort walls and ruins. Use a few seeded
  variants. Damage, construction, and wood/stone sources change the model.
- **Armies:** a banner with faction colour and emblem, and the commander's
  existing portrait. Stacks, sieges and cut-off supply keep distinct marks.
- **Emblems:** all eight botanical emblems drawn as simple heraldic shapes, since
  colour alone must not identify a faction.

**Secrecy:** landforms are public, as in the painting. Anything that depends on
a place's state (buildings, resource sites, roads, armies) must use the filtered
campaign view, never full state.

## Interface design

### Screen brief

| Question | Answer |
| --- | --- |
| Current decision | Where to move, defend or invest this season |
| Dominant focus | The map |
| Primary action | The selected object's order; End Turn when nothing is selected |
| Supporting information | Gold/Wood/Stone, date, urgent conditions |
| Deferred information | Accounts, full rosters, biographies, history, map controls' secondary options |
| Layout | Values below at 1920×1080; must also fit the 1280×720 logical minimum |
| Input | Everything works by touch; mouse and keys add shortcuts |

### Layout

| Position | Content | Size at 1920×1080 |
| --- | --- | --- |
| Top bar | Emblem and menu; resources with last season's net; date | 56 high |
| Left edge | Notification icons, collapsed | 56 wide |
| Right edge | Attention, collapsed | 56 wide |
| Bottom centre | Selected army or settlement; absent with no selection | about 1180×184 |
| Bottom right | End Turn, with map modes and zoom above it | about 200×150 |

By area the top bar, panel and End Turn group cover about 17%, leaving over 80%
of the map visible during selection. At 1280×720 logical size, a 1000×150 panel
and 48-high bar leave roughly 75%. Both meet the report's target; confirm them
on captures.

**Army panel:** name, commander, movement left and supplied/cut-off mark; six
cards; then March, Recruit and Details. A card shows portrait, name, troop type,
headcount bar and a wound or attention mark. Empty slots offer Recruit.

**Settlement panel:** name, size, owner and condition; current work; facilities
and an empty Build slot; then Develop/Enter Region, Recruit and Manage. Foreign
places show only what is known, plus Kingdom.

Full sheets (Career, History, Build, Records, battles) remain. They lose only the
actions that moved into the panel.

### Selecting and ordering

Today a tap on a destination moves the selected army at once. The report wants
left-click to select only. Support both without adding a confirmation:

| Input | Result |
| --- | --- |
| Tap or left-click army / place | Select it |
| Touch, army selected, tap a place | Move, as today |
| Mouse, army selected, right-click a place | Move or attack |
| Mouse, army selected, hover a place | Preview route, cost, arrival and known danger |
| March, then tap or left-click a place | Move; works without a right button |
| Middle-drag / double-click / Tab / Escape | Pan / focus / Overview / clear selection |

Battles, sieges and border crossings keep their existing review steps. The
tutorial text must name the new controls in the same slice that changes them.

### Map modes

Terrain is the clean default, with subtle borders. Ship **Political**, **Supply**
and **Military** first; their facts already reach the map. Economy and population
come later, for owned places only. Diplomacy colours can be part of Political. An
Infrastructure mode is unnecessary if roads read clearly.

### Notifications

Sort existing events into three levels: *critical* opens a card, *important* adds
an icon, *historical* goes only to Records. Existing delivery settings still win.

## Delivery

Each slice is buildable, committed separately, and checked with formatting,
strict Clippy, the source-size gate and the listed captures. Per project policy,
write no new tests. Files stay under 800 lines; several UI files are already close.

### R0: Landscape prototype, then decide

- Build the generator and ground texture. Show it through one capture scene,
  leaving normal play on the painting.
- Report any site or non-bridge road in water; the count must be zero for every
  supported layout.
- Measure generation time in native and browser builds, and memory.
- Capture the whole country, normal zoom and one region.

**Gate: the user reviews the captures.** Continue only if it looks like a coherent
place without symbols or labels. Proposed budget: under 3 seconds in the browser
with no frozen frame. If the look falls short, adjust the art direction here,
before other slices rely on it.

#### R0 results (2026-12-12)

Captures: `docs/verification/ui_landscape_{country,campaign,campaign_coast,region,region_river}.png`,
from `examples/landscape_review.rs`.

| Check | Result |
| --- | --- |
| Places in water, all seven layouts | 0 |
| Non-bridge road samples in water, all seven layouts | 0 |
| Bridges without water | 2 of 23 in layout 2/5, 1 of 18 in the current 3/5, otherwise 0 |
| Browser time, headless Chrome on one desktop, four runs | **3.2 to 3.5 s; misses the 3 s budget** |
| Longest frame while shaping | **0.65 to 0.87 s, one blocked frame; misses "no frozen frame"** |
| Longest frame while painting | 12 to 13 ms, with one run at 43 ms |
| Native release, one run | 0.5 s shaping, 1.2 s painting |
| Browser WASM heap | 26.5 MB, excluding the uploaded texture (about 10 MB) |

Times cover generation only, for a 2112x1188 country texture. The first attempt
used 2640x1485; the smaller one is softer at campaign zoom. Region views paint
separately, about 0.8 to 0.9 s each in a native development build.

Open before R1 ships: make shaping resumable like painting, and bring the total
under budget. Known flaws in the look: the river in the `landscape_region`
capture breaks where roads crowd it, some confluences are blunt or overshoot,
and trees and hills look smooth and rounded in region views.

### R1: The generated land replaces the painting

- Use it for country, region and title; remove the ribbon overlay, flat city
  background and dark region wash.
- Switch territory and labels to the new land test; smooth and cache borders.
- Delete the atlas, its loader, `map_path`, registry entry and README credit.
  Update `tests/asset_registry.rs`, which reads that path.
- Captures: title, early fog, full country, region, an older saved layout, Rosemarch.

#### R1 results (2026-12-12)

The painting, its loader and its land mask are gone. The land is built once per
launch behind the title and kept in memory; a new campaign reuses it. Regions are
painted on first visit and the last three are kept. Nothing is saved between launches.

| Check | Result |
| --- | --- |
| Places in water, and roads in water without a bridge, all seven layouts | 0 |
| Authored crossings no river reaches | 1 of 23 in layout 2/5 and 1 of 18 in the current layout; no bridge is drawn there |
| Browser time from start to finished country, three runs | 2.4 s after the river rework below |
| Longest land step in one frame, in the real browser game | under 16 ms; redrawing borders took 18 ms once |
| Browser download, gzip of the WASM | 0.2 MB larger from the faster build level; the 3.3 MB painting is gone |

The release profile now builds Kestrum at `opt-level = "s"` instead of `"z"`.
Headless Chrome, with software graphics, also showed pauses of up to 0.7 s at load
and 0.5 s when opening setup. They are not land work and were not investigated.

Captures: title, production_world, m03_early_fog, m03_country, m03_riverfold,
m03_westmere, gameplay and region (Rosemarch), and landscape_older_layout. No real
older save was available, so that layout was checked only in the review example.

Rivers were reworked after review. One drainage network, worked out from the open
sea inland over the generated heights, carries every river downhill. Rivers merge
where they meet, start on higher ground where they can, and cut a valley whose bed
never climbs. The audit reports 0 uphill beds in all seven layouts.

Bridges come last. Rivers ignore roads except for a small cost that discourages
running beside one; then every stretch of road over water gets a bridge, bank to
bank (35 in the current layout, where 18 were authored). Authored crossings only
say where a river must run. Combat and AI still use the Bridge tag on places, so
the extra bridges change no rules.

Left for R2: the small flat buildings, fields and trees in region views, which now
look out of place, and straight roads.

### R2: Places, roads and armies become physical

- Add the sprite sheet, settlements, landforms, curved roads, bridges and banners.
- Retune the zoom bands: buildings and sites close up; names, banners and main
  roads at normal zoom; kingdoms, capitals and large forces in Overview.
- Keep the 48-pixel touch target and crowded-group behaviour.
- Captures: each settlement stage, damage, siege, crowded capitals, all three
  bands, high contrast.

#### R2 results (2026-12-12)

Settlements, trees, rocks, fields and heraldry are modelled in code, rendered to
one sheet as they come into view, and drawn north to south. Every stage, fort
walls, ruins, damage, siege, construction and wood or stone sources has its own
look. Roads wind along one shared line (`landscape::winding`) that bridges, rivers,
part-seen roads and movement previews also follow. Armies are banners with the
faction emblem over the commander's portrait.

Review decisions:

- The small-model building style, the army portraits and the roads stay as they are.
- Ownership rings were too much information and are gone. Borders, tint and crowned
  standards show ownership; a ring marks only the selection.
- Crowding is solved by regions. From afar, each crowded vicinity shows only its
  capital, or else its largest settlement, with one danger mark. Tapping it zooms
  in, and its neighbours appear as they separate. Numbered circles are gone.

Zoom bands: Overview shows capitals, villages and larger, with compact banners
and dots for quiet places; normal zoom adds every settlement, names and portraits;
Detail adds resource captions, region pips and entrance marks.

Known issues, recorded and not pursued:

- Alert boxes ("Supply cutoff") still cover settlements. R4 reworks notifications.
- In region views an army banner can stand on top of a large city.
- Some roads kink near junctions, and some pairs run almost on top of each other.
- The river around Westmere still makes a squarish loop.
- Two different places are both called "Westmere Green" in the layout data.
- Kingdom names rarely find room in Overview; the standards identify kingdoms there.
- Browser memory rose from about 476 to 524 MB with the picture sheet.
- The browser land build is close to its 3-second limit and passes it on a busy
  machine. Time it again on a quiet one. Levelling only the climbing rivers and
  thinning road points was tried, but it overflowed the stack and was dropped.
- Not captured: high contrast and a close region view of a siege. Both are
  implemented. Region views were not timed in the browser.

### R3: One contextual panel

Ship as three commits: the top bar and controls; the army panel and ordering
rules; the settlement panel and removal of the side inspector.

- Keep one function per control area for both drawing and hit-testing.
- Update tutorial wording and Map Key alongside.
- Captures at 1920×1080 and the minimum size: no selection, army, stacked armies,
  owned/foreign/unknown place, recruitment, long names, tutorial. Exercise every
  row of the input table except middle-drag and double-click by touch.

### R4: Modes and priorities

- Add the three map modes with a short legend, then notification levels.
- Captures: each mode with eight factions, a cut-off army, and a busy season.

### R5: Polish and acceptance

- Apply the palette across sheets; add short panel and mode transitions with a
  reduced-motion option; consider a better body font than DejaVu Sans.
- Play an early and a developed campaign at 1080p and 1440p, native and browser.
  This also covers the outstanding
  [M05 acceptance](map-playability-plan.md#m05-integrated-playability-acceptance).

## Risks

| Risk | Response |
| --- | --- |
| Generated terrain looks like flat noise | R0 gate; spend effort on shading, sprites and composition, not more noise |
| Browser load time or memory | Measure in R0; reduce texture size before reducing sprite detail |
| Sprites and labels crowd the clustered capitals | Keep grouping; show fewer buildings per place below close zoom |
| Generated art reveals undiscovered facts | Landforms from static layout only; everything else from the filtered view |
| Mouse and touch rules diverge confusingly | March works the same on both; test both in R3 |

## Documents to update when work starts

- [Interface chapter](10-interface-and-accessibility.md): screen brief, layout
  and input rules (R3).
- [Decisions](13-decisions-and-open-questions.md): generated map, ordering rules.
- [Map playability plan](map-playability-plan.md): point M05 at R5.
- README controls and asset list (R1 and R3).

## Needs the user

1. The R0 look: approve or redirect from the captures.
2. Confirm that portraits stay as they are. The plan assumes yes.
