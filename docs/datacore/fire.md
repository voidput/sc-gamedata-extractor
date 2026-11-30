---
title: Fire in the game records
tags: [docs, datacore]
updated: 2026-11-30
---

# Fire in the game records

Everything the DataCore holds about fire: the global rules, which entities can start a fire, which can burn, where fire lives (rooms), what feeds it (oxygen), what it gives off (smoke, heat), what it does to people, and how it is put out. Written from the full record dump of LIVE 4.10.201.48085 and PTU 5.0.202.46035. The published dataset is [game-fire](../datasets/game-fire.md); the last section lists what that dataset still leaves in the records.

Two words are used strictly here. **Stated** means the record says it: a field with that name holds that value. **Inference** means the meaning is read from the field's name, its neighbours or the pattern of its values, and the evidence is given. The records carry numbers, not formulas: no record says how the engine combines them.

## Records

| What | Where (`libs/foundry/records/`) | Struct | LIVE | PTU |
|---|---|---|---|---|
| Global fire rules | `roomsystem/firehazard/firehazardglobalparams.json` | `FireHazardGlobalParams` | 1 | 1, byte-identical |
| Temperature and fire flag on an entity | any entity with physics: `SEntityPhysicsControllerParams.PhysType.temperature` | `EntityTemperature` holding `EntityFireHazard` | 20,455 | 21,338 |
| Fire starter on an item | `Components[]` of the item | `EntityComponentFireIgniter` | 494 | 507 |
| Ignite roll on a health state | the item's `SInteractionStateMachineParams` state `EnterEventDispatchers[]` | `FireHazardIgniteEvent` | 401 | 414 |
| Fire misfire | the item's `EntityComponentMisfireParams.misfires[]` | `SFireMisfireEffect` | 215 | 215 |
| Ship explosion countdown | same list, power plants | `SHostExplosionEffect` | 89 | 89 |
| Room that can burn | `entities/roomsystem/room*.json`, `carriageroom.json` | `EntityComponentFireArea` | 8 | 8 |
| Air in the room | `roomsystem/atmospherestatetemplates/`, `gascompositiontemplates/`, `gasparams/` | see [rooms-atmosphere](rooms-atmosphere.md) | | |
| Hand extinguisher | `entities/scitem/weapons/fps_weapons/kegr_fire_extinguisher_01.json` (+ `_igniter`) | `SWeaponActionFireExtinguisherParams` | 2 | 2 |
| Extinguisher helper entity | `entities/roomsystem/extinguisherhelper.json` | `EntityComponentExtinguisher` | 1 | 1 |
| Test entities | `entities/roomsystem/fireigniter.json`, `fireprototype_entity.json` | | 2 | 2 |
| Per-bullet ignition override | `ammoparams/**` `projectileParams` | `BulletProjectileParams.ignitionChanceOverride` | 239 | 246 |

Temperatures read as kelvin (inference: the default room is 294.15, which is 21 °C, and the room-state range for temperature tops out at 373.15, which is 100 °C). Distances read as metres (inference: they sit beside radii and ranges the game shows in metres). Chances on `FireHazardIgniteEvent` are percentages (20 and 100); chances elsewhere are fractions (0.05).

## The global rules: `FireHazardGlobalParams`

One record, the same on both builds. The six-element arrays are indexed by damage type in the order of `DamageInfo`'s fields: physical, energy, distortion, thermal, biochemical, stun (stated by `DamageInfo`'s field order `DamagePhysical … DamageStun`; that these arrays use the same order is inference, and it fits: only index 3, thermal, is non-zero anywhere).

### `update`

| Field | Value | Meaning | In [game-fire](../datasets/game-fire.md)? |
|---|---|---|---|
| `fixedFPS` | 1 | Inference: the fire simulation steps once a second. | yes, `rules.fixedFPS` |

### `ignition`: what can start a fire

| Field | Value | Meaning | In game-fire? |
|---|---|---|---|
| `globalIgnitionChanceMultiplier` | 1.0 | Inference: scales every ignition chance. | yes |
| `explosionChanceMultiplier[6]` | thermal 0.25, rest 0 | Chance multiplier for damage that arrives as an explosion, per damage type. | yes |
| `projectileChanceMultiplier[6]` | all 0 | Same, for projectile hits. | yes |
| `collisionChanceMultiplier[6]` | all 0 | Same, for collisions. | yes |
| `fallbackChanceMultiplier[6]` | all 0 | Same, for any other damage source (inference from "fallback"). | yes |
| `damageTypeIgnitionModifiers[6]` | thermal 1.0, rest 0 | Per damage type weight. Only thermal damage counts. | yes |
| `globalFlashIgnitionThresholdMultiplier` | 1.0 | Scales a "flash ignition" threshold. The threshold itself is not in any record; meaning not established beyond the name. There is a `voxelFlashIgnitionEffect` particle, so flash ignition is a distinct visual event. | yes |

What the values say (stated): with every projectile, collision and fallback multiplier at zero, **damage from a bullet, a beam or a crash has zero ignition chance on both builds**. Only the thermal part of an explosion carries a non-zero multiplier, 0.25. How the multiplier is applied to the damage (chance per hit, per point of thermal damage, capped or not) is not in the records.

One per-ammo override exists: `BulletProjectileParams.ignitionChanceOverride`. It is −1.0 on all 239 LIVE and all 246 PTU bullet records (inference: −1 means "no override, use the global multiplier"). No shipped ammo overrides it, including the thermal ammo of the test igniter gun (`ammoparams/fps/kegr_fe_igniter_thermal_01_ammo_thermal.json`, 18 thermal damage).

### `propagation`: how fire grows and spreads

| Field | Value | Meaning | In game-fire? |
|---|---|---|---|
| `fireMassThreshold` | 0.75 | Meaning not established. Inference from the name: a share of burnable mass at which a burning cell changes behaviour. | yes |
| `radiativeFactor` | 0.3 | Inference: share of heat output passed on by radiation. | yes |
| `minimumHeatIntensityOutput` | 5.0 | Inference: floor on the heat a burning cell gives off. | yes |
| `maximumRadiationRadius` | 4.0 | Radiant heat reaches at most this far. | yes |
| `maximumConvectionDistance` | 10.0 | Convected heat reaches at most this far. | yes |
| `standardConvectionTemperature` | 900.0 | Reference temperature for convection; 900 K if kelvin. | yes |
| `surfaceAreaBurnRateCurveVoxels` | 1.0 | Burn-rate curve exponent or scale for voxels (room surfaces). Meaning not established. | yes |
| `surfaceAreaBurnRateCurveEntities` | 1.0 | Same for burning entities. | yes |
| `oxygenPressureRange` | 0.1 – 0.15 | Oxygen window. See below. | yes |

The names "voxels" and "entities" (here and in `defaultEffects`: `voxelFireEffect`, `entityFireEffect`) state that fire has two carriers: voxels of a room's surfaces, and entities standing in the room.

**Oxygen window (inference, well supported).** The default room atmosphere (`roomsystem/atmospherestatetemplates/default.json`) is pressure 1.0, and the default composition (`gascompositiontemplates/atmosphericcompositiontemplate.earthatmosphere.json`) is nitrogen 7,809, oxygen 2,095, argon 93, carbon dioxide 4 parts, so oxygen is 2,095 / 10,001 = 0.2095 of the air and its partial pressure is 0.2095. `oxygenPressureRange` 0.1 – 0.15 sits below that on the same scale: fire is unaffected in normal air, weakens as oxygen partial pressure falls from 0.15 to 0.1, and cannot burn below 0.1. Whether the scaling between the two ends is linear is not stated. `extinguishing.oxygenReduction` 0.21 is the whole oxygen share of normal air, which fits an extinguisher that removes oxygen locally.

### `smoke`

| Field | Value | Meaning | In game-fire? |
|---|---|---|---|
| `defaultSmokeComposition` | `gascompositiontemplates/defaultsmoke.json` | Gases a fire adds: carbon dioxide 600, carbon monoxide 100, methane 25, hydrogen cyanide 3 parts (of 728). | yes, `rules.smoke.gases` |
| `dynamicPart` | 100.0 | Meaning not established. | yes, `rules.smoke.dynamicPart` |
| `particulateMatter` | `gasparams/fineparticulatematter.json` | The soot gas: `fogDensity` 50.0, the only gas of the 16 with fog. | yes, `rules.smoke.particulate` |
| `waterVapor` | `gasparams/hydrogendioxide.json` | Water vapour gas record. | **no** |
| `defaultEffects.maximumSmokeEmission` | 100.0 | Cap on smoke emission. | yes, `rules.maximumSmokeEmission` |

By the records these gases do nothing to a person directly: `ActorToxicGasParams.toxicGases` is empty on every actor status record, and no actor record names hydrogen cyanide or methane. Smoke hurts by displacing oxygen, and the soot only fogs the room. Details and the player's pressure, oxygen and temperature thresholds are in [rooms-atmosphere](rooms-atmosphere.md).

### `damageToHealth`: what fire does to a person

| Field | Value | Meaning | In game-fire? |
|---|---|---|---|
| `minimumDamageTemperature` | 300.0 | No damage below this temperature. | yes |
| `baseDamage` | 12.0 | Base damage; per second if the fire steps at 1 Hz (inference). | yes |
| `referenceHealth` | 100.0 | Health the base damage is quoted against. | yes |
| `curveAngle` | 7.3 | Shape of the damage-by-temperature curve. The curve's form is not in the records. | yes |
| `curveOffset` | 0.7 | Same. | yes |

### `extinguishing`

| Field | Value | Meaning | In game-fire? |
|---|---|---|---|
| `oxygenReduction` | 0.21 | Oxygen removed where the agent lands. | yes |
| `heatTransferMultiplier` | 3000.0 | Cooling strength of the agent. | yes |
| `radiationAbsorption` | 500.0 | Inference: the agent also blocks radiant heat. | yes |

### `roomConnector`: fire passing through a door or vent

| Field | Value | Meaning | In game-fire? |
|---|---|---|---|
| `igniteThreshold` | 200.0 | Level at which fire crosses an open connector and lights the next room. The unit is not stated. | yes, `roomConnectorIgniteThreshold` |
| `maxVolumeRadius` | 1.0 | Radius of the volume lit on the far side. | yes, `roomConnectorMaxVolumeRadius` |
| `vectorFieldThreshold` | 1500.0 | From here down the fields drive the visible draught of flame through the opening. | **no** |
| `vectorFieldMaxHeatReleaseRateDiff` | 2000.0 | Names the quantity being compared across the opening: heat release rate. | **no** |

"Heat release rate" also appears as `lightParams.maxHeatReleaseRate` 10,000.0, the level at which fire light is brightest. So the engine tracks a heat release rate per burning area, on a scale where a difference of 2,000 across an opening gives the strongest draught and 10,000 saturates the light (inference from the fields sharing the term). Whether `igniteThreshold` 200 and `vectorFieldThreshold` 1,500 are on that same scale is not established.

### Cosmetic blocks

`defaultEffects` (particle effects, plus `entityReferenceSize` 3.0 and `entityMinimumSize` 2.0, which size the flame on a burning entity), `lightParams` (up to 15 fire lights, light temperature 1,900), `particleSpawning`, `fog`, `permanentEffects` (scorch marks: three fire-look sets and four surface sets, afterglow up to 500). None change what burns.

## What can start a fire

### Items with a fire igniter

`EntityComponentFireIgniter` marks an item that can light its surroundings. Every one is identical: `strength` 1.0, a sphere of `radius` 1.0 with `falloffExponent` 2.0, `igniteOnLoad` false. 493 LIVE records are ship items; the other is the bare test entity `entities/roomsystem/fireigniter.json`.

| Item type | With igniter (LIVE / PTU) | Ignite roll on destruction | Other trigger |
|---|---|---|---|
| PowerPlant | 89 / 89 | none | none: its critical misfire blows up the ship |
| Cooler | 84 / 84 | 20 % | |
| Radar | 79 / 79 | 20 % | fire misfire |
| Shield | 73 / 73 | 20 % | fire misfire |
| Missile | 67 / 80 | 100 % | |
| QuantumDrive | 63 / 63 | 20 % | fire misfire |
| LifeSupportGenerator | 12 / 12 | 20 % | |
| JumpDrive | 12 / 12 | 20 % | |
| Battery | 6 / 6 | 100 % | |
| Bomb | 3 / 3 | 100 % | |
| GravityGenerator | 3 / 3 | none | none found |
| SpaceMine | 2 / 2 | 100 % | |

No other ship item type carries an igniter: not guns, turrets, thrusters, fuel tanks, fuel intakes, missile racks, EMP or quantum interdiction generators (counted over all 8,712 LIVE records under `entities/scitem/ships`). By the records, those cannot be the origin of a fire.

The igniter component has no chance or condition of its own. It is the thing an event fires (inference: every item with a `FireHazardIgniteEvent` or `SFireMisfireEffect` also has the component, never the reverse).

### Ignite roll on destruction: `FireHazardIgniteEvent`

Sits in the `EnterEventDispatchers` of a state in the item's `HealthStates` state machine. On every record it is the `Destroyed` state, which the machine's `SHealthStateModifier` maps to health ratio 0 – 0.01 (`useHealthRatio` true), against `Working` at 0.01 – 1.

| Field | Values (LIVE) | Meaning |
|---|---|---|
| `ignitionChance` | 20.0 on 323, 100.0 on 78 | Percent chance to ignite when the item is destroyed. 100 on every missile, bomb, mine and battery; 20 on everything else. |
| `ignitionStrength` | 100.0 on all 401 | Strength of the ignition. Constant, so its scale cannot be read from the data. |
| `ignitionRadius` | 0.125, 0.25, 0.5, 1, 2, 4 | Radius lit. Set by item size, see below. |
| `offset` | (0, 0, 0) on all | Where on the item the fire starts. Never used. |

Radius by type and size (LIVE; PTU identical for these types):

| Type | S0 | S1 | S2 | S3 | S4 |
|---|---|---|---|---|---|
| Shield, LifeSupportGenerator | 0.125 | 0.25 | 0.5 | 1 | 2 |
| Radar | 0.125 (12), 1 (8) | 0.25 | 0.5 (21), 1 (1) | 1 | 2 |
| Cooler | 0.25 | 0.5 (25), 1 (1) | 1 | 2 | 2 |
| QuantumDrive | | 0.5 | 1 | 2 | 4 |
| JumpDrive | | 0.5 | 0.5 | 0.5 | 0.5 |
| Battery | 1 | 1 | | 1 | |
| Missile, Bomb, SpaceMine | 1 at every size (S0 – S12) | | | | |

Example, `entities/scitem/ships/cooler/cool_aegs_s01_polar_scitem.json`, state `Destroyed`:

```json
{"_Type_": "FireHazardIgniteEvent", "ignitionStrength": 100.0, "ignitionRadius": 0.5,
 "ignitionChance": 20.0, "offset": {"x": 0.0, "y": 0.0, "z": 0.0}}
```

### Fire as a misfire: `SFireMisfireEffect`

215 items: every radar (79), shield (73) and quantum drive (63). The effect has no parameters of its own (`effectTrigger` and `effectTag` are null on all). In `EntityComponentMisfireParams` these items have four `misfireLevels`; levels 0 to 2 are empty and level 3 holds one entry, weight 5.0, pointing at the fire effect. So a fire is the only outcome of the highest misfire level and nothing happens at the three below (stated by the lists; that level 3 is the most severe is inference from order).

When a misfire is rolled is set by `triggerConditions` (`SMisfireStatCondition`: degradation 1.0, damage 0.9, heat 0.6 or 0.8, distortion 0.6) and the window (`minWindowLength` / `maxWindowLength`: 15 – 120 s, shields 45 – 600 s). The chain is documented in [item-resource-network](item-resource-network.md). Shields also list four `SLegacyMisfireEventParams` in `misfires[]`, but no level points at them.

Game modes can switch this off: `ResourceNetworkParams.enableMisfires` and `enableCriticalMisfires` in the 24 `gamemode` records.

### Power plants: countdown to the ship exploding

Power plants have the igniter but neither an ignite roll nor a fire misfire. Their [misfire list](item-resource-network.md#misfires-entitycomponentmisfireparams) holds one `SHostExplosionEffect`, reached through an `SMisfireCriticalItemStateCondition` on `criticalConditions: ["Damage"]`. This is not a fire path. The effect is the host ship exploding: the struct is named for the host, its states include `selfDestructState`, and that is how it plays in game (confirmed by the repo owner; the records do not describe the blast itself).

| Field | Values | Meaning |
|---|---|---|
| `explosionChance` | 0.05 on all 89 | Chance the critical state ends in the ship exploding. Per what interval is not stated. |
| `explosionCountdown` | 20 – 854 s, 46 distinct values | Seconds from critical malfunction to the explosion. Set per plant, loosely by size: S0 32 – 48, S1 26 – 84, S2 45.5 – 150, S3 20 – 262, S4 262 – 854. |
| `healthCancelRatio` | 0.2 on all | Inference: repairing the plant above 20 % health cancels the countdown. |
| `degradationAdditionalRollsFactor` | 0.0 on all | Unused. |
| `criticalMalfunctionStates` | `safeState`, `selfDestructState`, `criticalMalfunctionState` | The three states of the plant's state machine the effect moves between. |

For a fire simulation this is the end of the run, not a new fire: a crew that cannot get the plant back above 20 % health inside the countdown loses the ship. Why power plants carry an igniter with no event that fires it is not established. A power plant that is simply destroyed still has its own `DeathExplosionParams` (energy and thermal on all 89), which is [an explosion like any other](damage-health.md#explosions-explosionparams) under the global rule.

### Explosions

Any `ExplosionParams` with thermal damage is an ignition source under the global rule: death explosions of items, hit detonations of missiles, bombs and mines, and detonating ammo (30 `ammoparams` records carry `ExplosionParams`). `ExplosionParams` has no fire field of its own. See [damage-health](damage-health.md) for the struct.

## What can burn

### The fire flag: `EntityFireHazard`

Every entity with a physics controller has an `EntityTemperature` block, and inside it `fireHazard`:

| Field | Values (LIVE, 20,455) | Meaning |
|---|---|---|
| `fireHazard.enable` | true 18,969; false 1,486 | Whether the entity takes part in fire. |
| `fireHazard.dissolveOnBurn` | false on all | Would remove the entity as it burns. Unused. |
| `fireHazard.dissolvePercentageRange` | 0 – 1 on all | Unused. |
| `enable` (temperature) | true 3,226; false 17,229 | Whether the entity tracks its own temperature. |

The 1,486 with the fire flag off are exactly the thrusters: 949 `ManneuverThruster`, 429 `MainThruster` and 108 untyped thruster records (templates and per-ship thruster classes). All have temperature on. So thrusters heat up, overheat and misfire, and are excluded from fire (stated).

The flag defaults to true, and 17,229 entities have it on with temperature off. Whether an entity with no temperature tracking can actually catch fire is not established: the flag sits inside the temperature block, which suggests it needs temperature on (inference, weak).

Entities with temperature on and the fire flag on, LIVE (PTU in brackets where different): Cargo 1,340 (1,333), PowerPlant 88, Radar 79, Shield 73, Missile 67 (80), QuantumDrive 63, LifeSupportGenerator 12, Battery 6, Bomb 3, GravityGenerator 3, Misc 3, SpaceMine 2, and the test table `fireprototype_entity`. The Cargo rows are commodity boxes (`entities/scitem/carryables/tractorbeamonly/carryable_tbo_fl_*scu_commodity_*`): by the records, **cargo is the bulk of what can heat and burn in a hold**. Coolers (84) and jump drives (12) have an igniter but temperature off.

### Rooms: `EntityComponentFireArea`

The eight room classes (`Room`, `Room_RN`, `Room_RN_Cockpit`, `Room_RN_WithSeparateVent`, `Room_Interactable`, `Room_EM_FPS_IR_FPS`, `RoomGravity`, `CarriageRoom`) each carry:

| Field | Value | Meaning |
|---|---|---|
| `combustibility` | 1.0 on all 8 | How readily the room's surfaces burn. One value everywhere, so no room class is more or less flammable than another. |
| `repairRate` | 0.0 on all 8 | Inference: rate at which burnt surface recovers by itself. Zero: it does not. |

Which rooms a ship has, their volumes and which doors join them are in the ship's object containers, [not in DataCore](README.md#what-the-datacore-does-not-hold). [MCsim](../datasets/README.md#consumers)'s `build_fire_layout.py` reads them. Room atmosphere, connectors and gas exchange are in [rooms-atmosphere](rooms-atmosphere.md).

A cockpit room differs from a normal room only in its atmosphere block (`isCockpitAtmosphere` true, `disableRequiresResources` true, `overrideThermalEnergyCorrectionRatePerCubicMetre` 100,000 against the global 3,000): by the names, a cockpit's temperature is pulled back to normal about 33 times harder, without needing life support resources (inference).

## Putting a fire out

### Hand extinguisher

`kegr_fire_extinguisher_01` and its twin `kegr_fire_extinguisher_01_igniter` carry the same `SWeaponActionFireExtinguisherParams`, field for field:

| Field | Value | Meaning |
|---|---|---|
| `extinguishingRange` | 5.0 | Reach of the spray. |
| `coneAngle` | 20.0 | Spray cone, degrees. |
| `minRadius` / `maxRadius` | 0.1 / 3.0 | Radius of the area treated, near to far (inference). |
| `extinguishStrength` | 2.0 | Strength at the nozzle. |
| `maxRangeExtinguishStrength` | 1.0 | Strength at full range. |
| `extinguishStrengthFalloffDistance` | 5.0 | Distance over which strength falls from 2 to 1. |
| `ammoPerSecond` | 25.0 | Agent used per second. |
| `wearPerSecond` | 0.0 | No wear. |
| `sensorRange`, `fireDetectionRange` | 10.0, 10.0 | Range of the built-in fire sensor. |
| `fireDetectionIntervalTime` | 1.0 | Sensor update, seconds. |
| `aimFireDetectionMode` / `Temperature` / `Radius` | Temperature / 300.0 / 1.0 | The aim readout treats anything above 300 as fire, within 1 m of the aim point. |
| `thrustParams` | accel ±5.0, max speed 20.0 | The spray pushes the user (zero-g thrust). |

The magazine (`entities/scitem/weapons/magazines/kegr_fire_extinguisher_01_mag.json`) holds 3,000 with `maxRestockCount` 3. At 25 per second that is **120 seconds of spray per magazine** (computed). The magazine's ammo record is `kegr_fe_igniter_thermal_01_ammo_thermal`, 18 thermal damage, which only makes sense for the igniter twin; what the extinguisher's ammo damage does when it sprays is not established.

What the agent does where it lands is the global `extinguishing` block: oxygen −0.21, heat transfer ×3,000, radiation absorption 500.

### Extinguisher helper

`entities/roomsystem/extinguisherhelper.json` has `EntityComponentExtinguisher`: `strength` 1.0, `ExtinguishType_Spray` with `maximumDistance` 10.0 and `coneAngle` 20.0. It is the only record with this component. No ship item, room or vent carries one, so **the records hold no automatic fire suppression system** on either build. Wall cabinets (`gadget_cabinet_kegr_fire_extinguisher_01_*`, about 40 variants) only store the hand extinguisher.

### Starving a fire

Stated by `oxygenPressureRange`: below 0.1 oxygen partial pressure there is no fire. A room opened to vacuum goes to pressure 0. The rates at which a room vents and refills are `GlobalGasParams` in [rooms-atmosphere](rooms-atmosphere.md).

## How the pieces chain

1. **Source** (stated). A fire starts from one of: an item's 20 % or 100 % ignite roll when it is destroyed; a level-3 misfire on a radar, shield or quantum drive; thermal damage from an explosion, at a 0.25 multiplier. Bullets, beams and collisions are at zero. A power plant's critical misfire is separate: it counts down to the ship exploding.
2. **Ignition** (inference). The source lights fire voxels within its radius (item roll: 0.125 – 4 m by size, strength 100; igniter component: 1 m sphere with squared falloff).
3. **Burning** (inference). Each second (`fixedFPS` 1) a burning cell gives off heat by radiation (to 4 m, factor 0.3) and convection (to 10 m, reference 900 K), needs oxygen partial pressure above 0.1 – 0.15, and adds smoke gases and soot to the room.
4. **Spread to entities** (stated that they can, not how). Entities with the fire flag burn; an entity on fire shows the entity fire effect scaled against a 3 m reference.
5. **Spread to rooms** (stated threshold, inferred mechanism). Through an open connector once its `igniteThreshold` of 200 is passed; what quantity is compared with 200 is not stated.
6. **Effect on items** (inference). Room heat raises item temperature; above the item's [overheat and misfire temperatures](item-resource-network.md#temperature-cooling-and-overheat-entitytemperature) it shuts down or misfires, which for radars, shields and quantum drives can light another fire.
7. **Effect on people** (stated values). Above 300, damage from a base of 12 against 100 health, shaped by `curveAngle` 7.3 and `curveOffset` 0.7. Smoke has no toxic effect in the records; it lowers the oxygen share.
8. **End** (stated values). Oxygen below 0.1, or extinguishing agent (oxygen −0.21, cooling ×3,000), or nothing left to burn. Burnt room surfaces do not recover (`repairRate` 0).

## LIVE vs PTU

- `FireHazardGlobalParams`: identical.
- 13 more missile-type records with igniter and 100 % ignite roll: twelve templates (`BOMB_S03/S05/S10_Template`, `GMISL_S01/02/03/04/05/07/09/10/12_Template`) and one real missile, `MISL_S02_CS_FSKI_Tempest_TURRET`.
- `EntityTemperature.useParentRoomOccupant` is false on every LIVE record and true on PTU for exactly the 1,486 thrusters. Inference: a thruster now takes its ambient temperature from the room its parent ship part is in.
- `SEntityComponentRoomConnectorParams` gains `rotation` on PTU.
- [Room and atmosphere records changed](rooms-atmosphere.md#live-vs-ptu) around the new Nyx system and gas clouds; none of the fire-relevant defaults (default atmosphere, earth composition, smoke composition, `GlobalGasParams`) changed. Checked by diffing the `roomsystem` folder.
- Extinguisher, igniter component, ignite roll values, misfire and power-plant explosion values: identical. The room classes differ only in item-port attach fields (`attachAxesToAlign`), nothing fire or atmosphere related.

## Dataset gaps

The twelve gaps this note first listed are built into [game-fire](../datasets/game-fire.md) (additive, `_schema` stays `game-fire@1`); [game-fire](../datasets/game-fire.md) documents the fields.

| Gap | Now in game-fire as |
|---|---|
| Ten gameplay fields of the global rules | `rules.radiativeFactor`, `minimumHeatIntensityOutput`, `surfaceAreaBurnRateCurveVoxels`, `surfaceAreaBurnRateCurveEntities`, `roomConnectorMaxVolumeRadius`, `maxHeatReleaseRate`, `maximumSmokeEmission`, `damageToPlayers.curveAngle`, `curveOffset`, `extinguishing.radiationAbsorption` |
| Smoke gases | `rules.smoke` (`dynamicPart`, `gases[]` with parts and share, `particulate`) |
| Default air | `rooms[].air` (`pressure`, `temperature`, `humidity`, `composition`, `oxygenShare`) |
| Igniter shape | `items[].igniter` |
| Power-plant ship explosion | `items[].criticalExplosion` |
| Gravity generators | listed: an igniter alone now lists an item |
| Fire and temperature flags | `items[].fireHazard`, `items[].temperatureEnabled`; thrusters counted in `summary.fireHazardOffByType` |
| Extinguisher | `extinguishers[]` with `magazineCapacity` and `spraySeconds` |
| Room classes | `rooms[]` (`combustibility`, `repairRate`, `cockpit`, `thermalCorrectionOverride`) |
| Burnable cargo | `summary.burnableCargo` (a count; the boxes are not listed) |
| Bullet ignition overrides | `summary.bulletIgnitionOverrides`, and `ignitionOverrides[]` when there are any |
| Ignite offset | `items[].ignite[].offset`, only when not the origin |

Still in the records and not in any dataset:

- Which commodity each burnable cargo box holds, as a flag on [game-commodities](../datasets/game-commodities.md) (join).
- The 14 items with `SVolatileCargoHealthStateModifier` (volatile cargo), not looked at here.
- `roomConnector.vectorField*` and the cosmetic blocks, which do not change what burns.

## Open questions

- The formula behind every rule: how a chance multiplier meets a damage value, the damage-by-temperature curve from `curveAngle` and `curveOffset`, how heat release rate is computed from burning mass. Only in-game measurement can settle these.
- The unit of `ignitionStrength` (100 on every roll) against the igniter component's `strength` (1.0) and the extinguisher's `extinguishStrength` (2.0).
- Whether the fire flag matters when temperature is off (17,229 entities).
- What `fireMassThreshold`, `smoke.dynamicPart` and the flash-ignition threshold measure.
- Why the extinguisher's magazine references the igniter's thermal ammo.
- Whether `explosionChance` 0.05 on power plants is rolled once or repeatedly during the countdown, and why power plants carry a fire igniter that no event fires.

## Related

- [game-fire](../datasets/game-fire.md): the published fire rules, items, rooms and extinguishers built from these records
- [rooms-atmosphere](rooms-atmosphere.md): the oxygen, smoke gases, connectors and venting fire leans on
- [item-resource-network](item-resource-network.md): the misfire chain and item heat that can start a fire
- [damage-health](damage-health.md): `ExplosionParams` and health states behind explosion and destruction ignition
- [game-atmosphere](../datasets/game-atmosphere.md): published gas rules, compositions and room classes
- [consumer-datasets item 1](../plans/specs/consumer-datasets.md#1-game-fire-fuel-tanks-mcsim): fuel tanks added to game-fire
- [consumer-datasets item 2](../plans/specs/consumer-datasets.md#2-game-fire-hit-detonation-for-explosives-mcsim): `hitExplosion` for missiles, bombs and mines
- [D5](../plans/specs/cross-dataset-derivations.md#d5-per-ship-totals-from-loadout--components): per-ship `fireParts[]` from game-fire item ids
