---
title: game-ordnance (game-ordnance.json)
tags: [docs, datasets]
updated: 2026-12-21
---

# game-ordnance (game-ordnance.json)

Guided ordnance and what launches and decoys it: every ship missile, torpedo, ground missile and rocket with its seeker and lock fields, fuse, lifetime, three flight phases with their acceleration limits, own emission and hit explosion; bombs and mines with the same fuse block; every missile, ground-missile and bomb rack with its release fields and ports; the missile controllers; the flare and chaff rounds with their signatures; the countermeasure launchers with their fire action; and per vehicle the racks and controllers its default loadout names. On LIVE 4.10.201.48085 it holds 64 missiles, 3 bombs, 2 mines, 6 countermeasure rounds, 198 countermeasure launchers, 173 racks, 18 controllers and 871 vehicles; the file is 1,119,710 bytes as written (pretty-printed), 634,574 bytes minified (the LIVE r8 `build.json` size) and 42,043 bytes with gzip -9. PTU 5.0.202.46035 has 65 missiles (adds `MISL_S02_CS_FSKI_Tempest_TURRET`), 171 racks (`BMBRCK_CRUS_STARL_S03_Left` and `_Right` are gone) and 875 vehicles, 1,107,254 bytes as written (630,750 minified). The record-level background is [ordnance-sensors](../datacore/ordnance-sensors.md). The consumer is [MCsim](../consumers/mcsim.md), which read these fields raw in `persim/scripts/build_ordnance.py` before this dataset existed ([consumer-datasets](../plans/specs/consumer-datasets.md) section 3).

## Source

- DataCore records, picked by the filters `**/entities/scitem/ships/**`, `**/entities/spaceships/**`, `**/entities/groundvehicles/**`, `**/ammoparams/**` and `**/radarsystem/radarsystemglobalparams*` (`crates/sc-gamedata/src/domains/ordnance.rs`, `filters`). Rows are chosen by component, not by file name:
  - `missiles[]`: `EntityClassDefinition` under `entities/scitem/ships/` with `SCItemMissileParams` (`parse_missile`). This includes the 21 `GMISL_*` ground missiles and the Venom rocket, which a `misl_*.json` glob misses. The two FPS launcher rounds under `entities/scitem/weapons/magazines/` are not ship items and are not listed.
  - `bombs[]`: `SCItemBombParams` (`parse_bomb`); `mines[]`: `SCItemSpaceMineParams` (`parse_mine`).
  - `countermeasureAmmo[]`: `AmmoParams` whose `projectileParams.typeParams._Type_` is `CounterMeasureFlareParams` or `CounterMeasureChaffParams` (`parse_countermeasure_ammo`). All six are listed, including `vehiclecountermeasureflares`, which no launcher uses (`launchers` 0).
  - `countermeasureLaunchers[]`: ship items with `AttachDef.Type` `WeaponDefensive` and an `SAmmoContainerComponentParams` (`parse_countermeasure_launcher`).
  - `racks[]`: `SCItemMissileRackParams` (`parse_rack`): 149 `MissileLauncher`, 16 `BombLauncher` (15 `BMBRCK_*` under `bombcompartments/` and `MRCK_S03_TEMP_BOMB`), 8 `GroundVehicleMissileLauncher`.
  - `controllers[]`: `SCItemMissileControllerParams` (`parse_controller`): the 16 `controller_missile*` records and the two Idris turrets `AEGS_Idris_K_Turret_Large` and `AEGS_Idris_SCItem_Turret_Upper_Front`, which carry the component themselves.
  - `ships[]`: every `EntityClassDefinition` under `entities/spaceships/` or `entities/groundvehicles/` with `VehicleComponentParams` whose default loadout names a listed rack or controller, directly or through the own default loadout of an item it fits (`ship_links`).
  - `rules.signatureTypes`: `radarsystem/radarsystemglobalparams.json` (`RadarSystemGlobalParams`, `signature_types`).
- Templates are left out of `missiles[]`, `bombs[]` and `mines[]`: a row whose name is a placeholder ([game-weapons](game-weapons.md)' `isTemplate` rule) or whose record name contains `_template`. LIVE skips `MISL_S09_CS_TALN_Argos_2`, `MISL_S10_Template`, `MISL_S12_Template`; PTU also skips the twelve new `BOMB_S0x_Template` and `GMISL_Sxx_Template` records. `summary.skippedTemplates` lists them.
- Localization (`Data/Localization/english/global.ini`) for item names.
- Derives from no other dataset. The ship links reuse [game-ships](game-ships.md)' `loadout_entries` and `is_vehicle_path` (`crates/sc-gamedata/src/domains/ships.rs`). A rack is named here by its record short name (`MRCK_S02_BEHR_Dual_S01`); game-ships `loadout.missiles[].rack` keeps the lower-case file name when the loadout entry uses `entityClassReference` (`mrck_s02_behr_dual_s01`). A join to that field must be case-insensitive: on LIVE 874 of its `rack` values match a rack here exactly, 555 match only case-insensitively, and 11 name no rack record. The same holds for game-ships `loadout.bombs[].rack` (16 exact, 8 case-insensitive only).
- Sort: missiles, bombs, mines, launchers, racks and controllers by size, then record name; ammo by `ammo`; ships by record name.

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_schema` (`game-ordnance@1`), `_assumptions[]`, `rules{}`, `missiles[]`, `bombs[]`, `mines[]`, `countermeasureAmmo[]`, `countermeasureLaunchers[]`, `racks[]`, `controllers[]`, `ships[]`, `summary{}`. A field is omitted when the record has no value for it.

`_assumptions` states the three readings the file rests on: the signature index order applies to `emissionsParams` and to the flare radar signatures (inference), how a signature key is derived from its display name, and the template rule.

Identity, on every item row (`missiles`, `bombs`, `mines`, `countermeasureLaunchers`, `racks`, `controllers`):

| Field | Type | Meaning | LIVE values/range | Source |
|---|---|---|---|---|
| `name` | string | Localised name, or the record short name when the name is a placeholder | always | `AttachDef.Localization.Name` (`item_identity`) |
| `isTemplate` | true? | Name is a placeholder; on racks, launchers and controllers only (templates are skipped elsewhere) | 20 launchers, 10 racks, 0 controllers | identity |
| `nameKey`, `descriptionKey`, `nameStatus` | string? | String-table keys and placeholder status | | `Localization.Name/Description` |
| `type`, `subType` | string? | `AttachDef.Type` / `SubType` (`UNDEFINED` dropped) | missiles: `Missile` with `Missile` 22, `GroundVehicleMissile` 21, `Torpedo` 20, `Rocket` 1 | `AttachDef` |
| `size`, `grade`, `manufacturer` | number? / string? | `AttachDef.Size`, `Grade`, referenced manufacturer upper case | missile size 0 – 12 (0 on `NOVP_Rocket_Venom_S1_Strike_TL_IR`) | `AttachDef` |
| `recordName`, `id` | string | `EntityClassDefinition.<short>`, record GUID | always | record |

### `rules`

| Field | Type | Meaning | LIVE values | Source |
|---|---|---|---|---|
| `signatureTypes[]` | array of 8 | The [eight signature slots](../datacore/ordnance-sensors.md#the-eight-signature-slots), in index order | | `signatureSystemParams.signatureTypeParams[8]` |
| `signatureTypes[].index` | number | Slot index | 0 – 7 | position |
| `signatureTypes[].key` | string | `ir`, `em`, `cs`, `db`, `rs`, `id` from a `displayName` of the form `@hud_scanning_info_<key>_signature`; the index as a string for any other name | `ir`, `em`, `cs`, `db`, `rs`, `id`, `6`, `7` | derived from `displayName` |
| `signatureTypes[].displayName` | string | The string-table key | `@hud_scanning_info_ir_signature` … `@LOC_EMPTY` on 6 and 7 | `displayName` |

### `missiles[]`

Fuse and lifetime (`SCItemMissileParams`):

| Field | Type | Meaning | LIVE values/range | Source |
|---|---|---|---|---|
| `health` | number? | Hit points of the missile itself | 25 – 1000 (25 on 31, 667 on 20) | `SHealthComponentParams.Health` |
| `volumeMicroScu` | number? | The item's storage volume, micro-SCU; also on `bombs[]` and `mines[]` (since 2026-12-21). Missiles have no restock conversion rate, unlike rounds in [game-ammo](game-ammo.md) | S1 59,848; S2 276,770; S3 1,144,001; S5 2,924,306; S9 10,455,610; S12 28,777,775 | `AttachDef.inventoryOccupancyVolume.microSCU` |
| `enableLifetime` | bool | Lifetime limit is on | true on 64 | `enableLifetime` |
| `maxLifetime` | number s | Time after which the missile is removed | 10 – 165 | `maxLifetime` |
| `armTime` | number s | Arming delay after launch (inference from the name) | 0.8 – 5 (1.5 on 18) | `armTime` |
| `igniteTime` | number s | Delay between release and motor ignition (inference) | 0.1 – 0.8 | `igniteTime` |
| `collisionDelayTime` | number s | Meaning not established; by name a window after release in which collision is ignored | 0.5 on 62, 0.3 on 2 | `collisionDelayTime` |
| `explosionSafetyDistance` | number m | Minimum distance from the launcher before the warhead may detonate (inference) | 5 on 39, 1500 on 20, 700 on 5 | `explosionSafetyDistance` |
| `projectileProximity` | number m | Proximity fuse distance (inference) | 0.5 on 63, 0.2 on 1 (Venom rocket) | `projectileProximity` |

[Seeker and lock](../datacore/ordnance-sensors.md#seeker-and-lock-stargetingparams-field-targetingparams), under the record's names (`SCItemMissileParams.targetingParams`, `STargetingParams`):

| Field | Type | Meaning | LIVE values/range |
|---|---|---|---|
| `trackingSignalType` | string | The signature the seeker reads | `Infrared` 25, `CrossSection` 21, `Electromagnetic` 18 |
| `trackingSignalMin` | number | Minimum signal for tracking; unit not established | 4 – 40.9 (11.2 on 19) |
| `lockSignalAmplifier` | number | Multiplier on the signal during lock (inference) | 2.5, 5, 6 |
| `lockTime` | number s | Time to acquire lock | 0 – 10 |
| `lockingAngle` | number deg | Lock cone; half or full angle not established | 12 – 60 |
| `minRatioForLock` | number | Meaning not established | 1 on 64 |
| `lockIncreaseRate`, `lockDecreaseRate` | number | Rate lock progress grows and decays (inference from the names); what the value 9999 does is not established | 0.6 – 4; 9999 on 64 |
| `lockRangeMin`, `lockRangeMax` | number m | Lock range; −1 on the Venom rocket (meaning of −1 not established) | −1 – 3500; −1 – 40000 |
| `lockResolutionRadius`, `lockResolutionFalloffPower` | number | Meaning not established (by name, how far apart two sources must be to resolve) | 700; 4.5 on 64 |
| `signalResilienceMin`, `signalResilienceMax` | number | Meaning not established (by name, how much stronger a decoy must be to pull the seeker off) | 1.0; 1.7 on 64 |
| `allowDumbFiring` | bool | By name, the missile can be fired without lock (inference) | true on 64 |
| `maxTimesCanMiss` | number | Passes allowed after a miss; −1 unlimited (inference) | −1 on 62, 0 on 2 (Scimitar, Hellion) |

[Guidance](../datacore/ordnance-sensors.md#guidance-sguidanceandcontrolparams-field-gcsparams) (`SCItemMissileParams.GCSParams`, `SGuidanceAndControlParams`):

| Field | Type | Meaning | LIVE values/range | Source |
|---|---|---|---|---|
| `isDumbMissile` | bool | | false on 64 | `isDumbMissile` |
| `dumbfireRotationScale` | number | | 0.5 on 64 | `dumbfireRotationScale` |
| `linearSpeed` | number m/s | Cruise speed; relative or absolute not established | 230 – 1500 | `linearSpeed` |
| `boostPhaseDuration` | number s | Length of the boost phase | 0.5, 1.0, 1.5, 2.0 | `boostPhaseDuration` |
| `terminalPhaseEngagementTime` | number s | Time-to-impact at which the terminal phase starts (inference) | 0.5 – 3 (1.5 on 53) | `terminalPhaseEngagementTime` |
| `terminalPhaseEngagementAngle` | number deg | Angle condition for the terminal phase (inference) | 45 on 60, 80, 120 | `terminalPhaseEngagementAngle` |
| `fuelTankSize` | number | Fuel amount; no burn rate exists in the records | 10 – 130 | `fuelTankSize` |
| `pid` | object | `proportional`, `integral`, `derivative` controller gains | 100, 0.5, 10 on 64 | `pidProportionalTerm`, `pidIntegralTerm`, `pidDerivativeTerm` |
| `phases.boost`, `phases.intercept`, `phases.terminal` | object | Per-phase limits | | `boostPhase`, `interceptPhase`, `terminalPhase` |
| `phases.*.angularSpeed` | number | Turn-rate limit (inference from the name; the unit, by name degrees per second, is not stated) | boost 8 – 225, intercept 12.5 – 500, terminal 28.5 – 550 | `angularSpeed` |
| `phases.*.maxLinearAccelerationPositive`, `…Negative` | `{x, y, z}` | Acceleration limits per body axis (inference from the name; unit not stated). That `y` is the forward axis is inference: `y` is the largest component of the boost limit on 64 of 64 missiles | boost `y` 25 – 400 / −400 – −25; terminal `y` 40 – 800 | `maxLinearAccelerationPositive/Negative` |
| `phases.*.maxRotationAccel` | number | Angular acceleration limit (inference from the name; unit not stated) | 10 – 850 | `maxRotationAccel` |
| `phases.*.pidAggression` | number | Gain scale | 1 on most; 10 on 3 boost, 2 intercept and 5 terminal phases; 5 on 1 intercept phase | `pidAggression` |

Emission, blast and cluster:

| Field | Type | Meaning | LIVE values/range | Source |
|---|---|---|---|---|
| `emission` | object | The active entry of `emissionsParams`: the missile's [own signature](../datacore/ordnance-sensors.md#emissions-sordnanceemissionsparams) | 64 of 64 | `emissionsParams[i]` with `active` true (one per record) |
| `emission.index` | number | Slot index of the active entry | 0 on 62, 1 on 2 (the two Pioneers) | position |
| `emission.signature` | string? | The slot's key from `rules.signatureTypes`; absent when the global record is missing | `ir` 62, `em` 2 | join by index (inference that the order applies; see `_assumptions`) |
| `emission.min`, `emission.max` | number | Emission range (inference: ramps between them while the motor runs) | 15000 / 50000 on 49; up to 50000 / 100000; 1500 / 1500 on the Pioneers | `minValue`, `maxValue` |
| `emission.riseRate`, `emission.decayRate` | number /s | Rate of change (inference) | 7500 on 55, 10000 on 7, 100 on 2 | `riseRate`, `decayRate` |
| `explosion` | object | [Warhead](../datacore/damage-health.md#explosions-explosionparams): `damage` (non-zero types, keys `physical`, `energy`, …), `minRadius`, `maxRadius` | 64 of 64; `minRadius` 0.5 – 45, `maxRadius` 0.8 – 65; physical on all, energy on 3 | `explosionParams` (`parse_explosion`, as [game-fire](game-fire.md) `hitExplosion`) |
| `cluster` | object? | Cluster munition fields, copied: `launchDetachTime`, `impactDetachTime`, `detachDelay`, `detachSpeed`, `detachAngleIncrement`, `detachAngleRelativeToGravity`, `detachAngleInitial`, `detachAngleResetCount`. The submunition is not referenced | 2 (`MISL_S02_IR_NOVP_Rattler`, `GMISL_S03_IR_NOVP_Viper`): 2, 5, 0.1, 50, 51, false, 0, 0 | `clusterParams` |

### `bombs[]`

Identity, `health`, the fuse block as in `missiles[]` (`SCItemBombParams`), `emission`, `explosion`, plus:

| Field | Type | Meaning | LIVE values | Source |
|---|---|---|---|---|
| `dragAreaRadius` | number | Drag reference radius for the fall (inference) | 0.5, 0.5, 0.9 | `dragAreaRadius` |
| `centreOfPressureOffsetY` | number | Aerodynamic stability offset | 1.5, 1.5, 3.5 | `centreOfPressureOffsetY` |
| `maximumDropAngleFromFlatFlight` | number deg | | 90 on 3 | `maximumDropAngleFromFlatFlight` |

[LIVE rows](../datacore/ordnance-sensors.md#bombs-and-mines): Thunderball (size 3), Stormburst (5), Colossus (10). `maxLifetime` 300, `armTime` 0.5 / 3 / 5, `explosionSafetyDistance` 50; `explosion` radius 40 / 100 / 250 with `minRadius` equal to `maxRadius`; damage physical + energy 12500 + 14500, 22346 + 24356, 45676.59 + 522620.4. `emission` is slot 1 (`em`): 15000 / 50000 on the size 3 and 5, 50000 / 100000 on the Colossus. A bomb has no seeker or guidance fields.

### `mines[]`

Identity, the fuse block (`SCItemSpaceMineParams`), `emission` and `explosion`. LIVE has two [test records](../datacore/ordnance-sensors.md#bombs-and-mines), `MINE_Test` and `MINE_Test_Placeable` (named "Argos IX Torpedo" through a reused name key): `enableLifetime` false, `armTime` 1.5, `igniteTime` 0.52, `explosionSafetyDistance` 55, `projectileProximity` 50, explosion 26065.49 physical + 395620.4 energy, radius 12 – 15.13, `emission` slot 0 (`ir`) 15000 / 50000. Neither has health.

### `countermeasureAmmo[]`

| Field | Type | Meaning | LIVE values | Source |
|---|---|---|---|---|
| `ammo` | string | Join key, the file name after its last dot; equals [game-ships](game-ships.md) `loadout.countermeasures[].ammo` and `countermeasureLaunchers[].ammo` | `behr_flare`, `jokr_chaff`, `jokr_flare`, `nova_chaff`, `taln_chaff`, `vehiclecountermeasureflares` | record path |
| `recordName`, `id` | string | `AmmoParams.<short>`, GUID | | record |
| `kind` | string | `Flare` or `Chaff` | 3 / 3 | `projectileParams.typeParams._Type_` |
| `speed`, `lifetime`, `inheritVelocity` | number | Ejection speed m/s, projectile life s, share of launcher velocity inherited | 0 – 250; 0.8 – 12; 1 on 6 | root |
| `startInfrared`, `endInfrared`, `startElectromagnetic`, `endElectromagnetic`, `startCrossSection`, `endCrossSection` | number | [Signature the decoy presents](../datacore/ordnance-sensors.md#ammo-countermeasureprojectileparamstypeparams) at the start and end of its life (inference: linear between) | e.g. `behr_flare` 20000, 20000, 20000, 20000, 6500, 6500; Start equals End except `vehiclecountermeasureflares` IR 50000 → 20000 | `typeParams.Start*/End*` |
| `startDecibel`, `endDecibel` | number | | 0 on 6 | `typeParams` |
| `radiusRange` | `{min, max}`? | Chaff volume radius, m | 400 / 400 (`taln`, `nova`), 800 / 800 (`jokr`) | `typeParams.radiusRange.minimum/maximum` |
| `volumeSpawnDelay`, `volumeLifetime` | number? s | Chaff: delay before the volume appears, how long it lasts (inference) | 1; 8 or 12 | `typeParams` |
| `radarSignatures` | object? | The flare's second signature set as a radar object, keyed by signature (`ir`, `em`, `cs`, … `6`, `7`); flares only. Which of the two sets a seeker reads is not established | `behr_flare` ir 14000, em 10000, cs 3000; `jokr_flare` 3300, 60000, 20000 | `radarObjectParams.radarProperties.baseSignatureParams.signatures[8]` (root of `AmmoParams`), keyed by index |
| `launchers` | number | Countermeasure launchers whose `ammoParamsRecord` references this record | 81, 18, 19, 2, 78, 0 | count over `countermeasureLaunchers` |

### `countermeasureLaunchers[]`

Identity plus:

| Field | Type | Meaning | LIVE values | Source |
|---|---|---|---|---|
| `ammo` | string? | Key of the referenced ammo | `behr_flare` 81, `taln_chaff` 78, `jokr_flare` 19, `jokr_chaff` 18, `nova_chaff` 2 | `SAmmoContainerComponentParams.ammoParamsRecord` |
| `initialAmmoCount`, `maxAmmoCount` | number | Rounds | 1 – 600 (5 on 75, 48 on 74) | `SAmmoContainerComponentParams` |
| `fireAction` | object? | The first single or burst fire action with a `fireRate`, depth first | 198 of 198 | `SWeaponActionFireSingleParams` / `SWeaponActionFireBurstParams` |
| `fireAction.type` | string | The action's struct type | Single 98, Burst 100 | `_Type_` |
| `fireAction.fireRate` | number | Fire rate; the unit is not stated in the record | 50 (single), 450 or 300 (burst) | `fireRate` |
| `fireAction.cooldownTime`, `fireAction.shotCount` | number? | Burst actions only; absent on single actions | 0.5 or 1.0; 1 on 99, 3 on 1 | `cooldownTime`, `shotCount` |
| `fireAction.spread` | `{min, max}` | Spread | 0 / 0 single, 4 / 10 burst | `launchParams.spreadParams.min/max` |

Whether paired [launchers](../datacore/ordnance-sensors.md#launchers-entitiesscitemshipscountermeasures-198) on one ship fire together is not in the records.

### `racks[]`

Identity plus (`SCItemMissileRackParams`):

| Field | Type | Meaning | LIVE values | Source |
|---|---|---|---|---|
| `launchDelay` | number s | Delay between successive releases (inference) | 0.125 on 154, 0 – 1 | `launchDelay` |
| `detachVelocityForward`, `detachVelocityUp`, `detachVelocityRight` | number m/s | Ejection velocity along the rack's axes (inference from the names); the sign convention of `detachVelocityUp` is not established | 0 – 100; −10 – 20; −10 – 10 | `detachVelocity*` |
| `relativeDetachType` | string | Frame the detach velocity is applied in (inference) | `Weapon` 163, `Ordnance` 8, `WeaponHost` 2 | `relativeDetachType` |
| `igniteOnPylon` | bool | Motor lights while still attached (inference) | true on 41 | `igniteOnPylon` |
| `ports[]` | array | Ports that hold ordnance: ports with no `Missile` or `Bomb` type are left out | 0 – 64 per rack; empty on `VNCL_MissileRack_Blade` and `MRCK_S08_BEHR_Non_S05_PUDefenseTurret_NoAnim`; 17 racks have more than 12 (16, 18, 20, 24, 30, 32, 48 or 64) | `SItemPortContainerComponentParams.Ports[]` |
| `ports[].name`, `.minSize`, `.maxSize` | string, number | Port name and size bounds | | `Name`, `MinSize`, `MaxSize` |
| `ports[].types[]` | array | `{type, subTypes}` for each `Missile` or `Bomb` entry of the port's `Types`; `subTypes` omitted when empty | `Missile` / `["Missile"]` 772 ports, `Bomb` / `["Utility"]` 242, `Missile` / `["Torpedo"]` 119, `Missile` / `["GroundVehicleMissile"]` 63, `Missile` / `["Missile","Torpedo"]` 28, `Bomb` / `["UNDEFINED"]` 1 | `Types[].Type`, `SubTypes` |

### `controllers[]`

Identity plus (`SCItemMissileControllerParams`):

| Field | Type | Meaning | LIVE values | Source |
|---|---|---|---|---|
| `maxArmedMissiles` | number | By name, how many missiles can be armed at once (inference) | 2 – 16 (4 on 8) | `maxArmedMissiles` |
| `launchCooldownTime` | number s | Cooldown between launches | 4 on 14, 3 on 2, 0.1 (Storm AA), 0 (A2 bomber) | `launchCooldownTime` |
| `lockAngleAtMin`, `lockAngleAtMax` | number deg | [Lock cone](../datacore/ordnance-sensors.md#scitemmissilecontrollerparams-18-identical-in-ptu) at minimum and maximum range (inference) | 18 on 18; 18 on 16, 8 on the two Idris turrets | `lockAngleAtMin/Max` |

### `ships[]`

| Field | Type | Meaning | LIVE values | Source |
|---|---|---|---|---|
| `recordName` | string | The vehicle (`EntityClassDefinition.<short>`), as game-ships `vehicles[].recordName` | 871 | record |
| `racks[]` | `{item, count}`? | Every listed rack the default loadout names, anywhere in the vehicle's tree or in the own default loadout of an item fitted at a leaf entry, with how many entries name it. `item` is the rack's record short name; match it case-insensitively against game-ships `loadout.missiles[].rack` | 777 vehicles | `SEntityComponentDefaultLoadoutParams.loadout.entries[]` |
| `controllers[]` | `{item, count}`? | The same for missile controllers (including the Idris turrets) | 866 vehicles | same |

The join is by `entityClassName`, case-insensitive, or, when that is empty, by the file name of `entityClassReference`. On LIVE 2,057 rack and controller entries name the item by class name and 2,093 by reference (the Eclipse torpedo rack, for one). Example: `AEGS_Gladius` → racks `MRCK_S03_BEHR_Dual_S02` ×2, `MRCK_S03_BEHR_Single_S03` ×2; controller `Controller_Missile` ×1. Variants are separate rows (the AI and mission copies of a ship are listed under their own record names). An entry with no nested loadout also counts what the named item's own `SEntityComponentDefaultLoadoutParams` names, one level deep; an entry with a nested loadout counts only that nested tree, which overrides the item's own. This links the module and remote-turret cases: `GRIN_MDC` gets `Controller_Missile` from its `Grin_Rear_Module_MDC`, `RSI_Bengal_PU_AI_UEE` and `RSI_Bengal_PU_AI_UEE_FleetWeek_2021` get `MRCK_S06_BEHR_Beehive_S02` ×4 from their four `RSI_Bengal_SCItem_Remote_Turret_MissileLauncher`, and `RSI_Aurora_Mk2_MissileModule_TEMP` gets the eight `MRCK_S01_RSI_Aurora_Mk2_Combat_Module_Rack` of `RSI_Aurora_Mk2_Module_Missile`. An item fitted inside an item's own loadout is not opened further. game-ships does not read item loadouts, so its `loadout.missiles` lacks these. These are the [stock racks](../datacore/ordnance-sensors.md#how-a-ship-points-at-them); a rack a player can fit but the stock loadout does not name is not linked.

### `summary`

Counts of each section, and `skippedTemplates[]`: the record names left out as templates (3 on LIVE, 15 on PTU).

## Derived, estimated and curated values

No value is an estimate. Derived: `rules.signatureTypes[].key` and every keyed signature (`emission.signature`, `radarSignatures`) by the display-name rule; `countermeasureAmmo[].launchers` and `ships[]` by count and join. Everything else is copied from one record field.

## Consumers

- **MCsim** (`persim/scripts/build_ordnance.py`, `missile_controllers.py`): [reads these fields raw](../plans/specs/consumer-datasets.md#3-game-ordnance-mcsim-new-dataset) from the extracted records today (missile seeker, fuse and flight; flare and chaff signatures; launcher fire action; controllers and racks by regex over the ship JSON). This dataset gives the same values plus the acceleration limits, own emission, explosion inner radius, bombs, rack release fields and the ship links by loadout join.

## Derivable data

### Fields the source records carry that the dataset does not read

- `SCItemMissileParams.requiresLauncher` (true on all) and `maxArmableOverride` (0 on all).
- Rack animation fields: `detachTrigger`, `rackTag`, `slotTags`, `fragReadyUp`, `fragStowAway`.
- Missile `audioParams`, `shakeParams`, `SDistortionParams` and the radar contact type.
- The two FPS launcher rounds (`entities/scitem/weapons/magazines/`) and `SMissileLauncher` on the FPS launchers.
- Radar `sensitivityModifiers`, ping factors and the other `radarsystem` rules: see [ordnance-sensors](../datacore/ordnance-sensors.md) gap 11.

### Open questions

The records do not give the detection-range law, the decoy decision rule, the unit of `trackingSignalMin`, the fuel burn rate, or which of the flare's two signature sets a seeker reads. See [ordnance-sensors](../datacore/ordnance-sensors.md), Open questions.

## Related

- [ordnance-sensors](../datacore/ordnance-sensors.md): the missile, rack, controller, countermeasure and signature records behind every section
- [damage-health](../datacore/damage-health.md): `ExplosionParams`, the warhead block
- [game-ships](game-ships.md): loadout racks, missiles, bombs and countermeasure launchers joined case-insensitively
- [game-weapons](game-weapons.md): the older `missiles[]` list and the template rule reused here
- [game-ammo](game-ammo.md): the same flare and chaff `AmmoParams` rows without their signatures
- [game-ship-components](game-ship-components.md): `missileRacks`, `missiles` and `countermeasures` headline stats
- [game-fire](game-fire.md): `hitExplosion`, read by the same `parse_explosion`
- [consumer-datasets](../plans/specs/consumer-datasets.md): section 3, the MCsim request that built this file
- [changelog](../changelog.md): new on 2026-11-27 in the DataCore pass
