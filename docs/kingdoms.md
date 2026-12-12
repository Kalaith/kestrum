# Kingdoms

A campaign has 4 to 8 kingdoms including the player's, each with a name and one of
eight botanical emblems. Every kingdom starts with one Village headquarters, one
army of Warriors, Spearmen and Archers, and a founding lord.

**Headquarters** is the root of supply and pays a bonus. **Capital** is a political
role that helps growth. They can be moved separately.

## Economy

Gold, Wood and Stone are the only stockpiles. Food, trade and horses are local
conditions. Prices and income are in [economy.json](../assets/data/economy.json).

- Income arrives before upkeep. Unpaid upkeep blocks recruitment and recovery until
  a later season is fully paid; there is no debt and no forced disbanding.
- Upkeep is charged per surviving formation, whatever its headcount.
- Places cut off from headquarters pay half. Damage and occupation reduce income;
  besieged, contested and ruined places pay nothing.
- Recruitment is immediate at a supplied place of Outpost size or larger. Riders
  need a Stable and horses, Medics an Infirmary, Siege Engines a Workshop and a Fort.
- Losing a facility stops new training there but takes nothing from people already trained.

## Diplomacy and endings

Kingdoms are at War or Peace, and all start at Peace. A peace carries a short truce.
Rivals weigh strength, recent losses and stalemate when offered peace, so holding
the line can end a war. ([diplomacy.json](../assets/data/diplomacy.json))

A kingdom is defeated when it has no settlement of Outpost size or larger and no
army; losing the capital is not enough. The victor annexes it or accepts submission,
which only removes it from play. The player wins when every other kingdom is
annexed or submitted, and loses by the same test as a rival.

## Rivals

Rivals use the same commands, costs and knowledge limits as the player, with no
income bonus. Each has a temperament: balanced, aggressive, defensive, peaceful or
expansionist. It changes when they fight, how far they spread and what they guard.
They avoid wars with stronger neighbours and limit how many they fight at once.
([ai.json](../assets/data/ai.json))

## What the player knows

Before a battle the player learns only that a hostile force is near. Fighting
reveals the troops and people who took part, and that record stays dated: it is
never updated from the enemy's real state. Alerts, searches, biographies and map
marks follow the same limit. Counts on danger marks count known conditions, not
enemy strength. Observer mode has no fog.
