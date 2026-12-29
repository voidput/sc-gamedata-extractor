---
title: Cargo grid data
tags: [docs, plans, specs]
updated: 2026-12-28
status: active
---

# Cargo grid data

Put what a cargo planner needs on the ship itself: each grid's size in cells, its box size
limits as the record lists them, whether the ship loads at a dock, and the landing pad classes.
Asked for on 2026-12-28 by the two consumers that bake these from raw records today: the
[starorg-codex](../../consumers/starorg-codex.md) MCP `cargo` tool and the StarOrg Lab cargo
viewer page. Phase 1 is built; phases 2 and 3 are open.

Rules, as in [dump-enhancements](dump-enhancements.md#rules-for-every-item): values come from
records, anything resting on an assumption is marked, no prose, size growth measured.

## Problem and consumers

| Need | Before | Now |
|---|---|---|
| Grid size on the ship | join to [game-ship-components](../../datasets/game-ship-components.md) by item | `loadout.cargoGrids[].dimensions`, `cells`, `scu`, `container` |
| Box size limits per grid | not published | `minPermittedItemSize`, `maxPermittedItemSize`, as listed |
| Whether an SCU figure is exact | not stated | `cells` present means exact |
| Grid with no container record | silent (no size) | `noContainer: true` |
| Loads at a dock, not in a hangar | not published | `vehicles[].cargoHandling.requiresDocking` |
| Landing pad classes | hard-coded by the consumer | `landingPadSizes[]` |
| Grid position in the hull | not published | open, [phase 3](#phases) |
| Pad class per ship, pads per location | inferred or player-reported | open, [phase 2](#phases) |

## What the records contain

Read on 2026-12-28 from LIVE 5.0.205.51942.

- **`InventoryContainer.inventoryType`** (600 records). Open types (244) carry
  `minPermittedItemSize`, `maxPermittedItemSize` (`Vec3`, metres), `isExternalContainer` (true on
  45), `gridPosOffset` (non-zero on 4) and `gridCellSize.centimeters` (1 on all 244, not
  published: it is not the 1.25 m cell). Closed types (356) carry `capacity` in
  `standardCargoUnits` (265), `microSCU` (88) or `centiSCU` (3).
- **Cargo grid items** (146 in game-ship-components): 139 name a container; 138 of those are
  whole 1.25 m cells on every side (`GRIN_MTC_CargoGrid` is not). 7 name none: the six Javelin
  grids and `ANVL_Hornet_CargoGrid_F7C`. `MISC_Hull_A_CargoPlate` is typed `CargoGrid` but has
  no container component at all, so it has no component entry.
- **On ships:** 439 vehicles have grids, 908 grid entries. Every entry with a container (885)
  is whole cells, and Σ `scu` × `count` equals `totals.cargoScu` on all 439.
- **`CargoControllerParams`** on all 1,116 vehicles: `cargoRequiresDocking` and `cargoDeckLoaded`
  true on the five Hull C records only, with `loadBatchAmount` / `unloadBatchAmount` 32 SCU;
  the other 1,111 state false and 1 µSCU.
- **`VehicleComponentParams.cargoEntrySize`** (`Vec2`): 10 × 7 on three records (the Gatac
  Tyilui), zero elsewhere. No unit is stated.
- **`LandingPadSize`** (`landingpadsize/*.json`): six records, `id` 1 to 6, `shipSize` and
  `groundVehicleSize` (`Vec3`). Tiny 12 × 16 × 6, XSmall 24 × 32 × 12, Small 48 × 48 × 16,
  Medium 56 × 88 × 18, Large 72 × 128 × 36, XLarge 160 × 272 × 64.

## Decisions

- **`maxPermittedItemSize` is published as listed, not as a limit.** Reported by both consumers,
  not checked in game by this repo: the Cutlass Black main grid lists 2.5 × 1.25 × 1.25 (2 SCU)
  and carries larger boxes in game; applying it changes the full load on 35 of the Lab's 95 ships.
  Where min equals max at 2.5 × 10 × 2.5 (the Hull C grids) it reads as "32 SCU boxes only".
- **Sizes stay in metres** under the record's field names. `cells` is the only conversion, and
  only where every side divides by 1.25.
- **`container` is not an item reference.** The reverse-link walk takes every loadout string as
  a candidate item; a container name can equal a grid item's name in lower case
  (`rsi_constellation_taurus_cargogrid_tail`). The key is excluded there.
- **`boundingBox` is left as recorded.** Its axis order is not uniform: on 33 of 1,116 vehicles
  z is larger than y (Caterpillar 39.5 × 13.4 × 111.5, the Nox), elsewhere length is on y. No
  record says which axis is which, so no normalised length is derived. Noted in
  [game-ships](../../datasets/game-ships.md).

## Phases

1. **Done 2026-12-28.** Container fields in [game-containers](../../datasets/game-containers.md);
   the same on [game-ship-components](../../datasets/game-ship-components.md) `cargoGrids[].detail`
   and on [game-ships](../../datasets/game-ships.md) `loadout.cargoGrids[]`; `cargoHandling`;
   `landingPadSizes[]`. Additive, all three stay `@1`. Minified growth: game-ships +344 kB
   (2.9 %), game-containers +49 kB (29 %), game-ship-components +20 kB (0.5 %).
2. **Open: docking and pads.** Docking collar and dock tags per ship (`hardpoint_docking_collar`,
   `Station_Dock_Large`); any record tying a vehicle to a `LandingPadSize` (`ATC_DataManager`
   keys `timeToTakeOffMinOverrideByDockingClass` by it); per location the landing areas with
   their pad size and count, and whether the commodity kiosk auto-loads or has a cargo deck
   (consumers fall back to UEX's player-reported flags). Template rows in
   [game-starmap](../../datasets/game-starmap.md) (`DistributionCentre_TEMPLATE`,
   `HightechOutpost_TEMPLATE`): flag or drop. None of these records were read for this spec.
3. **Open: grid position and rotation in the hull.** The top request of both consumers; the Lab
   lays grids side by side without it. The port name is published
   (`cargoGrids[].ports[].name`); the port's transform is not in the DataCore records read here.
   Source not located.

Also open, docs only: whether the records say how the base and per-box loading times of
[game-cargo](../../datasets/game-cargo.md) `loading` combine. The consumers sum base + n × per box
as their own reading.

## Related

- [game-ships](../../datasets/game-ships.md): `loadout.cargoGrids[]`, `cargoHandling`, `landingPadSizes[]`
- [game-ship-components](../../datasets/game-ship-components.md): `cargoGrids[].detail`
- [game-containers](../../datasets/game-containers.md): the container fields
- [game-cargo](../../datasets/game-cargo.md): manifests and loading timings, unchanged
- [starorg-codex](../../consumers/starorg-codex.md): its copy of the crate follows this one
- [backlog](../next/backlog.md): phases 2 and 3
