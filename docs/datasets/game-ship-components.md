---
title: game-ship-components (game-ship-components.json)
tags: [docs, datasets]
updated: 2026-12-28
---

# game-ship-components (game-ship-components.json)

Everything that slots into a ship and carries a stat: shields, quantum drives, power plants, coolers, radars, thrusters, fuel and quantum fuel tanks, armour, cargo grids, missile racks, weapon mounts, ship guns and tools, missiles, countermeasures, jump drives, quantum enforcement devices, EMPs, self-destructs, batteries and life support. Each item has the same headline columns (power, EM/IR, health, mass, distortion, volume) plus a category-specific `stats` map and an optional `detail` block. On LIVE 4.10.201.48085 it holds 3623 items in 22 categories; the published file is 4,412,182 bytes minified (LIVE r8 `build.json`), including the `_schema` key (since tags 4.10.201.48085 / 5.0.202.35026, commit `b9e3700d0`). PTU 5.0.202.46035: 248 weapons, 80 missiles and 171 missile racks, otherwise the same counts. It is also the item index [game-ships](game-ships.md) resolves loadouts and totals against.

## Source

- DataCore: every `EntityClassDefinition` under `entities/scitem/ships/`, plus `inventorycontainers/` for cargo grid sizes, `radarsystem/radarsystemglobalparams` for the radar signature names and `rules.signature`, `radarsystem/vehicleradarsystemsharedparams` for `rules.radar`, `radarsystem/radarcontactgroups` for the group names in radar `sensitivityModifiers`, and `entities/jumppoints/` for the jump point entity's `SJumpPointParams.requiredFuel` (filters, `Domain::filters` in `crates/sc-gamedata/src/domains/components.rs`). The jump point entity matches no category, so it adds no item.
- Jump drives are joined to the `JumpDriveFlightParams` record their `flightTuning` names (`entities/scitem/ships/jumpdrive/jumpdriveflighttuning/`, already inside the ships filter) by `join_jump_drive` in `parse_components`. [game-ships](game-ships.md) resolves its loadouts through `parse_component` alone and does not get these joined figures.
- Category by first match in `CATEGORIES` (components.rs:442): the category's params struct must be present, and where `types` is set, `AttachDef.Type` must be one of them. `mounts` also needs a `/weapon_mounts/` path (components.rs:961). Items matching no category are left out.
- Shared columns (`crates/sc-gamedata/src/helpers_ships/item_common.rs`):
  - identity `item_identity` (:48) from `SAttachableComponentParams.AttachDef`;
  - `power`, `em`, `ir` from `resource_profile` (:117), the `ItemResourceComponentParams.states[]` entry named `Online` (else the first);
  - `health` `SHealthComponentParams.Health`; `mass` `SEntityPhysicsControllerParams.PhysType.Mass`; `distortionMax` `SDistortionParams.Maximum`;
  - `durability` `durability_of` (:261); `distortion` `distortion_of` (:330); `volume` `AttachDef.inventoryOccupancyVolume.microSCU`;
  - `powerPriority` `power_priority`, `powerMin` `power_min`, `powerBands` `power_bands`, `states` `network_states` (all from `ItemResourceComponentParams`; added after `detail` in each item).
- Localization (`Data/Localization/english/global.ini`) for names.
- Code: `parse_component` (components.rs:937), `parse_components` (:1014), `Domain::parse` (:1408). Groups are sorted by size, then name.
- Derives from no other dataset. Cargo grids read `inventorycontainers` records through `domains/containers.rs` `parse_container`.

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_assumptions[]` (when a `kind` or a `jumpFuelEstimate` is present; on LIVE and PTU it holds both notes, see Derived values), `rules` (the radar-system records every ship radar shares, see [Rules](#rules)), then one array per category in first-seen order, then `summary`. `_schema: "game-ship-components@1"` after `_build` (since tags 4.10.201.48085 / 5.0.202.35026), and an entry in `build.json` `files[]`.

`summary` (LIVE): armor 225, batteries 6, missileRacks 173, cargoGrids 143, coolers 84, countermeasures 198, fuelTanks 217, quantumFuelTanks 157, jumpDrives 12, lifeSupport 12, powerPlants 89, quantumDrives 63, quantumEnforcement 7, radars 79, selfDestruct 7, shields 73, thrusters 1485, weapons 244, mounts 117, emp 7, missiles 67, and since the [DataCore pass](../changelog.md#2026-11-27) fuelIntakes 158.

The [item-resource-network](../datacore/item-resource-network.md#item-states-and-deltas-itemresourcecomponentparams) fields (`powerPriority`, `powerMin`, `powerBands`, `states`, the two `durability.wear` additions) were added without a schema bump. Measured as compact JSON with the same serializer, they take the LIVE file from 3,331,865 to 4,101,550 bytes and the PTU file from 3,348,463 to 4,118,751; `states` on the 1,485 thrusters is the largest share.

`rules` and radar `detail.sensitivityModifiers` (phase 1 of the stealth-signature-data spec, `docs/plans/specs/stealth-signature-data.md`) were added the same way, at `@1`: 10,292 bytes on LIVE, measured as `jq -c` output with and without them on a single-domain run (no `stockOn`). Not yet published.

### Common fields (every category)

| Field | Type | Meaning | Units/range (LIVE, all 3623) | Source |
|---|---|---|---|---|
| `name` | string | Localised name, or record short name when a placeholder | 3623 | `AttachDef.Localization.Name` |
| `isTemplate` | true? | Name is a placeholder (template or stub) | 1996 (1470 of them thrusters, 154 fuel intakes) | identity |
| `nameKey`, `descriptionKey`, `nameStatus` | string? | String-table keys; status absent when real | 3620 / 1328 / 1996 | `loc_refs` |
| `recordName`, `id` | string | `EntityClassDefinition.<short>`, GUID | 3623 | record |
| `category` | string | The category array it sits in | 22 values | `CATEGORIES` |
| `type`, `subType` | string? | `AttachDef.Type` / `SubType`. `UNDEFINED` is dropped from `subType` only: 108 thrusters have `type: "UNDEFINED"` | 3623 / 2825 | `AttachDef` |
| `size`, `grade` | number | `AttachDef.Size` / `Grade` | 3623 | `AttachDef` |
| `manufacturer` | string? | Manufacturer record name, upper case (`GODI`) | 2389 | `AttachDef.Manufacturer` |
| `power` | number? | Power drawn per second while online (doc comment, components.rs:67) | 0 – 12; 556 items; unit not stated | `Online` state `consumption` of `Power` |
| `em`, `ir` | number? | Nominal EM / IR signature in the online state | em 0 – 54,500, ir 0 – 15,000; 2702 | `signatureParams.EMSignature/IRSignature.nominalSignature` |
| `health` | number? | Item health | 0 – 750,000; 2967 | `SHealthComponentParams.Health` |
| `mass` | number? | Physics mass | −1 – 6,870,000; 3039; the −1 is read as is, meaning not established | `PhysType.Mass` |
| `distortionMax` | number? | Distortion absorbed before the item shuts down | 10 – 500,000; 733 | `SDistortionParams.Maximum` |
| `durability` | object? | `health`, `resistances` (multipliers ≠ 1 only), `selfRepair {count, seconds, healthRatio}`, `repairRestoreRatio`, `wear {maxLifetimeHours, damageConversionRate, overheatMultiplier, atmosphereMultiplier, onlyWhenAttached}`, `misfireWindow {min, max}`; since the [DataCore pass](../changelog.md#2026-11-27) also the keys in the `durability.*` rows below, appended after these | 3324 | health, `ItemResourceComponentParams.selfRepair`, first `SDegradationParams.accumulators[]`, `EntityComponentMisfireParams` |
| `durability.thresholds`, `durability.damageCaps`, `durability.damageCapLimits` | damage map? | Per-type `Threshold`, `DamageCap` and `DamageCapLimit` of the health pool's resistance entries, non-zero entries only. What a threshold or cap does is not established (see [damage-health](../datacore/damage-health.md)) | 0 items on LIVE and PTU: the only ship items with a non-zero value, the eight Javelin turrets, are in no category | `SHealthComponentParams.DamageResistances.<Type>Resistance.Threshold` / `DamageCap` / `DamageCapLimit` |
| `durability.damageCap` | number? | Pool-level `DamageCap`, when non-zero | 0 items | `SHealthComponentParams.DamageCap` |
| `durability.pushDamageToParentWhenDead` | false? | Written only when false (the minority value; true on 7,090 of 7,796 health pools). Inference from the name: once dead, further damage does not go to the parent | 317: armor 225, missiles 64, thrusters 19, weapons 9 | `PushDamageUpPartsHeirarchyWhenDead` |
| `durability.detachFromPortOnDeath` | true? | Written only when true | 59: fuelTanks 33 (all 31 `ExternalFuelTank`), weapons 22, missileRacks 2, thrusters 2 | `DetachFromItemPortOnDeath` |
| `durability.repairable`, `durability.salvageable` | false? | Written only when false | 226 each: all 225 armor, one weapon | `IsRepairable`, `IsSalvagable` |
| `distortion.powerOnlyAtMax` | bool | `PowerChangeOnlyAtMaxDistortion` as recorded, on every item with a distortion pool. True means the item keeps working until the pool is full; false means power falls as it fills (inference from the name pair) | 733; true on 156 (all 89 powerPlants, all 67 missiles) | `SDistortionParams.PowerChangeOnlyAtMaxDistortion` |
| `durability.wear.atmosphereMultiplier` | number? | Wear rate multiplier in atmosphere (inference from the name) | 578 items: 1 on 564, 1.5 on 14 | `SWearAccumulatorParams.AtmosphereMultiplier` |
| `durability.wear.onlyWhenAttached` | bool? | The item wears only while fitted (inference from the name) | 578 items: true 454, false 124 | `SWearAccumulatorParams.AccumulateOnlyWhenAttached` |
| `powerPriority` | number? | `defaultPriority`, a bare integer: the item's priority when a resource is short (inference from the name). Which end wins is not stated | 2703 items: 50 ×2216, 100 ×340 (fuel and quantum fuel tanks), 30 ×84 (coolers), 10 ×62 (quantum drives), 0 ×1 | `ItemResourceComponentParams.defaultPriority` |
| `powerMin` | number? | `minimumConsumptionFraction` of the delta that consumes `Power` in the state `power` is read from (`Online`, else the first): the share of the request below which the item does not run (inference). A fraction, not segments | 550 items; 0 – 1 (1 ×221, 0 ×132 guns, 0.5 ×63) | `states[].deltas[].minimumConsumptionFraction` |
| `powerBands[]` | array? | That state's three `powerRanges` bands as the record holds them: `{band, start, modifier, registered}`, `band` one of `low`, `medium`, `high`, `registered` the record's `registerRange`. Absent when no band is registered and every modifier is 1. Inference: `start` is the number of [power segments](../datacore/item-resource-network.md#power-ranges-powerrangeparams) at which the band begins and `modifier` scales output in it; the record does not say what it multiplies. Also inference: a band with `registered` false (always `start` 0 on LIVE) is one the item does not have, so a consumer that follows that reading skips it; the dataset keeps it because many carry a non-neutral modifier | 311 items: coolers 84, radars 79, shields 73, quantum drives 63, life support 12 (same on PTU); e.g. 1 / 0.7, 2 / 0.85, 3 / 1 on a 3-segment shield. Unregistered with modifier ≠ 1: radars low 0.7 ×79 and medium 0.85 ×79, quantum drives low ×63 and medium ×63, coolers low ×54 and medium ×15, shields low ×45 and medium ×11, life support low ×8 and medium ×4 | `states[].powerRanges.{low,medium,high}.{start, modifier, registerRange}` |
| `states[]` | array? | Every `ItemResourceState` in record order: `name`, `consumption[]` and `generation[]` (one entry per delta side: `resource`, `amount`, `unit`, `delta`, and `minFraction` on consumption, `dynamic` true when the delta has a `dynamicAmountOverride` or `dynamicResourceOverride` struct, read as the amount being replaced at run time (inference: the structs are fieldless, e.g. `ItemResourceDynamicAmountCoolant`), `discharge` the storage delta's `discharge` flag, read as a draining tank (inference from the name)), and `reflects[]` (resources an `ItemResourceDeltaNetworkReflection` mirrors) | 2702 items; states `Online` 2478, `Idle` 192, `Travelling` 63, `Closed` / `Open` / `Pumping` 31 each, `Transiting` 12, `Power` 1 | `ItemResourceComponentParams.states[]` |
| `states[].…[].unit` | string | Named by the amount field the record uses: `segment` (`SPowerSegmentResourceUnit.units`), `standard` (`standardResourceUnits`), `centi` (`centiResourceUnits`), `micro` (`microResourceUnits`). The scale between them is not stated | standard 3168, centi 1485 (thruster fuel), segment 392, micro 63 (quantum fuel) | `resourceAmountPerSecond` |
| `states[].…[].delta` | string | The delta struct, `ItemResourceDelta<Kind>` as `consumption`, `generation`, `conversion` or `storage`. On `storage`, `consumption` is the fill rate and `generation` the drain rate (inference from the side names; the record does not say) | | `_Type_` |
| `distortion` | object? | `max`, `decayDelay`, `decayRate`, `warningRatio`, `recoveryRatio`, `secondsToRecover` | 733; `secondsToRecover` 1 – 1056.11 | `SDistortionParams` |
| `volume` | number? | Inventory volume, micro-SCU | 1 – 120,000,000; 3611 | `AttachDef.inventoryOccupancyVolume.microSCU` |
| `stats` | object | Category stats, flat numbers keyed by the last path segment | always present | per category |
| `detail` | object? | Category structure that does not flatten | 2208 | per category |
| `kind` | string? | `quantumEnforcement` only: `snare` when `stats.radiusMeters` > 100, else `dampener`. A rule, stated in `_assumptions`, not a record field | snare 2 (Reynie, `QED_Template`), dampener 5 (Burke, Vertine, Captor, Tidelock, `QIG_Prototype`) | `SNARE_RADIUS_MIN_M`, `interdiction_kind` |
| `stockOn` | string[]? | `recordName`s of the [game-ships](game-ships.md) vehicles whose default loadout carries the item ([reverse link pass](../plans/specs/cross-dataset-derivations.md#d1-reverse-links-where-it-is-used--where-it-comes-from)) | 1567 items on LIVE | `reverse_links.rs` `link_components` |
| `stockPorts` | object[]? | `quantumEnforcement` only: one `{vehicle, port, uneditable?}` per loadout port carrying the item, sorted by vehicle then port. `uneditable` is true when the port's `flags` in [game-ships](game-ships.md) include `uneditable`, false when the port has a `flags` list without it, absent when the port has no `flags` list | 6 of 7 items, 41 entries on LIVE (40 on PTU); `QED_Template` has none; `uneditable` false only on the three `RSI_Constellation_Andromeda_*_QIG` ports | game-ships `vehicles[].loadout.quantumEnforcement[].ports[]` (`reverse_links.rs` `link_stock_ports`) |

### `stats` / `detail` per category

| Category | Identified by | `stats` keys (count with the key on LIVE) | `detail` | Rust |
|---|---|---|---|---|
| `shields` | `SCItemShieldGeneratorParams` | `MaxShieldHealth` (720 – 3,168,000), `MaxShieldRegen`, `DecayRatio`, `DownedRegenDelay`, `DamagedRegenDelay`, `ReservePoolDrainRateRatio`, `ReservePoolMaxHealthRatio`, `ReservePoolRegenRateRatio`, `ElectricalChargeDamageResistance`, `maxStunTime` (all 73); since the [DataCore pass](../changelog.md#2026-11-27) `minStunTime` (0 on all), `minAlphaDamageRatio` (0.005 on all), `maxAlphaDamageRatio` (0.15 on all) from `stunParams`, and `ReservePoolInitialHealthRatio` (1.0 on all). Inference from the two ranges: a single hit worth `minAlphaDamageRatio` – `maxAlphaDamageRatio` of the pool stuns regen for `minStunTime` – `maxStunTime` seconds | `resistance`, `absorption`: per damage type `{min, max}` from `ShieldResistance[6]` / `ShieldAbsorption[6]` | :444 |
| `quantumDrives` | `SCItemQuantumDriveParams` | `quantumFuelRequirement`, `disconnectRange`, `driveSpeed` (161,410,900 – 1,262,910,000), `cooldownTime`, `stageOneAccelRate`, `stageTwoAccelRate`, `spoolUpTime`, `engageSpeed`, `calibrationRate`, `min/maxCalibrationRequirement`, `inFlightThermalEnergyDraw`, `splineDriveSpeed` (all 63), then the `spline*` copies of `splineJumpParams`, then `interdictionEffectTime`, `calibrationProcessAngleLimit`, `calibrationWarningAngleLimit`, `calibrationDelayInSeconds` (all 63; see the table below). `jumpRange` is dropped when above 1e30 (the 3.4e38 "unbounded" sentinel): 63 of 63 on LIVE | none | :480 |
| `radars` | `SCItemRadarComponentParams` | `cooldownTime` (79), from `pingProperties`. The record has no other numeric stat | `signatureDetection[]`: 8 entries each, `{sensitivity, piercing, passive, active}`, in signature index order. `signatureDetectionByType` (79 of 79 on LIVE and PTU): the same 8 entries keyed by signature. `sensitivityModifiers[]` (79 of 79), and `sharedParams` only on a radar that does not use the vehicle shared record (none). See below | :520, :1047, :1155 |

Radar `detail` rows:

| Field | Type | Meaning | LIVE values/range | Source |
|---|---|---|---|---|
| `signatureDetection[]` | array of 8 | Per-signature detection, kept as it was: `sensitivity`, `piercing`, `passive` (`permitPassiveDetection`), `active` (`permitActiveDetection`) | as below | `SCItemRadarComponentParams.signatureDetection[8]` |
| `signatureDetectionByType` | object | The same 8 entries keyed by signature: `ir`, `em`, `cs`, `db`, `rs`, `id`, and `6`, `7` for the two unnamed slots. The key comes from `displayName` `@hud_scanning_info_<key>_signature`; `@LOC_EMPTY` keeps the index. That the radar list follows the slot order of the global record is inference ([ordnance-sensors](../datacore/ordnance-sensors.md), Signatures). In the written file the keys `6` and `7` come first (JSON objects are written with integer-like keys first) | 79 of 79 | `radarsystem/radarsystemglobalparams.json` `signatureSystemParams.signatureTypeParams[i].displayName`, joined by index |
| `signatureDetectionByType.ir` / `.em` | object | Infrared / electromagnetic sensitivity | `sensitivity` 0.75 – 1.0; `passive` and `active` true | index 0 / 1 |
| `signatureDetectionByType.cs` | object | Cross section | `sensitivity` 0.5 – 1.0; `passive` false, `active` true | index 2 |
| `signatureDetectionByType.db` | object | Decibel | `sensitivity` 0 on 79; both flags false | index 3 |
| `signatureDetectionByType.rs` | object | The slot the string table names "RS Signature" (`hud_scanning_info_rs_signature`); what it measures is not stated in the records | `sensitivity` 1.0 on 74, 0.6 – 0.85 on 5; `piercing` 1.0 | index 4 |
| `signatureDetectionByType.id`, `.6`, `.7` | object | ID and two unnamed slots | `id` and `6`: `sensitivity` 1.0; `7`: 0, both flags false | index 5 – 7 |
| `sensitivityModifiers[]` | array | Every `SCItemRadarSensitivityModifier` of the record, in record order: `contactGroups` (the `RadarContactGroupEntry` references by their `name`; an id with no entry in `radarcontactgroups` is kept as the id, with a run warning) and `sensitivityAddition` as recorded. A `modifierType` other than `SCItemRadarSensitivityModifierTypeContactGroups` is published with its struct name under `type`, first, and warned about; a `modifierType` that is null or has no `_Type_` is warned about and gets no `type` key. How the addition combines with `signatureDetection` sensitivity is not stated in the records | One entry on each of 79 (LIVE 4.10.201.48085 and PTU 5.0.204.47090), all `["GroundVehicle"]`: −0.65 ×21, −0.55 ×20, −0.7 ×17, −0.75 ×8, 0 ×13. By size: 0 → −0.75 (8) or 0 (12); 1 → −0.55 (20); 2 → −0.65 (21) or 0 (1); 3 → −0.7 (15); 4 → −0.7 (2). No `type` key on any | `SCItemRadarComponentParams.sensitivityModifiers[].modifierType.contactGroups[]` → `radarsystem/radarcontactgroups.json` `groups[]._RecordId_` / `name`; `.sensitivityAddition` |
| `sharedParams` | string? | The shared-params record the radar points at, as a path below `libs/foundry/records/`, written only when it is not `radarsystem/vehicleradarsystemsharedparams` (the run warns, as it does for a radar with no `sharedParams`) | 0 of 79 on LIVE and PTU: every radar points at the vehicle record, which `rules.radar` copies | `SCItemRadarComponentParams.sharedParams` |
| `countermeasures` | type `WeaponDefensive` | `maxAmmoCount`, `maxRestockCount` (198) | `ammo`: ammo params record name (`behr_flare`) | :552 |
| `weapons` | `SCItemWeaponComponentParams` | `maxAmmoCount` (220), `overheatTemperature` (65) | none. Types: WeaponGun 198, WeaponMining 24, TractorBeam 12, SalvageHead 9, TowingBeam 1. Only 3 of the 9 `SalvageHead` items are salvage heads (`Salvage_Head_standard`, `_Salvation`, `_Template`); the other 6 are tractor and towing beam records whose `AttachDef.Type` is `SalvageHead` (`GRIN_TractorBeam_S3`, `WEP_TractorBeam_S3_*`, `WEP_TowingBeam_S3_template`) | :568 |
| `missiles` | `SCItemMissileParams` | `lockTime`, `lockRangeMax`, `maxRadius`, `linearSpeed`, `maxLifetime` (67) | none | :586 |
| `powerPlants` | type `PowerPlant` | `powerOutput` (10 – 10,000), online `generation` of `Power` | none | :603 |
| `coolers` | type `Cooler` | `coolantOutput` (generation of `Coolant`) | none | :609 |
| `lifeSupport` | type `LifeSupportGenerator` | `lifeSupportOutput` | none | :615 |
| `thrusters` | `SCItemThrusterParams` | `thrustCapacity`, `fuelBurnRatePer10KNewton`, `minHealthThrustMultiplier` (1485); since the DataCore pass `thrustCapacityNew` when non-zero (72; 2 – 10,445,510; Gladius main 2,123,176 against 2,324,002 old), and `fuelBurnRatePer10KNewtonRN` in the unit the record uses: `fuelBurnRatePer10KNewtonRN` for `SStandardResourceUnit.standardResourceUnits` (1459; 1.9e-08 – 1.9e-06) or `fuelBurnRatePer10KNewtonRNMicro` for `SMicroResourceUnit.microResourceUnits` (26; 3 or 7). The scale between standard and micro units is implied by the names only, so no conversion is applied. Which pair is live, `thrustCapacity` + `fuelBurnRatePer10KNewton` or the `New` / `RN` pair, is not established | `thrusterType`: Main 380, Maneuver 810, Retro 295; `onlyActiveInVTOL: true` on the 31 VTOL-only thrusters (absent otherwise) | :623 |
| `quantumFuelTanks` | `SCItemFuelTankParams` + type `QuantumFuelTank` | `standardCargoUnits` (157); since the DataCore pass `hydrogenMaxFlowMultiplier`, `quantumMaxFlowMultiplier` (1.0 on all 157) | none | :653 |
| `fuelTanks` | `SCItemFuelTankParams` | `standardCargoUnits` (214 of 217). Types: FuelTank 185, ExternalFuelTank 31, FuelIntake 1. Since the DataCore pass `hydrogenMaxFlowMultiplier` and `quantumMaxFlowMultiplier` (217; 1.0 on 190, 0.45 – 2.15 on the fuel pods; the two are equal on every LIVE record), the maximum flow of each fuel relative to a plain tank (inference from the names), and on the one `FuelIntake` (`KRIG_P72_Archimedes_Intake`) its intake fields `fuelPushRate`, `minimumRate` | none | :659 |
| `fuelIntakes` | `SCItemFuelIntakeParams` (since the DataCore pass; last in `CATEGORIES`, so the one intake that also has a tank component stays in `fuelTanks`) | `fuelPushRate` (158; 0 on 72, else 0.5 – 400), `minimumRate` (158; 0.2 on 133, 0 – 0.5). Rate of fuel the intake adds and its floor (inference from the names; the unit is not stated). `stockOn` comes from game-ships `loadout.fuelIntakes` (155 of 158 rows on LIVE and PTU; the other 3 sit on no stock loadout). 154 rows are `isTemplate` (placeholder names), so join on `recordName` or `stockOn`, not on `name` | none | `FUEL_INTAKE_FIELDS` |
| `armor` | `SCItemVehicleArmorParams` | `signalInfrared`, `signalElectromagnetic`, `signalCrossSection` (225) | `damageMultiplier`, `deflection` (`armorDeflection.deflectionValue`), `penetrationAbsorption` (`armorPenetrationResistance.penetrationAbsorptionForType`), each a damage-type map | :665 |
| `missileRacks` | `SCItemMissileRackParams` | `missileCount` (ports accepting `Missile`), `missileSize` (largest `MaxSize`; 155 of 173) | none | :699 |
| `cargoGrids` | `SCItemInventoryContainerComponentParams` + type `CargoGrid` | `scu` (136 of 143) | `container` (inventory container name), `interiorDimensions {x, y, z}` (metres); since 2026-12-28 ([cargo-grid-data](../plans/specs/cargo-grid-data.md)) `cells [x, y, z]` (1.25 m cells, when every side is whole), `minPermittedItemSize` / `maxPermittedItemSize` (metres, as listed, not a tested limit), `isExternalContainer`, `noContainer: true` when the item names no container. LIVE 5.0.205.51942: 146 grids, 139 with a container, 138 with `cells` (`GRIN_MTC_CargoGrid` is not whole cells), 7 `noContainer` (six Javelin grids, `ANVL_Hornet_CargoGrid_F7C`) | :713 |
| `jumpDrives` | `SCItemJumpDriveParams` | `alignmentRate`, `alignmentDecayRate`, `tuningRate`, `tuningDecayRate`, `fuelUsageEfficiencyMultiplier` (12), then the `tunnel*` figures of the drive's flight tuning record and `jumpFuelEstimate` (12; see the table below) | `flightTuning`: the `JumpDriveFlightParams` record short name (`JumpDriveFlightTuning_S01` … `_S04`) | :741 |
| `quantumEnforcement` | `SCItemQuantumInterdictionGeneratorParams` | `jammerRange`, `maxPowerDraw` (the jammer's), `chargeTimeSecs`, `dischargeTimeSecs`, `cooldownTimeSecs`, `radiusMeters`, then 15 pulse, jammer and power-split fields (7; see the table below) | none | :758 |

#### Interdiction, calibration and jump tunnel stats

Every row is present on every item of its category on LIVE 4.10.201.48085 and PTU 5.0.202.46035, with the same values on both. Meanings beyond the record's field name are inference unless stated; [quantum-flight](../datacore/quantum-flight.md) has the evidence.

| Field | Type | Meaning | LIVE values/range | Source path |
|---|---|---|---|---|
| `quantumEnforcement[].stats.maxPowerDraw` | number | Jammer power draw. Kept as it was: before the pulse fields were read, this key already held the jammer's value, and it still does | 200 on 6, 0 on `QIG_Prototype` | `jammerSettings.maxPowerDraw` |
| `quantumEnforcement[].stats.jammerMaxPowerDraw` | number | The same value as `maxPowerDraw`, under an unambiguous name | 200 on 6, 0 on `QIG_Prototype` | `jammerSettings.maxPowerDraw` |
| `quantumEnforcement[].stats.pulseMaxPowerDraw` | number | Pulse (snare) power draw at full (inference). The key collision with the jammer's `maxPowerDraw` used to hide it | 1100 on 6, 0 on `QIG_Prototype` | `quantumInterdictionPulseSettings.maxPowerDraw` |
| `quantumEnforcement[].stats.jammerGreenZoneCheckRange` | number | Distance at which a green zone blocks the jammer (inference) | 4000 on 6, 0 on `QIG_Prototype` | `jammerSettings.greenZoneCheckRange` |
| `quantumEnforcement[].stats.pulseGreenZoneCheckRange` | number | Distance at which a green zone blocks the pulse (inference) | 30000 on 6, 0 on `QIG_Prototype` | `quantumInterdictionPulseSettings.greenZoneCheckRange` |
| `quantumEnforcement[].stats.activationPhaseDuration_seconds` | number | Delay between triggering and the pulse taking effect (inference) | 3 on 6, 1 on `QIG_Prototype` | `quantumInterdictionPulseSettings.activationPhaseDuration_seconds` |
| `quantumEnforcement[].stats.disperseChargeTimeSeconds` | number | Time to dump a charge without firing (inference; matches the item's `DisperseInteraction`) | 5 on 6, 0.5 on `QIG_Prototype` | `quantumInterdictionPulseSettings.disperseChargeTimeSeconds` |
| `quantumEnforcement[].stats.increaseChargeRateTimeSeconds` | number | Ramp time of the charge rate up; meaning beyond the name not established | 3.5 on 6, 4.5 on `QIG_Prototype` | `quantumInterdictionPulseSettings.increaseChargeRateTimeSeconds` |
| `quantumEnforcement[].stats.decreaseChargeRateTimeSeconds` | number | Ramp time of the charge rate down; meaning beyond the name not established | 1.5 on all 7 | `quantumInterdictionPulseSettings.decreaseChargeRateTimeSeconds` |
| `quantumEnforcement[].stats.stopChargingPowerDrawFraction` | number | Power share below which charging stops (inference) | 0.2 on 6, 0 on `QIG_Prototype` | `quantumInterdictionPulseSettings.stopChargingPowerDrawFraction` |
| `quantumEnforcement[].stats.maxChargeRatePowerDrawFraction` | number | Power share for the full charge rate (inference) | 0.85 on 6, 0 on `QIG_Prototype` | `quantumInterdictionPulseSettings.maxChargeRatePowerDrawFraction` |
| `quantumEnforcement[].stats.activePowerDrawFraction` | number | Power share while the pulse is active (inference) | 0.95 on 6, 0 on `QIG_Prototype` | `quantumInterdictionPulseSettings.activePowerDrawFraction` |
| `quantumEnforcement[].stats.tetheringPowerDrawFraction` | number | Power share while tethering a caught ship (inference) | 0.8 on 6, 0 on `QIG_Prototype` | `quantumInterdictionPulseSettings.tetheringPowerDrawFraction` |
| `quantumEnforcement[].stats.basePowerDrawFraction` | number | Idle share of the device's power (inference) | 0.2 on 6, 0.18 on Reynie | `basePowerDrawFraction` |
| `quantumEnforcement[].stats.pulsePowerFraction` | number | Share reserved for the pulse (inference) | 0.8 on 6, 0.82 on Reynie | `pulsePowerFraction` |
| `quantumEnforcement[].stats.jammerPowerFraction` | number | Share reserved for the jammer (inference) | 0.4 on 6, 0.18 on Reynie | `jammerPowerFraction` |
| `quantumDrives[].stats.interdictionEffectTime` | number | Duration of the interdiction effect on this drive when it is pulled out of quantum (inference). Not the same value as `splineInterdictionEffectTime` (5 on all 63) | 1.3 – 3.3 s, 15 distinct (2.5 on 13) | `SCItemQuantumDriveParams.params.interdictionEffectTime` |
| `quantumDrives[].stats.calibrationProcessAngleLimit` | number | Aim cone for calibration, degrees (inference) | 5 on all 63 | `params.calibrationProcessAngleLimit` |
| `quantumDrives[].stats.calibrationWarningAngleLimit` | number | Aim cone at which calibration warns, degrees (inference) | 8 on all 63 | `params.calibrationWarningAngleLimit` |
| `quantumDrives[].stats.calibrationDelayInSeconds` | number | Delay before calibration starts (inference) | 1.5 on all 63 | `params.calibrationDelayInSeconds` |
| `jumpDrives[].stats.tunnelMaxSpeed` | number | Top speed in the jump tunnel (inference; unit not stated) | 1300 on all 12 | `flightTuning` → `JumpDriveFlightParams.linear.maxSpeed` |
| `jumpDrives[].stats.tunnelLinearAccelerationPositiveX` / `PositiveY` / `PositiveZ` / `NegativeX` / `NegativeY` / `NegativeZ` | number | Linear acceleration in the tunnel per record axis and sign (inference). Always six keys, so a patch that tunes one axis changes a value, not the key set. All six are equal on every LIVE and PTU record | 500 (S01), 400 (S02), 300 (S03), 200 (S04 on 6) | `linear.linearAccelerationPositive.*`, `linear.linearAccelerationNegative.*` |
| `jumpDrives[].stats.tunnelLinearAccelDecay` | number | Linear acceleration decay in the tunnel (inference) | 2, 4, 5, 8 for S01 – S04 | `linear.linearAccelDecay` |
| `jumpDrives[].stats.tunnelMaxAngularVelocityX` / `Y` / `Z` | number | Angular velocity limit in the tunnel per record axis (inference); which axis is pitch, roll or yaw is not stated | X 60 / 40 / 35 / 35, Y 180 / 100 / 70 / 40, Z as X, for S01 – S04 | `rotation.maxAngularVelocity.x/y/z` |
| `jumpDrives[].stats.tunnelAngularAccelerationDecay` | number | Angular acceleration decay in the tunnel (inference) | 2, 3, 5, 6 for S01 – S04 | `rotation.angularAccelerationDecay` |
| `jumpDrives[].stats.tunnelRespoolTime` | number | Meaning beyond the name not established | 3 on all 12 | `respoolTime` |
| `jumpDrives[].stats.tunnelExitRecoverySpeed` | number | Meaning beyond the name not established | 200 on all 12 | `exitRecoverySpeed` |
| `jumpDrives[].stats.jumpFuelEstimate` | number | Estimate: fuel for one jump, `requiredFuel` × `fuelUsageEfficiencyMultiplier` (see `_assumptions`); unit not stated | 240,000 (S01), 360,000 (S02), 1,080,000 (S03), 1,920,000 (S04 on 6) | `entities/jumppoints/jumppoint_permanent` `SJumpPointParams.requiredFuel` (240,000) × `SCItemJumpDriveParams.fuelUsageEfficiencyMultiplier` |
| `jumpDrives[].detail.flightTuning` | string | Short name of the flight tuning record joined | `JumpDriveFlightTuning_S01` … `_S04` | `SCItemJumpDriveParams.flightTuning` |
| `emp` | `SCItemEMPParams` | every top-level number: `chargeTime`, `cooldownTime`, `distortionDamage`, `empRadius`, `minEmpRadius`, `minPhysRadius`, `physRadius`, `pressure`, `unleashTime` (7) | none | :778 |
| `selfDestruct` | `SSCItemSelfDestructComponentParams` | `damage`, `minRadius`, `radius`, `time` (7) | none | :784 |
| `batteries` | type `Battery` | `standardCargoUnits` (6; all 6 are placeholder-named) | none | :790 |
| `mounts` | type `Turret` under `/weapon_mounts/` | `gunCount` (ports accepting `WeaponGun`), `gunSize` (100 of 117) | none | :797 |

Units of the category stats are not stated in the Rust source except `interiorDimensions` (metres) and `volume` (micro-SCU).

### Rules

`rules` holds the radar-system records every ship radar shares, copied by key. Built by `rules` (components.rs:1355) from `radar_rules` (:1240) and `signature_rules` (:1300). Each half is left out, with a run warning, when its record is not in the set; the rest of the file still builds. Identical on LIVE 4.10.201.48085 and PTU 5.0.204.47090.

| Field | Type | Meaning | LIVE value | Source |
|---|---|---|---|---|
| `radar.source` | string | The record, as a path below `libs/foundry/records/` | `radarsystem/vehicleradarsystemsharedparams` | `RadarSystemSharedParams.VehicleRadarSystemSharedParams` |
| `radar.radars` | number | Published radars whose `sharedParams` points at this record | 79 (of 79) | count of `radars[]` |
| `radar.focusAngles` | number[8] | Focus angles, degrees by name. Positional: a non-numeric entry would be written as `null` in its slot (as in every number list of `rules.radar`); none is | 360, 180, 90, 45, 22.5, 11.25, 5.625, 2.8125 | `focusAngles` |
| `radar.maxPassiveDistance` | number | As recorded; 0 here | 0 | `radarParams.maxPassiveDistance` |
| `radar.applyNearbyAmbientSignatures` | bool | Whether the ambient multipliers in `signature.types[]` apply to vehicle radars (by the name) | false | `applyNearbyAmbientSignatures` |
| `radar.scan` | object | `enableManualFocusScan`, `enablePingWaveScan`, `enablePassiveScan`, `requireLockedTarget` | true, true, false, false | `scanParams` |
| `radar.ping.type` | string | The ping type struct | `BasicPingTypeParams` | `pingParams.pingTypeParams._Type_` |
| `radar.ping.maxActiveDistance`, `.cooldownRate` | number | As recorded | 0, 0.5 | `pingParams.pingTypeParams.pingSettingsParams` |
| `radar.ping.contactLifeTime`, `.blobLifeTime` | `{min, max}` | Lifetime as a min / max pair, seconds by name | `{min 5, max 15}` each | `pingParams.contactLifeTime` / `blobLifeTime` `.lifeTimeMin` / `.lifeTimeMax` |
| `radar.ping.pingWaveAcceleration`, `.pingWaveJerk`, `.pingWaveJerkDistance` | number | Ping wave kinematics: how the wave travels, not how far it detects | 30000, 20000, 20000 | `pingParams` |
| `radar.ping.detectionLevels` | object | The eight `PingDetectionLevelParams`, keyed by signature as `signatureDetectionByType` is (`6`, `7` first in the written file): `contactSensitivityFactors[8]`, `blobSensitivityFactors[8]`, `pierceFactors[8]`. What the eight entries of each list index (by size, the eight focus angles) is not stated. Absent when `radarsystemglobalparams` is missing (no signature names to key by), as `signatureDetectionByType` is; that run already warns that `rules.signature` is left out | `ir`, `em`, `cs`, `db`, `id`, `6`: contact 1.01 – 2, blob 2 – 5; `rs`: contact 2 – 9, blob 10; `7`: all 1; pierce 1 everywhere | `pingTypeParams.pingSettingsParams.detectionLevelParams[8]` |
| `signature.source` | string | The record | `radarsystem/radarsystemglobalparams` | `RadarSystemGlobalParams` |
| `signature.crossSection` | object | `globalCSFactor {x, y, z}`, `maxDistance`, `lineOfSightAngle`. Where `globalCSFactor` enters a cross-section is not stated | `{10, 10, 10}`, 10000, 45 | `signatureSystemParams.crossSectionParams` |
| `signature.globalDBFactor`, `.globalAmbientIRFactor`, `.dBSignaturePeakHoldTime` | number | As recorded | 1, 1, 2 | `signatureSystemParams` |
| `signature.types[]` | array of 8 | `index` and `key` as in [game-ordnance](game-ordnance.md) `rules.signatureTypes`, then `nearbyAmbientMultiplier`, `allowDampening`, `allowGenerateUnknownContacts`, `allowVisibleContacts`, `allowGenerateBlobs` | ambient 1, 1, 0, 0, 0, 0, 0, 0; flags true except `6` `allowVisibleContacts` false and `7` false on the other three | `signatureSystemParams.signatureTypeParams[8]` |

No record maps a signal to a distance, and none is published.

### Example (LIVE, one shield)

```json
{
  "name": "AllStop",
  "nameKey": "item_NameSHLD_GODI_S01_AllStop",
  "descriptionKey": "item_DescSHLD_GODI_S01_AllStop",
  "recordName": "EntityClassDefinition.SHLD_GODI_S01_AllStop_SCItem",
  "id": "339bd641-8dfb-4bc1-b273-5ffc5f702fbb",
  "category": "shields", "type": "Shield", "size": 1, "grade": 3, "manufacturer": "GODI",
  "power": 3, "em": 1240, "ir": 0, "health": 210, "mass": 120, "distortionMax": 3150,
  "durability": {"health": 210, "resistances": {"physical": 0.9, "energy": 0.9, "thermal": 0.1},
    "selfRepair": {"count": 1, "seconds": 40, "healthRatio": 0.2}, "repairRestoreRatio": 0.1,
    "wear": {"maxLifetimeHours": 0, "damageConversionRate": 0.5, "overheatMultiplier": 2},
    "misfireWindow": {"min": 45, "max": 600}},
  "distortion": {"max": 3150, "decayDelay": 1.5, "decayRate": 210, "warningRatio": 0.75, "recoveryRatio": 0, "secondsToRecover": 16.5},
  "volume": 84000,
  "stats": {"MaxShieldHealth": 3168, "MaxShieldRegen": 602, "DecayRatio": 0.25, "DownedRegenDelay": 11.5, "DamagedRegenDelay": 5.75,
    "ReservePoolDrainRateRatio": 2.5, "ReservePoolMaxHealthRatio": 1, "ReservePoolRegenRateRatio": 1,
    "ElectricalChargeDamageResistance": 0, "maxStunTime": 12},
  "detail": {
    "resistance": {"physical": {"min": 0, "max": 0.25}, "energy": {"min": 0, "max": 0}, "distortion": {"min": 0.75, "max": 0.95},
      "thermal": {"min": 0, "max": 0}, "biochemical": {"min": 0, "max": 0}, "stun": {"min": 0, "max": 0}},
    "absorption": {"physical": {"min": 0, "max": 0.45}, "energy": {"min": 1, "max": 1}, "distortion": {"min": 1, "max": 1},
      "thermal": {"min": 1, "max": 1}, "biochemical": {"min": 1, "max": 1}, "stun": {"min": 1, "max": 1}}}
}
```

## Derived, estimated and curated values

`_assumptions` holds two notes (`INTERDICTION_KIND_ASSUMPTIONS`, `JUMP_FUEL_ASSUMPTIONS` in components.rs), each present only when its field is:

- `quantumEnforcement[].kind` is the rule `radiusMeters > 100` → `snare`, else `dampener`. The records store "no snare" as a 1 m radius on the four player dampeners; the NPC `QIG_Prototype` (10 m) is a dampener by this rule. [snares](../consumers/snares.md) applied the same rule before it was published.
- `jumpDrives[].stats.jumpFuelEstimate` = `SJumpPointParams.requiredFuel` × `fuelUsageEfficiencyMultiplier`. The records state both numbers, not that they multiply, and not the unit.

Computed rather than copied:

- `jumpDrives[].stats.tunnelLinearAcceleration*` is six keys, one per axis and sign component, even though all six are equal today; the key set does not depend on the values.
- `stockPorts` is a join over [game-ships](game-ships.md) loadouts, added by the [reverse-link pass](../plans/specs/cross-dataset-derivations.md#d1-reverse-links-where-it-is-used--where-it-comes-from) after the domains are written, like `stockOn`.

- The [DataCore-pass](../changelog.md#2026-11-27) additions are copies; the minority-only health flags and the non-zero-only thresholds are filters, not computations.

- `distortion.secondsToRecover` = `decayDelay` + `Maximum` × (1 − `RecoveryRatio`) ÷ `DecayRate`, 2 dp (item_common.rs:330). It assumes a linear decay at `DecayRate`, which the record does not state.
- `cargoGrids[].stats.scu` is exact when `detail.cells` is present (138 of 139 sized grids on LIVE 5.0.205.51942), otherwise approximate: interior volume (x × y × z, metres) ÷ 1.953125 (one SCU as a 1.25 m cube), 2 dp (`approx_scu`, `domains/containers.rs:91`). It is not a capacity the record states. [game-ships](game-ships.md) `totals.cargoScu` and `capabilities.cargo_scu` sum it.
- `missileRacks.missileCount` / `mounts.gunCount` count ports by accepted type; `missileSize` / `gunSize` take the largest `MaxSize`.
- `power` sums every `Power` consumption delta in the online state; `powerOutput` / `coolantOutput` / `lifeSupportOutput` sum the generation deltas.
- `durability.resistances` keeps only multipliers that differ from 1 (`health_resistances`, item_common.rs:245).
- `jumpRange` is removed when it is the unbounded sentinel.
- `powerBands` keeps all three bands with `registerRange` as `registered`, and is omitted only when no band is registered and every modifier is 1; reading an unregistered band as one the item does not have is an inference (see the field row); `states[].…[].unit` and `.delta` are named from the record's field and struct names; `powerMin` and `powerBands` come from the same state as `power`.

## Redaction

Nothing. `game-ship-components.json` is not in `PROSE_FIELDS`; items carry `descriptionKey` only.

## Consumers

- **snares** `scripts/build-data.mjs:34`: `interdictors()` (`:130-154`) reads `quantumEnforcement[]` `isTemplate`, `recordName`, `name` and `stats.radiusMeters` (> 100 means a snare; "no snare" is stored as a 1 m radius), `jammerRange`, `chargeTimeSecs`, `dischargeTimeSecs`, `cooldownTimeSecs`. These keys and `maxPowerDraw` keep their names and values; `kind`, `stockPorts` and the pulse fields are additions it can read in place of its own rule. `drives` (`:242-255`) reads `quantumDrives[]` `isTemplate`, `manufacturer`, `recordName`, `name`, `size`, `grade`, `stats.driveSpeed`, `stageOneAccelRate`, `stageTwoAccelRate`, `spoolUpTime`, `cooldownTime`.
- **[MCsim](../consumers/mcsim.md)** `persim/scripts/build_ordnance.py:272-280` indexes every category by `recordName` stem and sums `em` / `ir` for `powerPlants`, `coolers`, `shields`, `quantumDrives`, `radars`, `lifeSupport` (`EMIT_SLOTS`, `:65`). `build_fire.py:125` (`comp_index`, lower-cased stem) reads `name`, `size`, `durability.selfRepair` (`count`, `seconds`, `healthRatio`) and `distortionMax` (`:194-210`).
- **[SCMCP](../consumers/scmcp.md)** `src/versions.ts:33` diffs the file by its `weapons` collection.
- **[starorg-codex](../consumers/starorg-codex.md)** (branch `dev`): the [dump reader](../plans/specs/dump-reuse.md) lists the file in `DUMP_USE` (`crates/starorg-mcp/src/prebuilt.rs:229`): schema version 1, top-level keys `armor`, `missiles`, `mounts`, `quantumDrives`, `shields`, `weapons` and `summary` required, no redaction accepted. `crates/starorg-core/src/model/items.rs:214` models a component by these field names; `crates/starorg-core/src/enhance/items.rs` (`:132-191`) writes lines from `shields` stats (`MaxShieldHealth`, `MaxShieldRegen`, `DownedRegenDelay`, `DamagedRegenDelay`, `detail.resistance`) and `quantumDrives` stats (`driveSpeed`, `spoolUpTime`, `cooldownTime`, `quantumFuelRequirement`, `stageOne/TwoAccelRate`, `min/maxCalibrationRequirement`). It labels `quantumFuelRequirement` "per Gm" and `driveSpeed` ÷ 1e6 as Mm/s; the Rust source states neither unit.
- **sc-gamedata** itself: `domains/ships.rs` resolves every loadout item through `parse_component`.
- [consumer-datasets](../plans/specs/consumer-datasets.md) lists no contract specific to this file; the [general ones](README.md#consumers) apply (`_build` equals the tag; the `_schema` stem and `build.json` `files[]` hashes). Do not rename the stat keys above without telling snares and starorg-codex, and keep the seven top-level keys starorg-codex's `DUMP_USE` requires.

## Derivable data

The game data is CIG's: we don't add to it, we derive from it. More that the shipped records already hold:

### Fields the source records carry that the dataset does not read

From `extracted-data` (build 4.10.201.48085, files dated 2026-11-24):

- **[Radar](../datacore/ordnance-sensors.md#radar).** `sensitivityModifiers[]` and the shared record (`rules.radar`) are read now. Still unread: `aimAssist.distanceMinAssignment` 845, `distanceMaxAssignment` 1105, `outsideRangeBufferDistance` 60 (Ecouter); `deltaSignatureSpike[8]`; `signatureDetection[].deltaSignatureSensitivity` / `deltaSignaturePierce`; `contactGroups`; `aiProperties`. In the shared record: `deltaSignatureBaseSpike`, `deltaSignatureSensitivityParams`, the `highlightParams`, blob scale and VFX / audio blocks, and the `scanParams` keys besides the four `rules.radar.scan` copies (`enableNewBindings`, `enableAutoFocusScan`, `allowPassiveUnlockContactType`, `enableActiveUnlockName`). In the global record: `signatureUIParams`, `actorMultiplierParams`, the master-mode delta signature references.
- **Gun heat.** `overheatTemperature` is read only from `connectionParams.simplifiedHeatParams`, which is `null` on most guns (65 of 198 `WeaponGun` have it). The same items carry `SEntityPhysicsControllerParams.PhysType.temperature.itemResourceParams.overheatTemperature` (an `EntityTemperatureItemResource`; 450 on `KLWE_LaserRepeater_S3`), the path [game-fire](game-fire.md) already reads for other item types, and `connectionParams` holds `heatRateOnline` (60), `heatStats`, `overclockStats`, `overpowerStats`, `underpowerStats`.
- **[Quantum drive](../datacore/quantum-flight.md#quantum-drive).** `params.interdictionEffectTime`, the calibration angle and delay fields and the `splineJumpParams` numbers are now read (see the table above). Still unread: `heatParams.preRampUp/rampUp/rampDown/postRampDownThermalEnergyDraw` (all 1350 on the Beacon).
- **Missile racks.** `SItemPortContainerComponentParams.Ports[].Types[].SubTypes` (`["Missile"]` on `MRCK_S03_BEHR_Dual_S02`) and `MinSize` (2), and `SCItemMissileRackParams.launchDelay` (0.125): published in [game-ordnance](game-ordnance.md) `racks[]`, not here.
- **Cargo containers.** `InventoryContainer.inventoryType.maxPermittedItemSize` (1.25 × 2.5 × 1.25 on `aegs_avenger_cargogrid_stalker`, i.e. the largest box that fits), `minPermittedItemSize`, `maxPercentageErasedOnParentDestruction` 90, `isExternalContainer` false (all under `inventoryType`).
- **Salvage tooling.** Salvage heads (`weapons[]` type `SalvageHead`) keep only `maxAmmoCount`; the records carry `SSalvageModifier` and `SWeaponActionFireSalvageRepairParams` numbers. Salvage modifiers (`utility/salvage/salvagemodifiers/*`) and salvage storages (`salvagemunching/salvageinternalstorage_*`, Reclaimer 448 SCU) are in no category. See [game-salvage](game-salvage.md).
- **Resource profile.** Built since the [item-resource-network](../datacore/item-resource-network.md) pass: `states[]` carries every state with every delta (the quantum drive `Travelling` state, the external tank `Open` / `Pumping` rates, coolant and fuel draws with their `dynamic` flag), next to `powerPriority`, `powerMin` and `powerBands`. The resource network's global constants are in [game-fire](game-fire.md) `network`.

### Values computable with other datasets

- **Where each component ships** ([reverse link](../plans/specs/cross-dataset-derivations.md#d1-reverse-links-where-it-is-used--where-it-comes-from)): [game-ships](game-ships.md) `vehicles[].loadout.*[].item` → this file's `recordName` stem. A `stockOn: [vehicle]` list per item would serve SCMCP's item questions and starorg-codex's component tooltips. Plain join, no estimate. Built as `stockOn` on every category and, with port names, as `stockPorts` on `quantumEnforcement`.
- **Where to get**: join to [game-item-obtain](game-item-obtain.md) by record id or name (loot, contract awards, Wikelo, blueprints). Per-shop stock and prices are server-side; [game-shops](game-shops.md) gives only the sell-back percent per item type.
- **[Per-ship signature totals](../datacore/ordnance-sensors.md#where-a-ships-signature-comes-from)**: MCsim's `build_ordnance.py` already sums `em` / `ir` over a ship's stock emitters; the same sum per vehicle would be a plain derived total. Applying the armour `signals` multipliers on top is MCsim's model, so the product would be an estimate.
- **[Shield time to full](../datacore/damage-health.md#generator-scitemshieldgeneratorparams)**: `MaxShieldHealth` ÷ `MaxShieldRegen` (+ `DownedRegenDelay`). Assumes a linear regen; estimate.
- **[Cooling and power balance per ship](../datacore/item-resource-network.md#dataset-gaps)**: Σ `coolantOutput`, Σ `powerOutput`, Σ `power` over a stock loadout. Plain totals; [game-ships](game-ships.md) `totals` has `powerOutput`, and `totals.byStateEstimate` sums `powerDraw` / `coolantDraw` per power state (an estimate; see game-ships `_assumptions`).

### Parse gaps

- **[Bomb racks](../datacore/ordnance-sensors.md#racks-and-controllers)**: `missileCount` counts ports whose `Types[].Type` is `Missile`. Bomb racks declare `Type: "Bomb"` ports, so all 16 `BombLauncher` racks (15 `BMBRCK_*` and `MRCK_S03_TEMP_BOMB`) get `missileCount: 0` and no `missileSize`; e.g. `BMBRCK_S03_AEGS_Eclipse` has 20 size-3 `Bomb` ports (`SubTypes` `["Utility"]`). 18 of 173 racks have no size: those 16 plus two `MissileLauncher` records with no `Missile` port (`VNCL_MissileRack_Blade`, `MRCK_S08_BEHR_Non_S05_PUDefenseTurret_NoAnim`).
- **Gun overheat** (above): 133 of 198 guns lack `overheatTemperature` though the value is on the record.
- **Cargo grids without size**: the 7 grids with no `scu` (`AEGS_Javelin_CargoGrid*` ×6, `ANVL_Hornet_CargoGrid_F7C`) have `containerParams: null` on the record; nothing to read.
- **Fuel tanks without capacity**: `KRIG_P72_Archimedes_Intake` (a `FuelIntake`), `MISC_FuelRefinery_L` / `_R` have no `ResourceContainer`; 214 of 217 have `standardCargoUnits`.
- **Placeholder names**: 1996 items are `isTemplate`, including 1470 of 1485 thrusters, 154 of 158 fuel intakes, all 143 cargo grids and all 6 batteries. Names fall back to record short names.
- **`mass` −1**: one item (`GLSN_Basher_Thruster`) carries −1; read as is.

Related specs: [consumer-datasets](../plans/specs/consumer-datasets.md) section 3 ([game-ordnance](game-ordnance.md)), [dump-enhancements](../plans/specs/dump-enhancements.md), [dump-reuse](../plans/specs/dump-reuse.md).

## Related

- [item-resource-network](../datacore/item-resource-network.md): states, power bands, priority, misfires and wear behind the shared columns
- [damage-health](../datacore/damage-health.md): health pools, resistances, shields, armour and distortion
- [quantum-flight](../datacore/quantum-flight.md): quantum drives, interdiction devices, jump drives, thrusters and fuel tanks
- [ordnance-sensors](../datacore/ordnance-sensors.md): radars, signatures, missiles, racks and countermeasures
- [game-ships](game-ships.md): the loadouts that resolve against this file and give `stockOn` / `stockPorts`
- [game-weapons](game-weapons.md): the same ship guns with ammo-based damage and DPS
- [game-ordnance](game-ordnance.md): racks, missiles and countermeasures in more depth
- [game-fire](game-fire.md): health-pool items and resource-network constants
- [cross-dataset-derivations](../plans/specs/cross-dataset-derivations.md): D1 reverse links that add `stockOn`
