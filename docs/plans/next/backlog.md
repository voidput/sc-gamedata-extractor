---
title: Backlog
tags: [docs, plans, next]
updated: 2026-12-28
---

# Backlog

- [ ] Dump enhancements: items [8](../specs/dump-enhancements.md#8-generated-name-fallback), [9](../specs/dump-enhancements.md#9-mission-and-quest-item-links), [4b](../specs/dump-enhancements.md#4b-area-placement-from-object-containers) ([spec](../specs/dump-enhancements.md))
- [ ] Tool data sync: [snares](../../consumers/snares.md), [Bindscape](../../consumers/bindscape.md), [MCsim](../../consumers/mcsim.md) fire + ordnance on the consumer side ([spec](../specs/tool-data-sync.md) [steps 4–7](../specs/tool-data-sync.md#steps))
- [ ] Bodies and atmospheric flight leftovers ([game-bodies](../../datasets/game-bodies.md) [Open questions](../../datasets/game-bodies.md#open-questions)): check `atmosphere.model` against one in-game density reading; read the drag and lift law and the efficiency curve's x axis from the executable before any top speed in air is published; point [game-mining-spawns](../../datasets/game-mining-spawns.md) `bodySize` at [game-bodies](../../datasets/game-bodies.md) `radius`; find what places hand mineables on Nyx I in PTU 5.0 (Sadaryx, Aphorite: `_v5` rocks and library resources exist, nothing read places them); read `creatureDistributions` and the geology and soil sets behind `ground`; Arena Commander planets under `ObjectContainers/EA/`
- [ ] Wikelo leftovers ([game-wikelo-trades](../../datasets/game-wikelo-trades.md)): read `additionalPrerequisites[]` (completed-contract tags, Wikelo rank; tags are bare GUIDs); find when a blueprint grant fires (`missionResults` slot 1, never slot 0); join `handIns[].item` to [game-item-obtain](../../datasets/game-item-obtain.md) for a cost-to-complete; add ship rewards to the game-item-obtain index (it has no ships)
- [ ] DataCore pass leftovers (the built gaps are marked **Built** in each note under `docs/datacore/`): radar group modifier and ping factors, heat-to-IR per item, signature spikes ([ordnance-sensors](../../datacore/ordnance-sensors.md#dataset-gaps) 11–13); `aiDamageModifiers` per vehicle ([damage-health](../../datacore/damage-health.md#dataset-gaps) 9); radiation emitters, room resource states, door breach and airlock cycle fields, room volumes and the door graph from `.socpak` ([rooms-atmosphere](../../datacore/rooms-atmosphere.md#dataset-gaps) 5, 6, 10, 11); the estimates that need a formula the records do not give (trip time, coolant balance, time to overheat, time to kill, detection range). [MCsim](../specs/consumer-datasets.md#3-game-ordnance-mcsim-new-dataset): switch `build_ordnance.py` to [game-ordnance](../../datasets/game-ordnance.md).
- [ ] Flight model blocks: [game-ships](../../datasets/game-ships.md) `flight.boost` and `flight.boostCapacitor` read the new-model block while `enableNewModel` is false; select by the flag, name both blocks, move time-to-full-speed under `flight.newModel`, `game-ships@2`. First: the Gladius boosted-roll check (240 or 200 deg/s) and the PTU 5.0.203 flag ([spec](../specs/flight-model-blocks.md) [phases](../specs/flight-model-blocks.md#phases))
- [ ] Crafting data: [game-blueprints](../../datasets/game-blueprints.md) drops every cost node's `context[]`, so the quality-to-stat modifiers (5,783 on LIVE), the 29 property records, fabricators and the starter set are unpublished; add them as optional fields (`@1` stays), plus item-cost `resource` and the scenario-progress blueprint pools, then the item-provenance rows in [game-item-obtain](../../datasets/game-item-obtain.md) ([spec](../specs/crafting-data.md) [phases](../specs/crafting-data.md#phases))
- [ ] Wikelo trades data: copy `requires`, `availability` and timers from the collector contracts onto each [game-wikelo-trades](../../datasets/game-wikelo-trades.md) trade, name the tags (`IntroDone`) and list the drop-off location templates ([spec](../specs/wikelo-trades-data.md) [phases](../specs/wikelo-trades-data.md#phases)); takes over the prerequisites part of the Wikelo leftovers above
- [ ] Stealth signature data: radar ping factors, focus angles and the ground-vehicle sensitivity addition, heat-to-IR per item and signature spikes ([ordnance-sensors](../../datacore/ordnance-sensors.md#dataset-gaps) 11–13) into [game-ship-components](../../datasets/game-ship-components.md) with the cross-section globals; thruster items, contact group and base signature per vehicle into [game-ships](../../datasets/game-ships.md), so the 67 ships whose EM total exceeds their listed items reconcile. Additive, both stay `@1`. Detection range stays out: no record gives it ([spec](../specs/stealth-signature-data.md) [phases](../specs/stealth-signature-data.md#phases))
- [ ] Cargo grid data, phases 2 and 3: docking collar and dock tags per ship, a pad size per vehicle if a record states one, landing areas and cargo services per location, the [game-starmap](../../datasets/game-starmap.md) template rows; then each grid's position and rotation in the hull, whose source is not located ([spec](../specs/cargo-grid-data.md) [phases](../specs/cargo-grid-data.md#phases))

## Related

- [cargo-grid-data](../specs/cargo-grid-data.md): docking, pads and grid position after the built phase 1
- [now](../now/todo.md): the active items ahead of these
- [ideas](../later/ideas.md): the ice box
- [changelog](../../changelog.md): what already landed
- [dump-enhancements](../specs/dump-enhancements.md): items 8, 9 and 4b
- [tool-data-sync](../specs/tool-data-sync.md): the consumer-side steps 4–7
- [consumer-datasets](../specs/consumer-datasets.md): MCsim's ordnance bake onto game-ordnance
- [flight-model-blocks](../specs/flight-model-blocks.md): which boost block is live, and the dataset change
- [crafting-data](../specs/crafting-data.md): modifiers, fabricators and item provenance
- [wikelo-trades-data](../specs/wikelo-trades-data.md): prerequisites and locations on each trade
- [stealth-signature-data](../specs/stealth-signature-data.md): radar rules, signature fields and thruster items for stealth and detection tools
- [game-wikelo-trades](../../datasets/game-wikelo-trades.md): the parse gaps behind the Wikelo leftovers
- [DataCore record map](../../datacore/README.md): the system notes whose dataset gaps are listed here
