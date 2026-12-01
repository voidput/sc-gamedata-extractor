---
title: Damage, health and protection (ships and ship items)
tags: [docs, datacore]
updated: 2026-11-30
---

# Damage, health and protection (ships and ship items)

How a hit becomes lost health: the six damage types, the health pool and resistances every damageable entity carries, vehicle armour, ammo penetration, shields, distortion, and explosions. Almost all of it sits inside `EntityClassDefinition` records as components (`SHealthComponentParams`, `SCItemVehicleArmorParams`, `SCItemShieldGeneratorParams`, `SDistortionParams`), plus `AmmoParams` records for the projectile side and a few small global records. The records give the inputs. They do not give the formula: no record states the order in which shield, armour and resistance are applied, so every step of the chain below is marked as stated or as inference.

Builds: LIVE 4.10.201.48085, PTU 5.0.202.46035. Record paths are relative to `libs/foundry/records/`.

## Records

| What | Where | Root or component struct | LIVE | PTU |
|---|---|---|---|---|
| Damage vector | everywhere | `DamageInfo` | 1,980 | 2,051 |
| Health pool | `entities/**`, 7 in `creatures/`, `rsi_polaris_kaboos_exterior.json` | `SHealthComponentParams` (one per record, never two) | 7,796 | 7,861 |
| Resistance set | inside the health pool, and 12 macros in `damage/` | `DamageResistance` → 6 × `DamageResistanceEntry` | 7,806 / 46,836 | 7,871 / 47,226 |
| Damage macros | `damage/` | `DamageMacro` (7), `DamageResistanceMacro` (12) | 19 | 19 |
| Explosions | health pools, missiles, ammo, mining, commodities | `ExplosionParams` | 656 | 716 |
| Vehicle armour | `entities/scitem/ships/armor/` | `SCItemVehicleArmorParams` | 225 | 225 |
| Vehicle damage settings | `entities/spaceships/`, `entities/groundvehicles/` | `VehicleComponentParams` | 1,111 | 1,115 |
| AI damage modifiers | `vehiclecombat/aidamagemodifiers/` | `SVehicleAiDamageModifiers` | 6 | 6 |
| Ammo penetration | `ammoparams/` | `AmmoPenetrationParams` | 243 | 250 |
| Shield generators | `entities/scitem/ships/shieldgenerator/` | `SCItemShieldGeneratorParams` | 73 | 73 |
| Shield emitters | `entities/scitem/ships/controller/controller_shield_*.json` | `SCItemShieldEmitterParams` | 146 | 146 |
| Distortion pool | ship items | `SDistortionParams` | 1,287 | 1,303 |
| Initial damage presets | `initialdamageoverrides/` | `InitialDamageOverride` | 6 | 6 |
| Global hit behaviour | `sglobalhitbehaviorparams/sglobalhitbehaviorparams.json` | `SGlobalHitBehaviorParams` | 1 | 1 |
| Game-mode switches | `gamemode/` | `ResourceNetworkParams`, `SSCDamageHandling` | 24 / 22 | 24 / 22 |

No struct type in this area exists in only one channel, and none of the structs listed gains or loses a field on PTU. PTU changes values only.

## Damage types: `DamageInfo`

Six floats, always in this field order: `DamagePhysical`, `DamageEnergy`, `DamageDistortion`, `DamageThermal`, `DamageBiochemical`, `DamageStun`. `DamageResistance` uses the same order (`PhysicalResistance` … `StunResistance`). Three places store six unnamed values instead: `SVehicleAiDamageModifiers.modifiers[6]`, `ShieldResistance[6]` / `ShieldAbsorption[6]`, and the [fire ignition arrays](fire.md#ignition-what-can-start-a-fire). That these follow the same order is inference; the evidence is that index 2 is the only shield entry with a high value (distortion) and index 3 is the only non-zero fire entry (thermal).

`DamageInfo` is reused for things that are not damage: armour `damageMultiplier`, `deflectionValue` and `penetrationAbsorptionForType` are `DamageInfo` structs holding multipliers and thresholds per type.

| Field | LIVE range | Non-zero in | PTU |
|---|---|---|---|
| `DamagePhysical` | 0 – 1,230,000 | 1,260 of 1,980 | same range |
| `DamageEnergy` | 0 – 1,000,000 | 1,062 | same |
| `DamageDistortion` | 0 – 12,500 | 308 | max 5,000,000 (`ammoparams/fps/vlk_apex_ammo_special_emp.json`) |
| `DamageThermal` | 0 – 1,000 | 634 | same |
| `DamageBiochemical` | 0 – 10 | 451 | same |
| `DamageStun` | 0 – 350 | 515 | same |

`DamageParams` (8 records) is the alternative form: `damageMacro` (reference to a `DamageMacro` in `damage/`) plus `damageTotal`. A `DamageMacro` is a `DamageInfo` used as proportions: `damageballistic` 100 physical, `damagemacro.damagelaser` 100 energy, `damagedistortion` 100 distortion, `damagemacro.highexplosivedamage` 40 physical + 50 energy, and `damageneutron`, `damageplasma`, `damagetachyon` all 100 energy. That the macro is normalised and scaled by `damageTotal` is inference from the two-field shape. Users: the four tachyon beam ammo records (`damageTotal` 0 on all four, so their damage is elsewhere), three commodity damage configs, one destructible tank, and every `SInitialDamage`.

## Health pool: `SHealthComponentParams`

Every damageable entity has exactly one. Of the 7,796 LIVE pools, 4,055 are ship items (`entities/scitem/ships/`), 1,491 carryables, 1,063 spaceship entities, 528 doors.

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `Health` | float | 0 – 123,456,800; ship items 1 – 1,000,000 | Health pool. On vehicle entities it is a placeholder: 1.0 on 1,084 of 1,102, 1234 on 9, 10 on 4, 3 on 1, 123,456,800 on the four `anvl_liberator*` records | yes: [game-ship-components](../datasets/game-ship-components.md) `health`, [game-fire](../datasets/game-fire.md) `health`, [game-ships](../datasets/game-ships.md) `armor.health` |
| `DamageCap` | float | 0 on 7,795; 500 on `rsi_polaris_kaboos_exterior.json` | Pool-level cap. Inference from the name: most damage one hit can remove. One mission prop uses it | game-ship-components `durability.damageCap`, when non-zero |
| `DamageResistances` | struct | `DamageResistance` on 7,794; `DamageResistanceReference` with a null `damageResistanceRecord` on 2 (`entities/destruction/explodableobject.json`, `explodable_crate_radiation.json`) | Per-type entries, see below | multipliers only |
| `DamageResistances.IgnoreMeleeDamage` | bool | true on 423 | Stated by name | no |
| `hitManipulationParams` | struct? | 9 non-null, all destructible props | `ai.damageMultiplier` and `player.damageMultiplier` (0 or 1): who is allowed to damage it | no |
| `InitialDamage` | `SInitialDamage`? | 10 non-null (salvage debris, race checkpoints) | Damage applied at spawn, see Initial damage | no |
| `SerializedDamageMapPath` | string | set on 30 (29 `salvageablerepairable`, the Polaris prop); empty on every ship item and vehicle | A `.dm` damage-map file in the archive | no |
| `HealthLevelStates` | list of `HealthDamageState` | non-empty on 510; 4 entries on 41 `TurretBase`, 12 `Turret`, 13 thrusters, 47 ground turrets | Geometry and effect tags per health level. Visual. The health thresholds are not in this struct | no |
| `DestroyedGeometryTag`, `ExplodedGeometryTag`, `DebrisGeometryTag` | string | mostly empty | Visual | no |
| `DeathExplosionParams` | `ExplosionParams`? | 527 non-null | Explosion when the pool reaches zero, see Explosions | game-fire `deathExplosion` (damage and radii) |
| `ExplosionDelayTime` | float | 0 on 7,786; 587 on `powerplant/powr_vncl_s04_mauler.json`; 1.0 on four refuel nozzles and `hrst_laserrepeater_s6`; 0.2 on `mxox_neutroncannon_s3` | Seconds between death and the explosion (inference from name) | game-fire `deathExplosion.delay` |
| `ExplosionRandomDelayRange` | float | 2.0 on two weapons, else 0 | Random addition to the delay | game-fire `deathExplosion.randomDelay` |
| `ExplosionBone` | string | set on 6 | Where the explosion is placed | no |
| `DeathGasComposition` | list of `SGasMass` | 38 non-empty: sarin 0.5 on 14 canisters and cargo boxes, `fineparticulatematter` 25.0 on 3, null gas on 17 | Gas released on death; ties to the [room system](rooms-atmosphere.md#gas-released-by-destruction) | no |
| `PushDamageUpPartsHeirarchyWhenDead` | bool | true on 7,090; false on all 225 `Armor` items, 64 of 67 missiles, 187 doors | Once dead, further damage goes to the parent (inference from name) | game-ship-components `durability.pushDamageToParentWhenDead` (false only) |
| `alwaysPropagateHitToParent` | bool | true on 8 | | no |
| `duplicateHitToParent` | bool | true on 9 (character items) | | no |
| `PropagateExplosionDamageToChildren` | bool | true on 80: Constellation vehicle records, 21 storage cages, 11 `entities/scitem/weapons` records | | no |
| `applyExplosionFalloffFromOrigin` | bool | true on 7,784 | | no |
| `DetachFromItemPortOnDeath` | bool | true on 238: all 31 `ExternalFuelTank`, 30 mining modifiers, 19 mining lasers | | game-ship-components `durability.detachFromPortOnDeath` (true only) |
| `DetachFromEntityOnDeath`, `DestroySelfOnDeath`, `DestroyChildrenOnDeath` | bool | true on 54 / 7 / 48 | | no |
| `sendOnDestructionEventToMasterRootContainer` | bool | true on 97, including all 89 `PowerPlant` | A power plant's death is reported to the ship (inference) | no |
| `UpdateObservableStatus` | bool | true on 121: all 67 missiles, 3 bombs | | no |
| `IsSalvagable`, `IsRepairable` | bool | false on 306 / 305, including all 225 `Armor` and all 31 mining modifiers | Stated by name | game-ship-components `durability.salvageable`, `.repairable` (false only) |
| `SalvageDamageModifier` | float | 1.0 on all 7,796 | Constant, unused | no |
| `InteractionLocks` | list | 381 entries; `MinHealthRatio` and `MaxHealthRatio` are 0 on all | Constant, unused | no |
| `maelstromEvents` | list | empty on all | Unused | no |
| `ClientOnly`, `UnlockInteractionsOnDeath`, `UseDirtShaderForDamage`, `MirrorSalvageHit`, `DisableMaterialDamage`, `sequencerTasks` | | minority values on 1 – 262 records | Presentation and salvage plumbing | no |

### Resistance entries: `DamageResistanceEntry`

| Field | LIVE values (46,836 entries) | Meaning | In a dataset? |
|---|---|---|---|
| `Multiplier` | 0 – 2,500; 0 on 9,211 | Share of incoming damage of that type that is applied. 0 is immunity, above 1 is a weakness. The reading as a multiplier on damage is from the name; [game-armor](../datasets/game-armor.md) documents the same reading | yes, on ship items and vehicles |
| `Threshold` | 0 on 46,812; 1.0 on 24 | See below | game-ship-components `durability.thresholds`, when non-zero; game-armor keeps it for personal armour when set |
| `DamageCap` | 0 on 46,830; 45 on 5 and 10 on 1 | See below | game-ship-components `durability.damageCaps`, when non-zero; game-armor, when set |
| `DamageCapLimit` | 0 on all 46,836 | Constant zero in both channels. Unused | game-ship-components `durability.damageCapLimits`, when non-zero (never) |

Where the non-zero values are:

- **`Threshold` 1.0, 24 entries.** `PhysicalResistance` on the eight `entities/scitem/ships/turret/aegs_javelin_scitem_turret_*` records (five with `Multiplier` 1, three `*_invulnerable` with `Multiplier` 0 on all six types), and `ThermalResistance` (`Multiplier` 0) on 16 `RemovableChip` carryables (`carryable_1h_sq_compboard_*`, `carryable_1h_sq_pyro_serverblade_*`). PTU adds six entries at 0.01: all six types on `entities/scitem/gameplayinteractables/destructibles/gpi_destructible_explosive_storagetank_fuel_hightech_b.json`.
- **Entry `DamageCap`, 6 entries.** All in one macro, `damage/superheavyarmor.json` (personal armour): 45 on physical, energy, distortion, thermal and stun, 10 on biochemical. No ship item, vehicle or prop sets it.
- **Pool `DamageCap` 500, 1 record.** `rsi_polaris_kaboos_exterior.json`, `Health` 50,000.

So for ships and ship items `Threshold`, `DamageCap` and `DamageCapLimit` are zero everywhere except the Javelin turrets. What `Threshold` does is not established: a value of 1.0 could be a minimum damage per hit or a fraction, and the records do not say whether a hit under it is dropped or reduced.

### Multipliers by ship item type (LIVE; PTU identical)

| Item type | Count | Physical / energy / distortion / thermal / biochemical / stun |
|---|---|---|
| `PowerPlant` | 89 | 0.85 / 0.7 / 1 / 0.1 / 1 / 1 (one with thermal 0) |
| `Cooler`, `Shield` | 84, 73 | 0.9 / 0.9 / 1 / 0.1 / 1 / 1 |
| `QuantumDrive`, `LifeSupportGenerator` | 63, 12 | 0.85 / 0.85 / 1 / 0.1 / 1 / 1 |
| `JumpDrive` | 12 | 0.8 / 0.8 / 1 / 0.1 / 1 / 1 |
| `Radar` | 79 | 0.1 / 0.1 / 1 / 0.1 / 1 / 1 (7 with 0.2 / 0.2) |
| `WeaponGun` | 198 | 0.6 / 1 / 1 / 1 / 1 / 1 on 184; all 1 on 10; all 0 on 4 |
| `Missile` | 67 | 1 / 1 / 1 / 1 / 0 / 0 |
| `Armor` | 225 | physical 0.68 – 1.0 (0.81 on 101), energy 0.96 – 1.43, rest 1; 34 distinct sets |
| `Seat`, `SeatDashboard` | 78, 196 | 0 / 0 / 1 / 0 / 0 / 1 on 77 and 196: only distortion and stun reach them |
| Thrusters, turrets, racks, countermeasures | ~2,100 | all 1, except about 30 "invulnerable" variants with all 0 |
| Vehicle entity | 1,063 | all 1; all 0 on 12 (Bengal AI variants, `AEGS_Idris_P_FW_25`, nine Starfarer derelict pieces) |

Thermal 0.1 is on every powered internal component.

### Health states

The thresholds that turn a health ratio into a state are in a separate component, `SHealthStateModifier.stateRanges[]` (`state` pointer, `min`, `max`, with `useHealthRatio`), read through the item's `SInteractionStateMachineParams` state names. 507 ship items have one. 492 use the same two ranges: `Working` 0.01 – 1.0 and `Destroyed` 0 – 0.01. Twelve use `Healthy` 0.9 – 1, `Damaged` 0.25 – 0.9, `VeryDamaged` 0.001 – 0.25, `Dead` 0 – 0.001. game-fire reads this for `ignite[].belowHealthRatio`.

### Example

`entities/scitem/ships/powerplant/powr_aegs_s01_regulus_scitem.json` (LIVE):

```json
{"_Type_": "SHealthComponentParams", "Health": 270.0, "DamageCap": 0.0,
 "DamageResistances": {"IgnoreMeleeDamage": false,
   "PhysicalResistance": {"Multiplier": 0.85, "Threshold": 0.0, "DamageCap": 0.0, "DamageCapLimit": 0.0},
   "EnergyResistance":   {"Multiplier": 0.7,  "Threshold": 0.0, "DamageCap": 0.0, "DamageCapLimit": 0.0},
   "ThermalResistance":  {"Multiplier": 0.1,  "Threshold": 0.0, "DamageCap": 0.0, "DamageCapLimit": 0.0}},
 "PushDamageUpPartsHeirarchyWhenDead": true, "sendOnDestructionEventToMasterRootContainer": true,
 "DeathExplosionParams": {"minRadius": 0.5, "maxRadius": 1.0, "minPhysRadius": 1.0, "maxPhysRadius": 1.5,
   "pressure": 200.0, "hitType": "explosion", "friendlyFire": "None", "holeSize": 0.0,
   "damage": {"DamagePhysical": 0.0, "DamageEnergy": 100.0, "DamageThermal": 100.0}}}
```

## The `damage` folder

19 records. Seven are the `DamageMacro` proportions above. Twelve are `DamageResistanceMacro` records for personal armour (`lightarmor`, `mediumarmor`, `heavyarmor`, `superheavyarmor`, `undersuitarmor`, `combatflightsuitarmor`, the three `*utility` classes, `heavyarmor_ai_exclusive`, and the two defaults). Each holds a `damageResistance` (same struct as on a health pool) and an `impactForceResistance` float. They are referenced by `SCItemSuitArmorParams.damageResistance` (2,405 items) and are the subject of game-armor. No ship item references one: ship resistances are written inline on each item.

## Vehicle armour: `SCItemVehicleArmorParams`

225 `Armor` items, one per hull variant (`ARMR_<ship>`). The item has its own health pool as well.

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `damageMultiplier` | `DamageInfo` | 8 distinct sets. 0.75 / 0.6 / 1 / 1 / 1 / 1 on 140; 0.7 / 0.5 on 44; 0.6 / 0.4 on 19; 0.85 / 0.7 on 9; 0.8 / 0.65 on 8. Stun is 1.0 on all | Per-type multiplier on damage that gets past the armour (name) | yes: components `detail.damageMultiplier`, ships `armor.damageMultiplier` |
| `armorDeflection.deflectionValue` | `DamageInfo` | physical 0 – 550 (42 distinct), energy 0 – 418 (46 distinct); distortion, thermal, biochemical and stun are 0 on all 225 | Per-type deflection figure, in damage units of one hit. Whether it is a threshold or is subtracted is not stated | yes: `detail.deflection`, `armor.deflection` |
| `armorDeflection.healthCurve` | `BezierCurve` | empty (`points: []`) on all 225 | Would scale deflection with armour health (inference from name and placement). Unused: no curve is authored | no |
| `armorPenetrationResistance.basePenetrationReduction` | float | 1.0 on all 225 | Constant | no |
| `armorPenetrationResistance.penetrationAbsorptionForType` | `DamageInfo` | 1 / 1 / 0 / 1 / 1 / 1 on all 225 | Constant. Distortion alone is 0: inference, armour takes nothing away from distortion that penetrates | yes: `detail.penetrationAbsorption` |
| `signalInfrared`, `signalElectromagnetic`, `signalCrossSection` | float | 0.12 – 1.5, 0.3 – 3.0, 0.55 – 1.5 | Multipliers on the ship's signatures | yes: `stats`, `armor.signals` |
| own `SHealthComponentParams.Health` | float | 0 (`armr_template`), then 360 – 220,320; median 3,900 | The armour's own pool | yes: `armor.health` |
| own `DamageResistances` | | physical 0.68 – 1.0, energy 0.96 – 1.43 | Multipliers on damage taken by the armour pool itself (inference: a second set, distinct from `damageMultiplier`) | components `durability.resistances`; [game-ships](../datasets/game-ships.md) `armor.poolResistances` |

The armour item therefore carries two per-type multiplier sets. On `ARMR_AEGS_Gladius`: `damageMultiplier` 0.75 physical / 0.6 energy, and health-pool resistances 0.81 physical / 1.21 energy. The repo's `deflect` command uses only the first.

On the vehicle, `VehicleComponentParams.vehicleArmourModifiers[]` holds two `SVehicleArmourModifier` entries on all 1,064 spaceships, identical everywhere: `modifier` 0.0 for `Shield`, `Radar`, `PowerPlant`, `Cooler`, `LifeSupportGenerator`, and 0.2 for `Turret`, `MainThruster`, `ManneuverThruster`, `UtilityTurret`, `WeaponGun`, `WeaponMining`, `WeaponDefensive`. Ground vehicles have none. What the number scales is not established. Inference from the grouping: a per-item-type share of the hull armour's effect, with external items given 0.2 and internal components 0.

Example, `entities/scitem/ships/armor/armr_aegs_gladius.json` (LIVE):

```json
{"_Type_": "SCItemVehicleArmorParams", "signalInfrared": 1.13, "signalElectromagnetic": 1.13, "signalCrossSection": 1.13,
 "damageMultiplier": {"DamagePhysical": 0.75, "DamageEnergy": 0.6, "DamageDistortion": 1.0, "DamageThermal": 1.0, "DamageBiochemical": 1.0, "DamageStun": 1.0},
 "armorPenetrationResistance": {"basePenetrationReduction": 1.0,
   "penetrationAbsorptionForType": {"DamagePhysical": 1.0, "DamageEnergy": 1.0, "DamageDistortion": 0.0, "DamageThermal": 1.0, "DamageBiochemical": 1.0, "DamageStun": 1.0}},
 "armorDeflection": {"deflectionValue": {"DamagePhysical": 11.0, "DamageEnergy": 9.0},
   "healthCurve": {"_Type_": "BezierCurve", "points": [], "useLUT": false}}}
```

## Hull and vehicle-level settings

Hull part health is not in DataCore (it is in a dataset [since 2026-11-30](../changelog.md#2026-11-30): [game-ships](../datasets/game-ships.md) `hull.health`, `hull.vitalHealthMin` and `hullDefinitions`, read from the vehicle XML). `VehicleComponentParams.vehicleDefinition` names the XML (`scripts/entities/vehicles/implementations/xml/aegs_gladius.xml`) that holds the part tree and its damage values. The vehicle entity's own `SHealthComponentParams.Health` is a placeholder (1.0), its `SerializedDamageMapPath` is empty, and only four `entities/scitem/ships/shippart/` records exist (ARGO MPUV pod, body and legs, health 240 – 2,500). What DataCore holds for the hull is this, all on `VehicleComponentParams`:

| Field | LIVE values (1,111) | Meaning | In a dataset? |
|---|---|---|---|
| `vehicleHullDamageNormalizationValue` | 800 – 5,000,000; median 4,500 | A per-hull scale. Not a health value by name. What it normalises is not established | yes: game-ships `hull.damageNormalization` |
| `componentPenetrationDamageMultiplier` | 0.3 (36), 0.4 (375), 0.5 (235), 0.6 (154), 0.7 (52), 0.8 (98), 0.9 (13), 1.0 (148) | Multiplier on penetrating damage that reaches a component (name). Small ships are low, capitals are 1.0: Gladius 0.4, Polaris 0.8, Idris 1.0 | yes: game-ships `damageModel.componentPenetrationDamageMultiplier` |
| `fusePenetrationDamageMultiplier` | 0.7 (637), 0.0 (404), 1.0 (23), 2.727273 (40, all ground vehicles) | Same, for fuses | yes: `damageModel.fusePenetrationDamageMultiplier` |
| `criticalPartExplosionChance` | 1.0 (613), 0.0 (498) | Chance that a critical part's death explodes (name) | yes: `damageModel.criticalPartExplosionChance` |
| `typesToHitWithExplosions` | 11 item types on 1,029 spaceships, 12 (adds `Misc`) on 35, empty on ground vehicles | Item types an explosion is allowed to damage (name): `WeaponGun`, `WeaponMining`, `Turret`, `TurretBase`, `UtilityTurret`, `MainThruster`, `ManneuverThruster`, `MissileLauncher`, `Missile`, `Door`, `Elevator`. Internal components are not in the list | yes: `damageModel.typesToHitWithExplosions` |
| `vehicleArmourModifiers` | see armour | | yes: `damageModel.armourModifiers` |
| `aiEngineeringOptions` | `penetrationCanDamagePowerPlants` true 1,006; `powerPlantsCanExplodeOnDeath` true 565; `explosionCountdown` true 1,066; `canExplodeFromHullDamage` true 551 | Switches under an AI heading. Whether they apply to player-flown ships is not established | yes: `damageModel.aiEngineeringOptions` |
| `aiDamageModifiers` | → `vehicleaidamagemodifier_one` on 1,092, `_default` on 8, `_vncl` on 4 | Six per-type multipliers. `_one` and `_default` are all 1.0; `_vncl` is 1 / 0.8 / 1.2 / 1 / 1 / 1. Three more records exist that no vehicle references (`_pve` energy 1.4, `_pve_ac_mm` energy 2.0, `_pve_default` 0.5 / 2.0 / 0.5) | no |
| `emergencyStatusDamageThreshold` | 0.25 (727), 0.1 (274), 0.02 – 0.4 otherwise | Damage ratio at which the ship reports an emergency (name) | no |
| `allowSoftDestruction` | true 1,049 | | no |
| `shieldSDFParams.isoOverride` | 0 – 5.0 | Shield surface offset from the hull. Geometry | no |

The `aiDamageModifiers` and `typesToHitWithExplosions` counts are over the 1,104 records in the two vehicle folders; the other rows are over all 1,111 `VehicleComponentParams`.

[Game-mode records](item-resource-network.md#game-mode-switches-resourcenetworkparams) add four switches in `ResourceNetworkParams` (24 records): `enableExperimentalArmorPenetration` true on all, `shipPassDestroyedPartDamageToComponent` false on all, `shipPassDestroyedPartDamageToChild` true on all, `shipDestructionBufferMultiplier` 10.0 on all, and `shipDestructionHealthThreshold` 0.5 on all. `SSCDamageHandling.damageDisabled` and `bulletsInstaKillActors` are false in all 22.

`IFCSParams.damageHandling` and `partDamageParams` (277) describe how lost parts change flight (thrust thresholds, lift and drag curves); the coefficients are constant (20, 20, 2000, 2000) and they do not affect health.

## Ammo penetration and falloff

All under `AmmoParams.projectileParams` (`BulletProjectileParams` on 239, `TachyonProjectileParams` on 4, countermeasures on 6). The impact damage is `projectileParams.damage`; `hitType` is `bullet` on all.

| Field | LIVE values | Meaning | In a dataset? |
|---|---|---|---|
| `penetrationParams.basePenetrationDistance` | vehicle ammo 0 – 66.69 (zero on 14 of 173); FPS ammo 0 on 69 of 70 | Depth the round penetrates, in metres by the size of the values (inference). Largest: `klwe_massdriver_s10_ammo` 66.69, `behr_massdriver_s12_ammo` 51.48, S7 – S8 ballistic cannons 17.3 – 17.9 | yes: [game-ammo](../datasets/game-ammo.md) `penetration` |
| `penetrationParams.nearRadius`, `farRadius` | vehicle ammo: equal to each other on every record, and about 0.05 × the distance on 75 (0.04 – 0.08 on most others). FPS ammo: 0.5 / 5.0 on 69 | Radius of the penetration volume at its start and end (inference from names). Ship rounds describe a cylinder | yes: `penetrationRadius` |
| `pierceabilityParams.maxPenetrationThickness` | vehicle ammo 0.5 on all 169; FPS 0.2 – 0.5, 5000 on 5 | Thickest surface the round passes through | yes: `pierce.maxThickness` |
| `pierceabilityParams.damageFalloffLevel1..3` | vehicle ammo 0 on all; FPS non-zero on 14 – 25 | Damage lost per pierce level. FPS only in practice | yes: `pierce.level1..3` |
| `damageDropParams` (`damageDropMinDistance`, `damageDropPerMeter`, `damageDropMinDamage`, each a `DamageInfo`) | present on 59, all FPS; active on 36 | Range falloff. No vehicle ammo record has the struct | yes: `falloff` |
| `impulseFalloffParams` (`minDistance`, `dropFalloff`, `maxFalloff`) | 67, all FPS | Falloff of the push a hit gives, not of damage | no |
| `detonationParams` | 30 | `armTime` and `destructDelay` 0 on all; `safeDistance` non-zero on 2; `explodeOnImpact` true 27, `explodeOnFinalImpact` true 7, `explodeOnExpire` true 28, `explodeOnTargetRange` true 1; `explosionParams` | yes: game-ammo `explosion`; `damage` is unchanged, so the impact / explosion mix-up game-ammo documents is still open |
| `impactRadius`, `minImpactRadius` | 7.0 / 3.0 on one record, else 0 | | no |
| `keepAliveOnZeroDamage` | true on 16 | | no |
| `ignitionChanceOverride` | −1 on all 239 | Constant; the fire system's per-ammo override is unused | no |
| Tachyon `fullDamageRange`, `zeroDamageRange` | 0 – 4,000 and 5,000 – 19,500 on 4 beam ammo records | Linear falloff between the two ranges (inference from names) | yes: game-ammo `beamFalloff` |

Penetration distance has no fixed ratio to damage: per record, distance ÷ (physical + energy damage) spans 0.00003 – 0.044 for energy rounds and 0.0003 – 0.56 for physical rounds. It is authored per weapon.

The armour side of penetration is the constant pair above (`basePenetrationReduction` 1.0, absorption 1 for every type but distortion), and the vehicle side is `componentPenetrationDamageMultiplier` and `fusePenetrationDamageMultiplier`. Nothing in DataCore gives hull thickness per ship; `SSalvageRepairMaterialParams.hullThicknessMeters` is a single salvage setting.

## Shields

### Generator: `SCItemShieldGeneratorParams`

| Field | LIVE values (73) | Meaning | In a dataset? |
|---|---|---|---|
| `MaxShieldHealth` | 720 – 3,168,000 | Shield pool | yes |
| `MaxShieldRegen` | 228 – 232,320 per second | Regeneration rate | yes |
| `DamagedRegenDelay` | 2.92 – 9.34 s | Delay before regen after a hit (name) | yes |
| `DownedRegenDelay` | 5.83 – 18.7 s | Delay after the shield is fully down (name) | yes |
| `DecayRatio` | 0.25 on all | Constant. Meaning not established | yes |
| `ReservePoolInitialHealthRatio` | 1.0 on all | Constant | yes |
| `ReservePoolMaxHealthRatio`, `ReservePoolRegenRateRatio` | 1.0 on all | A reserve pool as large as the shield, regenerating at the same rate (inference: ratios of the main figures) | yes |
| `ReservePoolDrainRateRatio` | 2.5 on all | Constant | yes |
| `ElectricalChargeDamageResistance` | 0 on all | Constant | yes |
| `ShieldAbsorption[6]` (`Min`, `Max`) | physical 0 – 0.45; the other five 1 – 1; identical on all 73 | Share of a hit the shield takes. Physical is absorbed at most 45%, so at least 55% passes to the hull; every other type is fully absorbed while the shield is up | yes: `detail.absorption` |
| `ShieldResistance[6]` (`Min`, `Max`) | physical 0 – 0.25; distortion 0.75 – 0.95; the other four 0 – 0; identical on all 73 | Reduction of the absorbed part before it is taken from the shield pool (inference: named resistance, applied to what the shield absorbed) | yes: `detail.resistance` |
| `stunParams` | `minAlphaDamageRatio` 0.005, `maxAlphaDamageRatio` 0.15, `minStunTime` 0, `maxStunTime` 12 on all | A single hit worth 0.5% – 15% of the pool stuns regen for 0 – 12 s (inference: the two ranges map onto each other) | yes, all four |

What moves a value between `Min` and `Max` is not established. `SCItemShieldEmitterParams.usePowerForAbsorptionCalculations` is false on all 146, which rules out power as the driver today. No field named "hardening" exists in either channel.

`SLegacyShieldGeneratorMisfireParams` (four per generator) gives [misfire levels](item-resource-network.md#misfires-entitycomponentmisfireparams): `regenReductionRatio` 0 / 0.3 / 0.6 / 0.9 and `healthReductionRatio` 0 / 0.3 / 0.6 / 0.6.

### Emitter: `SCItemShieldEmitterParams`

On the ship's `ShieldController` item, not on the generator. `FaceType` is `Bubble` on 108 and `Quadrant` on 38: the number of faces the pool is split across. `MaxReallocation` 1.0, `ReconfigurationCooldown` 2.5 and `MaxElectricalChargeDamageRate` 100 are constant. [game-ships](../datasets/game-ships.md) carries it as `vehicles[].shieldEmitter`, joined through the first `ShieldController` in the stock loadout.

Hazards can skip shields: `HazardComponentParams.ignoreShields` is true on all 39 LIVE hazard volumes.

## Distortion: `SDistortionParams`

A second pool beside health on 1,287 items. Distortion damage fills it; it does not remove health (inference from the separate pool and from the EMP item, `SCItemEMPParams.distortionDamage` 1,000 – 3,300, which deals nothing else).

| Field | LIVE values | Meaning | In a dataset? |
|---|---|---|---|
| `Maximum` | 10 – 500,000 | Pool size. 500,000 on turrets, guns, mining and salvage heads, tractor beams, EMPs: effectively immune | yes: `distortionMax`, `distortion.max` |
| `DecayRate` | 0 – 500,000 per second | Drain rate. `Maximum` ÷ `DecayRate` is 15 s on power plants, coolers, shields, quantum drives, life support; 25 s on missiles and bombs; 5 s on jump drives; 1 s on the 500,000 group | yes |
| `DecayDelay` | 0 on 783; components 1.5, 3.0, 4.5 or 6.0 s by size | Wait before the pool starts draining | yes |
| `WarningRatio` | 0.75 on all | Constant | yes |
| `RecoveryRatio` | 0 on 1,188; 0.7 on 98 (missiles, bombs, jump drives, gravity generators) | Fill ratio the pool must fall back to before the item works again (inference) | yes |
| `PowerRatioAtMaxDistortion` | 0 on all | Constant: a full pool means no power | no |
| `PowerChangeOnlyAtMaxDistortion` | true on 161: all 89 power plants, 67 missiles, 3 bombs | The item is unaffected until the pool is full; elsewhere power falls as it fills (inference from the name pair) | yes: `distortion.powerOnlyAtMax` |

For main components `Maximum` is about 8.5 × `Health` (median, power plants, coolers, shields, quantum drives).

## Explosions: `ExplosionParams`

656 LIVE. By location: 527 `DeathExplosionParams`, 74 item `explosionParams` (67 missiles, 3 bombs, 2 space mines, 2 others), 30 ammo `detonationParams.explosionParams`, 13 triggerable devices, 7 mining, 3 commodity damage configs, 1 `SExplosionComponentParams`, 1 `SGlobalElectronParams`.

| Field | LIVE values | Meaning | In a dataset? |
|---|---|---|---|
| `damage` | `DamageInfo` on 652, `DamageParams` on 4 | Damage at full strength | [game-fire](../datasets/game-fire.md) (`deathExplosion`, `hitExplosion`), [game-weapons](../datasets/game-weapons.md) missiles |
| `minRadius`, `maxRadius` | 0 – 250 | Full damage inside `minRadius`, none beyond `maxRadius` (inference from the pair; the falloff shape is not stated). Only `bomb_s10_fski_colossus` reaches 250 | game-fire |
| `minPhysRadius`, `maxPhysRadius` | 0 – 250 | The same pair for the physical push | game-fire |
| `pressure` | 0 – 273,280 | Impulse strength. 200 on power plants, 1,000 – 20,000 on fuel pods | game-fire; [game-commodities](../datasets/game-commodities.md) reads the commodity one |
| `hitType` | `explosion` on 655, `hazard` on 1 (`carryable_tbo_fl_1scu_commodity_processedgoods_procyoncanister_time`) | Hit class | game-fire |
| `friendlyFire` | `None` 634, `Self` 14, `Team` 8 | Who is exempt (inference). `Self` on ship and ground turrets and destructible tanks, `Team` on refuel nozzles and commodity configs | game-fire |
| `holeSize` | 0 on 649; 100 on 6 destructible tanks; 1.0 on one ammo record | Hole cut in geometry | no |
| `terrainHoleSize` | 3.0 on 612 | Terrain deformation | no |
| `angle`, `angleVertical` | 100 / 180 on 2 proximity mines, else 0 | Directional cone | no |
| `shockwaveParams` | 30 non-null | `detonationSpeed` 500 or 2,500, `duration` ~1 s, `resistance` | no |
| `explosionZone` | `AdamHosted` on all | Constant | no |
| `flashbangParams`, `fragmentParams`, `radarContactType` | null on all | Unused | no |
| `soundRadius`, `effect*`, `sound*`, `maxblurdist`, `particleStrength`, `customMaterialEffect` | | Audio and VFX | no |

### Which items have a death explosion

527 pools carry one (565 PTU). 181 of them have all six damage values at zero (192 PTU): the explosion is an effect only.

| Item | With explosion | Damage types (LIVE) | Size |
|---|---|---|---|
| `PowerPlant` | all 89 | energy + thermal on all | total 140 – 200; radius 0.5 – 3 / 1 – 5; pressure 200 |
| `Missile` | all 67 | physical + thermal on 61; physical + energy + thermal on 2; zero on 4 | total up to 750,125; radius 1.25 – 12 / 1.88 – 15.75 |
| `Bomb` | all 3 | physical + energy + thermal | total 27,037 – 568,422; radius 40 – 250 |
| `ExternalFuelTank` | all 31 | physical 500 | radius 2.5 / 25; pressure 1,000 – 20,000 |
| `FuelTank` | 2 (`MISC_FuelRefinery_*`) | physical 500 | same |
| `TurretBase` | 41 | physical on 12; zero on 29 | |
| `Turret` | 12 | physical + energy on 5; physical on 2; zero on 5 | total up to 200 |
| `Container` | 9 | physical | |
| Thrusters | 13 | zero on all | effect only |
| `WeaponGun` | 2 | zero | effect only, with a delay |
| `ToolArm`, `DockingCollar` | 3, 1 | physical | |
| Everything else, nearly all off-ship | 254 | carryables: physical, stun, distortion mixes; ground turrets and FPS devices: physical; destructible tanks: physical + thermal | |

No cooler, shield generator, quantum drive, jump drive, radar or life support item has a death explosion. A missile's death explosion differs from its hit explosion: the hit (`SCItemMissileParams.explosionParams`) is physical on 62 and physical + energy on 5, never thermal.

### Explosions and fire

The fire rules give thermal damage that arrives by explosion a 0.25 ignition multiplier (`roomsystem/firehazard/firehazardglobalparams.json`, `ignition.explosionChanceMultiplier` = 0, 0, 0, 0.25, 0, 0; `projectileChanceMultiplier`, `collisionChanceMultiplier` and `fallbackChanceMultiplier` are all zero). So the thermal part of a death explosion is the damage-side input to fire: every power plant and 63 of 67 missiles have one. Power plants also carry the [misfire](item-resource-network.md#the-chain-per-item-type) `SHostExplosionEffect` (`explosionChance` 0.05, `explosionCountdown` 20 – 854 s, `healthCancelRatio` 0.2), which leads to that same death explosion. Both are covered in [fire](fire.md); nothing here repeats it.

## Initial damage

`SInitialDamage` describes damage dealt to an entity when it spawns: `Damage.HealthFraction` (0.1 – 0.9) with a `damageMacro`, `MinHitCount` / `MaxHitCount` (1 – 5), hit radius fractions, `MaxDamageRatio` (0.5 – 0.9), `HitDamageVariationFactor`, `BoundingBoxScale`, and damage-map scale and noise. `RandomSeed` is −1 on all 16. Ten sit inline on health pools (salvage debris, race checkpoints). Six are presets in `initialdamageoverrides/`, referenced from ship spawn descriptions (`SpawnDescription_Ship.initialDamageSettings`, null on 7,054 of 7,313): `salvagecontractor_lightdamage` 238 times, `salvagecontractor_highdamage` 7, `salvagecontractor_lightdamagecoverup` 6, `defendship_halfdamage` 6, `capitalship_highdamage` 2. `restorationcontractor_highdamage` is not referenced through that field. All six use `damagemacro.highexplosivedamage`. Not in a dataset; relevant to salvage and mission tools, not to combat.

## Global records

`sglobalhitbehaviorparams/sglobalhitbehaviorparams.json` holds `damagePerTickUpperLimit` 0.0 and `timeUpperLimit` 0.0 in both channels. Both zero: no global cap on damage per tick is set (inference: zero means off, as with the other caps).

## How the pieces chain

No record states an order of operations. The table gives the order the field names and value patterns imply, for a projectile hitting a shielded ship.

| Step | What happens | Source |
|---|---|---|
| 1. Damage at range | Ship projectiles deal `projectileParams.damage` at any range: no vehicle ammo has `damageDropParams`. Beams and tachyon rounds fall off between `fullDamageRange` and `zeroDamageRange` | Stated (absence of the struct); beam falloff shape is inference |
| 2. Attacker scaling | AI-flown ships multiply by their `aiDamageModifiers` per type. Whether this is damage dealt or received is not established; it is 1.0 for all but four Vanduul records | Inference |
| 3. Shield absorption | While a face has health, the shield takes `ShieldAbsorption` of each type: all of energy, distortion, thermal, biochemical, stun; 0 – 45% of physical. The rest continues to the hull | Values stated; that absorption is the first step, and which of `Min` / `Max` applies, are inference |
| 4. Shield resistance | The absorbed part is reduced by `ShieldResistance` (physical 0 – 25%, distortion 75 – 95%) before leaving `MaxShieldHealth`. A large single hit stuns regen (`stunParams`); regen resumes after `DamagedRegenDelay` or `DownedRegenDelay` | Inference for the order; values stated |
| 5. Armour deflection | The part that reaches the hull is compared, per type, with the armour's `deflectionValue` (physical and energy only). The repo's `deflect` treats a hit at or below the value as fully deflected and a hit above it as passing whole | Inference. The records give a number per type and nothing about threshold versus subtraction, per hit versus per second, or the effect of armour health (the `healthCurve` is empty) |
| 6. Armour multiplier | Damage that is not deflected is scaled by the armour `damageMultiplier` per type | Inference from the name; this is what `deflect` and `engage` do |
| 7. Armour pool | The armour item has its own `Health` and its own resistance multipliers, and does not push damage to its parent when dead. How damage is split between armour pool and hull part is not established | Inference |
| 8. Penetration | With `enableExperimentalArmorPenetration` on in every game mode, the round continues `basePenetrationDistance` into the ship inside a `nearRadius` / `farRadius` volume. Items inside it take the damage scaled by the ship's `componentPenetrationDamageMultiplier` (fuses: `fusePenetrationDamageMultiplier`), and armour removes `penetrationAbsorptionForType` × `basePenetrationReduction` | Inference from names. The geometry test and what "absorption 1.0" removes are not in the records |
| 9. Item resistance | The item that is hit multiplies each type by its own `DamageResistances.<Type>Resistance.Multiplier` | Stated as a multiplier by name; the position in the order is inference |
| 10. Threshold and cap | `Threshold`, entry `DamageCap`, `DamageCapLimit` and pool `DamageCap` would apply here. They are zero on every ship item except the eight Javelin turrets | Stated values; effect not established |
| 11. Health removed | The sum over types leaves `Health`. Distortion fills `SDistortionParams` instead | Inference for distortion |
| 12. Death | At ratio 0.01 most items enter `Destroyed`. `DeathExplosionParams` fires after `ExplosionDelayTime`, damaging only the item types in the ship's `typesToHitWithExplosions`. With `PushDamageUpPartsHeirarchyWhenDead`, later hits go to the parent | State ranges stated; the rest inference |

Hull part health and the hull's own damage multipliers are in the vehicle XML, so steps 5 – 7 cannot be closed from DataCore alone.

## LIVE vs PTU

- **Shields, all 73 generators.** `ShieldAbsorption` physical max 0.45 → 0.8. `ShieldResistance` physical 0 – 0.25 → 0.4 – 0.5, energy 0 – 0 → 0.35 – 0.45; distortion unchanged. `MaxShieldHealth` 720 – 3,168,000 → 842 – 19,008,000 (× 0.96 on 23, × 1.17 on 26, × 1.2 on 15, × 1.7 – 6 on 9). `MaxShieldRegen` × 1.3 on 49, × 0.33 on 15, × 0.45 – 1.25 on the other 9. `DownedRegenDelay` × 1.4 and `DamagedRegenDelay` × 1.5 on all.
- **Armour deflection.** 220 of 225 change: physical × 1.6 – 1.7, energy × 1.8 – 1.9. Gladius 11 / 9 → 18 / 16; Idris-M 554 / 485 → 909 / 873.
- **Armour health.** 224 of 225 change: × 0.92 on 116, × 1.21 on 46, × 2.3 on 32, × 4.0 on 16, × 11.5 on 5 (Reclaimer, 890 Jump, Perseus, Polaris, Mauler), × 34.5 on 7 (Idris, Javelin, Bengal: `ARMR_RSI_Bengal` 220,320 → 7,601,040).
- **Armour multipliers.** Two change: `ARMR_ORIG_m80` 0.75 / 0.6 → 1.2 / 0.65, `ARMR_RSI_Galaxy` 0.7 / 0.5 → 0.75 / 0.6.
- **Turret health.** × 3.9 on 138 `Turret`, 130 `TurretBase`, 8 `UtilityTurret` (range 500 – 1,000,000 → 1,950 – 3,900,000).
- **Ship destruction.** `ResourceNetworkParams.shipDestructionHealthThreshold` 0.5 → 1.22 in 23 of 24 game modes.
- **Ground vehicles.** `fusePenetrationDamageMultiplier` 2.727273 → 0.3 on 38; `typesToHitWithExplosions` goes from empty to 13 types (adds `GroundVehicleMissileLauncher`, `AttachedPart`). `aiEngineeringOptions` changes on 56 vehicles.
- **Explosion radius 250 → 2,000.** Two new ammo records, both under `ammoparams/fps/`: `vlk_apex_ammo_special_emp.json` (`minRadius` 1,000, `maxRadius` 2,000, same for the physical radii, `soundRadius` 4,000, damage 125 physical + 5,000,000 distortion) and `vlk_apex_ammo_special_airburst.json` (500 / 1,000, 1,000 energy). No existing record's radius grows; the LIVE maximum, `bomb_s10_fski_colossus` at 250, is unchanged.
- **Other explosions.** 71 new `ExplosionParams` (26 on new missiles, 14 on new `gpi_destructible_*` props), 11 removed (seven destructible server racks, a generator, two fuel storage tanks, one Ballista turret). Seven gas and radiation canisters shrink: damage 110 → 20, radius 2 / 7 → 2.5 / 5, pressure 200 → 500. `destructDelay` becomes 1.0 on 3 ammo records; one gains `impactRadius` 100.
- **Resistance entries.** Six new `Threshold` 0.01 values on one destructible fuel tank. `DamageCap` and `DamageCapLimit` unchanged.
- **Personal armour macros.** `impactForceResistance` changes on six (`heavyarmor` 0.65 → 0.4, `lightarmor` 0.9 → 0.8, `mediumarmor` 0.6925 → 0.6); the utility classes take their base class's multipliers.
- **Unchanged.** Item resistance multipliers on ship components, every `SDistortionParams` value, `vehicleHullDamageNormalizationValue` on all 1,087 shared vehicles, `componentPenetrationDamageMultiplier` apart from new records, ammo penetration and pierce values, `SGlobalHitBehaviorParams`.

## Dataset gaps

Ranked by use to [MCsim](../consumers/mcsim.md) and to the `deflect` / `engage` commands.

1. `VehicleComponentParams.componentPenetrationDamageMultiplier`, `fusePenetrationDamageMultiplier`, `criticalPartExplosionChance`, `typesToHitWithExplosions`, `vehicleArmourModifiers`, `aiEngineeringOptions` → [game-ships](../datasets/game-ships.md) `damageModel{}`. Copy. [MCsim](../consumers/mcsim.md): these are the per-ship terms between a hull hit and component damage, and the list of item types an internal explosion can reach. Already listed as derivable in game-ships; nothing reads them. **Built**: game-ships `vehicles[].damageModel` (`componentPenetrationDamageMultiplier`, `fusePenetrationDamageMultiplier`, `criticalPartExplosionChance`, `typesToHitWithExplosions`, `armourModifiers`, `aiEngineeringOptions`).
2. `SCItemShieldGeneratorParams.stunParams.minAlphaDamageRatio`, `maxAlphaDamageRatio`, `minStunTime` and `ReservePoolInitialHealthRatio` → [game-ship-components](../datasets/game-ship-components.md) shield `stats`. Copy. MCsim shield regen: only `maxStunTime` is published, which is half of the mapping. **Built**: game-ship-components `shields[].stats.minAlphaDamageRatio`, `maxAlphaDamageRatio`, `minStunTime`, `ReservePoolInitialHealthRatio`.
3. `SCItemShieldEmitterParams.FaceType` (and the three constants) from the ship's `ShieldController` → game-ships `loadout.shieldFaces` or `capabilities`. Join (vehicle default loadout → controller item). MCsim: whether the pool is one bubble or four quadrants changes time-to-drop by a factor of the face count. **Built**: game-ships `vehicles[].shieldEmitter` (`item`, `faceType`, `maxReallocation`, `reconfigurationCooldown`, `maxElectricalChargeDamageRate`), joined through the first `ShieldController` in the stock loadout; LIVE `Bubble` 777, `Quadrant` 286.
4. `ExplosionParams.minPhysRadius`, `maxPhysRadius`, `pressure`, `friendlyFire`, `hitType` and the owner's `ExplosionDelayTime` → [game-fire](../datasets/game-fire.md) `deathExplosion` / `hitExplosion`. Copy. MCsim fire and chain-explosion timing; `ExplosionDelayTime` 587 s on the Mauler plant is not visible today. **Built**: `game-fire` explosion `minPhysRadius`, `maxPhysRadius`, `pressure`, `friendlyFire`, `hitType` on `deathExplosion` and `hitExplosion`, and `deathExplosion.delay` / `.randomDelay` from the owner.
5. `projectileParams.detonationParams` (`explodeOnImpact`, `explodeOnExpire`, `safeDistance`, `explosionParams.damage`, radii) → [game-ammo](../datasets/game-ammo.md) `explosion{}`, with `projectileParams.damage` kept as `damage`. Copy. Fixes the impact / explosion mix-up game-ammo documents, which feeds `deflect` and `engage` through game-weapons. **Built**: game-ammo `ammo[].explosion` (trigger flags, non-zero `armTime` / `safeDistance` / `destructDelay`, `damage`, `damageTotal`, radii, `pressure`); `damage` is left unchanged, so the impact / explosion mix-up itself is still open.
6. `SDistortionParams.PowerChangeOnlyAtMaxDistortion` → game-ship-components `distortion.powerOnlyAtMax`. Copy. MCsim: separates items that degrade as distortion builds from the 161 that work until the pool is full. **Built**: game-ship-components `distortion.powerOnlyAtMax`.
7. `DamageResistances.*.Threshold`, entry `DamageCap`, pool `DamageCap` → game-ship-components `durability.thresholds`, emitted only when non-zero. Copy. Eight Javelin turrets today; keeps the dataset honest if CIG starts using them, at no cost. **Built**: game-ship-components `durability.thresholds`, `durability.damageCaps`, `durability.damageCapLimits`, `durability.damageCap`. Empty on both channels: the Javelin turrets are in no component category.
8. Armour item `DamageResistances` multipliers → game-ships `armor.poolResistances`. Join (already in game-ship-components `durability.resistances`). `deflect` shows one multiplier set; the armour pool has a second. **Built**: game-ships `vehicles[].armor.poolResistances`.
9. `vehiclecombat/aidamagemodifiers/*` resolved per vehicle → game-ships `aiDamageModifiers` (emit only when not all 1). Join. MCsim PvE scenarios; four Vanduul records differ.
10. `ResourceNetworkParams.shipDestructionHealthThreshold`, `shipDestructionBufferMultiplier`, `enableExperimentalArmorPenetration`, `shipPassDestroyedPartDamageTo*` → a `rules` block in game-ships or game-fire. Copy. One number changes on PTU (0.5 → 1.22) and it governs when a ship counts as destroyed. **Built**: game-ships top-level `rules.gameModes.<GameMode>` with `shipDestructionHealthThreshold`, `shipDestructionBufferMultiplier`, `enableExperimentalArmorPenetration`, `shipPassDestroyedPartDamageToComponent`, `shipPassDestroyedPartDamageToChild` (why game-ships: see [game-ships](../datasets/game-ships.md)).
11. Health flags `PushDamageUpPartsHeirarchyWhenDead`, `DetachFromItemPortOnDeath`, `IsRepairable`, `IsSalvagable` → game-ship-components `durability`, minority value only. Copy. MCsim overkill routing; salvage tools. **Built**: game-ship-components `durability.pushDamageToParentWhenDead` (false only), `detachFromPortOnDeath` (true only), `repairable` and `salvageable` (false only).
12. Tachyon `fullDamageRange` / `zeroDamageRange` → game-ammo `beamFalloff`. Copy. `engage` models no falloff for ship weapons; four beam records have one. **Built**: game-ammo `ammo[].beamFalloff` (`fullDamageRange`, `zeroDamageRange`).
13. Time to kill a component through armour and shield → derived in `engage`. Estimate. Needs the order of operations, which the records do not give; label every output as an estimate.

## Open questions

- The order of shield absorption, armour deflection, armour multiplier and item resistance. No record states it.
- Whether `deflectionValue` is a per-hit threshold (as `deflect` assumes), a flat subtraction, or something applied to damage per second.
- What moves shield `Absorption` and `Resistance` between `Min` and `Max`. Not power today (`usePowerForAbsorptionCalculations` false everywhere). Shield face health and allocated pips are candidates; nothing in the records picks one.
- What `vehicleHullDamageNormalizationValue` normalises, and how it relates to the hull part health in the vehicle XML.
- What `SVehicleArmourModifier.modifier` (0.0 and 0.2) scales.
- Whether `aiEngineeringOptions` and `aiDamageModifiers` apply only to AI-flown ships.
- The meaning of `Threshold` 1.0 on the Javelin turrets, and whether entry `DamageCap` is per hit or per second (set only on one personal-armour macro).
- How damage is divided between the armour item's pool and the hull part behind it, and what happens when the armour pool reaches zero (its `healthCurve` is empty and it does not push damage upward).
- The falloff shape between an explosion's `minRadius` and `maxRadius`.
- What `DecayRatio` 0.25 and the shield reserve pool do in play; all four reserve fields are constant across generators.
- Whether the PTU shield and armour values are a finished rebalance or mid-change: resistance and absorption moved on every generator at once while component resistances did not move at all.

## Consumer models: MCsim time to kill

MCsim's TTK page builds a damage model on these records and checked it in [ttk-how-its-counted](https://github.com/voidput/MCsim/blob/4cda5ad/docs/research/ttk-how-its-counted.md) (2026-11-30). That report grades every claim by evidence tier: 1 = game records (this vault), 2 = CIG patch notes, 3 = third-party calculators. Only tier 1 is record fact here; the rest is **MCsim's reading** and is listed so the open questions above have their best current lead and a test. Every record value it cites matches this note (shield ranges on 73 generators and 146 emitters, `healthCurve` empty on 225 armours, `enableDegradationArmorMitigationLoss` false on 24 game modes, `vehicleArmourModifiers` 0.2 / 0.0, `stunParams`).

| Open question above | MCsim's verdict | Evidence beyond the records | Its test |
|---|---|---|---|
| Deflection: threshold or subtraction | Threshold, supported | 4.7 "minimum damage threshold"; 4.9 "Deflected" hit marker | T8 |
| Deflection against the raw hit or what passes the shield; before or after multipliers | Unknown | none | T9, T10 |
| Armour pool vs hull split while armour has health | "Pool first" contradicted; the split is unknown | 4.9 "Hull Hit" marker for a shot that penetrated armour | T4 |
| What happens when the armour pool reaches zero | Destroyed armour no longer reduces hull damage | 4.10 "Vehicle Armor Update" | T6 |
| Does the deflection threshold fall as armour wears | Yes, form unknown (the empty `healthCurve` does not say) | 4.7 "lower health state will allow smaller bullets" | T5 |
| Damage to the armour pool | Uses the pool's own resistances, not `damageMultiplier`; whether both apply is open | 4.10 notes | T3 |
| What moves shield absorption and resistance between Min and Max | Shield health (and power for resistance), direction and shape unknown | tech-preview notes (tier 3 copy) | T13 |
| Shield resistance on the bleed-through | Unknown | none | T11 |
| `MaxShieldHealth` per ship or per face on `Quadrant` shields | Unknown | none | T1 |
| Shield regen with 3+ generators | At most 2 generators regenerate (49 of 262 LIVE ships affected) | 4.5 multi-shield notes | T2 |
| What `vehicleArmourModifiers` scales | A modifier of the deflection values for those item types; how applied is not stated | 4.7 notes | none |

Correction to the report: it says PTU game-mode switches could not be re-checked because its old PTU extract had no `gamemode` folder. This pipeline reads `gamemode` on both channels: [game-ships](../datasets/game-ships.md) `rules.gameModes` has 24 modes on PTU 5.0.202.46035, with `shipDestructionHealthThreshold` 1.22 on some of them (0.5 on all of LIVE).

The report's own data asks are already published: per-generator `MaxShieldRegen`, both delays and the stun ratios in [game-ship-components](../datasets/game-ship-components.md) `shields[].stats`; the regen power modifiers as `shields[].powerBands` (low 0.7, medium 0.85, high 1.0); generator count per ship from game-ships `loadout`; the weak-point modifiers as game-ships `damageModel.armourModifiers`. See [MCsim](../consumers/mcsim.md) for what it reads.

## Related

- [game-ship-components](../datasets/game-ship-components.md): item health, resistances, `durability`, shield and distortion stats
- [game-ships](../datasets/game-ships.md): `damageModel`, armour, `shieldEmitter`, hull health and `rules.gameModes`
- [game-ammo](../datasets/game-ammo.md): penetration, pierce, falloff and detonation fields
- [game-fire](../datasets/game-fire.md): `deathExplosion` and `hitExplosion` from `ExplosionParams`
- [fire](fire.md): thermal explosion damage as the one live ignition source
- [item-resource-network](item-resource-network.md): the misfire chain, power-plant explosion and wear
- [ordnance-sensors](ordnance-sensors.md): missile, bomb and mine warheads, and EMP distortion
- [consumer-datasets item 2](../plans/specs/consumer-datasets.md#2-game-fire-hit-detonation-for-explosives-mcsim): hit explosions for explosives in game-fire
- [backlog](../plans/next/backlog.md): `aiDamageModifiers` per vehicle (gap 9) still open
- [changelog 2026-11-27](../changelog.md#2026-11-27): damage model, shield faces and explosions published
