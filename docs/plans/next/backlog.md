---
title: Backlog
tags: [docs, plans, next]
updated: 2026-11-25
---

# Backlog

- [ ] Dump enhancements: items 4a, 5, 3, 8, 9, 4b ([spec](../specs/dump-enhancements.md))
- [ ] Tool data sync: hub fan-out, snares, Bindscape, MCsim fire + ordnance ([spec](../specs/tool-data-sync.md) steps 3–7)
- [ ] Dump reuse: publish 4.10.201 after merge, build.json manifest, `_schema`, game-npc-loadouts ([spec](../specs/dump-reuse.md) items D, A, B, C)
- [ ] Consumer datasets: game-fire fuel tanks + hitExplosion, game-ships capabilities, game-ordnance ([spec](../specs/consumer-datasets.md)) — after Rust switch-over
- [ ] Cross-dataset derivations D1–D8: refining keys, ship loadout parse fixes + totals, reverse links, missions joins, tag index ([spec](../specs/cross-dataset-derivations.md))
- [ ] DataCore pass leftovers (the built gaps are marked **Built** in each note under `docs/datacore/`): radar group modifier and ping factors, heat-to-IR per item, signature spikes ([ordnance-sensors](../../datacore/ordnance-sensors.md) 11–13); `aiDamageModifiers` per vehicle ([damage-health](../../datacore/damage-health.md) 9); radiation emitters, room resource states, door breach and airlock cycle fields, room volumes and the door graph from `.socpak` ([rooms-atmosphere](../../datacore/rooms-atmosphere.md) 5, 6, 10, 11); the estimates that need a formula the records do not give (trip time, coolant balance, time to overheat, time to kill, detection range). MCsim: switch `build_ordnance.py` to `game-ordnance`.
