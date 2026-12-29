---
title: game-ships (game-ships.json)
tags: [docs, datasets]
updated: 2026-12-28
---

# game-ships (game-ships.json)

Every ship and ground vehicle record: identity (name, manufacturer, career, role, crew, size, bounding box), hull and armour, radar cross section, flight numbers from the stock flight controller, the stock loadout sorted by item type, `totals` summed from that loadout, power pips, and `capabilities` flags in [sc-telemetry](../consumers/sc-telemetry.md)'s `derive_caps` [rules](../plans/specs/consumer-datasets.md#4-game-ships-capabilities-sc-telemetry). On LIVE 4.10.201.48085 it holds 1104 vehicles (1099 named, 5 templates, 1088 with a loadout). The extract is 10,935,992 bytes minified; as published (`description` stripped, `_redacted` added) 10,512,169 bytes (LIVE r8 `build.json`). Both figures include the `_schema` key (since tags 4.10.201.48085 / 5.0.202.35026, commit `b9e3700d0`); the build's `data/` holds the extract shape, with `description` still in. PTU 5.0.202.46035: 1108 vehicles, 1092 with a loadout.

## Source

- DataCore, filters in `crates/sc-gamedata/src/domains/ships.rs:1816`: `**/entities/spaceships/**`, `**/entities/groundvehicles/**`, `**/entities/scitem/ships/**`, `**/ammoparams/**`, `**/inventorycontainers/**`, `**/landingpadsize/**` (for `landingPadSizes`, since 2026-12-28), `**/scitemmanufacturer/**` (for `manufacturerCode` / `manufacturerName`), and (since the [DataCore pass](../changelog.md#2026-11-27)) `**/gamemode/*` for `rules`. Archive files: the vehicle XML definitions (`files()`, the [game-paints](game-paints.md) globs), for `hullDefinitions`, port flags, gun stations and seats.
- A vehicle is an `EntityClassDefinition` under `entities/spaceships/` or `entities/groundvehicles/` (`is_vehicle_path`, ships.rs:1767) that has `VehicleComponentParams` (`parse_vehicle`, ships.rs:1587). Components read from the vehicle record:
  - `VehicleComponentParams`: `vehicleName`, `vehicleDescription`, `vehicleCareer`, `vehicleRole`, `manufacturer`, `movementClass`, `crewSize`, `isGravlevVehicle`, `maxBoundingBoxSize`, `vehicleHullDamageNormalizationValue`.
  - `SAttachableComponentParams.AttachDef.Size`; `SHealthComponentParams.DamageResistances` (`parse_hull`, ships.rs:754).
  - `SSCSignatureSystemParams.radarProperties.crossSectionParams.crossSection`.
  - `SItemPortContainerComponentParams.resourceNetworkPowerPools.itemPools` (`parse_power_pools`, ships.rs:1024; `parse_dynamic_power_pools`, ships.rs:1042).
  - `SEntityComponentDefaultLoadoutParams.loadout` (flattened depth first, `loadout_entries`, ships.rs:778).
- Loadout items resolve against every ship item under `entities/scitem/ships/` (`build_vehicle_context`, ships.rs:1679): [game-ship-components](game-ship-components.md) `parse_component` for components, `helpers_ships/weapons.rs` for gun DPS and missile damage (with `ammoparams`), and `inventorycontainers` for cargo grids. The flight block comes from the first `FlightController` item's `IFCSParams` (`parse_flight`, ships.rs:916).
- Localization (`Data/Localization/english/global.ini`): names, descriptions, career and role.
- Code: `parse_loadout` (ships.rs:1176), `derive_capabilities` (ships.rs:186), `Domain::parse` (ships.rs:1837).
- Shares its item parse with [game-ship-components](game-ship-components.md); reads no other dataset file. `game-search-index.json` is derived from this file and [game-item-tags](game-item-tags.md) (`write_search_index`, `crates/sc-gamedata/src/search_index.rs:626`).

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_schema`, (published: `_redacted`), `_assumptions[]`, `vehicles[]`, `hullDefinitions{}` (hull parts, below), `landingPadSizes[]` (below, since 2026-12-28), `byManufacturer{}`, `byRole{}`, `summary{}`, `rules{}` (since the DataCore pass), `flightControllers{}` (atmospheric flight, below). `_schema` is `"game-ships@1"` (since tags 4.10.201.48085 / 5.0.202.35026), with an entry in `build.json` `files[]`.

- `summary`: `vehicles` 1104, `named` 1099, `templates` 5, `withLoadout` 1088.
- `byManufacturer` / `byRole`: count of named vehicles per `manufacturer` / `role`, largest first (aegs 176, anvl 165, drak 143, ...; Light Fighter 104, Heavy Fighter 83, ...). 23 manufacturer keys, 59 role keys, including `procedural_text_null` 14 and `rsi_2025` / `mrai_2025` / `gama_2026` manufacturer records.
- `vehicles[]` sorted by `name` (locale compare).

### `vehicles[]`

| Field | Type | Meaning | Units/range (LIVE, of 1104) | Source |
|---|---|---|---|---|
| `name` | string | Display name, or record short name when the name is a placeholder | 1104 | `vehicleName` |
| `recordName`, `id` | string | `EntityClassDefinition.<short>`, GUID | 1104 | record |
| `displayName` | string? | Localised name when real | 1099 | `vehicleName` |
| `description` | string? | Localised description. **Stripped on publish** | 1084 in the extract, 0 published | `vehicleDescription` |
| `nameKey`, `descriptionKey` | string? | String-table keys | 1100 / 1100 | `loc_refs` |
| `nameStatus` | string? | `empty` 4, `unresolved` 1; absent when real | 5 | `loc_refs` |
| `manufacturer` | string? | Manufacturer record short name, **lower case** (`aegs`, `rsi_2025`), unlike components' upper-case codes | 1103 | `VehicleComponentParams.manufacturer` |
| `manufacturerCode`, `manufacturerName` | string? | The manufacturer's code and localised name, joined by upper-cased `manufacturer` (Gladius: `AEGS`, `Aegis Dynamics`) | 1103 | manufacturer records under `scitemmanufacturer/` (`add_manufacturer_names`, `domains/manufacturers.rs:116`) |
| `movementClass` | string? | Spaceship 1064, ArcadeWheeled 40 | 1104 | `movementClass` |
| `career`, `role` | string? | Localised; when the text is a placeholder, the key tail (`@vehicle_focus_combat` → `combat`, `tidy_classifier` ships.rs:736) | 1104; includes `procedural_text_null` (14 each) and `LOC_PLACEHOLDER` (career 2, role 3) | `vehicleCareer`, `vehicleRole` |
| `crewSize` | number? | | 1 – 35 | `crewSize` |
| `size` | number? | The game's size class; doc comment says 1 to 6 | 1–6, plus 10 on the three `VNCL_Mauler*` records | `AttachDef.Size` |
| `isGravlev` | true? | | 15 | `isGravlevVehicle` |
| `boundingBox` | `{x, y, z}` | Metres (doc comment), as recorded. **The axis order is not uniform:** length is on y for most vehicles (Gladius 17.5 × 21 × 5.5) but on z for 33 of 1,116 on LIVE 5.0.205.51942 (Caterpillar 39.5 × 13.4 × 111.5, the Nox 1.32 × 1.45 × 5.15). No record says which axis is which, so no normalised length is published | 1104 | `maxBoundingBoxSize` |
| `hull.damageNormalization` | number? | Hull damage normalisation; real hull HP is in the vehicle XML, not DataCore (ships.rs:22) | 800 – 5,000,000; on all 1104 | `vehicleHullDamageNormalizationValue` |
| `hull.health` | number? | **Inference.** Health of the vehicle XML part whose damage behaviour calls the `Destroy` group (the first such part with no vital ancestor, document order). That this part reaching its `damageMax` destroys the vehicle is inferred from the XML; the game-mode destruction thresholds in `rules.gameModes` are not applied | 1,096 LIVE vehicles. Gladius 2,350, Hurricane 7,800 | vehicle XML `<Part damageMax>` |
| `hull.vitalHealthMin` | number? | The weakest vital part; equal to `health` when there is one vital part | 1,096 LIVE vehicles, lower than `health` on 46 (Hurricane body 7,000) | vehicle XML |
| `hull.definition` | string? | Key into top-level `hullDefinitions` (XML file stem, `#modification` when a modification applies) | 1,099 | `vehicleDefinition` |
| `hull.resistances` | damage map? | Hull multipliers that differ from 1 | 12 vehicles (all 0, e.g. `AEGS_Idris_P_FW_25`) | `SHealthComponentParams.DamageResistances` |
| `damageModel` | object? | `VehicleComponentParams` damage settings, copied; see below (since the [DataCore pass](../changelog.md#2026-11-27)) | 1104 | `VehicleComponentParams` |
| `crossSection` | `{x, y, z}`? | Radar cross section per axis, m² per the doc comment | 1053 | `crossSectionParams.crossSection` |
| `loadout` | object? | Stock loadout by item type, see below | 1088 | default loadout |
| `totals` | object? | Sums over the loadout, see below | 1088 | derived |
| `flight` | object? | Stock flight controller numbers, see below | 1029 (35 spaceships and all 40 ground vehicles have none) | `IFCSParams` |
| `armor` | object? | Armour item: `item`, `health`, `deflection`, `damageMultiplier`, `signals {signalInfrared, signalElectromagnetic, signalCrossSection}` | 1074 | armour component (`parse_armor`, ships.rs:996) |
| `armor.poolResistances` | damage map? | Multipliers that differ from 1 on the armour item's own health pool (`SHealthComponentParams.DamageResistances`), a second set beside `damageMultiplier`. That they scale damage taken by the armour pool itself is inference from the name and placement. `deflect` and `engage` read `damageMultiplier` only (since the DataCore pass) | 1074; physical 0.68 – 0.95 (0.81 on 531), energy 0.96 – 1.43 | armour item `SHealthComponentParams.DamageResistances.*.Multiplier` |
| `shieldEmitter` | object? | The stock shield controller's emitter, see below (since the DataCore pass) | 1063 | `ShieldController` item `SCItemShieldEmitterParams` |
| `powerPools` | object? | [Power pips](../datacore/item-resource-network.md#power-pools) per item type, positive fixed pools only | 1097, all `{"WeaponGun": n}` | `itemPools[].poolSize` |
| `dynamicPowerPools` | object? | `DynamicPowerPool` entries: item type to the record's `maxItemCount`, as recorded (−1 kept). Gladius: `Shield` 2; `FlightController`, `TractorBeam`, `TowingBeam`, `WeaponMining`, `SalvageHead` −1 | 1104 | `itemPools[].maxItemCount` (`parse_dynamic_power_pools`) |
| `weaponCapacitorBuff` | object? | Multipliers the ship's `engineeringBuff` item puts on its guns' capacitors: `powerRatio`, `ammoLoad` (capacitor size), `regen`. Perseus: 1, 2.7, 1. Absent when all are 1 | 292 | `SRegenConsumerModifier` (`parse_weapon_capacitor_buff`) |
| `fireParts` | string[]? | Stock loadout items that [game-fire](game-fire.md) lists with a health pool (radars, power plants, coolers, shields, quantum and jump drives, life support, batteries, fuel and quantum fuel tanks, missiles, bombs); assumption in `_assumptions` | 1088 | derived (`FIRE_SLOTS`, ships.rs:1076) |
| `insurance.baseWaitTimeMinutes` | number? | Claim wait, as recorded | 1,116 of 1,116 on LIVE 5.0.205.33738. Gladius 5.83, Polaris 75.83, Idris-M 253 | `StaticEntityClassData[SEntityInsuranceProperties].shipInsuranceParams` (`parse_insurance`) |
| `insurance.mandatoryWaitTimeMinutes` | number? | The part of the wait an expedite cannot skip, by the name | Gladius 1.94, Polaris 18.96 | same |
| `insurance.baseExpeditingFee` | number? | Expedite fee, aUEC by the name | Gladius 2,335, Polaris 44,030, Idris-M 150,990 | same |
| `repair.hullHealth` | number? | Sum of the health of every part in the vehicle's `hullDefinitions` list | 1,111 vehicles. Gladius 6,110, Cutlass Black 29,760, Polaris 3,947,100 | derived (`hull_repair`) |
| `repair.parts` | integer? | How many hull parts that sums | Gladius 26 | derived |
| `repair.canistersEstimate` | object? | **Estimate.** Canisters a tool's Repair mode needs for the whole hull from 0: `hullHealth x healthToAmmoRatio / canisterCapacity`, 2 dp, keyed by [game-salvage](game-salvage.md) `tools[].item`. Skins of a tool already listed are left out. Assumption in `_assumptions`; not checked in game | Gladius `{grin_multitool_01_default_salvage_repair: 1.96, grin_salvage_repair_01: 0.81}`; Polaris 1,263.07 / 526.28 | derived |
| `repair.shipServiceEstimate` | object? | **Estimate.** What a carrier's landing repair service spends on the whole hull from 0: `{service, commodity, units}`, `units = hullHealth / commodityToHitPoints` (2 dp) of the first `RepairShipServiceDef` in [game-salvage](game-salvage.md) `repairServices`. The unit of `units` is not stated in the records (SCU or a fraction of it); assumption in `_assumptions` | Gladius `{CryAstro_VehicleServices, RMC, 2.72}`; Cutlass Black 13.23; Liberator 122.22; Polaris 1,754.27; Idris-M 6,895.56 | derived |
| `services` | object? | The vehicle offers services to ships landed on it: `servicesClass` (the `AreaServices` record), `repairAvailable`, `useZoneServicing`, `allowHostile`, `usingRequireBeingLanded`, as recorded | 86 records, all `{CryAstro_VehicleServices, true, true, false, true}`: Idris-M/P, Liberator, Polaris, Carrack, 890 Jump, 600i, Galaxy, Ironclad Assault, Starlancer TAC, Tyilui and their variants | `ShipServicesProviderParams` (`parse_services`) |
| `cargoHandling` | object? | How cargo is loaded, as recorded (since 2026-12-28, [cargo-grid-data](../plans/specs/cargo-grid-data.md)): `requiresDocking`, `deckLoaded`, `loadBatch` / `unloadBatch` (the amount with the record's own unit key, `microSCU` or `standardCargoUnits`), and `entrySize {x, y}` when not zero (no unit stated) | 1,116 of 1,116 on LIVE 5.0.205.51942. `requiresDocking` and `deckLoaded` true with batches of 32 `standardCargoUnits` on the five Hull C records; false and 1 `microSCU` on the other 1,111. `entrySize` 10 × 7 on three Gatac Tyilui records | `CargoControllerParams` (`cargoRequiresDocking`, `cargoDeckLoaded`, `loadBatchAmount`, `unloadBatchAmount`), `VehicleComponentParams.cargoEntrySize` (`parse_cargo_handling`) |
| `capabilities` | object | Always present, see below | 1104 | derived |
| `isTemplate` | true? | Name is a placeholder | 5 | |

### `hullDefinitions` (since 2026-11-30)

Map from `hull.definition` to the vehicle XML's parts that have health, depth first, `skipPart="1"` subtrees and the `Modifications` block left out: `{name, health, parent?, detachRatio?, vital?}`. `parent` is the nearest ancestor part with health; `vital` is true when a `DamageBehavior class="Group"` names the `Destroy` damages group (on all 153 XMLs read that group is named `Destroy` and called at `damageRatioMin="1"`). `detachRatio` is copied; what it means is **not stated**. 254 keys on LIVE. Kept at top level so ship variants sharing an XML do not repeat it (+15 % to the file instead of +27 %). Source: `scripts/entities/vehicles/implementations/xml/*.xml` in the archive, the same files the port flags come from.

### `landingPadSizes` (since 2026-12-28)

The six `LandingPadSize` records (`landingpadsize/*.json`), by their `id`: `{name, recordName, id, shipSize {x, y, z}, groundVehicleSize {x, y, z}}`, metres by the field type, as recorded (`parse_landing_pad_sizes`). `id` is the record's own number, not its GUID. LIVE 5.0.205.51942 `shipSize`: Tiny 12 × 16 × 6, XSmall 24 × 32 × 12, Small 48 × 48 × 16, Medium 56 × 88 × 18, Large 72 × 128 × 36, XLarge 160 × 272 × 64; `groundVehicleSize` is zero on Tiny, XSmall and XLarge. No record read here ties a vehicle to a pad size: fitting a `boundingBox` into `shipSize` is a consumer's own reading, and needs the axis caveat on `boundingBox`.

### `loadout`

**Ports (`ports[]`, since the [DataCore pass](../changelog.md#2026-11-27)).** Every loadout entry (each list item, and `armor`) carries `ports`: one `{name, flags?}` per item port the entry stands for, in loadout order, so `ports.length` equals `count` (1 when `count` is absent). `name` is the loadout entry's `itemPortName`. `flags` are the whitespace-separated words of the port's flags string, as written (a leading `$` is kept: `$editable`, `$uneditable`), empty when the port has none, and absent when no port definition was found. The port definition is looked up on the parent item's record for a nested entry (`SItemPortDef.Flags`, e.g. a jump drive on its quantum drive), else on the vehicle entity's `SItemPortContainerComponentParams.Ports`, else in the vehicle's XML definition (`<Part class="ItemPort">` → `<ItemPort flags="...">`, with the vehicle's modification applied as [game-paints](game-paints.md) reads it; `record_port_flags`, `xml_port_flags`). Names are matched without regard to case. LIVE: 36,834 ports, 36,593 with flags; the common words are `editable` 17,205, `uneditable` 10,764, `invisible` 9,030, `$editable` 6,151, `selfphys` 1,937. What a flag does in game is not stated by the records. `invisible` is not a targeting flag: on small ships it covers nearly every component (Avenger: radar, power plant, coolers, shields, quantum drive, life support). [MCsim](../consumers/mcsim.md) reads it as "probably not a physical item in the ship", which is its hypothesis. MCsim cross-checked the flags against its own read of `Data.p4k`: 2,000 of 2,007 parts agree, and the 7 that differ (`DRAK_Cutter_Rambler`, `DRAK_Cutter_Scout`) are where this dataset applies the vehicle XML modification. Example (Idris-P): `radars[0].ports` is `[{"name": "hardpoint_radar", "flags": ["invisible", "editable"]}]`. With `ports` the LIVE extract was 6,723,832 bytes minified when they were added (10,935,992 now, with the later additions).

List slots hold `{item, name?, size?, count?}` (identical entries collapse with `count`, `count_duplicates` ships.rs:870). `item` is the item record short name.

| Key | Holds | Extra fields | Vehicles with it |
|---|---|---|---|
| `shields`, `powerPlants`, `coolers`, `quantumDrives`, `jumpDrives`, `radars`, `lifeSupport`, `quantumFuelTanks`, `cargoGrids` | items of that `AttachDef.Type` | | 1065, 1087, 1075, 986, 924, 1073, 1032, 985, 436 |
| `cargoGrids` (since 2026-12-28) | as above | From the grid's `InventoryContainer`, copied from [game-ship-components](game-ship-components.md) `cargoGrids[].detail` so no join is needed: `container` (record name), `dimensions {x, y, z}` (metres), `cells [x, y, z]` (1.25 m cells, only when every side is a whole number of them), `scu` (one grid; exact when `cells` is present), `minPermittedItemSize` / `maxPermittedItemSize` (metres, **as listed**: not a tested limit, see [game-containers](game-containers.md)), `isExternalContainer`, and `noContainer: true` when the grid item names no container (then no size). `ports[].name` is the hardpoint each instance sits on | 439 vehicles, 908 entries on LIVE 5.0.205.51942: 885 with a container, all whole cells; 23 `noContainer` (`MISC_Hull_A_CargoPlate` on 5 vehicles, the six Javelin grids on 3) |
| `quantumEnforcement` | `QuantumInterdictionGenerator` items | | 41 |
| `fuelTanks` | `FuelTank` and `ExternalFuelTank` | | 1035 |
| `fuelIntakes` | `FuelIntake` items (since the DataCore pass) | | 1017 LIVE (2094 items over 1055 entries), 1021 PTU. Gives [game-ship-components](game-ship-components.md) `fuelIntakes[]` its `stockOn`. `KRIG_P72_Archimedes_Intake` is typed `FuelIntake` and listed here, while game-ship-components files it under `fuelTanks` because it also has a tank component; it was in no loadout list before, so `totals.fuel` is unchanged. Intakes have no resource states on LIVE or PTU (0 of 159 records carry `ItemResourceComponentParams`), so they add nothing to `totals.byStateEstimate`; one that gains states will be summed like any other component |
| `armor` | single object, the `Armor` item | | 1074 |
| `weapons` | `WeaponGun`, `WeaponMining`, `TractorBeam`, `EMP` | `type`, `mount` (parent item), `dps`, `stations[]` | 1038 |
| `seats` | item ports whose XML `ControllerDef` has a `UserDef`: `{port, controllableTags}` | | 1075 LIVE |
| `missiles` | `Missile` items | `rack` (parent item), `damage` (total of the missile's damage map) | 758 |
| `bombs` | `Bomb` items | `rack` (parent item), `damage` (total of the bomb's damage map) | 15 LIVE (`CRUS_Spirit_A1` 10 × `BOMB_S05_FSKI`, Starlifter A2 variants, two `_Bomb_Test` records), 14 PTU |
| `salvageHeads` | `SalvageHead` items | `mount` (parent item) | 34 |
| `salvageModifiers` | `SalvageModifier` items | `head` (parent item) | 34 |
| `salvageStorage` | `SalvageInternalStorage` items | `scu` (`ResourceContainer.capacity.standardCargoUnits`) | 34 |
| `batteries` | `Battery` items | | 0 LIVE (no vehicle record references a `BATT_*` item) |
| `countermeasures` | `WeaponDefensive` | `ammo` (ammo record), `capacity` (`maxAmmoCount`) | 1026 |
| `thrusters` | counts `{main, retro, maneuver}` | retro = `SubType` Retro or port name containing "retro" | 1039 |
| `turrets` | count of `Turret` / `TurretBase` / `UtilityTurret` items | | 1007 |
| `missileRacks` | count of `MissileLauncher` / `GroundVehicleMissileLauncher` / `BombLauncher` items | | 775 |

**Gun stations (`weapons[].stations[]`, since 2026-11-30).** One `{port, control, turret?, controllableTags?, defaultWeaponGroup?}` per gun, in loadout order, merged like `ports`. `port` is the vehicle hardpoint at the top of the gun's chain. `control` is **a rule of thumb from item records**: the nearest `Turret` / `TurretBase` above the gun that has `SCItemTurretParams` and is not a `gimbalMount` decides it (`TurretBase` manned; `Turret` with `SCItemTurretRemoteParams` remote; `Turret` without it, a port named for the pilot, or no turret pilot; an `_AI_Turret` item ai). LIVE: pilot 2,939, manned 1,981, remote 1,220, ai 222. `turret` names that turret item, on non-pilot stations only. `controllableTags` and `defaultWeaponGroup` are the vehicle XML's own words for the port, published beside `control` and not merged into it: a seat in `loadout.seats` with the same `controllableTags` is the one that runs that port (inference from Redeemer, Scorpius, Perseus; Hurricane's nose guns and Corsair's chin guns carry tags no seat shares). Point-defence guns are not in the loadout entries read, so no station is `pdc`. Since `stations[].turret` names turret items, game-ship-components gained `stockOn` on 19 turret mounts through the [reverse links](../plans/specs/cross-dataset-derivations.md#d1-reverse-links-where-it-is-used--where-it-comes-from); dropping the key would remove them.

A gun nested under another gun is skipped (AI variants keep a stale child entry, ships.rs:1190).

### `totals` (all derived, rounded to 2 dp)

`weaponDps` (Σ `dps` × count; 0.8 – 373,726.8), `weapons` and `missiles` (item counts), `missileDamage` (Σ damage × count), `shieldHealth` / `shieldRegen` (Σ `MaxShieldHealth` / `MaxShieldRegen`; 720 – 8,448,000 / 228 – 619,520), `armorHealth` (armour item `health`; 360 – 220,320), `powerOutput` (Σ `powerOutput`; 10 – 290), `fuel` / `quantumFuel` (Σ `standardCargoUnits`), `cargoScu` (Σ cargo grid `scu`; 1 – 4608), `thrustMain` / `thrustRetro` / `thrustManeuver` (Σ `thrustCapacity` by role, counted per loadout entry), `countermeasures` (`{flare, chaff, ...}`: Σ capacity by the ammo name's last `_` word), `bombs` / `bombDamage` (as `missiles` / `missileDamage`; 15 vehicles, damage 27,000 – 2,273,187.96), `salvage` (`{heads, modifiers, storageScu}`; 34 vehicles), `byStateEstimate` (per [power state](../datacore/item-resource-network.md#state-to-power-coolant-and-fuel-per-item-type) sums, assumption in `_assumptions`).

### `flight`

| Field | Meaning | Range | Source (`IFCSParams.`) |
|---|---|---|---|
| `controller` | [Flight controller](../datacore/quantum-flight.md#flight-controller-ifcsparams) record short name | | |
| `scmSpeed`, `maxSpeed`, `boostSpeedForward`, `boostSpeedBackward` | Speeds; unit not stated | scm 22 – 900, max 523 – 1575 | same names |
| `speedWall {headroomForward, headroomBackward, ratioForward, ratioBackward}` | **Derived.** How far the boosted speed limits sit from `scmSpeed`: `headroom*` = `boostSpeedForward` / `boostSpeedBackward` − `scmSpeed` (2 dp; negative when boosting backward is capped under `scmSpeed`), `ratio*` = the same limit ÷ `scmSpeed` (3 dp). Left out without a positive `scmSpeed` or without both boosted limits. Gladius: 294, 42, 2.301, 1.186 | on all 1035 with `flight`; headroom forward 77 – 425 (median 226), backward −196 – 208 (median 13, negative on 67); ratio forward 1.356 – 13.182, backward 0.109 – 10.455 | derived from `scmSpeed`, `boostSpeedForward`, `boostSpeedBackward` |
| `pitch`, `yaw`, `roll` | Degrees per second (doc comment); IFCS x = pitch, y = roll, z = yaw | | `maxAngularVelocity`, falling back to `speedProfile.angularVelocity` (a 60/200/60 placeholder on most hulls, ships.rs:918) |
| `boostCapacitor {max, regenPerSecond, regenDelay}` | | | `afterburnerNew.capacitorMax / capacitorRegenPerSec / capacitorRegenDelayAfterUse` |
| `stunThresholdGs` | G-load that stuns the pilot | 50 on every LIVE vehicle | `ifcsCoreParams.stunThresholdGs` |
| `positiveLinearScale`, `negativeLinearScale` | `{x, y, z}`: per-axis scale on linear acceleration in the positive and negative direction (name). Which world axis x, y and z are for linear motion is not stated; by the values y is the forward axis (inference) | x 0.81 – 2.985, y 0.288 – 2.273, z 0.216 – 2.67; 1.0 on most axes | `positiveLinearScale`, `negativeLinearScale` (top level; the `accelerationData.*Scale` copy is not read) |
| `positiveAngularScale`, `negativeAngularScale` | `{x, y, z}`: per-axis scale on angular acceleration; x pitch, y roll, z yaw as for the rates | 0.029 – 6.155 | `positiveAngularScale`, `negativeAngularScale` |
| `positiveLinearTimeToFullSpeed`, `negativeLinearTimeToFullSpeed` | `{x, y, z}`: seconds to reach full speed per axis and direction (name) | 1.5 – 4.75; 3 on 935 of 1029 | `speedProfile.positiveLinearTimeToFullSpeed`, `speedProfile.negativeLinearTimeToFullSpeed` |
| `linearAccelDecay`, `angularAccelDecay` | Decay rates; what decays and in which unit is not stated | 1 – 12.5 (3 on 441) / 2.5 – 14.25 (12 on 257) | `linearAccelDecay`, `angularAccelDecay` |
| `boost` | object: the boost (afterburner) model beyond the capacitor, see below | 1029 | `afterburnerNew` |

All flight additions are since the [DataCore pass](../changelog.md#2026-11-27); the keys above them are unchanged.

`flight.boost` fields. Vectors are `{x, y, z}` as recorded. On LIVE every published controller has the same scalars (idle cost 1, linear and angular cost 0, threshold 0.25, ramp 0.6 / 0.3 s), so a patch that tunes them shows in a diff.

| Field | Meaning | LIVE values | Source (`IFCSParams.afterburnerNew.`) |
|---|---|---|---|
| `idleCost` | Capacitor drained per second while boosting (inference from the name) | 1.0 on all 1029 | `capacitorAfterburnerIdleCost` |
| `linearCost`, `angularCost` | Extra drain by linear and angular input (name) | 0 on all | `capacitorAfterburnerLinearCost`, `capacitorAfterburnerAngularCost` |
| `thresholdRatio` | Minimum capacitor share to start boosting (inference) | 0.25 on all | `afterburnerCapacitorThresholdRatio` |
| `accelMultiplierPositive`, `accelMultiplierNegative` | Multiplier on acceleration per axis while boosting | 1.2 – 1.55 / 1.2 – 1.35 | `afterburnAccelMultiplierPositive`, `afterburnAccelMultiplierNegative` |
| `linSpeedMultiplierPositive`, `linSpeedMultiplierNegative` | Multiplier on linear speed per axis | 1.0 – 1.35 / 1.0 – 1.2 | `afterburnLinSpeedMultiplierPositive`, `afterburnLinSpeedMultiplierNegative` |
| `angAccelMultiplier`, `angVelocityMultiplier` | Multipliers on angular acceleration and rate | 1.0 – 1.15 | `afterburnAngAccelMultiplier`, `afterburnAngVelocityMultiplier` |
| `rampUpTime`, `rampDownTime` | Boost onset and release, seconds | 0.6 / 0.3 on all | `afterburnerRampUpTime`, `afterburnerRampDownTime` |
| `durationEstimate` | **Estimate.** Seconds a full capacitor lasts: `capacitorMax / idleCost`, rounded to 2 dp; left out when the cost is not positive. Assumptions in `_assumptions` | 20 on all 1029 | derived |

### `damageModel`

Copied from the vehicle's `VehicleComponentParams` (`parse_damage_model`). Present on all 1104 LIVE vehicles. What each value does in the damage chain is not stated by the records; see [damage-health](../datacore/damage-health.md).

| Field | Type | Meaning | LIVE values | Source |
|---|---|---|---|---|
| `componentPenetrationDamageMultiplier` | number | Multiplier on penetrating damage that reaches a component (name) | 0.3 – 1.0, 8 distinct; 0.4 on 375. Gladius 0.4, Idris 1.0 | `componentPenetrationDamageMultiplier` |
| `fusePenetrationDamageMultiplier` | number | The same for fuses (name) | 0.7 (637), 0 (404), 2.727273 (40, the ground vehicles), 1.0 (23) | `fusePenetrationDamageMultiplier` |
| `criticalPartExplosionChance` | number | Chance that a critical part's death explodes (name) | 1.0 (606), 0 (498) | `criticalPartExplosionChance` |
| `typesToHitWithExplosions` | string[]? | Item types an explosion may damage (name); left out when the record's list is empty | 11 types on 1029, 12 (adds `Misc`) on 35, absent on the 40 ground vehicles | `typesToHitWithExplosions` |
| `armourModifiers` | `{types[], modifier}[]`? | `SVehicleArmourModifier` entries: a modifier per group of item types. What it scales is not established | the same two entries on all 1064 spaceships (0.0 for `Shield`, `Radar`, `PowerPlant`, `Cooler`, `LifeSupportGenerator`; 0.2 for `Turret`, `MainThruster`, `ManneuverThruster`, `UtilityTurret`, `WeaponGun`, `WeaponMining`, `WeaponDefensive`); absent on ground vehicles | `vehicleArmourModifiers` |
| `aiEngineeringOptions` | object? | The record's four booleans as recorded: `penetrationCanDamagePowerPlants` (true 999), `powerPlantsCanExplodeOnDeath` (true 558), `explosionCountdown` (true 1059), `canExplodeFromHullDamage` (true 551). Whether they apply only to AI-flown ships is not established | 1104 | `aiEngineeringOptions` |

### `shieldEmitter`

The `SCItemShieldEmitterParams` of the first `ShieldController` item in the stock loadout (`parse_shield_emitter`). The controller itself is still not listed in `loadout`.

| Field | Type | Meaning | LIVE values | Source |
|---|---|---|---|---|
| `item` | string | Controller record short name | 1063 vehicles | loadout entry |
| `faceType` | string | `Bubble` or `Quadrant`: the number of faces the [shield pool](../datacore/damage-health.md#emitter-scitemshieldemitterparams) is split across (inference from the values and name) | `Bubble` 777, `Quadrant` 286 | `FaceType` |
| `maxReallocation` | number | | 1.0 on all | `MaxReallocation` |
| `reconfigurationCooldown` | number | Seconds (inference) | 2.5 on all | `ReconfigurationCooldown` |
| `maxElectricalChargeDamageRate` | number | | 100 on all | `MaxElectricalChargeDamageRate` |

### `rules`

`rules.gameModes` maps each `GameMode` record's short name (`SC_Default`, `EA_Duel`, `None`, ... 24 on both channels) to the [ship-destruction fields](../datacore/item-resource-network.md#game-mode-switches-resourcenetworkparams) of its `params.resourceNetworkParams` (`ResourceNetworkParams`), sorted by name (`parse_game_mode_rules`). The block sits in game-ships, not in a dataset of its own, because these switches act on ships (when a ship counts as destroyed, whether destroyed-part damage passes on) and game-ships is the file MCsim and sc-telemetry already load; they are game-wide values, so they appear once here rather than on every vehicle. `SC_Default` is the persistent universe's mode by its name (inference).

| Field | Type | Meaning | LIVE | PTU 5.0.202.46035 | Source (`ResourceNetworkParams.`) |
|---|---|---|---|---|---|
| `shipDestructionHealthThreshold` | number | Governs when a ship counts as destroyed (name); the ratio it is compared with is not stated | 0.5 in all 24 | **1.22** in 23 modes, 0.5 in `None` | `shipDestructionHealthThreshold` |
| `shipDestructionBufferMultiplier` | number | | 10 in all | 10 in all | `shipDestructionBufferMultiplier` |
| `enableExperimentalArmorPenetration` | bool | Armour penetration switch | true in all | true in all | `enableExperimentalArmorPenetration` |
| `shipPassDestroyedPartDamageToComponent` | bool | Damage on a destroyed part passes to the component in it (name) | false in all | false in all | `shipPassDestroyedPartDamageToComponent` |
| `shipPassDestroyedPartDamageToChild` | bool | Damage on a destroyed part passes to its child parts (name) | true in all | true in all | `shipPassDestroyedPartDamageToChild` |

### `rules.atmosphericFlight` and `flightControllers` (raw atmospheric flight values)

Every [flight controller](../datacore/quantum-flight.md#flight-controller-ifcsparams) (`IFCSParams`) carries the same block of aerodynamic coefficients, curves and thruster efficiency curves; only its aero surfaces, and on five controllers one curve, are its own. So the block is published once, and a controller keeps only what is its own (`crates/sc-gamedata/src/helpers_ships/atmospheric.rs`). Values are copied as recorded with `_Type_` keys removed. **Nothing is derived**: drag, lift and top speed in air are computed by the game from these and from the air density ([game-bodies](game-bodies.md)), by a law that is not in the records.

`rules.atmosphericFlight`: per field, the value most controllers have (on LIVE 4.10.201.48085 every field but one is the same on all 277).

| Field | Meaning | LIVE value | Source (`IFCSParams`) |
|---|---|---|---|
| `controllers` | How many flight controllers the rule was taken over | 277 | count |
| `liftMultiplier`, `dragMultiplier`, `scmMaxDragMultiplier` | Multipliers; what they multiply is not stated | 7, 5, 4 | same names |
| `aerodynamics{}` | 25 fields: `baseDragCoefficient` 1.2, `baseLiftCoefficient` 8, `landingGearDragCoefficient` 300, `maxPitchDragCoefficient` 230, `maxYawDragCoefficient` 180, `maxPitchLiftCoefficient` 500, `maxYawLiftCoefficient` 18, `liftInducedDragReductionFactor` 35, `stallSpeedModifier` 1, torque derivatives and limits (x/y/z), the curves `pitchLiftCoefficient`, `invertedPitchLiftCoefficient`, `pitchDragCoefficient`, `yawLiftCoefficient`, `yawDragCoefficient`, `yawInducedRollCoefficient`, `torqueCoefficient` (each `{points: [{x, y}], useLUT}`), and `turbulence{}` | | `atmosphericFlightParams.aerodynamicsParams` without `surfaceAnimations` (animation variable names) |
| `commandControl{}` | `maxAngularVelocityGoal` 45/145/15, `angularTrimLimits` 70/80, `angularTrimLimitsTransitionBuffer` 20, `gLimiterCurvePower` 5 | | `atmosphericFlightParams.commandControlParams` |
| `thrusterEfficiency{}` | `atmosphericEfficiencyCurve` (6 points) and `maxSupportedAtmosphericEfficiency` 1.5. What the curve's x axis is (pressure, density) is not established | | `thrusterEfficiencyParams` |
| `legacyThrusterEfficiency{}` | The same two fields of the older block. `ifcsgamemodeparams_default` has `enableNewModel` false, which suggests this one is in use; not established | | `legacyThrusterEfficiencyParams` |
| `aeroSurface{}` | Surface fields with one value on every surface of every controller: `liftLevelFlight` 0, `peakLift` 1.1, `minLift` 0.6, `negativeAoAMultiplier` 1, `criticalAngle` 16, `fullyStalledAngle` 20 | 2,218 surfaces | `aeroSurfaces[]` |

Not copied: `atmosphericFlightParams.aerodynamicFXParams` (vapour trail and mach cone effects) and the top-level `turbulenceParams`.

`flightControllers`: a map from flight controller record short name (`Controller_Flight_AEGS_Gladius`, the value of `vehicles[].flight.controller`) to what is its own. 275 entries on LIVE 5.0.205.51942 (one per controller record, 191 of them used by a vehicle); since `model` was added every controller has an entry, where before the 7 with no surfaces and no differences had none. Many vehicles share one controller, which is why this is not on the vehicle.

| Field | Type | Meaning | Source |
|---|---|---|---|
| `aeroSurfaces[]` | object[] | The controller's surfaces (8 on 230 controllers, 7 to 16 overall): `name` (`HorizontalFuselage`, `WingLeft`, `drag`, … 28 names), `size` `{x, y}`, `offset` `{x, y, z}`, `orientation` `{x, y, z}` (degrees, by the values), `flatPlateSurface` (bool), `flatPlateMultiplier` (0.5, 0.8 or 1), `torqueMultiplier` `{x, y, z}`, and `detachParentPartName` / `transformParentPartName` when set. Units of `size` and `offset` are not stated (they read as metres) | `aeroSurfaces[]` minus the `rules.atmosphericFlight.aeroSurface` fields |
| `model{}` | object? | The rest of the controller's `IFCSParams` as recorded, on all 275. `linearLimiterType` (`NormalizedUniformWithMaxRadius`) and `pitchYawLimiterType` (`Ellipsoid`), one value each on all 275. `bootWaitTime` 4 and `spoolUpTime` 3 on all 275. `speedProfile {angularVelocity {x, y, z}, linearVelocityLimiter, angularVelocityLimiter}`: the rate set `flight.pitch` / `yaw` / `roll` use only as a fallback (60 / 200 / 60 on 250; Gladius 77 / 200 / 55). `accelerationData`: `linearAccelerationLimiterDefault`, `angularAccelerationLimiter`, `positive/negativeLinearScale`, `positive/negativeAngularScale` (`{x, y, z}`; `negativeLinearScale.y` 0.62 – 1.5) and the two curves `linearThrustPowerAssignmentModifier` / `angularThrustPowerAssignmentModifier` as their `points` `[{x, y}, …]` (2 distinct curves each). `jerkProfile {linJerkTime, linAccelerationDecay, angJerkTime, angAccelerationDecay}` (`linJerkTime` 0.5 on 250, 0.2 on 11; `linAccelerationDecay` 3 on 261). `boostLegacy`: the `afterburner` block, the one `flight.boost` does not read, with `flight.boost`'s keys minus `durationEstimate`, plus `capacitor {max, regenPerSecond, regenDelay}`; its `linSpeedMultiplier*` are 1 / 1 / 1 on all 275 and `angVelocityMultiplier` 1.2 / 1.2 / 1.2 on 260. What each value is applied to, and which of the two sets the game uses, is not stated in the record: see [flight-model-blocks](../plans/specs/flight-model-blocks.md#what-is-live-and-how-we-know). Not copied: `speedProfile.proximityAssist` and its four rotation modifiers, and the `capacitorAssignment*` record references | `linearLimiterType`, `pitchYawLimiterType`, `ifcsCoreParams`, `speedProfile`, `accelerationData`, `jerkProfile`, `afterburner` |
| `atmospheric{}` | object? | Only the fields where this controller differs from `rules.atmosphericFlight`, in the same nesting. 5 controllers, all `aerodynamics.yawInducedRollCoefficient` | the same block |

### `capabilities`

Eleven booleans plus `cargo_scu` (number or `null`) and `cargoKnown: false` when `cargo` is false. Rules (ships.rs:186): `mining` = a `WeaponMining` in `loadout.weapons` or role contains "mining"; `salvage` = role contains "salvage" or `salvageHeads` non-empty; `refuel` = role contains "refuel"; `tractor` / `emp` = `TractorBeam` / `EMP` in weapons; `guns` = `WeaponGun` or turrets; `scan`, `quantum`, `qed`, `missiles` = non-empty `radars`, `quantumDrives`, `quantumEnforcement`, `missileRacks`; `cargo_scu` = `totals.cargoScu` when > 0; `cargo` = `cargo_scu` set or `cargoGrids` non-empty. LIVE true counts: mining 27, salvage 35 (`GAMA_Hyun` by its salvage heads), refuel 23, tractor 136, guns 1056, scan 1073, quantum 986, qed 41, emp 21, missiles 775, cargo 436; `cargoKnown: false` 668.

### Example (LIVE, published shape, trimmed)

Trimmed: `loadout` keeps 7 of the Gladius's 18 keys and one entry per list, `totals` 7 of its 15 keys, and `flight` drops `boostSpeedForward` / `boostSpeedBackward`.

```json
{
  "name": "Aegis Gladius",
  "recordName": "EntityClassDefinition.AEGS_Gladius",
  "id": "b6b59889-7226-458e-a6b0-1c9392128a3c",
  "displayName": "Aegis Gladius",
  "nameKey": "vehicle_NameAEGS_Gladius", "descriptionKey": "vehicle_DescAEGS_Gladius",
  "manufacturer": "aegs", "movementClass": "Spaceship", "career": "Combat", "role": "Light Fighter",
  "crewSize": 1, "size": 2,
  "boundingBox": {"x": 17.5, "y": 21, "z": 5.5},
  "hull": {"damageNormalization": 2134},
  "crossSection": {"x": 6923, "y": 1731, "z": 8654},
  "loadout": {
    "shields": [{"item": "SHLD_GODI_S01_AllStop_SCItem", "name": "AllStop", "size": 1, "count": 2}],
    "weapons": [{"item": "KLWE_LaserRepeater_S3", "name": "CF-337 Panther Repeater", "size": 3, "type": "WeaponGun", "mount": "mount_gimbal_s3", "dps": 545.63, "count": 2}],
    "missiles": [{"item": "MISL_S03_CS_FSKI_Arrester", "name": "Arrester III Missile", "size": 3, "rack": "MRCK_S03_BEHR_Single_S03", "damage": 3200, "count": 2}],
    "countermeasures": [{"item": "AEGS_Gladius_CML_Flare", "name": "Aegis Gladius - Decoy Launcher", "size": 1, "ammo": "behr_flare", "capacity": 48}],
    "thrusters": {"main": 2, "retro": 2, "maneuver": 8}, "turrets": 3, "missileRacks": 4
  },
  "totals": {"weaponDps": 1944.59, "shieldHealth": 6336, "armorHealth": 3300, "powerOutput": 16, "fuel": 1.6, "quantumFuel": 0.6, "countermeasures": {"flare": 48, "chaff": 5}},
  "flight": {"controller": "Controller_Flight_AEGS_Gladius", "scmSpeed": 226, "maxSpeed": 1193, "pitch": 68, "yaw": 52, "roll": 200,
    "boostCapacitor": {"max": 20, "regenPerSecond": 0.75, "regenDelay": 0.2}, "stunThresholdGs": 50},
  "armor": {"item": "ARMR_AEGS_Gladius", "health": 3300, "deflection": {"physical": 11, "energy": 9, "distortion": 0, "thermal": 0, "biochemical": 0, "stun": 0},
    "damageMultiplier": {"physical": 0.75, "energy": 0.6, "distortion": 1, "thermal": 1, "biochemical": 1, "stun": 1},
    "signals": {"signalInfrared": 1.13, "signalElectromagnetic": 1.13, "signalCrossSection": 1.13}},
  "powerPools": {"WeaponGun": 4},
  "capabilities": {"mining": false, "salvage": false, "refuel": false, "tractor": false, "guns": true, "scan": true, "quantum": true,
    "qed": false, "emp": false, "missiles": true, "cargo": false, "cargo_scu": null, "cargoKnown": false}
}
```

## Derived, estimated and curated values

One `Estimate` field, `flight.boost.durationEstimate`, whose assumptions are in `_assumptions` (beside the `totals.byStateEstimate` and `fireParts` entries); no curated sources. Derived (not copied):

- **`hull.health`, `hull.vitalHealthMin`, `hullDefinitions[].vital`** and **`weapons[].stations[].control`**: two `_assumptions` entries (inference from the XML, and the station rule above).
- **`flight.speedWall`**: subtraction and division on `scmSpeed`, `boostSpeedForward` and `boostSpeedBackward`, nothing else. It is the size of the gap between the unboosted and the boosted speed limit, not a measurement: acceleration, G load, the time to reach either limit and how fast speed falls back to `scmSpeed` after boost are not in the records (no ship mass; see [flight-model-blocks](../plans/specs/flight-model-blocks.md#related-asks-not-in-this-spec)). The record fields nearest to those are `positive/negativeLinearTimeToFullSpeed` here and `rules.atmosphericFlight.scmMaxDragMultiplier` (4 on every controller), neither of which says what it is applied to. Sideways and vertical limits are not recorded as speeds and are not derived.
- **`flight.boost.durationEstimate`**: `capacitorMax / capacitorAfterburnerIdleCost`. Assumes the idle cost is the whole drain, no regeneration while boosting, and that boosting runs to an empty capacitor rather than stopping at `thresholdRatio`.

- **`totals`**: [sums over the stock loadout](../plans/specs/cross-dataset-derivations.md#d5-per-ship-totals-from-loadout--components), through [game-ship-components](game-ship-components.md) stats. `cargoScu` rests on cargo grid `scu` (interior volume ÷ 1.953125 m³; see [game-ship-components](game-ship-components.md)). On LIVE 5.0.205.51942 every grid with a container is whole 1.25 m cells (`cargoGrids[].cells`), so `cargoScu` is exact for all 439 gridded vehicles and equals Σ `scu` × `count`; a grid without `cells` would make it approximate. Grids marked `noContainer` add nothing.
- **`loadout.weapons[].dps`** and so `totals.weaponDps`: per-shot damage × pellets × damage multiplier × fire rate ÷ 60, the best fire mode, bursts averaged over their cooldown (`fire_mode_dps`, `helpers_ships/weapons.rs:198`). Heat, ammo and power limits are not applied, so it is a peak figure.
- **`loadout.missiles[].damage`**: total of the missile's damage map.
- **`capabilities`**: rule-derived flags (sc-telemetry's rules, not the game's); `cargoKnown: false` marks "no cargo data", not "no cargo".
- **`career` / `role` fallback**: when the string is a placeholder, the key tail stands in.
- **`flight` angular rates**: prefer `maxAngularVelocity`, fall back to the speed profile.

`repair.canistersEstimate` reads `healthToAmmoRatio` as canister ammo spent per hit point (Cambio SRT 0.1, multitool 0.08). The records do not state the direction; the other reading (hit points per ammo) would empty a 750-unit Cambio canister in under half a second at its 160 HP/s repair rate, so it was not used. It counts hull parts only, each at full `damageMax`; components, thrusters and armour are not added. No aUEC repair price exists in the records read: the station repair bill is not derived, and no RMC SCU figure either (`ammoToMaterialFactor` has no stated unit). `repair.shipServiceEstimate` is the carrier case (landing on an Idris, Liberator or another vehicle with `services`): the service record spends RMC at `commodityToHitPoints` 2,250, read as hit points per unit; whether a unit is an SCU, and whether the carrier draws it from cargo, is not stated and not checked in game. `insurance` is copied as recorded.

## Redaction

[Publish removes](README.md#redaction) `description` from every object (only `vehicles[].description` exists) and inserts `"_redacted": ["description"]` after `_build` and `_schema` (`PROSE_FIELDS` and `redact_prose`, `crates/sc-gamedata/src/localization.rs`, redaction module). `descriptionKey` stays, so the text is one string-table lookup away; the [published string table](game-strings-english.md) keeps name keys only.

## Consumers

- **sc-telemetry** `sctelemetry/shipcaps.py`: `build_table` (`:177`) reads `recordName`, `displayName` / `name`, `role`, `career`, `manufacturer`, `size`, `crewSize`; `vehicle_caps` (`:129`) prefers `capabilities` per key and honours `cargoKnown: false`; `derive_caps` (`:82`) falls back to `loadout.weapons[].type`, `loadout.turrets/radars/quantumDrives/quantumEnforcement/missileRacks/cargoGrids`, `totals.cargoScu`. `gamedata_hub.py:36` fetches it from the hub; `server.py:1149` takes it as `--gamedata`.
- **MCsim** `persim/scripts/build_data.py:295` (`ship_record`: `name`, `flight.scmSpeed/boostSpeedForward/maxSpeed/pitch/yaw/roll`, `totals.shieldHealth/armorHealth`) and `:312` (`ship_bbox`: `boundingBox`). `build_ordnance.py:284` (`movementClass`, `crossSection`, `displayName`, `size`, `role`, `boundingBox`, `loadout` emitter slots + `countermeasures` `ammo/capacity/count` + `missiles` `item/count/rack`, `armor.signals`, `flight` rates and `scmSpeed`, `totals`). `build_fire.py:170` (`movementClass`, `loadout` slots, `armor.health/deflection/damageMultiplier`, `totals.shieldHealth`) and `:285` (`_build`).
- **[snares](../consumers/snares.md)** `scripts/build-data.mjs:36`, `interdictors()` `:130-154`: `recordName`, `displayName`, `loadout.quantumEnforcement[0].item`, `loadout.quantumDrives[0].item`.
- **[SCMCP](../consumers/scmcp.md)** `src/versions.ts:32` diffs by `vehicles`; `src/itemfinder.ts:142` builds search entries from `name`, `recordName`, `manufacturer`, `role`, `career`, `isTemplate` (`ShipLike`, `src/vendor/sc-gamedata/fuzzy.ts:47`) when no search index is published.
- **sc-gamedata** itself: `search_index.rs:195-216` (`isTemplate`, `recordName`, `manufacturer`, `name`, `role` / `career`, `nameKey`) and `mcp.rs:46`.
- **[starorg-codex](../consumers/starorg-codex.md)** (branch `dev`): the [dump reader](../plans/specs/dump-reuse.md) lists the file in `DUMP_USE` (`crates/starorg-mcp/src/prebuilt.rs:230`): schema version 1, top-level keys `vehicles`, `byManufacturer`, `byRole` and `summary` required, `description` the only field `_redacted` may name (the app fills it from its local string table). `crates/starorg-core/src/model/ships.rs:33` models the record (`recordName`, `id`, `manufacturer`, `movementClass`, `crewSize`, `size`, `isGravlev`, `boundingBox`, `hull`, `loadout`, `totals`, `flight`, `armor`, `isTemplate`).
- Contracts from [consumer-datasets](../plans/specs/consumer-datasets.md):
  - stays at `data/game-ships.json`; `_build` equals the tag and equals `game-fire._build` (MCsim);
  - `_schema` stem `game-ships`; `build.json` `files[]` size and sha256 match;
  - starorg-codex (not in the spec; from its `DUMP_USE`): the four top-level keys stay, and `_redacted` names nothing but `description`;
  - `vehicles[].capabilities` keeps the key names `cargo_scu` and `cargoKnown`; tell sc-telemetry before renaming (verified 2026-11-25: 0 mismatches against `derive_caps` over 1104 vehicles).

## Derivable data

The game data is CIG's: we don't add to it, we derive from it. More that the shipped records already hold:

### Fields the source records carry that the dataset does not read

From `extracted-data/libs/foundry/records/entities/spaceships/aegs_gladius.json` (dated 2026-11-24, build 4.10.201.48085) unless noted:

- **Role and career by reference.** `VehicleComponentParams.vehicleRoleRef` / `vehicleCareerRef` point to `vehicle/roles/*.json` / `vehicle/careers/*.json` (Gladius: `roles/lightfighter.json`, `careers/combat.json`). Where the localised text is `procedural_text_null` (global.ini has `procedural_text_null=` empty), the reference still names one: `MISC_Starfarer_Gemini_Derelict_Nose` → `roles/heavyrefuelling.json`, `careers/support.json`. The `vehicle/` records are outside the filters today and are not in `extracted-data`, so what a role record holds (a display-name key or only its file name) is not established; the file stem alone already gives a classifier.
- **[Dynamic power pools](../datacore/item-resource-network.md#power-pools).** `resourceNetworkPowerPools.itemPools[]` mixes `FixedPowerPool` (`WeaponGun` `poolSize` 4) with `DynamicPowerPool` entries that have `maxItemCount` instead of `poolSize` (Gladius: `Shield` 2; `FlightController`, `TractorBeam`, `TowingBeam`, `WeaponMining`, `SalvageHead` −1). `parse_power_pools` keeps positive `poolSize` only, which is why every LIVE `powerPools` is `{"WeaponGun": n}`; the dynamic entries are now published as `dynamicPowerPools` (`parse_dynamic_power_pools`, ships.rs:1042).
- **Emergency thresholds.** `emergencyStatusDamageThreshold` 0.25 and `emergencyStatusChargeThreshold` 0.8. Meaning not established beyond the names.
- **Other `VehicleComponentParams`**: `landingSystem` (→ `scitem/ships/landingsystem/aegs_gladius_landingsystem.json`), `dogfightEnabled`, `allowSoftDestruction`, `aiDamageModifiers` (→ `vehiclecombat/aidamagemodifiers/vehicleaidamagemodifier_one.json`), `objectContainers[].fileName` (interior socpaks, e.g. `objectcontainers\ships\aegs\gladius\base_int_all_main.socpak`). `cargoEntrySize` is published as `cargoHandling.entrySize` since 2026-12-28.
- **[Damage model](../datacore/damage-health.md#hull-and-vehicle-level-settings) inputs** (published as `damageModel` since the [DataCore pass](../changelog.md#2026-11-27)). `componentPenetrationDamageMultiplier` 0.4, `fusePenetrationDamageMultiplier` 0.0, `criticalPartExplosionChance` 0.0, `vehicleArmourModifiers[]` (`modifier` 0.0 for `Shield`, `Radar`, `PowerPlant`, `Cooler`, `LifeSupportGenerator`; 0.2 for turrets, thrusters, guns and `WeaponDefensive`), `typesToHitWithExplosions[]` (11 item types) and `aiEngineeringOptions` (`penetrationCanDamagePowerPlants` true, `powerPlantsCanExplodeOnDeath` false, `canExplodeFromHullDamage` false). Meaning not established beyond the names; MCsim's fire and damage pages would be the consumer.
- **Hull HP.** `vehicleDefinition` = `scripts/entities/vehicles/implementations/xml/aegs_gladius.xml`, an archive file. The module comment (ships.rs:22) says the real hull figure is there; since 2026-11-30 the extractor reads it into `hullDefinitions`, `hull.health` and `hull.vitalHealthMin` (above).
- **Wear.** `SDegradationParams.accumulators[0].MaxLifetimeHours` 25.0 (vehicle-level; components already expose theirs).
- **Cargo handling.** Published as `cargoHandling` since 2026-12-28. Still unread in `CargoControllerParams`: `requiredStateForCargoOccupancy`, `StateAnimForCargoOccupancy`, `cargoManifestOverride`. Docking collar, dock tags, a pad size per vehicle and each grid's position in the hull are open in [cargo-grid-data](../plans/specs/cargo-grid-data.md#phases).
- **Shop classification.** `SCItemPurchasableParams.displayType` (`@vehicle_class_lightfighter`).

### Values computable with other datasets

- **Manufacturer names**: `manufacturer` (lower-case record name) → [game-manufacturers](game-manufacturers.md). sc-telemetry keeps its own `MANUFACTURERS` table (`shipcaps.py`) for this; the dataset [now publishes](../plans/specs/cross-dataset-derivations.md#d7-manufacturer-resolution-everywhere) the resolved `manufacturerCode` / `manufacturerName` (above), which could retire it.
- **Variant families**: vehicles sharing a class (`AEGS_Reclaimer`, `_PU_AI_CIV`, `_Teach`, ...) are merged by sc-telemetry (`_merge`) and de-duplicated by MCsim (shortest record id per display name). A `baseClass` derived from the record (e.g. shared `vehicleDefinition` XML path) would give all tools one grouping. Grouping by name pattern instead would be curated, not derived.
- **Where a ship is rewarded**: join `recordName` / `id` to [game-wikelo-trades](game-wikelo-trades.md) rewards. [game-item-obtain](game-item-obtain.md) drops the 27 Wikelo vehicle rewards because they have no [game-item-tags](game-item-tags.md) row (see that note). Shop stock and prices are set by the server ([game-shops](game-shops.md)), so where a ship is sold cannot be derived from the files.
- **Per-ship fire parts, salvage storage, signature totals**: see [game-fire](game-fire.md), [game-salvage](game-salvage.md), [game-ship-components](game-ship-components.md).
- **Missile and bomb fits**: every rack a vehicle references and the sizes it takes ([consumer-datasets](../plans/specs/consumer-datasets.md) section 3, [game-ordnance](game-ordnance.md)).

### Parse gaps

- **Salvage heads, bombs, salvage modifiers and storage, batteries: [closed](../plans/specs/cross-dataset-derivations.md#d5-per-ship-totals-from-loadout--components).** `parse_loadout` now files them under `salvageHeads`, `bombs`, `salvageModifiers`, `salvageStorage` and `batteries` (ships.rs:1284-1346), with `totals.bombs` / `bombDamage` / `salvage`; `salvageHeads` also sets `capabilities.salvage`, so `GAMA_Hyun` (role "Generalist") is `salvage: true`. `CRUS_Spirit_A1` lists 10 `BOMB_S05_FSKI` (`totals.bombDamage` 467,020) beside its 4 Arrester III (`missileDamage` 12,800); bomb racks still count in `missileRacks` (3 on the A1). No LIVE vehicle record references a `BATT_*` item, so `batteries` is empty; MCsim asks for that slot (`build_fire.py:42`).
- **Placeholder roles.** 14 derelict / wreck records (`DRAK_Cutlass_Black_AI_Derelict_*`, `MISC_Starfarer_Gemini_Derelict_*`) have career and role `procedural_text_null`, and 3 templates `LOC_PLACEHOLDER`; they land in `byRole`. The role references above would fix them.
- **Size outside the documented range.** `size` is documented as 1 to 6 but the three `VNCL_Mauler*` records have 10.
- **No flight block** on 35 spaceships (templates, comms probes, derelicts, wrecks, `DRAK_Cutlass_Black_PU_Boarding`, `VNCL_Hunter_AI_VAN`, five `RSI_Apollo_Medivac_*` variants, `EAObjectiveDestructable_Satellite`) and on all 40 `ArcadeWheeled` ground vehicles: `flight` is set only from a `FlightController` item with `IFCSParams` in the stock loadout.
- **`powerPools`** shows fixed pools only (above).

Related specs: [consumer-datasets](../plans/specs/consumer-datasets.md) sections 3–4, [dump-enhancements](../plans/specs/dump-enhancements.md), [dump-reuse](../plans/specs/dump-reuse.md), [tool-data-sync](../plans/specs/tool-data-sync.md).

## Related

- [cargo-grid-data](../plans/specs/cargo-grid-data.md): cargo grid fields, `cargoHandling`, `landingPadSizes` and what is still open
- [damage-health](../datacore/damage-health.md): hull, armour, shield emitter and `damageModel` records
- [quantum-flight](../datacore/quantum-flight.md): flight controller, boost, thrusters and atmospheric flight behind `flight`
- [item-resource-network](../datacore/item-resource-network.md): power pools, power states and the `rules.gameModes` switches
- [ordnance-sensors](../datacore/ordnance-sensors.md): racks, countermeasures, cross section and armour signals
- [game-ship-components](game-ship-components.md): the item stats the loadout and `totals` are built from
- [game-weapons](game-weapons.md): gun DPS and missile damage per loadout entry
- [game-ordnance](game-ordnance.md): missiles, bombs and racks the loadout points at
- [game-fire](game-fire.md): health-pool items behind `fireParts`
- [cross-dataset-derivations](../plans/specs/cross-dataset-derivations.md): D1 reverse links, D5 totals, D7 manufacturer names
- [changelog](../changelog.md): hull health, gun stations and atmospheric flight by day
