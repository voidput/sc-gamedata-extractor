---
title: Backlog
tags: [docs, plans, next]
updated: 2026-11-30
---

# Backlog

- [ ] Dump enhancements: items 4a, 5, 3, 8, 9, 4b ([spec](../specs/dump-enhancements.md))
- [ ] Tool data sync: hub fan-out, snares, Bindscape, MCsim fire + ordnance ([spec](../specs/tool-data-sync.md) steps 3–7)
- [ ] Dump reuse: publish 4.10.201 after merge, build.json manifest, `_schema`, game-npc-loadouts ([spec](../specs/dump-reuse.md) items D, A, B, C)
- [ ] Consumer datasets: game-fire fuel tanks + hitExplosion, game-ships capabilities, game-ordnance ([spec](../specs/consumer-datasets.md)) — after Rust switch-over
- [ ] Cross-dataset derivations D1–D8: refining keys, ship loadout parse fixes + totals, reverse links, missions joins, tag index ([spec](../specs/cross-dataset-derivations.md))
- [ ] Bodies and atmospheric flight leftovers ([game-bodies](../../datasets/game-bodies.md) Open questions): check `atmosphere.model` against one in-game density reading; read the drag and lift law and the efficiency curve's x axis from the executable before any top speed in air is published; point game-mining-spawns `bodySize` at game-bodies `radius`; find what places hand mineables on Nyx I in PTU 5.0 (Sadaryx, Aphorite: `_v5` rocks and library resources exist, nothing read places them); read `creatureDistributions` and the geology and soil sets behind `ground`; Arena Commander planets under `ObjectContainers/EA/`
- [ ] Wikelo leftovers ([game-wikelo-trades](../../datasets/game-wikelo-trades.md)): read `additionalPrerequisites[]` (completed-contract tags, Wikelo rank; tags are bare GUIDs); find when a blueprint grant fires (`missionResults` slot 1, never slot 0); join `handIns[].item` to game-item-obtain for a cost-to-complete; add ship rewards to the game-item-obtain index (it has no ships)
- [ ] DataCore pass leftovers (the built gaps are marked **Built** in each note under `docs/datacore/`): radar group modifier and ping factors, heat-to-IR per item, signature spikes ([ordnance-sensors](../../datacore/ordnance-sensors.md) 11–13); `aiDamageModifiers` per vehicle ([damage-health](../../datacore/damage-health.md) 9); radiation emitters, room resource states, door breach and airlock cycle fields, room volumes and the door graph from `.socpak` ([rooms-atmosphere](../../datacore/rooms-atmosphere.md) 5, 6, 10, 11); the estimates that need a formula the records do not give (trip time, coolant balance, time to overheat, time to kill, detection range). MCsim: switch `build_ordnance.py` to `game-ordnance`.
