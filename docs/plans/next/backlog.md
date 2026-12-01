---
title: Backlog
tags: [docs, plans, next]
updated: 2026-11-30
---

# Backlog

- [ ] Dump enhancements: items [8](../specs/dump-enhancements.md#8-generated-name-fallback), [9](../specs/dump-enhancements.md#9-mission-and-quest-item-links), [4b](../specs/dump-enhancements.md#4b-area-placement-from-object-containers) ([spec](../specs/dump-enhancements.md))
- [ ] Tool data sync: [snares](../../consumers/snares.md), [Bindscape](../../consumers/bindscape.md), [MCsim](../../consumers/mcsim.md) fire + ordnance on the consumer side ([spec](../specs/tool-data-sync.md) [steps 4–7](../specs/tool-data-sync.md#steps))
- [ ] Bodies and atmospheric flight leftovers ([game-bodies](../../datasets/game-bodies.md) [Open questions](../../datasets/game-bodies.md#open-questions)): check `atmosphere.model` against one in-game density reading; read the drag and lift law and the efficiency curve's x axis from the executable before any top speed in air is published; point [game-mining-spawns](../../datasets/game-mining-spawns.md) `bodySize` at [game-bodies](../../datasets/game-bodies.md) `radius`; find what places hand mineables on Nyx I in PTU 5.0 (Sadaryx, Aphorite: `_v5` rocks and library resources exist, nothing read places them); read `creatureDistributions` and the geology and soil sets behind `ground`; Arena Commander planets under `ObjectContainers/EA/`
- [ ] Wikelo leftovers ([game-wikelo-trades](../../datasets/game-wikelo-trades.md)): read `additionalPrerequisites[]` (completed-contract tags, Wikelo rank; tags are bare GUIDs); find when a blueprint grant fires (`missionResults` slot 1, never slot 0); join `handIns[].item` to [game-item-obtain](../../datasets/game-item-obtain.md) for a cost-to-complete; add ship rewards to the game-item-obtain index (it has no ships)
- [ ] DataCore pass leftovers (the built gaps are marked **Built** in each note under `docs/datacore/`): radar group modifier and ping factors, heat-to-IR per item, signature spikes ([ordnance-sensors](../../datacore/ordnance-sensors.md#dataset-gaps) 11–13); `aiDamageModifiers` per vehicle ([damage-health](../../datacore/damage-health.md#dataset-gaps) 9); radiation emitters, room resource states, door breach and airlock cycle fields, room volumes and the door graph from `.socpak` ([rooms-atmosphere](../../datacore/rooms-atmosphere.md#dataset-gaps) 5, 6, 10, 11); the estimates that need a formula the records do not give (trip time, coolant balance, time to overheat, time to kill, detection range). [MCsim](../specs/consumer-datasets.md#3-game-ordnance-mcsim-new-dataset): switch `build_ordnance.py` to [game-ordnance](../../datasets/game-ordnance.md).

## Related

- [now](../now/todo.md): the active items ahead of these
- [ideas](../later/ideas.md): the ice box
- [changelog](../../changelog.md): what already landed
- [dump-enhancements](../specs/dump-enhancements.md): items 8, 9 and 4b
- [tool-data-sync](../specs/tool-data-sync.md): the consumer-side steps 4–7
- [consumer-datasets](../specs/consumer-datasets.md): MCsim's ordnance bake onto game-ordnance
- [game-wikelo-trades](../../datasets/game-wikelo-trades.md): the parse gaps behind the Wikelo leftovers
- [DataCore record map](../../datacore/README.md): the system notes whose dataset gaps are listed here
