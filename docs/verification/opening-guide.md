# Opening guide — 2026-10-08

The first-100-turn review found that the guide taught screens rather than a
strategic loop: it never mentioned claiming land, the bandits beside the
capital, a second army or rival aggression, and it reached careers and
households before the first End Turn.

## Lesson order

| Step | Lesson | Completed by |
| --- | --- | --- |
| 1–4 | Capital, city investment, region, Country Map | unchanged |
| 5 | Movement; the prompt now says moving into an unclaimed place claims it | an accepted move |
| 6 | Clear Threat: bandits or wildlife near the capital | an accepted Clear Threat order, or automatically once no threat is visible |
| 7 | Raise Army: a second force so one can claim while one guards | recruiting with New Army (filling an existing army does not count) |
| 8 | End Turn; rivals attack weaker neighbors, so keep armies strong | End Turn |
| 9–11 | Career, Household, Records | unchanged, now after rivals have acted |

Show Capital is offered for the Raise Army step. Older saves keep their
completed steps; a partly completed guide resumes at the first missing lesson.

## Validation

`tests/tutorial.rs` pins the new order and checks that Clear Threat and New
Army record their lessons while filling an existing army does not. The hidden
native capture walk-through (Xvfb, 1920×1080, 30 frames) ran every changed
scene through its assertions and was inspected:
[route / threat prompt](ui_tutorial_route.png),
[raise army](ui_tutorial_raise_army.png),
[first turn](ui_tutorial_first_turn.png) (new scene),
[rival turn](ui_tutorial_turn.png), [people](ui_tutorial_people.png),
[career](ui_tutorial_career.png), [households](ui_tutorial_households.png),
[review](ui_tutorial_review.png) and [complete](ui_tutorial_complete.png).
The capture records the Clear Threat receipt directly; the expedition itself is
covered by the test. Minimum-size, browser and physical-touch checks were not
run.

## Production walkthrough and closeout — 2026-11-17

Compared `src/game/tutorial.rs`, `src/state/tutorial.rs`, and
`src/game/tutorial_capture.rs` with M04. The guide follows accepted city,
movement, recruitment, turn, career, household, and Records actions; opening a
review does not itself spend resources or issue an order. The blocked movement
prompt appears when a selected destination has no valid route, and an accepted
connected move advances the lesson. Help resumes at the first unfinished
lesson. `TutorialProgress` still serializes its `completed` set and `dismissed`
flag using the existing snake-case `TutorialStep` names, so this work requires
no save migration or changes to old lesson values.

The live Riverfold walkthrough exposed an early skip: moving its only army out
of adjacent threat range auto-completed Clear Threat even though the active
bandits remained at an explored site and became actionable again after another
army was raised. Reconciliation now waits until no active threat remains on the
player's explored map. A fresh seed-260926 replay kept lesson 6/11 after moving
Rose Host to Riverfold Old Road, then offered the Bandits / Riverfold Crossing
expedition when the army returned to Riverfold Green. The victory advanced the
guide to Raise Army. This keeps the optional step adaptive without hiding a
known, still-actionable threat.

Three distinct production seeds were walked through in a local browser at a
**1920×1080** viewport. Riverfold and Westmere used the pre-fix release WASM;
Eastfold exercised blocked-action recovery on that same build. After changing
the Clear Threat reconciliation, the updated release WASM was rebuilt and the
Riverfold seed was replayed. All runs used workspace assets and an isolated
browser storage sandbox; no native save catalogue entry was opened or changed.
The browser reported no page errors or failed requests.

| Seed | Start and observed actions | Result |
| --- | --- | --- |
| 260926 | Riverfold Green; invested 250 Gold, 100 Wood, and 75 Stone; moved Rose Host to Riverfold Old Road; dismissed and resumed Help in the initial run. On the updated build, kept the Clear Threat step, returned to Riverfold Green, and cleared Bandits at Riverfold Crossing. | City investment opened the region; movement spent 3; Help resumed at the same 7/11 lesson; the updated build retained lesson 6/11 until the threat was cleared, then advanced to Raise Army. |
| 1613493245 | Westmere Green; invested in the capital; moved into the Westmere Bridge bandit encounter; started the battle and used To Result; recruited a second Warriors army; paused and stepped the first rival turn. | Rose Host won the encounter (95/100 Warriors remained); the guide advanced to Raise Army; the first rival turn could be paused and stepped. |
| 3894649421 | Eastfold Green; invested in the capital and entered its region; selected the army's current site as a movement destination, then chose Eastfold Bridge. | The live guide showed “This destination is unavailable” and the map explained that a connected route must begin at the army's current site. Choosing Eastfold Bridge spent 3 movement, arrived, and advanced the guide. |

The production starts show a useful investment consequence, two legal
movement choices (including an attack on bandits), blocked-action recovery,
visible rival playback controls, and three different starting regions. Help
dismiss/resume was exercised in the Riverfold campaign. The existing serialized
lesson names and old-save default dismissal were inspected in source; no
pre-change native save was loaded specifically for this walkthrough. The
career, household, and Records end of the guide remains covered by the existing
capture helper and prior captures, not by these short production walkthroughs.
No published build, physical device, or first-time human playtest is claimed.

Current browser evidence: [Riverfold after clearing the threat](ui_m04_opening_riverfold.png),
[Westmere starting region](ui_m04_opening_westmere.png), and
[Eastfold after blocked-action recovery](ui_m04_opening_eastfold_recovery.png).
The retained lesson is also shown [before the threat is cleared](ui_m04_opening_threat_retained.png).
