---
title: game-salvage (game-salvage.json)
tags: [docs, datasets]
updated: 2026-12-21
---

# game-salvage (game-salvage.json)

The global salvage constants: structural salvage (hull fracture and disintegration) and the multitool repair beam. It holds two objects read from two singleton records, plus `vehicles`: the record names of the vehicles whose stock loadout carries a salvage head. Most of the two records' bulk (highlight colours, VFX tags) is left out on purpose. On LIVE 4.10.201.48085 `summary` is `{records: 2, vehicles: 34}` and the published file is 2,121 bytes (revision 8 `build.json`, `_schema` key included; the key dates from tags 4.10.201.48085 / 5.0.202.35026, commit `b9e3700d0`). PTU 5.0.202.46035 (revision 4, 2,122 bytes) has the same constants and 34 vehicles; two names differ (`AEGS_Reclaimer_Boarded_001`/`_002` in place of `AEGS_Reclaimer_BIS2024_Temp` and `AEGS_Reclaimer_Showdown`).

## Source

- [DataCore records](../datacore/README.md#folders-a-dataset-reads), picked by the filters in `crates/sc-gamedata/src/domains/salvage.rs:108`:
  - `libs/foundry/records/vehiclesalvageglobalparams/vehiclesalvageglobalparams.json` (`_Type_` `VehicleSalvageGlobalParams`) → `structural`, `parse_structural_salvage` (salvage.rs:56).
  - `libs/foundry/records/sglobalsalvagerepairbeamparams/sglobalsalvagerepairbeamparams.json` (`_Type_` `SGlobalSalvageRepairBeamParams`) → `repairBeam`, `parse_repair_beam` (salvage.rs:69).
  - `**/entities/spaceships/**`, `**/entities/groundvehicles/**` and `**/entities/scitem/ships/**` → `vehicles`, `salvage_vehicles` (salvage.rs:82): every vehicle record (`is_vehicle_path` plus `VehicleComponentParams`) whose stock loadout carries a `SalvageHead` item not mounted on a gun (`carries_salvage_head`, `crates/sc-gamedata/src/domains/ships.rs:1059`), sorted. The prune (salvage.rs:120) keeps only `AttachDef`, `VehicleComponentParams` and the default loadout on entities.
- `Domain::parse` (salvage.rs:134) takes the first record of each global type; a missing record drops its object.
- Shares the salvage-head rule with [game-ships](game-ships.md) (`loadout.salvageHeads`, `capabilities.salvage`) but reads no dataset file. No localization needed.
- The module comment (salvage.rs:4) says per-tool stats (scraper heads, modifiers) "live on the items and are in [game-ship-components](game-ship-components.md)". On LIVE that holds only for salvage heads, and only partly; see Parse gaps.

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `structural{}`, `repairBeam{}`, `tools[]`, `canisters[]`, `repairServices[]`, `_assumptions[]`, `vehicles[]`, `summary{}`. `_schema: "game-salvage@1"` after `_build` (since tags 4.10.201.48085 / 5.0.202.35026), and an entry in `build.json` `files[]`.

### `structural`

| Field | Type | Meaning | Units/range (LIVE) | Source |
|---|---|---|---|---|
| `vehicleFractureForceScale` | number | Scale on the force that fractures a hull into salvageable pieces (doc comment, salvage.rs:27) | 0.25 | `vehicleFractureForceScale` |
| `sourceIdleFieldStrength` | number | Meaning not established | 0.1 | `structuralVFX.sourceIdleFieldStrengthValue` |
| `sourceMinEngagedFieldStrength` | number | Meaning not established | 0.2 | `structuralVFX.sourceMinEngagedFieldStrengthValue` |
| `disintegrateDissolveTime` | number | Time for a disintegrated piece to dissolve (salvage.rs:34) | 1; seconds per the doc comment | `structuralVFX.targetDisintegrateDissolveTime` |

### `repairBeam`

| Field | Type | Meaning | Units/range (LIVE) | Source |
|---|---|---|---|---|
| `hitsPerSecond` | number | Meaning not established | 10 | `hitsPerSecond` |
| `hitDuration` | number | Meaning not established | 0.3 | `hitDuration` |
| `hullThicknessMeters` | number | Hull thickness that repair material fills (salvage.rs:46) | 0.009; metres | `materialParams.hullThicknessMeters` |
| `ammoToMaterialFactor` | number | Repair material units per unit of beam ammo (salvage.rs:49) | 100 | `materialParams.ammoToMaterialFactor` |
| `materialResource` | string | Short name of the referenced `ResourceType` record | `"RMC"` | `materialParams.RMCResourceType` (`ref_short_name`) |

### `tools[]` (since 2026-12-21)

Every item with a `SWeaponActionFireSalvageRepairParams` fire action (`repair_tools`), by record name; `*template*` records left out. 7 on LIVE 5.0.205.33738: the Pyro RYT Multi-Tool attachment, four Cambio SRT records (base, two skins, Cambio-II "Glacier") and the two ship salvage heads (Salvage mode only, no canister).

| Field | Type | Meaning | Units/range (LIVE) | Source |
|---|---|---|---|---|
| `item` | string | Record short name | `grin_salvage_repair_01` | record name |
| `name` | string? | Localized name | `"Cambio SRT"` | `AttachDef.Localization.Name` |
| `canister` | string? | The `canisters[].item` the tool's stock loadout names (first in name order) | `grin_tool_resource_salvage_repair_01` | `SEntityComponentDefaultLoadoutParams` |
| `canisterCapacity` | number? | That canister's `capacity` | 750 (Cambio), 250 (multitool) | derived |
| `repair`, `salvage` | object? | The fire action whose `salvageRepairMode` is `Repair` / `Salvage` | see below | `SWeaponActionFireSalvageRepairParams` |

Mode fields, copied as recorded: `healthToAmmoRatio` (Cambio Repair 0.1, Salvage 5.8; multitool 0.08 / 2; heads 0.5), `maxHealthRepairRate` (160 / 670; 95 / 310; 10), `maxDamageMapRepairRate`, `materialEfficiency` (Cambio Salvage 0.7), `repairedMaterialRatio`, `maxVehicleDamageRatio`, `maxRepairRatio` (the Vec4's `x`; 0.9 on ship heads). Units are not stated in the records.

### `canisters[]` (since 2026-12-21)

Magazines whose `SAmmoContainerComponentParams.ammoContainerType` is `Salvage` (`canisters`): `item`, `name`, `capacity` (`maxAmmoCount`), `initial` (`initialAmmoCount`). 4 on LIVE: Cambio SRT Canister 750 and Cambio-Lite SRT Canister 250, each empty and `_filled`.

### `repairServices[]` (since 2026-12-21)

The entries of the `AreaServices` records that carry `commodityToHitPoints` (`repair_services`), by area name. 2 on LIVE 5.0.205.33738.

| Field | Type | Meaning | LIVE | Source |
|---|---|---|---|---|
| `area` | string | `AreaServices` record short name | `CryAstro`, `CryAstro_VehicleServices` | record name |
| `type` | string | The entry's struct type | `RepairService`, `RepairShipServiceDef` | `_Type_` |
| `commodityToHitPoints` | number? | As recorded; by the name, hit points per unit of commodity. Unit not stated | 10, 2,250 | same name |
| `commodityToDegradationLifetime` | number? | As recorded; meaning not established | 30, 2,250 | same name |
| `commodity` | string? | `ResourceType` the service spends | `HPMC`, `RMC` | `repairCommodity` |
| `serviceDelayTime` | number? | Seconds, by the name | 4 | same name |

`CryAstro_VehicleServices` is the record the `ShipServicesProviderParams` of 86 vehicles name ([game-ships](game-ships.md) `services`): the repair a ship gets when landed on an Idris, Liberator, Polaris and the like. Which locations use `CryAstro` is not read.

`_assumptions[]` holds the readings [game-ships](game-ships.md) `repair.canistersEstimate` and `repair.shipServiceEstimate` use.

### `vehicles`

`string[]`: `EntityClassDefinition.<className>` of each vehicle whose [stock loadout carries a salvage head](../plans/specs/cross-dataset-derivations.md#d5-per-ship-totals-from-loadout--components), sorted. 34 on LIVE: 16 `AEGS_Reclaimer*`, 3 `ARGO_MOTH*`, 6 `DRAK_Vulture*`, `GAMA_Hyun`, 5 `MISC_Fortune*`, 3 `RSI_Salvation*`.

### `summary`

| Field | Type | Meaning | Range |
|---|---|---|---|
| `records` | integer | How many of the two records were found | 2 |
| `vehicles` | integer | Length of `vehicles` | 34 |

### Example (LIVE, file body, `vehicles` trimmed)

```json
{
  "structural": {
    "vehicleFractureForceScale": 0.25,
    "sourceIdleFieldStrength": 0.1,
    "sourceMinEngagedFieldStrength": 0.2,
    "disintegrateDissolveTime": 1
  },
  "repairBeam": {
    "hitsPerSecond": 10,
    "hitDuration": 0.3,
    "hullThicknessMeters": 0.009,
    "ammoToMaterialFactor": 100,
    "materialResource": "RMC"
  },
  "vehicles": ["EntityClassDefinition.AEGS_Reclaimer", "EntityClassDefinition.ARGO_MOTH", "EntityClassDefinition.GAMA_Hyun"],
  "summary": { "records": 2, "vehicles": 34 }
}
```

## Derived, estimated and curated values

Values are copied as is; `materialResource` is the reference's short name. `vehicles` is derived: a vehicle is listed by the loadout rule above, not by a record field naming it a salvage ship.

## Redaction

[Nothing](README.md#redaction). `game-salvage.json` is not in `PROSE_FIELDS` (`crates/sc-gamedata/src/localization.rs`, redaction module).

## Consumers

- **[sc-telemetry](../consumers/sc-telemetry.md)** (branch `feat/gamedata-hub`) `sctelemetry/shipcaps.py:29` (`SALVAGE_FILE`) loads it next to `game-ships.json` (`:273-276`). `salvage_classes` (`:66`) looks for a `vehicles` or `ships` list of class or record names, or of objects with `recordName` / `class` / `className`. The file's `vehicles` is a list of record names, one of those shapes, so its 34 vehicles now reach the [salvage flag](../plans/specs/consumer-datasets.md#4-game-ships-capabilities-sc-telemetry). `gamedata_hub.py:36` fetches it from the dumps hub.
- Contracts from [consumer-datasets](../plans/specs/consumer-datasets.md): the file stays at `data/game-salvage.json`; `_build` equals the tag; the `_schema` stem is `game-salvage`; `build.json` `files[]` size and sha256 match the published bytes. `vehicles` must keep one of the shapes `salvage_classes` accepts.
- **[starorg-codex](../consumers/starorg-codex.md)** (branch `dev`): the [dump reader](../plans/specs/dump-reuse.md) lists it in `DUMP_USE` (`crates/starorg-mcp/src/prebuilt.rs:228`): schema version 1, top-level keys `structural`, `repairBeam` and `summary` required, no redaction accepted. Contract: keep all three keys.
- No other checked consumer ([snares](../consumers/snares.md), [MCsim](../consumers/mcsim.md), [Bindscape](../consumers/bindscape.md), [SCMCP](../consumers/scmcp.md)) reads it.

## Derivable data

The game data is CIG's: we don't add to it, we derive from it. More that the shipped records already hold:

### Fields the source records carry that the dataset does not read

From the two global records in `extracted-data` (files dated 2026-11-12, build 4.10.201.48085):

- `SGlobalSalvageRepairBeamParams.highlightParams.colors[].hullThreshold`: 0.9999, 0.66, 0.33, 0.0. These are the hull-health bands the repair HUD colours by. UI data, but they are the game's own condition bands.
- `SGlobalSalvageRepairBeamParams.highlightParams.filterItemTypes[].itemType`: Seat, Usable, SalvageFillerStation, Display, SeatAccess, SeatDashboard, NOITEM_Vehicle, WeaponPersonal, Relay. Whether this list excludes those types from repair or only from highlighting is not established.
- `globalSalvageAudioParams.friendlyFireMessageCooldownScale` 10.0. Meaning not established.
- `VehicleSalvageGlobalParams.structuralVFX` tag references (`sourceResonateTag`, `sourceDisintegrateTag`, `sourceFieldMaterialsTag`, ...) into `tagdatabase`. These could be resolved to tag names through [game-item-tags](game-item-tags.md) data.

### Per-ship salvage data the records hold

Item records under `extracted-data/libs/foundry/records/entities/scitem/ships/` (files dated 2026-11-24):

- **Salvage modifiers.** `entities/scitem/ships/utility/salvage/salvagemodifiers/*.json` carry `EntityComponentAttachableModifierParams.modifiers[].weaponModifier.weaponStats.salvageModifier` (`SSalvageModifier`); their `AttachDef.Type` is `SalvageModifier`. Example, `salvage_modifier_scraper_large`: `salvageSpeedMultiplier` 0.05, `radiusMultiplier` 6.0, `extractionEfficiency` 0.6. None of these items is in [game-ship-components](game-ship-components.md) (0 matches for `Salvage_Modifier` across all categories), so the module comment's claim does not hold for modifiers. [game-ships](game-ships.md) now lists the stock ones per vehicle in `loadout.salvageModifiers` (item, name, `head`, `count`; `ships.rs:1330`), without their stats.
- **Salvage heads.** `Salvage_Head_standard` is in game-ship-components `weapons[]` (type `SalvageHead`, "Baler Salvage Head"), but only `maxAmmoCount` is kept. The record also carries five `SSalvageModifier` entries (all 1.0 on the standard head) and `SWeaponActionFireSalvageRepairParams` with `maxVehicleDamageRatio` 0.9, `materialEfficiency` 1.0, `repairedMaterialRatio` 1.0, `healthToAmmoRatio` 0.5, `maxHealthRepairRate` 10.0, `maxDamageMapRepairRate` 10.0. Meaning of each not established beyond the names.
- **Salvage buffer per ship.** `salvagemunching/salvageinternalstorage_<maker>_<ship>.json` (`AttachDef.Type` `SalvageInternalStorage`) has `ResourceContainer.capacity.standardCargoUnits` (`aegs_reclaimer` 448, `argo_moth` 240, `gama_hyun` 40, `drak_vulture` 16, `misc_fortune` 14, `rsi_salvation` 8) and `inclusiveResources` `ResourceType.RMC` and `ResourceType.ConstructionMaterialChunks`. Ships' default loadouts reference these storages; [game-ships](game-ships.md) now reads that capacity into `loadout.salvageStorage[].scu` (`ships.rs:1331-1338`; 448 on the Reclaimer).

### Values computable with other datasets

- **The `vehicles` list for sc-telemetry** ([built](../plans/specs/cross-dataset-derivations.md#d5-per-ship-totals-from-loadout--components); see Shape). 34 of the 1104 LIVE vehicles in [game-ships](game-ships.md) carry `salvage_head_standard` or `salvage_head_salvation` in their stock loadout records. game-ships `capabilities.salvage` is now the role or a stock salvage head (`derive_capabilities`, ships.rs:206), so all 34 get `salvage: true`, `GAMA_Hyun` (role "Generalist") included; a 35th, `RSI_Salvation_Template`, has the role but no head.
- **Repair material per area** (estimate): `hullThicknessMeters` × area gives a fill volume, and `ammoToMaterialFactor` converts beam ammo to material units. How the game turns volume into RMC is not stated, so any RMC-per-m² figure is an estimate.
- **Salvage throughput per ship** (estimate): salvage head + fitted modifiers (`salvageSpeedMultiplier`, `extractionEfficiency`) + storage SCU, joined through game-ships loadout. The base scrape rate is not in these records, so absolute rates would be estimates; ratios between ships would not.

### Parse gaps

- Four of the eight published numbers (`sourceIdleFieldStrength`, `sourceMinEngagedFieldStrength`, `hitsPerSecond`, `hitDuration`) have no stated meaning in code.
- The salvage tooling stats the module comment points to game-ship-components for are mostly absent there (see above).
- `game-ships` keeps `SalvageHead` items out of `loadout.weapons` (its `GUN_TYPES`, ships.rs:907, has no `SalvageHead`) but files them under `loadout.salvageHeads` (ships.rs:1329), so a consumer can recover them there. See [game-ships](game-ships.md).

Related specs: [consumer-datasets](../plans/specs/consumer-datasets.md) section 4 (capabilities), [tool-data-sync](../plans/specs/tool-data-sync.md).

## Related

- [game-ships](game-ships.md): the shared salvage-head rule, `loadout.salvageHeads` / `salvageModifiers` / `salvageStorage` and `capabilities.salvage`
- [game-ship-components](game-ship-components.md): salvage heads in `weapons[]`, the only tool stats published
- [damage-health](../datacore/damage-health.md): health pool `IsSalvagable` / `IsRepairable` flags on ship items
- [datacore](../datacore/README.md): the two global salvage folders this file reads
- [cross-dataset-derivations](../plans/specs/cross-dataset-derivations.md): D5, which built `vehicles[]` and the salvage loadout lists
- [consumer-datasets](../plans/specs/consumer-datasets.md): section 4, sc-telemetry's salvage capability
