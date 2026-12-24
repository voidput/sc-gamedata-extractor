---
title: snares (voidput/snares)
tags: [docs, consumers]
updated: 2026-12-23
---

# snares (voidput/snares)

snares is the quantum snare planner at snare.starorg.tools: a static Vite/React page that solves where to park an interdiction ship so it covers the routes into a destination, all client-side from one baked `universe.json`. It reads four datasets. On every Pages deploy `scripts/bake-dumps.sh` sparse-clones `voidput/sc-gamedata-dumps` (LIVE is the latest release, PTU the newest prerelease, or a pinned `--tag`), checks `build.json` `channel` and that the four files exist, records the tags and `revision`s in `public/data/source.json`, and runs `scripts/build-data.mjs --data <dir> --channel live|ptu` to write `public/data/universe.json` and `universe-ptu.json`. `data-sync.yml` redeploys daily (skipped when the site already serves the same tags and revisions) and on the `workflow_dispatch` that `make publish` sends. Without `--data`, `build-data.mjs` falls back to a sibling checkout (`../sc-gamedata/data` or `data-ptu`). Pinned commit: `b000717`.

## Reads

| Dataset | Fields / keys it uses | Where |
|---|---|---|
| [game-starmap](../datasets/game-starmap.md) | `locations[]`: `recordName`, `type`, `name` (kind), `system`, `parent`, `position` (refuses a file with none), `quantum.arrivalRadius` / `obstructionRadius` / `adoptionRadius`, `size` (radius of a planet or moon), `hiddenInStarmap`, `amenities` (`Refinery`, `Hospital`, `Hangar XL`, `Commodity Trading - Loading Dock`), `armisticeRadius`, `monitoredRadius`, `jammerRadius`, `local`, `turnsWith`, `rotationHours`, `gridRadius`; top-level `_build`, `_extracted` | `scripts/build-data.mjs:33`, `:40-50`, `:52-57`, `:60-63`, `:66-97`, `:103-121`, `:209`, `:230-231` |
| [game-ship-components](../datasets/game-ship-components.md) | `quantumEnforcement[]`: `isTemplate`, `recordName`, `name`, `stats.radiusMeters`, `jammerRange`, `chargeTimeSecs`, `dischargeTimeSecs`, `cooldownTimeSecs`. `quantumDrives[]`: `isTemplate`, `manufacturer`, `recordName`, `name`, `size`, `grade`, `stats.driveSpeed`, `stageOneAccelRate`, `stageTwoAccelRate`, `spoolUpTime`, `cooldownTime` | `scripts/build-data.mjs:34`, `:130-156`, `:242-255` |
| [game-quantum](../datasets/game-quantum.md) | `rules`, copied whole into `universe.json`; the app types it as `Record<string, number>` | `scripts/build-data.mjs:35`, `:232`; `src/lib/types.ts:113` |
| [game-ships](../datasets/game-ships.md) | `vehicles[]`: `recordName`, `displayName`, `loadout.quantumEnforcement[0].item`, `loadout.quantumDrives[0].item` | `scripts/build-data.mjs:36`, `:135-151` |

Not read at the pinned commit, added for it on 2026-12-23: `locations[].containerParent` (the star map location whose object container holds the place; it replaces the planner's "nearest Lagrange point within 50 Mm" guess for the stop a route makes on the way to a Lagrange station or a gateway) and `locations[].rotationAxis` (a body's spin axis, `0,0,1` on every body so far). See [game-starmap](../datasets/game-starmap.md#derived-estimated-and-curated-values).

`bake-dumps.sh` also reads `build.json` `channel` and `revision` (`scripts/bake-dumps.sh:49-57`) and refuses a tag without the four files (`:58-60`).

## Contracts

- `game-starmap.json` keeps `_build`: `build-data.mjs` copies it into `universe.json` and reads its major version for the 5.0 rule below ([consumer-datasets](../plans/specs/consumer-datasets.md#contracts-to-keep-no-change-never-break)).
- `locations[].position` must exist on positioned locations, or the bake stops (`build-data.mjs:52-57`).
- `quantum.rules` stays an object of plain numbers; `jump` sits beside it, not inside ([game-quantum](../datasets/game-quantum.md)).
- The `quantumEnforcement` and `quantumDrives` stat keys above keep their names and values; tell snares before renaming ([game-ship-components](../datasets/game-ship-components.md)).
- `recordName` keeps the `<Type>.<id>` form: ids are cut after the first `.` (`build-data.mjs:38`), and loadout `item` matches the device id case-blind (`:132`, `:139`).
- A tag's `build.json` `channel` must match the channel it is baked as (`bake-dumps.sh:54-57`); the four files sit at `data/<name>.json`.
- General rules for every dataset: `_build` equals the tag, the `_schema` stem equals the file stem ([datasets README](../datasets/README.md#consumers)).

## Its own models and hypotheses

These are snares' readings, not record facts.

- **Snare vs dampener.** A device whose `stats.radiusMeters` is over 100 m is a snare; the game stores "no snare" as a 1 m radius. AI, test, salvage and other variants are skipped by an id regex ([build-data.mjs:123-156](https://github.com/voidput/snares/blob/b000717/scripts/build-data.mjs)).
- **Traffic weight.** Three tiers of how busy a place is (city planet 10, refinery station 9, full-service hub 8, down to asteroid bases 0.25), read off amenities because "the game files hold no traffic figures". Jump points to systems not in the data are dead ends; Nyx I and Levski count as hot from 5.0 ([build-data.mjs:158-225](https://github.com/voidput/snares/blob/b000717/scripts/build-data.mjs)).
- **Surface places.** Cities, outposts and points of interest without a position are baked as aliases of the nearest placed planet or moon above them ([build-data.mjs:99-121](https://github.com/voidput/snares/blob/b000717/scripts/build-data.mjs)).
- **Quantum travel time.** One mean acceleration of the two drive stages, symmetric braking; "good to a few seconds" ([src/lib/kinematics.ts](https://github.com/voidput/snares/blob/b000717/src/lib/kinematics.ts)).
- **Routes follow the containers.** Seen in game on 2026-12-23 (LIVE 5.0.205.33738): a far jump to HUR-L1 Green Glade Station is plotted through HUR L1 and stops there first, the same for CRU L1 and HUR L5, and a jump to a gateway stops at its jump point first. This matches `containerParent`, not `parent`; the records do not say the router uses it.
- **Routes, markers and turning places.** Routes as cones to the arrival radius, orbital marker positions fitted to measured distances, routing round bodies, which places turn with a body, and the parked-ship assumption are all marked as models in [docs/architecture.md](https://github.com/voidput/snares/blob/b000717/docs/architecture.md).

## Its docs

- [docs/architecture.md](https://github.com/voidput/snares/blob/b000717/docs/architecture.md): data flow from `game-starmap`, the solver model, routes round a body, turning places, dampen mode, law (armistice, monitored and jammer radii).
- [docs/plans/specs/snare-planner.md](https://github.com/voidput/snares/blob/b000717/docs/plans/specs/snare-planner.md): the v1 planner spec.

## Related

- [game-starmap](../datasets/game-starmap.md): positions, quantum radii, amenities and law radii it bakes
- [game-ship-components](../datasets/game-ship-components.md): snare devices and quantum drives
- [game-quantum](../datasets/game-quantum.md): the global quantum rules it copies
- [game-ships](../datasets/game-ships.md): which ships carry a snare
- [quantum-flight](../datacore/quantum-flight.md): the records behind drives and quantum rules
- [tool-data-sync](../plans/specs/tool-data-sync.md): how snares moved to baking from the dumps (step 4)
- [consumer-datasets](../plans/specs/consumer-datasets.md): the `_build` contract
- [dump-reuse](../plans/specs/dump-reuse.md#f-revisions-instead-of-silent-tag-moves-2026-11-25): the `revision` it compares
