# Kestrum

Kestrum is a generational strategy game about kingdoms, armies, people shaped by
service, and places changed by decades of war and peace.

## Current milestone

M01A of the [map playability plan](docs/map-playability-plan.md) is complete under
its [recorded scope](docs/verification/spatial-scale.md): spatial scale and map
navigation use the sole 1920×1080 spec. Engineering checks, 14 native captures,
automated native actions, background browser gameplay, publishing and reload
are recorded. The later [opening balance](docs/verification/opening-balance.md)
record supersedes the inherited production-victory failure.
It builds on M01's [kingdom overview](docs/verification/kingdom-overview.md).
M02's contextual orders, persistent routes and local seasonal consequences are
implemented; [its verification record](docs/verification/map-orders.md) owns
the acceptance scope. M03 regional geography is complete under its [recorded
scope](docs/verification/regional-geography.md); M04 opening-guide walkthroughs
are complete under their [recorded scope](docs/verification/opening-guide.md).
M05 integrated acceptance remains outstanding.
The [notification feature plan](docs/notification-plan.md) is implemented:
durable receipts, conditional forecasts, the compact event rail/card and local
delivery settings. The [hero portrait generator](docs/hero-portrait-generator-plan.md)
provides persistent identity, save compatibility, cleaner anime layered artwork
and cached portraits in person-related views. The current proof catalog has two
faces, two noses, two eye styles and three hair silhouettes; the larger release
catalog is deferred at the user's wrap-up request.
[Outstanding agent work](todo.md) records remaining platform/context acceptance;
the larger release portrait catalog remains deferred as requested. The
[verification record](docs/verification/portraits-events.md) distinguishes
actual checks from those remaining tasks.
The [design index](docs/README.md) identifies the owning documents and historical
evidence.

K01–K18 and B01–B07 are complete under their recorded scope. This describes
implemented systems and earlier checks; it does not establish satisfying map
play, settled campaign balance or full platform acceptance. The current source
and the latest scoped evidence take precedence over old milestone prose.

## Implemented campaign

- Observe opens a separate AI-only session from the title menu. Watch the full
  map without fog, inspect every kingdom, and use Pause, Step or 1×/2×/4× speed.
  Its Log button opens recent wars, battles, new people and forces, defeats, and
  territory changes. Native sessions write a JSONL audit to the local app-data
  folder (`%LOCALAPPDATA%\kestrum\observer_logs` on Windows), including each
  AI action, rejected candidate reasons, and the resulting faction, army,
  territory, siege and resource state. Browser sessions keep the visible feed
  in memory because the browser sandbox does not expose a user-accessible audit
  file. Leaving restores the human campaign. See the
  [Observer screen brief](#observer) and
  [verification record](docs/verification/observer.md).
- Production setup creates a seeded human kingdom with a name, botanical
  emblem, 4–8 factions and 152 country-map nodes. New campaigns have no regions.
  Every node can receive city investment once it reaches Village; a city cannot
  directly neighbor another City or Major City. Rosemarch is a separate authored
  test scenario.
- Seasonal faction rounds use deterministic commands and state-owned randomness.
  Rivals recruit, move, build, fight and progress through the campaign rules.
  Pause, Step and Resume control their atomic actions.
  Army targets grow with developed holdings and affordable upkeep. Isolated
  forces can release stalled builders and plan to reopen supply corridors;
  see the [mid-game recovery evidence](docs/verification/ai-recovery.md) and
  its headless observer replay command.
- Physical control, political claims, contested regions, secure supply,
  exploration and observed enemy knowledge are persistent.
- Six-slot armies support recruitment, transfers, supplied recovery, service,
  careers and specialization. Each formation holds one named member plus troops,
  or troops alone; commander appointment is separate.
- Construction, roads, development, damage, occupation, refugees, local threats,
  capitals and headquarters affect places through time.
- War, peace, truces, annexation/submission and saved victory/defeat are available.
  Submission is a narrow inactive defeat outcome, with no tributary simulation.
- Battle preparation, deterministic formation combat, tactics, doctrines, leaders,
  battlefield playback, lasting casualties, wounds, retreat and sieges are implemented.
- Aging, mentorship, households, succession, heirlooms and bounded histories
  preserve continuity. Hidden enemy details remain restricted.
- The save catalogue supports named saves and round checkpoints without a
  game-imposed slot cap, explicit overwrite/deletion, and storage recovery.

## Map controls

Tap an Army marker, then a destination to move immediately. Moving into an
unowned place claims it; holdings without a supply path to headquarters pay
half income. Long orders use the
available allowance and save their remaining physical route. End Turn refreshes
movement and continues those orders; encounters and changed access can pause them.
A destination can also be queued when no movement remains. Cancel Route stops
it; another destination replaces it. Review Route inspects the saved order.

For orders inside a region, select the army and tap **Enter Region**. Tapping
its current region also opens the local sites. These navigation actions retain
the selected army and any queued route. Tap a hostile site to advance: an
undefended site is captured and defenders trigger battle or a siege. A peaceful
border names the kingdom blocking passage and offers **Kingdom** to review
**Declare War**. Place inspectors show Peace or War beside foreign control.

An army's site can be yours while the surrounding political claim belongs to
a rival. **No supply** means there is no secure friendly route to headquarters;
it prevents normal recovery, not movement or attacks.

Tap a place to inspect it. Enter Region and Country Map retain their respective
camera contexts. Drag to pan; pinch, the mouse wheel, or visible +/− controls
zoom. Overview fits known land and changes to Return View, which restores the
working camera. Recenter focuses the selected army or headquarters at campaign
scale. Close dismisses selection. Selection, End Turn and returning from a sheet
retain the camera; End Turn remains reachable during movement selection.

On the production country map, tint, borders and crowned standards show known physical control.
Inside a city region, tint follows each revealed site's physical controller.
Legacy authored regions retain their political claims on the country map.
Occupation and contested marks remain separate. Labels respond to zoom,
importance and available space. Compact owned force marks expose route,
siege, idle and supply state; selection opens full counts and order details.
Overview aggregates nearby forces. From afar, a crowded vicinity shows only its
capital or largest settlement; tap it to zoom in on its neighbours before
choosing an exact place or army. Regional force groups and armies sharing one
physical site remain distinct. Map Key explains these scales and symbols.

The map has independent presentation bounds of 5280×2970 for the world and
3360×1890 for regions. At normal zoom 1 in a 1920×1080 layout, they span 2.75
and 1.75 screen widths.
Kingdom overview, campaign and local detail bands reveal information as space
allows. Different entry and exit thresholds keep labels stable near a boundary.
These dimensions change the drawing; the saved physical graph and travel costs
remain authoritative.

Gold, Wood and Stone stay in a lower strip with the last completed season's
actual income, upkeep paid/due and recovery spending. Attention starts collapsed
beside it, opens upward to three known conditions per page and collapses during
selection. Tap Attention to close the current selection and reopen the list;
tap an entry to focus its exact observed place or owned army. World-region warnings aggregate only known
internal threats, participant sieges and hostile contact cues.

Army Details opens composition, recruitment and people. Manage opens a place's
construction, roads, focus and local actions. Develop City costs 250 Gold,
100 Wood and 75 Stone for a kingdom's first city; each City or Major City it
already holds adds 50% to the next investment. It requires a safe, supplied Village or Town with usable
conditions and no directly neighboring City or Major City. A city then offers
Enter Region, showing the city and its connected countryside. Fields, woods and
buildings reflect observed development; country and local views share the same
places, routes and resources. Menu contains Kingdom, Records,
save/load, settings and help. Recruit, Build and Focus also open directly from
an owned place's compact map inspector.

The title, campaign, observer and Escape menus all open the same full-window
**Settings** page. **General** holds fullscreen, sound, map names and label
contrast; **Notifications** sets how each event type is delivered. **Apply**
saves both tabs and **Cancel** discards both. **Defaults** resets the visible tab.

The introduction starts by managing the capital and paying for city development,
then enters that capital's region and returns to the Country Map. Movement
(which explains claiming), clearing a nearby threat, raising a second army and
the first End Turn follow; careers, household review and Records come after
rivals have acted. It can be dismissed
or resumed from How to Play; an already developed capital does not require a
second investment. M04's opening walkthrough is recorded in
[verification](docs/verification/opening-guide.md); broader integrated
playability acceptance remains M05 of the map plan.

## Current map limitations

M02 brings common orders and local outcomes onto M01A's spatial map. Collision
avoidance can suppress a badge in crowded views; zoom in or use Attention and
the event rail to inspect it. Detailed army composition, diplomacy and histories
retain their dedicated views. The current city-region change replaces the eight
pre-unlocked production regions with country nodes and local views earned
through investment. The underlying
authored route clusters remain. M03 now provides eight distinct regional
landscapes on topology revision 3, with 16 new country branches; its acceptance
and known limits are in the [regional geography record](docs/verification/regional-geography.md).

These are known design problems addressed by the active plan. The map's full
canvas and unclipped controls alone do not establish strategic readability.

## Screen briefs

### Observer

Observer opens separately from the title menu. Choose an AI kingdom count and
world seed, then Start observing. Every kingdom uses the AI, and the world and
regional maps reveal all places, borders and armies without fog.

| Question | Observer screen |
| --- | --- |
| Current decision | Where to look and how quickly the simulation advances. |
| Dominant focus | The full atlas, with regional detail available on selection. |
| Primary action | Pause or resume; advance one AI action while paused; choose 1×, 2× or 4× speed. |
| Supporting information | Season, current AI kingdom, playback status and speed; a Log button opens notable events and shows where the native audit file is written. |
| Deferred information | All AI kingdoms in a separate roster; local detail on selection; help in the menu. |
| Layout and camera | Full-window map with compact controls along the lower edge. |
| Input and feedback | Visible tap controls, drag/pinch and zoom buttons; selected speed and paused status remain visible. |

Opening a sheet suspends automatic turns. The simulation handles battles and
diplomatic decisions without human orders. The event panel keeps the latest 200
notable observer events in memory. The native JSONL audit writes one record per
AI step, including the selected command, candidate rejections and a state
snapshot so a pass can be checked against resources, reachable targets, army
movement, supply, sieges and campaign rules. Observer sessions are separate from
campaign saves; returning to the title restores any campaign already in memory.

### Strategic map

The [interface chapter](docs/10-interface-and-accessibility.md) owns the target
screen composition; the [map plan](docs/map-playability-plan.md#target-screen-brief)
owns its delivery. The map is the dominant play area. Calendar, active faction,
balances and actual seasonal accounts support it, with a compact attention list
that gives way to selection. Political fill, local control marks, army commander
portraits framed by faction color, settlement symbols and importance-based
labels explain the known world. Camera controls, Menu and End Turn remain
reachable; the selected-place inspector and movement card retain direct
destination-tap movement. M01A establishes useful working and overview scales
with smaller unselected symbols and fewer full cards. M02 keeps common actions,
remaining routes, work and seasonal consequences in that context.
Known political borders show each kingdom's color on its own side of a dark
outline. They retain the existing fog rules and follow the generated shoreline.

The border-access correction keeps the selected army's next decision beside
the map: Enter Region exposes local attack targets without losing its route.
Supply warnings explain recovery, foreign control shows the diplomatic state,
and a closed peaceful border opens that kingdom's war review. The existing
confirmation remains the point where war is declared.

Kestrum fits the actual canvas with the toolkit's Full HD preset. From 1280×720
through 1920×1080, each layout unit uses one window pixel, so the atlas reveals
more terrain at the same working zoom as the canvas grows. Larger canvases scale
with the limiting dimension, giving 4K a 1920×1080 layout at 2×. Compact layouts
support a minimum canvas of **1088×612** at the 85% automatic scale floor.
Smaller canvases show a prompt to enlarge the window or turn the device.
Measure the usable canvas separately from window decorations and browser chrome.
Resources and actual receipts sit above the bottom camera controls; Attention
opens upward at the right. A selected place uses one narrow side inspector.
Overview deliberately frames known land, Return View restores the working
camera, and Recenter focuses a selected army or home. Map Key explains scale
and symbols. Tutorial prompts share the quiet top strip and disappear when
completed or dismissed.

An owned-place inspector keeps Recruit, Build and Focus beside the selected
place. Recruitment shows costs and blockers, lets the player choose a local
army or a new army, and can be opened for the selected army from its movement
card. Construction choices and builder review keep costs, progress steps and
eligibility visible; Back returns to the same map selection. Successful place
orders leave their status in the inspector. Foreign places keep the Kingdom
entry for detailed war and peace review.

Saved orders draw their remaining directed route after selection is dismissed;
the selected force's route is emphasized. Overview retains aggregate force marks
and suppresses unselected route lines. Work badges show progress and pause
reasons, and supply cutoffs sit beside affected known places. Seasonal badges
group eligible outcomes at the same place or route; tap the whole badge to open
the existing event card and step through the group. Active warnings take priority.
Delivery settings, discovery and acknowledgement still govern which receipts appear.

### Management and setup sheets

The current decision is the selected army, place, record, save or setup choice.
That sheet is the dominant focus; costs, eligibility and confirmation remain
next to its primary action. The map is dimmed behind it and secondary systems
stay in their own sheets. Existing sheet content keeps its readable pixel sizes
in a centered 1280×720 logical region of the fitted canvas. Sheet drawing and
pointer input receive the same translation and viewport scale. Back,
confirmations and on-screen text entry
remain visible touch controls. Sheet navigation preserves map camera context.

### Portrait and notification integration brief

Runtime integration is implemented; remaining acceptance is in [todo.md](todo.md).
People and Career keep their existing decisions:
choose a person, inspect their service, and act on available career or transfer
options. A 64px roster portrait and 128px Career portrait support recognition;
names, status, costs and visible actions remain readable beside them. Children
and unknown identities use generic silhouettes. Dated memories render only their
saved appearance. Portraits add no gameplay action or permanent map panel.

Seasonal notifications support deciding whether a recent change needs attention
before End Turn. The atlas remains visible around the notification card.
A compact rail beneath the header opens one narrow, dismissible card; the card
temporarily replaces the inspector/expanded Attention region. End Turn and map
pan/zoom remain available outside it. Details, Recent and per-type delivery
settings are deferred until selected. Visible Open, Close, Show on Map and paging
controls support taps without hover; opening a receipt alone does not move the
camera or issue an order. Counts, navigation and portraits use observer-safe facts.

### Battle screens

Preparation shows opposing formations in one landscape. Select a friendly group
to edit its slots, ordered tactics and leader, then Start Battle. Execution
offers play/pause, step, speed and skip; those controls only present the resolved
receipt. Aftermath shows surviving groups and Continue returns to campaign play.
Detailed reports remain retrievable.

The fitted viewport centers the battlefield within a 1280×720 logical sheet.
The battle review records dense placement and small tactic and playback controls.

The [battle plan](docs/battle-system-implementation-plan.md) records the completed
delivery and the [battle review](docs/verification/battle-review.md) records later
fixes and remaining presentation issues.

## Known validation limits

The [evidence index](docs/verification/README.md) owns the pointers to current
records and inherited limitations. M01A passed formatting, strict Clippy, the
800-line source limit and its final 14-scene native capture batch, all at actual
1920×1080. Its full suite passed all targets except the production-victory target;
one profiling test remains intentionally ignored. Automated native actions,
background browser gameplay, publishing and reload passed, with a complete
1920×1080 browser capture in [spatial-scale verification](docs/verification/spatial-scale.md).
These limits remain:

- The 2026-10-09 testing-policy review deleted the gameplay, campaign-scenario
  and `midgame` suites; the remaining tests cover only the source-size and asset
  gates, content and save integrity, and settled algorithms. Gameplay is
  verified by playing and capturing affected scenes.
- Current canvas fitting and browser resize checks are recorded in
  [responsive viewport verification](docs/verification/responsive-viewport.md).
- Dense battlefield placement, target-priority editing, small tactic controls
  and aggregate morale have recorded presentation findings.
- Physical-touch testing was waived on 2026-09-28; further platform, performance
  and balance work was deferred under that scope. The waiver does not make those
  checks pass or remove visible touch-control requirements.
- One release profiling test is intentionally ignored.
- Native operating-system rapid-click timing remains unverified; the final
  headless checks exercise synthetic pointer frames and dispatched actions.

These inherited limits remain until superseded by scoped verification evidence.
Rerun affected checks for implementation changes and report exact remaining
failures. Do not reopen completed packages or weaken their regression assertions.

## Native development saves

Native debug, release and browser builds open the title first. Choose Continue
from the title screen to resume the catalogue's selected campaign.

`examples/prepare_midgame.rs` creates a separate **Briarhold - Midgame Battle
Review** save through production commands: Year 16, 60 completed rounds, broad
discovery, developed holdings, multiple armies and ten named adults. It preserves
existing catalogue entries. The catalogue number and Continue entry depend on
local saves; they are not stable project configuration.

With the native game closed:

```powershell
..\rust_management\cargo.ps1 run -p kestrum --example prepare_midgame
```

Native catalogue storage lives under `%LOCALAPPDATA%\kestrum`. The generator is
tracked; the user's catalogue is not a fixture to overwrite. Loaded campaigns
focus home at normal campaign scale. Overview explicitly fits known geography;
camera positions are transient and do not change the saved campaign schema.

## Gameplay analytics

Kestrum shares anonymous gameplay statistics with Hatchery Signals by default,
without a prompt. It reports active playtime, entering a campaign, and completing the first
season. Reports omit kingdom names, world seeds, and save contents.

## Development

Use the actual registered workspace. Macroquad is pinned to `=0.4.16`; toolkit
path is `../macroquad-toolkit`. Follow [AGENTS.md](AGENTS.md),
[CODE_STANDARDS.md](CODE_STANDARDS.md) and [UI_STYLE.md](UI_STYLE.md).
Shared guidance is maintained in `rust_management/docs/`.

Follow the authorized [Kestrum validation override](PROJECT_AGENTS.md): choose
focused checks before each slice and commit it after review. Broader integration
checks run at meaningful boundaries, without repeating unchanged suites.
The [delivery guide](docs/12-delivery-and-validation.md#required-engineering-checks)
lists commands and evidence requirements. Publishing is not authorized for the
current task because the wrapper updates an external deployment tracker.

For UI changes, use affected scenes in `scripts/capture_ui.ps1`, write directly
to `docs/verification/`, replace equivalent captures and confirm launched games
exit. Review the actual canvas at 1920×1080 and relevant compact sizes, and
exercise affected browser interactions in a headless session.
Add `-ShowOutput` to the capture command to expose successful game metric lines
through the shared wrapper (toolkit commit `0e495c0` or later). Keep verification
hidden and omit fullscreen/visible options.

## Code and artwork

- `src/data/`: typed content and semantic validation.
- `src/state/`: authoritative campaign state, invariants and compatibility.
- `src/engine/`: commands, simulation, observer projection and faction rounds.
- `src/navigation/`: map targets, cameras and exploration.
- `src/game/`: input/action coordination, projection, storage and capture.
- `src/ui/`: rendering and explicit player intents.
- `assets/data/game_config.json`: save identity, asset paths, timing and atlas label placement.
- `assets/data/game_text.json`: title copy, season names, geography names and interface text moved from `game_config.json`.
- Other files in `assets/data/`: setup, balance, world layout and scenarios.
- `src/landscape.rs`: the country and regional ground, generated at load from the world layout and `assets/data/landscape.json`.
- `assets/fonts/`: Cinzel (SIL OFL) and DejaVu Sans (Bitstream Vera license).
- `catalog_thumbnail.png`: stable publishing thumbnail.

Current new campaigns use topology revision 3 and country layout revision 5.
`regional_geography.json` layers eight distinct landscapes and 16 new country
branches over the unchanged authored baseline. Existing saves retain their
supported topology and geography, including saves without a topology field.
