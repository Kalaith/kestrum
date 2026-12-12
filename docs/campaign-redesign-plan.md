# Campaign redesign plan

**Status, 2026-12-12: R0 to R4 are finished. R5, polish and acceptance, is under way.**

The goal is a map-first campaign screen: a physical, generated world with one panel for
whatever is selected. Rules, saves, routes and costs do not change.

| Slice | State |
| --- | --- |
| R0 Landscape prototype | Done, look approved |
| R1 Generated land replaces the painting | Done |
| R2 Physical places, roads and armies | Done |
| [R3 One contextual panel](#r3-one-contextual-panel) | Done |
| [R4 Map modes and priorities](#r4-map-modes-and-priorities) | Done |
| [R5 Polish and acceptance](#r5-polish-and-acceptance) | In progress |

## What R0 to R2 settled

- The land is generated once per launch from the world layout, behind the title. Regions
  are painted on first visit and the last three are kept.
- Sites are always on land. Rivers run downhill from the sea inland, and then every stretch
  of road over water gets a bridge. Only the authored Bridge tag on a place affects combat and AI.
- Roads, bridges, part-seen roads and movement previews all follow one shared winding line.
- The small-model building style, commander portraits on banners, and the roads stay as they are.
- Ownership rings are gone. Borders, tint and crowned standards show ownership; a ring marks
  only the selection.
- From afar a crowded area shows only its capital or largest settlement. There are no
  numbered circles.
- Layered character portraits stay.

## Known issues

Recorded, not being pursued unless a slice touches them.

| Issue | Where it belongs |
| --- | --- |
| Kingdom names rarely fit in Overview on the Terrain map; the Political map names them. | Open |
| A unit with no officer shows only its troop's initial on its card, as do buildings; they need art. | Open |
| Very long names are still cut short in the bottom panel; the full sheets show them. | Open |
| Mouse shortcuts (right-click, hover, March, middle-drag, double-click, Tab) are built but captures only exercise touch; they need a hands-on check. | Open |
| In region views an army banner can stand on a large city. | Open |
| Some roads kink near junctions or run almost on top of each other. | Open |
| The river around Westmere makes a squarish loop. | Open |
| Two places are both named "Westmere Green" in the layout data. | Open |
| Sectors laid out as grids may still read as grids. Fixing that needs a new layout revision. | Open |
| The browser land build is close to its 3-second limit (2.4 s measured in R1) and passes it on a busy machine. | R5 |
| Urgent cards and minor events are new in R4; whether the levels feel right needs play. | R5 |
| Browser memory is about 524 MB. | R5 |
| **Mute in background** in Settings does nothing: the toolkit does not report when the window loses focus. | R5 |
| The sounds and music were measured, not heard; their character and balance need a listener. Browser load time and memory were last measured without them. | R5 |
| A lost holding's card repeats itself: "Your faction lost control of X. control was lost". | Open |
| Unavailable Focus choices cut their reason short: "needs the matching local terrain or". | Open |
| Sixteen years in, the notification edge is full: eight icons and "+4", several with the same route or coin symbol and no way to tell them apart without tapping. | Open |
| A cut-off region repeats "Supply cutoff" beside every place in Terrain. One mark for the area would do. | Open |
| An army without a commander at hand shows an empty black frame on its banner. | Open |
| Close up, siege, supply, event and army marks crowd a besieged fort and hide most of it. | Open |
| Some captures save part-transparent, so their dimmed map looks grey. The game itself is not affected; the cause is in the shared capture tool. | Open |
| Battle screen issues are listed under [Armies and combat](armies-and-combat.md#known-issues). | Open |

## Interface design

| Question | Answer |
| --- | --- |
| Current decision | Where to move, defend or invest this season |
| Dominant focus | The map |
| Primary action | The selected object's order; End Turn when nothing is selected |
| Supporting information | Gold/Wood/Stone, date, urgent conditions |
| Deferred information | Accounts, full rosters, biographies, history |
| Layout | Below at 1920×1080; must also fit the 1280×720 logical minimum |
| Input | Everything works by touch; mouse and keys add shortcuts |

### Layout

| Position | Content | Size at 1920×1080 |
| --- | --- | --- |
| Top bar | Emblem and menu; resources with last season's net; date | 56 high |
| Left edge | Notification icons, collapsed | 56 wide |
| Right edge | Attention, collapsed | 56 wide |
| Bottom centre | Selected army or settlement; absent with no selection | about 1180×184 |
| Bottom right | End Turn, with map modes and zoom above it | about 200×150 |

At 1280×720 logical size use a 1000×150 panel and a 48-high bar. Confirm on captures that
about three quarters of the map or more stays visible during selection.

**Army panel:** name, commander, movement left and a supplied or cut-off mark; six cards;
then March, Recruit and Details. A card shows portrait, name, troop type, headcount bar and
a wound or attention mark. Empty slots offer Recruit.

**Settlement panel:** name, size, owner and condition; current work; facilities and an empty
Build slot; then Develop or Enter Region, Recruit and Manage. Foreign places show only what
is known, plus Kingdom.

Full sheets (Career, History, Build, Records, battles) remain. They lose only the actions
that moved into the panel.

Do not add things Kestrum has no rule for: character levels, a supply percentage, campaign
morale, Food or Influence, or stance buttons. No minimap unless play shows a need.

### Selecting and ordering

| Input | Result |
| --- | --- |
| Tap or left-click army or place | Select it |
| Touch, army selected, tap a place | Move, as today |
| Mouse, army selected, right-click a place | Move or attack |
| Mouse, army selected, hover a place | Preview route, cost, arrival and known danger |
| March, then tap or left-click a place | Move; works without a right button |
| Middle-drag / double-click / Tab / Escape | Pan / focus / Overview / clear selection |

This changes the mouse only: today a left-click on a destination moves the army at once.
Battles, sieges and border crossings keep their review steps.

## Remaining slices

Each commit is buildable and checked as the [technical guide](technical.md#checks) describes,
with no new tests. Files stay under 800 lines; several UI files are already close.

### R3: One contextual panel

Three commits:

1. The top bar and controls. Done 2026-12-12. The compass, the "Campaign view" caption and
   the full accounts strip went; the Army sheet still has the accounts. Observer keeps its
   own older control strip.
2. The army panel and the ordering rules. Done 2026-12-12.
3. The settlement panel, and removal of the side inspector. Done 2026-12-12. Recruit, Build
   and Focus still open a card at the left while choosing, and Observer keeps its older card.

- Keep one function per control area for both drawing and hit-testing.
- Change the opening guide, How to Play, Map Key, `game_page.json` and
  [interface.md](interface.md) in the commit that changes the control.
- Capture at 1920×1080 and the minimum size: no selection, army, stacked armies, owned,
  foreign and unknown places, recruitment, long names, the guide.
- Exercise every row of the input table, except middle-drag and double-click by touch.

### R4: Map modes and priorities

Done 2026-12-12, in two commits: the modes, then event levels and small map icons.

- Terrain is the clean default with subtle borders. Add **Political** (including diplomacy
  colours), **Supply** and **Military**, one at a time, each with a short legend.
  Economy and population may come later, for owned places only.
- Sort existing events into three levels: *critical* opens a card, *important* adds an icon,
  *historical* goes only to Records. The player's delivery settings still win.
- Capture each mode with eight kingdoms, a cut-off army and a busy season.

### R5: Polish and acceptance

Six parts:

1. The charcoal, gold and parchment palette. Done 2026-12-12. Shared interface colours are in
   `src/ui/palette.rs`; map and battlefield colours stay beside what they draw.
2. Short panel and mode transitions, with a reduced-motion setting. Done 2026-12-12.
3. Fira Sans replaces DejaVu Sans for body text. Done 2026-12-12. It is as tall, about a
   tenth narrower, and has the arrows the interface uses.
4. Review of high contrast and a close siege. Done 2026-12-12: high contrast reads well; the
   siege is clear in the panel but crowded on the map.
5. Browser measurements, which need a published build.
6. Acceptance play.

- Time the land build and measure memory in the browser on a quiet machine.
- Play an early and a developed campaign at 1080p and 1440p, native and browser, and note
  what the player could and could not explain:
  1. Four seasons of a developed realm: is there a worthwhile next goal, or a reason to wait?
  2. A battle: which condition decided it, and what would they change?
  3. An interrupted order: is the reason clear, and can it be recovered after a reload?
  4. A dismissed event: can they find it again?
  5. A person or place that now matters: why, and what is the next step for it?
