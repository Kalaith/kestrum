# Interface

This describes the game today. Shared rules are in
[UI_STYLE.md](../UI_STYLE.md).

## Viewport

Design at 1920×1080. From 1280×720 to 1920×1080 controls keep their size and a larger
window shows more land; above that everything scales up. The smallest supported canvas
is 1088×612, below which the game pauses and asks for more room. Management sheets are
laid out at 1280×720 and centred.

Everything must work by touch with visible controls. Primary targets are at least 48
pixels. Mouse and keys may add shortcuts but never be required.

## Map

- Tap a place or army to select it. With an army selected, tap a destination to move.
- With a mouse, a left-click always selects. Right-click sends the selected army, or choose
  **March** and click. Hovering previews the route, cost and known danger.
- Middle-drag pans, double-click centres, Tab switches Overview, and Escape backs out of
  March, then the selection, then opens the menu.
- Drag to pan; pinch, wheel or +/− to zoom. Arrow keys also pan.
- **Overview** fits known land and becomes **Return View**. The target button goes to
  the selected army or home. Selecting, ending a turn and closing sheets keep the camera.

| Zoom | Shows |
| --- | --- |
| Overview | Capitals, villages and larger, small banners, dots for quiet places |
| Campaign | Every settlement, names, commander portraits |
| Detail | Also resource captions, region markers and entrances |

From afar a crowded area shows one place, with one danger mark; tapping it zooms in.
Borders and crowned standards show ownership, and a ring marks only the selection.
Zoom limits and thresholds are in [map_presentation.json](../assets/data/map_presentation.json).

| Mode | Shows |
| --- | --- |
| Terrain | The land, with faint borders. The default |
| Political | Kingdom colours and names; war, truce or peace with each; red along an enemy border |
| Supply | Headquarters, the roads supply travels, and your land that is supplied or cut off |
| Military | Your land, known enemies, sieges and threats, every planned march, and troops in each army |

One mode is on at a time, and all but Terrain show a short legend. The legend steps aside
while the Attention list is open. Observer always uses Political, without a legend.

## Around the map

- **Top bar:** Menu, Country Map while in a region, stocks beside what last season actually
  added or cost, and the date. Full accounts are in the Army sheet. No forecasts.
- **Lower right:** the four map modes, Overview, zoom, the target button, Key, and End Turn. Pause and Step
  replace End Turn while rivals act.
- **Army panel:** bottom centre, for the selected army. Commander, place, movement left and
  supply; six cards, where an empty one recruits; March, Recruit and Details. The line above
  it states the current order and holds its choices: Review or Cancel Route, Kingdom, Clear
  Threat, Move Group, Next army and Enter Region.
- **Place panel:** the same spot, for the selected place. Size, owner, supply and condition;
  your own places show work under way, what stands there and an empty Build card. Actions are
  Develop or Enter Region, Recruit and Manage, with Armies, Focus and History on the line
  above. A siege or threat takes the first action. Other places show what is known, plus
  Kingdom. Recruit, Build and Focus open a card at the left while you choose.
- **Attention:** the triangle at the right edge. It lists conditions
  that are true now, such as sieges and cut-off armies.
- **Notifications:** dated events, under the bell at the left edge. Tapping one
  opens a small card and never moves the camera; Show on Map does. Events have three levels:

  | Level | Examples | Shown as |
  | --- | --- | --- |
  | Urgent | Holding lost, siege, army destroyed, vacant command, unpaid upkeep, ruin risk | A card at the start of your next season, and an icon |
  | Important | Battles, blocked routes or work, deaths, finished work, diplomacy | An icon at the edge and beside the place |
  | Minor | Threats cleared, supply restored, work resumed, recognitions | The bell's list, and Records where it is history |

  Settings can move any event type to the list only, or turn it off; that also stops its card.
  Levels are in [notifications.json](../assets/data/notifications.json).
- **Beside places:** small tiles for work, lost supply and events. They gain words when you
  zoom in, and lost supply also does in Supply mode.

## Other screens

Army, Manage, Career, Households, Succession, Records, Kingdom, Saves and Settings open
over a dimmed map. Costs, requirements and confirmation sit beside the action, and Back
returns to the same selection. Battles have preparation, playback and aftermath in one scene.

Panels, sheets and map modes arrive with a movement of about a fifth of a second, and controls
work from the first frame. **Screen movement: Reduced** in Settings turns these and the map fades off.

**Observer** runs a separate AI-only world without fog, with pause, step and three speeds.
It never touches the player's campaign.

## Sound

Sound repeats what the screen already shows, so the game can be played muted. All of it is
generated at start; there are no sound files.

- **Cues:** a tap for controls, a seal for accepted orders, a dull double knock for refused
  ones, and their own sounds for marching, building and raising troops. A bell marks each new
  season and a horn comes with an urgent card. Battle playback sounds each event as it happens.
- **Music:** one tune whose instruments come and go. Winter is the sparsest, with the most
  wind; drums enter when armies meet and grow when the battle runs.

Settings has separate volumes for music, effects, interface and ambience.
**Mute in background** silences the game while another window or browser tab is in front.

## Opening guide

Invest in the capital, enter its region, return, move and claim, clear a threat, raise a
second army and end the turn. Careers, households and Records follow. It can be dismissed
and resumed from How to Play. Its text names controls exactly, so change both together.
