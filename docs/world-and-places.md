# World and places

## The map

The world is a fixed graph of 152 places joined by authored routes. It is the
same in every campaign; the seed decides starting kingdoms and contents. No route
or place is ever added or removed: settlements grow on existing places and roads
improve existing routes.

The land, rivers and bridges are drawn by `src/landscape.rs` from the layout, with
no image files. They are presentation only and never change routes or costs.
Landforms are public knowledge; anything about a place's state is not.

**Regions.** A functioning City or Major City opens a closer view of itself and
its nearby countryside. This is the same land seen nearer, never extra places or
income. New campaigns start with no regions open. *Rosemarch* is a small separate
scenario, kept for captures, that still uses nested regions with gate entrances.

## Control

| Term | Meaning |
| --- | --- |
| Occupancy | Which armies stand at a place |
| Control | Which kingdom holds the place; it may be contested |
| Claim | Which kingdom politically owns a Rosemarch region, decided by key sites |
| Occupation | How unsettled a newly taken place still is, 0 to 100 |

An army takes every unowned place it enters. It cannot enter foreign places at
peace. A fort must be besieged or assaulted.

## Time

The player acts, then each rival in turn. When all have acted, one season passes.
Four seasons make a year. Movement, battles and control resolve at once; income,
upkeep, building, sieges, recovery, growth and aging resolve once at the season's
end, followed by a checkpoint save. Seasons have no weather effects.

## Settlements

Unsettled → Camp → Outpost → Hamlet → Village → Town → City → Major City.

Size, fort, damage, occupation, and the capital and headquarters roles are
separate facts. A hamlet can hold a fort, and moving the capital changes no buildings.

- **Growth** comes from pressure built over seasons: safety, supply, trade, food,
  the capital and a Growth focus raise it; battle, isolation, damage and occupation
  lower it. Terrain caps the largest size. ([development.json](../assets/data/development.json))
- **Cities** need a deliberate investment in a safe, supplied Village or Town. No
  two cities may be direct neighbours. Each city already held makes the next dearer.
- **Decline** reduces a settlement and can leave a ruin. A ruin keeps its place on
  the map and can be reclaimed with an Outpost order.
- **Displaced people** move to safe friendly places nearby, or wait to be resettled.
  Population is moved, never invented.
- **Focus** is one of Growth, Fortification, Troop Training, Gold, Wood or Stone.
- **Building** covers outposts, forts, road improvements and five facilities:
  Training Ground, Stable, Infirmary, Workshop and Temple. Costs are paid up front;
  work pauses when its conditions fail. ([construction_rules.json](../assets/data/construction_rules.json))
- **Threats** are bandits and wildlife. Two start near each headquarters. From
  Year 4 bandits also seize ungarrisoned holdings of large realms.
  ([threats.json](../assets/data/threats.json))
