# Kestrum documentation

| Document | Covers |
| --- | --- |
| [Campaign redesign plan](campaign-redesign-plan.md) | The active work, the next slice (R3) and known issues |
| [Vision](vision.md) | What the game is meant to feel like, and what stays out of it |
| [World and places](world-and-places.md) | Map, regions, control, the calendar, settlement growth and decline |
| [Kingdoms](kingdoms.md) | Economy, diplomacy, rivals, victory and knowledge |
| [Armies and combat](armies-and-combat.md) | Formations, movement, supply, battles and sieges |
| [People and history](people-and-history.md) | Careers, heroes, aging, households, succession and records |
| [Interface](interface.md) | Viewport, screens, controls, notifications and the opening guide |
| [Technical guide](technical.md) | Code map, rules that must hold, saves, checks and captures |
| [Portrait art](portrait-art.md) | Portrait layers and how to export them |

Numbers live in `assets/data/*.json`; these documents name the file instead of
copying the value. If a document and the code disagree, the code is what the
game does: fix whichever is wrong.

Change a document in the same commit as the behaviour it describes. Delete what
is finished or replaced; Git keeps the history. `docs/verification/` holds only
screenshots, so results worth keeping go in the plan.
