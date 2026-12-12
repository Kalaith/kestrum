# Armies and combat

## Armies

An army has six slots. Each holds one formation of troops, and at most one named
person serving in it. Extra people never add a slot, headcount or upkeep.

- Troops are Warriors, Spearmen, Archers, Riders, Medics and Siege Engines. Service
  can specialise them into Shield Guard, Pikemen or Light Cavalry.
- A formation at zero headcount is gone, with its history. A surviving one keeps its
  veterancy however many replacements it takes.
- An army works without any named person, but much less well. The commander is a
  separate appointment and need not be the person in slot one.
- Formations and people transfer freely between armies at the same place. They keep
  the movement they have spent, so a transfer never refreshes anything.
- Armies stack without limit. The cost is the ground left unguarded.

The roster names both parts: `Lord Catrin Cairn + Warriors`, `Apprentice Elian + Archers`,
`Hero Elian + Archers`.

## Movement and supply

An army moves at the pace of its slowest member. Terrain sets a route's cost and an
improved road lowers it, for invaders too. A long order goes as far as it can and
continues each season until it arrives, is cancelled or is blocked.

Supply runs from headquarters through friendly, uncontested places. A supplied
army recovers troops each season for Gold. A cut-off army does not recover, but it
can still move and fight, and it does not starve.

## Battles

Armies meeting at war trigger a battle. The player prepares, then watches.

- Each army fields three front and three rear positions, with ordered tactics per
  formation. Up to four armies a side can take part.
- Starting the battle decides it once, deterministically. Playback only shows the
  saved result, so pausing, skipping or reloading cannot change it.
- Up to eight rounds of attacks, reactions and morale follow. Opening a gap in the
  front exposes the rear. Morale exists only inside a battle.
- Losses, wounds, deaths, retreat, damage to the place and service are applied once.
- Survivors retreat to a legal neighbouring place. With none, the army is destroyed.

Tuning: [combat_rules.json](../assets/data/combat_rules.json) and
[battle_tactics.json](../assets/data/battle_tactics.json).

## Sieges

Attacking a fort can begin a siege lasting several seasons, during which its walls
weaken. Besiegers can maintain, assault or withdraw; defenders can hold, sortie or
escape; an outside army can relieve them and fight alongside the garrison. Damage
stays with the place after the siege ends. ([siege_rules.json](../assets/data/siege_rules.json))

## Known issues

- With three or four armies a side, battlefield groups overlap or leave the screen.
- A tactic's target priority is saved and used but cannot be edited.
- Tactic rows and leader arrows are too small for comfortable touch.
- The battle header averages morale by group, counting destroyed ones, instead of by troops.
