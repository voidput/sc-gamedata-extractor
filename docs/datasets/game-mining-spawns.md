---
title: game-mining-spawns (game-mining-spawns.json)
tags: [docs, datasets]
updated: 2026-11-30
---

# game-mining-spawns (game-mining-spawns.json)

Where ores spawn. No single record links a place to an ore, so the domain walks a provider preset (one per body, belt or event) through its spawn groups, harvestable presets, rock entities and rock compositions down to the mineable elements. It then indexes the result per rock and per ore, and adds the hand-placed spots from loot-area slot presets. On LIVE 4.10.201.48085:
- 49 locations, 45 of them with ores and 27 named by a body;
- 1,014 spawn entries;
- 268 rocks, 260 with an RS signature;
- 801 `oreSpawns` rows;
- 33 ores in `oreLocations`;
- 41 ore keys, 33 with belts and 17 with spots.

Published size: 1,039,820 bytes minified (`jq -c . | wc -c`, `_schema` included; `build.json` LIVE r8 lists 1,039,819). Publish strips nothing here, so the parse output and the published file are the same size. The `_schema` key dates from tags 4.10.201.48085 / 5.0.202.35026 (commit `b9e3700d0`).

## Source

- Records (filters `**/harvestable/**`, `**/entities/mineable/**`, `**/mining/**` and `**/starmap/**`):

  ```text
  HarvestableProviderPreset   harvestable/providerpresets/**/hpp_<key>.json  (harvestableGroups[])
    -> HarvestableElement       groupName, groupProbability, harvestables[].relativeProbability
      -> HarvestablePreset      harvestable/harvestablepresets/<file>.json  (entityClass)
        -> EntityClassDefinition  entities/mineable/<rock>.json  (MineableParams, SSCSignatureSystemParams)
          -> MineableComposition  mining/rockcompositionpresets/**  (compositionArray[], depositName)
            -> MineableElement    mining/mineableelements/<element>.json  (resourceType)
  ```

  - Star map records give a location's body, system and path when the provider key names a star map object (26 locations).
  - Loot-area slot presets (through `item_sources::loot_areas`) give the `spots`.
- Rust: [`crates/sc-gamedata/src/domains/mining_spawns.rs`](../../crates/sc-gamedata/src/domains/mining_spawns.rs).
  - `impl Domain` at line 702, filters at line 714, `parse` at 733.
  - `describe_provider` at 74, `describe_rock` at 650, `rock_signature` at 643 ([slot 4 of the radar](../datacore/ordnance-sensors.md#the-eight-signature-slots) `baseSignatureParams.signatures`), `kind_of` at 628, `cluster_of` at 176.
  - `system_name` at 433, `belt_place` at 466, `ore_belts` at 508, `ore_spots` at 555.
  - `mined_elements` at 423 (also used by [game-commodities](game-commodities.md) `minedAs`).
  - `ore_core` and `area_place` are in `src/query/mined.rs` at 115 and 136.
- Derived from: `domains::starmap::build_locations` (the [game-starmap](game-starmap.md) locations), `domains::item_sources::loot_areas` (the [game-item-sources](game-item-sources.md) areas) and `domains::bodies::planet_resources` (the [game-bodies](game-bodies.md) planet file rows; `Domain::files` adds the body containers and the resource library).

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_schema`, `_assumptions[6]`, `locations[49]` (50 on PTU 5.0.202.46035, with `Nyx1`), `rocks[268]`, `oreSpawns[801]`, `oreLocations{33}`, `ores{41}`, `summary{14}`.

`summary` keys: `locations`, `locationsWithOres`, `locationsNamed`, `distinctOres`, `spawnEntries`, `withBodySize`, `withClusters`, `rocks`, `rocksWithSignature`, `oreKeys`, `oreKeysWithBelts`, `oreKeysWithSpots`, `planetFileLocations`, `planetFileEntries` (locations and entries read from planet files; both 0 on LIVE 4.10.201, 1 and 19 on PTU 5.0.202.46035).

### locations[]

| Field | Type | Meaning | Units/range | Source |
|---|---|---|---|---|
| `key` | string | Provider key, `HPP_` stripped (`Stanton2c_Belt`, `Pyro5e`) | 49 | record short name |
| `recordName` | string | `HarvestableProviderPreset.HPP_<key>` | | record |
| `system` | string? | Star map system, else the key's stem when it starts with a system name. `AaronHalo` → `Stanton` is curated | absent on 14 (Lagrange, AsteroidCluster, ResourceRush, ShipGraveyard, SpaceDerelict) | star map / heuristic |
| `body` | string? | Localized body name (the key is a string key), else the star map name | 27 | string table / star map |
| `place` | string | Readable place: the body, else built from the key | | `belt_place` |
| `placeSource` | string | `data` (body) or `heuristic` (built from the key) | 27 / 22 | derived |
| `starmapRecord`, `path` | string, string[]? | Matching star map record and the chain above it | 26 | star map |
| `bodySize` | number? | The star map object's `size` ([game-starmap](game-starmap.md) `locations[].size`). Read as the body's radius on planets and moons (Hurston 1,000,000; Aberdeen 274,000); the records do not say what it measures. `Pyro_AkiroCluster` 39,000 is not a body radius. The exact radius is [game-bodies](game-bodies.md) `radius` (differs by up to 833 m on 8 Stanton bodies) | m; 26 (`summary.withBodySize`) | star map `size` |
| `source` | string? | `"planetFile"` when the entries come from the body's planet file and no `HarvestableProviderPreset` record exists. `recordName` is then the container's archive path (`Data/ObjectContainers/PU/system/nyx/nyx1.socpak`). Absent otherwise | `Nyx1` on PTU 5.0 | [game-bodies](game-bodies.md) `bodies[].resources[]` |
| `entries` | object[] | Spawn entries (below) | 1,014 total | `harvestableGroups[].harvestables[]` |
| `ores` | string[] | Element keys reachable here | empty on 4 | derived |

`entries[]`:

| Field | Type | Meaning | Units/range | Source |
|---|---|---|---|---|
| `group` | string | Group name | 9 names, incl. `SpaceShip_Mineables`, `FPS_Mineables`, `Salvage_BrokenShips_*`, `Harvestables`/`Havestables` | `groupName` |
| `groupProbability` | number? | | 0.00033-45; scale differs by kind (see `_assumptions[0]`) | `groupProbability` |
| `relativeProbability` | number? | Weight within the group | | `relativeProbability` |
| `spawnShare` | number? | groupProbability × relativeProbability / sum of the group's weights | rounded 1e-5; max 35 | derived |
| `harvestable` | string | Harvestable preset file stem | | `harvestable` or `harvestableEntityClass` |
| `rock`, `kind`, `tier`, `deposit`, `signature`, `ores` | | As on `rocks[]` | absent when the chain does not reach a rock (663 entries) | resolved chain |
| `cluster` | object? | How the entry spawns in patches: one spawn places several of the same harvestable close together. `preset` (record short name, `MiningCluster_Med_Lrg`), `probability` (0..1: chance a spawn is a patch, else a single one), `minSize`, `maxSize` (fewest and most per spawn; `minSize` is 1 when `probability` < 1), `meanSize` (**estimate**: the size ranges weighted by their share, a size taken as even within its range, 1 for spawns that do not cluster) and `sizes[]` (`share`, `minSize`, `maxSize` per range; shares are the preset's `relativeProbability` normalised to 1) | 985 of 1,014 entries (`summary.withClusters`) | the entry's `clustering` → `HarvestableClusterPreset` (`probabilityOfClustering` / 100, `clusterParamsArray[]`). `minProximity` / `maxProximity` (spacing) are not copied |
| `ground`, `density`, `portion`, `sizeRange` | string?, number?, number?, number[2]? | Planet file entries only (group `PlanetResources`): the ground the row is tied to and the file's density, portion and size range. Such an entry has no `groupProbability`, `relativeProbability`, `spawnShare` or `cluster`; `harvestable` is the resource's library name (`gold`, `pouchweed`). A rock on two grounds has two entries | Nyx I: 15 ore entries on 13 rocks, 4 plant entries | [game-bodies](game-bodies.md) |

### rocks[]

| Field | Type | Meaning | Units/range | Source |
|---|---|---|---|---|
| `rock` | string | Rock entity class | 268 | entity short name |
| `kind` | string? | `ship` (235), `vehicle` (6), `hand` (26), from the `globalParams` file name | 1 absent | `MineableParams.globalParams` |
| `tier` | string? | `Common`..`Legendary`, from the composition name's prefix | 55 rocks | composition short name |
| `composition` | string | Composition short name | | `MineableParams.composition` |
| `deposit` | string | Localized deposit name | | `depositName` |
| `signature` | number? | RS signature on scan | 260 rocks; e.g. 4270 | `SSCSignatureSystemParams…signatures[4]` (0 = none) |
| `minimumDistinctElements` | number? | | e.g. 2 | `minimumDistinctElements` |
| `ores[]` | object[] | `{element, minPercent, maxPercent, probability, qualityScale}` | percent 0-100; `probability` 0-1 | `compositionArray[]` |
| `spawnsAt` | string[] | Bodies or keys whose entries reach this rock | empty on 212 rocks | derived |

### oreSpawns[], oreLocations, ores

- `oreSpawns[]`: one row per composition part per spawn entry. Fields: `ore` (element file stem), `oreKey`, `resource` (the element's ResourceType), `location`, `system`, `body`, `rock`, `kind`, `tier`, `signature`, `spawnShare`, `minPercent`, `maxPercent` and `qualityScale` (not 1 on 444 of 801 rows). By kind: ship 672, vehicle 54, hand 75. 147 rows have no system.
- `oreLocations`: `{element: [body or key, …]}`. Starorg's Dev table reads it as an index.
- `ores`: `{oreKey: {elements[], resources[], belts[], spots[]}}`.
  - `belts[]` (567 total) are summed per (location, rock): `location`, `place`, `placeSource`, `system`, `rock`, `kind`, `tier`, `spawnShare`, `minPercent` and `maxPercent`.
  - `spots[]` (253 total): `area`, `rock`, `slotShare` (0-1, rounded 1e-8), `configs[]`, and for 12 spots `place` with `placeSource: "curated"`.
  - Ore keys with no belt: `carinite`, `carinitepure`, `flowstone`, `jaclium`, `sadaryx`, `saldynium`, `testelementbalance` and `vlklimpet`.

```json
{"ore":"agricium_ore","oreKey":"agricium","resource":"Ore_Agricium","location":"AaronHalo","system":"Stanton",
 "body":"Aaron Halo","rock":"MineableRock_AsteroidUncommon_Aslarite","kind":"ship","tier":"Uncommon",
 "signature":3840,"spawnShare":0.0426,"minPercent":2,"maxPercent":5,"qualityScale":0.789}
```

## Derived, estimated and curated values

`_assumptions` has six entries (`MINING_ASSUMPTIONS`):

1. **Estimate:** `ores[].belts[].spawnShare` sums groupProbability × share of group over a location's groups, once per spawn entry. Group probabilities are not normalised across mining kinds (hand groups are in the tens, ship groups below 1), so compare it only within one kind.
2. `belts[].minPercent`/`maxPercent` are the lowest and highest bound over the parts of a rock that hold the ore, not a total. 55 of 268 rocks list an element twice.
3. **Heuristic:** `place` with `placeSource: "heuristic"` is built from the key (`Lagrange_B` → `Lagrange points`, `Pyro_Cool01` → `Pyro asteroid fields`, `Stanton2c_Belt` → `Yela Belt`). **Curated:** spots with `placeSource: "curated"` come from `area_place` (`rockcracker` → `Rock Cracker, Nyx`).
4. **Heuristic/curated:** `system` comes from the star map when the key names a body, else from the key stem; `AaronHalo` → `Stanton` is curated, and Lagrange, AsteroidCluster and ResourceRush keys have no system.
5. **Inference:** `locations[].bodySize` is the star map `size` in metres, read as the radius on planets and moons. The records do not say what `size` measures; on `Pyro_AkiroCluster` (39,000) it is not a body radius.
6. **Planet file locations.** A location with `source: "planetFile"` (Nyx I from PTU 5.0) has no provider record: its entries are the planet file's resource rows. `spawnShare` is absent, so the place sorts last among an ore's `belts`; `density` is not comparable with `spawnShare` and its unit is not stated. `oreSpawns[]` rows of such a location carry `ground` and `density` too. Only what the planet file places is listed: the hand mineables the star map text names for Nyx I (Aphorite, Dolivine, Sadaryx) are not in it.

Also derived, with no assumption: `entries[].spawnShare` (the per-entry share before summing), `kind` (from the global-params file name), `tier` (from the composition name), `oreKey` (`ore_core`: `MinableElement_FPS_Sadaryx` → `sadaryx`), `spawnsAt`, `oreLocations` and `summary`.

## Redaction

Nothing. `game-mining-spawns.json` is not in `PROSE_FIELDS`. `deposit` and `body` are localized names.

## Consumers

- **[SCMCP](../consumers/scmcp.md):** `src/versions.ts:37` registers `"mining-spawns": { file: "game-mining-spawns.json", collection: "locations" }` as the default cross-patch diff collection. Keep `locations` an array of records.
- **[starorg-codex](../consumers/starorg-codex.md)** (branch `dev`):
  - `crates/starorg-mcp/src/prebuilt.rs:220` needs top-level `locations`, `rocks`, `oreSpawns`, `oreLocations` and `summary`, schema 1, and checks the type with `typed_mining_spawns` (line 186), which deserialises `query::mined::MiningSpawns`.
  - `crates/starorg-gamedata/src/query/mined.rs:17-61` reads:
    - `rocks[]` `rock`, `kind`, `tier`, `signature`, and `ores[]{element, minPercent, maxPercent, probability, qualityScale}`;
    - `oreSpawns[]` `ore`, `location`, `system`, `body`, `rock`, `kind`, `tier`, `signature`, `spawnShare`, `minPercent`, `maxPercent` and `qualityScale`.
  - `crates/starorg-mcp/src/tools.rs:554` loads it. `app/src/components/commodities/MiningDetailView.svelte:21` and `app/src/lib/contract/types.ts:888` gate the Mining view on it.
  - The app's `crates/starorg-mcp/src/hints.rs` `system_name`/`belt_place` are due to be replaced by the dump's `system` and `place` ([dump-enhancements](../plans/specs/dump-enhancements.md), "Follow-ups").
- **sc-gamedata itself:** `src/query/mined.rs` (same fields) and `domains::commodities` (`mined_elements`).
- No reads in [snares](../consumers/snares.md), [MCsim](../consumers/mcsim.md), [Bindscape](../consumers/bindscape.md) or sc-telemetry.
- Contracts to keep:
  - `oreLocations` stays a list of names (Dev table index; dump-enhancements item 5 deviation).
  - `spawnShare` is not normalised across kinds.
  - The SCMCP and starorg keys above, and the general `_build` rule in [consumer-datasets](../plans/specs/consumer-datasets.md).
  - `_schema: "game-mining-spawns@1"` (since tags 4.10.201.48085 / 5.0.202.35026), and `build.json` `extractor` plus `files[]` hashes (same tags).

## Derivable data

- **Parse gaps:**
  - **663 of 1,014 entries resolve to no rock.** By group: `Salvage_BrokenShips_Elite`/`Normal`/`Poor` 198 each, `Salvage_FreshDerelicts` 48, `Harvestables` 13, `Havestables` 6, `SpaceShip_Mineables` 2.
    - The salvage entries point at `salvageablerepairable_shipdebris_*` presets, present at 22 belt and cluster locations.
    - The plant entries (`plant_decari`, `plant_prota`, …, at Pyro1, Pyro2, Pyro4, Stanton1, Stanton1a, Stanton2b and Stanton4) point at entities under `entities/scitem/harvestables/`, outside the `entities/mineable` filter. `harvestable_base_decari` has `HarvestableParams.looseSubConfigBase.subHarvestables[0].harvestable` → `harvestablepresets/fruit_decari.json`.

    Following these would give where salvage debris and gatherables spawn, with the same share maths. These are different activities, so they need their own top-level lists, not `oreSpawns`.
  - The 2 unresolved `SpaceShip_Mineables` entries are `mining_asteroidgoldonly` (the ResourceRush Gold locations). Its preset has `entityClass: null` and an empty `subHarvestables`, so the records themselves give no ore. That is why `ResourceRush_Gold` and `ResourceRush_Gold_HighDensity` have no ores, and it is not a parse error.
  - `oreLocations` lists the raw key where there is no body (`Lagrange_B`, `Stanton2c_Belt`, `Pyro_Cool01`) although `locations[].place` already reads `Lagrange points` / `Yela Belt`. The value cannot change (it is a contract), but a parallel `orePlaces` could carry `place`.
  - 241 of 253 `ores[].spots[]` have no `place`. [game-item-sources](game-item-sources.md) `areas[].place` now exists (item 4a), and 54 of the 60 distinct unplaced spot areas have one there (e.g. `cave_aberdeen_medium` → `Caves`, `asteroidbases/asteroidbase_dungeon_001` → `Asteroid bases`). That join is the open point of [dump-enhancements](../plans/specs/dump-enhancements.md) item 5. These places are **heuristic** (item-sources `placeSource`).
- **Fields the source carries but the dataset does not read:**
  - `HarvestableElement.clustering` → `harvestable/clusteringpresets/*.json` is now read into `entries[].cluster` (`cluster_of`, line 176); only `minProximity` / `maxProximity` (the spacing, e.g. 2 and 4 on `miningcluster_sml_med`) are still dropped.
  - `MineableCompositionPart.curveExponent`: 1.0 on 1,165 parts, and 1.5, 2, 2, 3, 4 and 5 on 6 others. The percent roll's shape is not established.
  - `HarvestableProviderPreset.areas[]` (`HarvestableAreaPreset`): biome modifiers on 6 providers (Pyro1, Pyro2, Pyro3, Stanton1, Stanton1a, Stanton4). Example: `debugGroupName: "Deserts"`, `globalModifier` 1.0, and `modifiers[]` that set `harvestableModifier` 0.0 on elements referenced by `_PointsTo_:ptr:N`. Resolving the pointers would say which ores a biome suppresses. Pointer resolution is not done anywhere in the crate yet.
  - `HarvestablePreset.respawnInSlotTime` (3600) and `harvestBehaviour.despawnTimer.despawnTimeSeconds` (600, plus `additionalWaitForNearbyPlayersSeconds` 300). All 207 `mining_*` presets share these values.
  - Rock `MineableParams.filledFactor` (1.0) and `SMineableHealthComponentParams.damageMapParamsCenter.laserDamageFullValue` (2500 on `MineableRock_AsteroidCommon_Iron`). What they change is not established.
- **Joins with other datasets:**
  - `rocks[].ores[].element` → [game-mining](game-mining.md) `mineableElements` (by lower-cased `recordName` short name; every element matches) gives per-rock resistance and instability. The Mining tab grading in starorg `query/mining.rs` would use it. **Estimate** if reduced to one rock difficulty.
  - `oreSpawns[].system` → [game-commodities](game-commodities.md) `resources[].quality.locationOverrides[].location` (`Pyro System`) gives which quality curve a belt rolls. The `qualityScale` effect on quality stays deferred (the files don't state how it applies; [dump-enhancements item 6](../plans/specs/dump-enhancements.md#6-quality-steps-and-share-estimates)).
  - `oreSpawns[].resource` → [game-refining](game-refining.md) `refinables[].raw` gives the refined product per belt.
- **Rock mass:** the entity's `SEntityPhysicsControllerParams.PhysType.Mass` is 1.0 on the sampled rock, while `MiningGlobalParams.defaultMass` is 100 (ship). A size or SCU per rock would rest on `cSCUPerVolume` and a runtime volume, which is an **estimate** the records cannot finish.

Related: [dump-enhancements](../plans/specs/dump-enhancements.md) items 4a, 5 and 6, and [dump-reuse](../plans/specs/dump-reuse.md).

## Related

- [game-mining](game-mining.md): resistance and instability per element
- [game-starmap](game-starmap.md): locations, system and `bodySize`
- [game-bodies](game-bodies.md): planet-file resource rows and exact radius
- [game-item-sources](game-item-sources.md): loot areas behind the hand spots
- [game-commodities](game-commodities.md): `minedAs` / `minedAt` from this file
- [game-refining](game-refining.md): refined product per ore
- [dump-enhancements item 5](../plans/specs/dump-enhancements.md#5-mining-one-ore-key-totals-per-belt-hand-spots): ore keys, belts and spots
- [dump-enhancements item 4a](../plans/specs/dump-enhancements.md#4a-area-place-classification): area places for the spot join
- [ordnance-sensors](../datacore/ordnance-sensors.md#the-eight-signature-slots): RS signature slot
- [changelog 2026-11-30](../changelog.md#2026-11-30): planet-file locations (Nyx I)
