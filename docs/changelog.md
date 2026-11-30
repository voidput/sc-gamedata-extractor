---
title: Changelog
tags: [docs]
updated: 2026-11-30
---

# Changelog

What changed in the extractor and the published data, by day. Built from `git log` on `main`;
merges and "published sizes" doc commits are left out. Per-field detail lives in each
[dataset note](datasets/README.md); plan progress in the [specs](plans/README.md).

## 2026-11-30

- **[game-ships](datasets/game-ships.md):** hull health from the vehicle XML `<Part damageMax>` (`hull.health`,
  `vitalHealthMin`, top-level `hullDefinitions`); gun stations per weapon and `loadout.seats[]`
  (`f453fcefc`).
- **[game-bodies](datasets/game-bodies.md), [game-mining-spawns](datasets/game-mining-spawns.md):** a body with no harvestable provider gets its resources
  from its planet file; PTU 5.0 adds Nyx I (`source: "planetFile"`, 19 entries).
- **[game-wikelo-trades](datasets/game-wikelo-trades.md):** collector contracts with their own hand-ins become trades
  (`summary.fromContracts`); title, description, `maxPerPlayer`, `blueprintRewards[]`,
  `notForRelease`; resource hand-ins.
- Published LIVE 4.10.201.48085-r8 and PTU 5.0.202.46035-r4.

## 2026-11-29

- **[game-bodies](datasets/game-bodies.md)** (new): planets and moons with radius, gravity, atmosphere and gas mix, and a
  derived pressure and density curve (`d66e86f4f`).
- **[game-mining-spawns](datasets/game-mining-spawns.md):** `bodySize` and patch sizes. **[game-ships](datasets/game-ships.md):** raw atmospheric flight values.
- Star map `size` documented as the body radius.

## 2026-11-27

DataCore pass, one note per system under [datacore](datacore/README.md):

- **[game-ordnance](datasets/game-ordnance.md)** (new): missiles, bombs, mines, countermeasures, racks and controllers; named
  radar signature slots.
- **[game-atmosphere](datasets/game-atmosphere.md)** (new): the room-system reference.
- Damage model, shield faces, flight and boost, explosions, fuel intakes.
- Misfire chain, heat by state, resource-network constants, component power states.
- Interdiction, quantum drive and jump tunnel stats; jump rules, solar systems, PTU route flags.
- `scripts/dataset_diff.py` proves a reparse only added fields.

## 2026-11-25

- **Rust switch-over:** the Rust crate is the only producer (diff, changes, notes, CLI, publish).
- **Cross-dataset derivations D1–D8:** reverse links (`stockOn`, `mountedOn`, `firedBy`), missions
  joined to reputation, starmap and law, [game-tag-index](datasets/game-tag-index.md), the resource chain on
  [game-commodities](datasets/game-commodities.md), ship totals per power state, quantum start estimates, manufacturer
  resolution, search index entry kinds.
- **New datasets:** [game-paints](datasets/game-paints.md), [game-npc-loadouts](datasets/game-npc-loadouts.md), [game-item-obtain](datasets/game-item-obtain.md), [game-keybinds](datasets/game-keybinds.md),
  game-attributes.
- `_schema` on every dataset; `build.json` with file hashes and a `<build>-r<n>` tag per publish.
- Per-channel release, launcher post-exit hook, dumps fan-out; publish dispatches data-sync to
  the tool repos only when something was published.
- A reference note for every dataset.

## 2026-11-24

- Starmap follows plain object containers at system level.

## 2026-11-14

- Starmap positions, zones, jammers, rotation period and local offsets from object containers.

## 2026-11-12

- Patch override for release titles.

## 2026-11-01

- Weapons baseline, build diffing, buff and nerf changes, deflection and engagement.
- Makefile and channel-aware releases; economy, armour, loot, law and consumables datasets;
  republishing a build.
- Rock scan signatures, quality bands, location hierarchy, blueprint rewards; material
  descriptions.

## 2026-09-05

- First extractor: Star Citizen game data into structured JSON.
