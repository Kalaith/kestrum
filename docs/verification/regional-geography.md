# M03 regional geography

## Compatibility boundary

Campaign worlds now record `topology_revision` independently of presentation
`layout_revision` and campaign rules. Missing topology fields default to the
original graph (revision 1). `assets/data/world_layout.json` remains unchanged
as its durable compatibility source. Unknown topology and mixed presentation
revisions fail validation through the existing recoverable load path.

The atlas integrity checks validate supported historical layouts 1-4, missing
field deserialization with full world equality, and malformed revision/geometry
rejection. These are content-integrity fixtures, not a claim that the user's
on-disk catalogue or every historical battle has been played through.

Formatting, strict all-target/all-feature Clippy and the full remaining test
suite pass. The broader suite is justified by the save/generation boundary;
it includes source-size and asset-registry gates. No visual behavior changes
in this slice; no captures or publication are required for it.

The full suite passes 38 tests with one release profiling case ignored. A final
unsupported-version fixture adjustment passes the focused four-case atlas
integrity target and another strict Clippy run.

Commands: `cargo fmt --all -- --check`,
`..\rust_management\cargo.ps1 clippy -p kestrum --all-targets --all-features '--' -D warnings`,
and `..\rust_management\cargo.ps1 test -p kestrum`.

## Three-landscape prototype checkpoint

At this checkpoint, new production worlds used topology 2 / layout 5.
Northwatch has a wooded fort approach and a longer bypass; Alder Vale a
productive basin with lateral
connections; Westmere a river-bank landscape with secondary crossing geometry.
The overlay preserves 152 physical sites and all 191 baseline route identities,
endpoints and costs, adding routes 192-196. All 32 internal prototype roads have
authored bends, with bridge validation at every river crossing.

City access still requires ordinary paid investment. Layout 5 uses a fixed
country radius of 0.06 and affine local scale 8; discovery cannot rearrange the
map. Site positions, road bends, bridges and landforms share that transform.
Terrain is filtered by known anchors and drawn beneath the existing fog.
Historical regional and layout-4 city projections are unchanged.

The landscape capture journeys use deterministic clear-route seeds, ordinary
movement to discover connections, a legal partial move ending before its new
edge, queued next-season continuation, and paid road work where available.
Queued movement and completed road state are serialized and validated again.
Read receipts are dismissed through the existing actions for the geography
image, without removing campaign history. These controlled journeys do not
stand in for autonomous NPC play or every possible opening seed.

Formatting, strict all-target/all-feature Clippy and the source-size gate pass
on the final renderer. The full retained suite passed 38 tests, one ignored,
after the content/save changes; its unchanged results were reused during
capture-helper and rendering corrections. No experimental gameplay tests were
added. An initial capture lacked discovered destinations, a seed preflight
included a guaranteed opening threat, and legacy focus entered its region
twice; those helper failures were corrected before the successful batch.

The shared hidden capture wrapper completed all six scenes with exit 0. After
the final terrain-only refinement, the five affected scenes were recaptured
with exit 0; unchanged legacy evidence was reused. Every image is 1920x1080.

| Scene | Seed / state | Final bytes |
| --- | --- | ---: |
| [Northwatch](ui_m03_northwatch.png) | 260928; queued route 193, completed paid road | 387302 |
| [Alder Vale](ui_m03_alder.png) | 260931; queued route 194, completed paid road | 376238 |
| [Westmere](ui_m03_westmere.png) | 260932; queued route 196, completed paid road | 388673 |
| [Country Observer](ui_m03_country.png) | 260926; 152 sites, 10 terrain features | 4342259 |
| [Early frontier](ui_m03_early_fog.png) | 260928; three known opening sites | 718537 |
| [Actual legacy save](ui_m03_legacy.png) | catalogue payload 36; original layout 3 | 2676355 |

Primary visual review covered the three working city views, country overview,
early discovery and the older regional view. Distant approaches continue
beyond the working viewport; known roads, sites and river bridges align;
unrevealed countryside remains concealed. Overview and return controls stay
visible. The renderer uses joined landform polygons, small deterministic trees,
ridge marks and field parcels over the existing atlas presentation.

The real legacy payload is read-only: version 2 / layout 3, with one queued
movement plan, 45 construction orders, 481 history events and three battles.
Normal campaign parsing, validation and serialization preserve world,
knowledge, history, queued plans, work, battles, sieges and pending-battle fields.
The original file's SHA256 is unchanged:
`FEA3D8D1C8D421F21DBB634292413E40388F7ED18A65C94452FFF5ED91522224`.
It contains no active siege or pending battle, so their historical-load
behavior is not established by this capture. No save catalogue was modified.

The final pooled release WASM build exited 0. Headless Chromium loaded that
artifact and current checkout assets through an in-memory localhost server.
Test-host sizing measured 1920x1080 CSS and drawing-buffer dimensions at DPR 1,
with active WebGL, no console/page errors, failed requests or server misses.
Mouse tutorial actions invested in the capital (500/200/150 resources became
250/100/75), entered its earned region and returned through Country Map.
Overview changed scale; mouse and emulated-touch drags visibly panned the map,
and a touch tap activated Recenter. Browser and server were closed afterward.
This is emulated touch acceptance, not physical-device play or publication.

The autonomous observer replay, seed 260926 with eight factions, exited 0 at
round 40. It recorded 14 actual traversals of new routes: 192 twice, 194 six
times, 195 twice and 196 four times; 30 retained battles and 68 completed road
orders. No siege-history entries occurred in this bounded replay. These counts
establish exercised connections, not long-campaign balance or victory quality.
The six failed-capture logs created by this task were removed after verifying
their contents and successful replacement evidence; older ignored logs remain.

## Country expansion acceptance — 2026-11-17

The production overlay now uses topology 3 / layout 5. It preserves the 152
physical country sites and 191 baseline route identities, and adds eight
sector layouts with 72 country patches and routes 207–222. The five added
landscapes were reviewed alongside Northwatch, Alder Vale and Westmere.
Production-content validation and focused generation/atlas tests pass; those
checks cover all eight designated starts, supported historic layouts, and
four- and eight-faction generated worlds. The BFS start table above records
wood and stone distances for each headquarters (all within three routes).
Focused targets passed: atlas revision 4/4, content 5/5 and generation 2/2.
Formatting, strict all-target/all-feature Clippy and the source-size gate also
passed on the final capture helper.

| Scene | What was reviewed | Bytes |
| --- | --- | ---: |
| [Country map](ui_m03_country.png) | Seed 260926, eight Observer kingdoms, eight sectors and country branches | 4,232,131 |
| [Riverfold](ui_m03_riverfold.png) | River valley, bridge and distinct local roads | 316,599 |
| [Lakeward](ui_m03_lakeward.png) | Coastal approaches, crossings and local roads | 300,817 |
| [Rosevale](ui_m03_rosevale.png) | Marsh approach, causeway and local roads | 338,374 |
| [Eastfold](ui_m03_eastfold.png) | Mountain pass and alternate approach | 326,086 |
| [Southplain](ui_m03_southplain.png) | Open routes and settlement/supply hub | 334,373 |
| [Riverfold city journey](ui_m03_riverfold_major.png) | Production route through the paid city neighborhood | 203,531 |
| [Lakeward city journey](ui_m03_lakeward_major.png) | Production route through the paid city neighborhood | 266,235 |
| [Browser country map](ui_m03_browser_country.png) | Current release WebGL at an exact 1920×1080 canvas and drawing buffer | 3,433,355 |
| [Existing older save](ui_m03_legacy.png) | Actual catalogue payload 36, layout 3, read-only legacy load | 2,676,355 |

The hidden capture wrapper completed the native scenes and verified each image
at 1920×1080. Capture-helper assumptions initially failed on authored marker
types and the dynamic paid-city radius; both checks were corrected to match
the production topology and city neighborhood, then the captures passed. No
sector geometry or routes were re-authored for this acceptance.

The browser used the current release WASM build and checkout assets. Chromium
reported no page or console errors, failed requests or server misses; the
visible country map showed all eight starting kingdoms. Fullscreen was not
used. This verifies rendered browser map acceptance at the target resolution,
not physical touch or publication.

The 8-faction, 40-round Observer replay for seed 260926 exited successfully
after 1,270 steps. It recorded 57 traversals of new route IDs (21 distinct
IDs), including 207–221; 29 battles, 84 completed road orders and no siege
history. This confirms that AI movement used expansion routes while operating
on the production map. The replay ended at its round cap without a campaign
victory, so it does not establish long-campaign balance. Detached holdings were
observed in this run and remain covered by the separate AI recovery task.

The actual older catalogue payload loaded through normal campaign parsing,
validation and serialization in read-only capture mode. Its SHA256 remained
`FEA3D8D1C8D421F21DBB634292413E40388F7ED18A65C94452FFF5ED91522224` before
and after. The file was not modified. The separate normal title Continue path
and developed regional view remain in the active acceptance queue.

## Production start validation — 2026-11-17

The current production-content check reproduced the recorded Settings startup
failure: `SiteId(1005)` was reported without accessible wood. The graph did
contain wood and stone within three routes for every designated start; the
distance helper used a depth-first stack and could report a longer path before
exploring the nearer one. It now traverses breadth-first, preserving the
three-route rule while measuring shortest route distance.

| Start | Wood routes | Stone routes |
| --- | ---: | ---: |
| Northwatch (`1005`) | 2 | 3 |
| Alder Vale (`1015`) | 2 | 2 |
| Westmere (`1025`) | 2 | 3 |
| Riverfold (`1035`) | 1 | 3 |
| Lakeward (`1045`) | 3 | 3 |
| Rosevale (`1055`) | 3 | 3 |
| Eastfold (`1065`) | 3 | 2 |
| Southplain (`1075`) | 3 | 2 |

Formatting, strict all-target/all-feature Clippy and the full retained test
suite passed: 38 tests, with the release profiling test intentionally ignored.
The suite includes production content and source-size validation. The hidden
Settings capture starts at 1920×1080 and exits successfully; see
[Settings capture](ui_settings.png). No browser interaction or publication was
needed for this validator-only correction.
