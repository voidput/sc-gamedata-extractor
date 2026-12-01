---
title: game-fire (game-fire.json)
tags: [docs, datasets]
updated: 2026-11-30
---

# game-fire (game-fire.json)

The fire-hazard rules every fire obeys (ignition by damage type, oxygen window, spread, room heat, player damage, extinguishing) and every ship item that can start or feed one: ignite rolls on entering a health state, thermal death explosions, fire misfires, overheat and misfire temperatures, the item cooling law, fuel tanks with a health pool, and the hit detonation of missiles, bombs and mines. It also carries the room classes that can burn with the air they start with, the hand extinguishers, and counts of what heats without burning (thrusters) and what burns in a hold (cargo boxes). On LIVE 4.10.201.48085 it holds 1 rules object, 526 items, 8 rooms and 2 extinguishers; the file is 706,822 bytes minified (`build.json` LIVE r8). PTU 5.0.202.46035 has 539 items (80 missiles instead of 67), 719,141 bytes, and the same rules, rooms and extinguishers. The record-level background is [fire](../datacore/fire.md).

## Source

- DataCore records, picked by the filters `**/roomsystem/firehazard/**` and `**/entities/scitem/ships/**` (`crates/sc-gamedata/src/domains/fire.rs:1511`):
  - `libs/foundry/records/roomsystem/firehazard/firehazardglobalparams.json` (`_Type_` `FireHazardGlobalParams`) → `rules`, `parse_fire_rules` (fire.rs:736).
  - Every `EntityClassDefinition` under `entities/scitem/ships/` → `items[]`, `parse_fire_item` (fire.rs:1352). Components read: `SAttachableComponentParams.AttachDef` (identity), `SHealthComponentParams` (`Health`, `DamageResistances`, `DeathExplosionParams`), `SInteractionStateMachineParams` (`FireHazardIgniteEvent` dispatchers, `ignite_events`, fire.rs:815), `EntityComponentMisfireParams` (`misfire_of`, fire.rs:855), `SEntityPhysicsControllerParams.PhysType.temperature` (`temperature_of`, fire.rs:902), and `SCItemMissileParams` / `SCItemBombParams` / `SCItemSpaceMineParams` `explosionParams` (`EXPLOSIVES`, fire.rs:1340).
- Localization (`Data/Localization/english/global.ini`) for item names (`needs_localization`, fire.rs:1526).
- Inclusion rule (`parse_fire_item`): an item is listed when it has an `EntityComponentFireIgniter` (since the [DataCore pass](../changelog.md#2026-11-27); adds the 3 gravity generators), an ignite event, a death explosion with a thermal part, a misfire that can pick `SFireMisfireEffect`, a damaging hit explosion, or it is a `FuelTank` / `QuantumFuelTank` / `ExternalFuelTank` with health or a death explosion (`FUEL_TANK_TYPES`, fire.rs:1337).
- Also read, for the joins: `roomsystem/gascompositiontemplates`, `gasparams`, `atmospherestatetemplates`, `entities/roomsystem` ([room classes](../datacore/rooms-atmosphere.md#rooms)), `entities/scitem/weapons` (extinguishers), `entities/scitem/carryables` (cargo count) and `ammoparams` (ignition overrides). Only records under `entities/scitem/ships/` become `items[]`.
- Since the item-resource-network pass ([item-resource-network](../datacore/item-resource-network.md)): `itemresourcenetwork/itemresourcenetworkglobal.json` (`_Type_` `ItemResourceNetworkGlobal`, filter `**/itemresourcenetwork/**`) → `network`, `parse_network`; the temperature blocks of every ship record with `SCItemThrusterParams` → `thrusterDefaults`, `thruster_defaults`. An item is now also listed when its `EntityComponentMisfireParams` has at least one trigger condition, level or effect; on LIVE and PTU every such item was already listed by another path, so the item count does not change.
- Derives from no other dataset. Items are sorted by type, then size, then record name (fire.rs:1546).

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `rules{}`, `items[]`, `rooms[]`, `extinguishers[]`, `ignitionOverrides[]` (only when there are any; none on LIVE or PTU), `network{}`, `thrusterDefaults{}`, `summary{}`. `network` and `thrusterDefaults` were added without a schema bump; both are present on LIVE 4.10.201.48085 and PTU 5.0.202.46035. The item-resource-network fields take the minified LIVE file from 455,894 to 698,498 bytes (PTU 465,837 to 710,206), most of it `misfireParams`. `_schema: "game-fire@1"` after `_build` (since tags 4.10.201.48085 / 5.0.202.35026), and an entry in `build.json` `files[]`.

Per-damage-type maps use the six keys `physical`, `energy`, `distortion`, `thermal`, `biochemical`, `stun`. In `rules` they come from positional arrays in that order (`per_type`, fire.rs:641).

### `rules`

| Field | Type | Meaning | Units/range (LIVE) | Source (`FireHazardGlobalParams.`) |
|---|---|---|---|---|
| `fixedFPS` | number | Meaning not established beyond the name ([MCsim](../consumers/mcsim.md) reads it as the fire tick rate in Hz) | 1 | `update.fixedFPS` |
| `globalIgnitionChanceMultiplier` | number | Meaning not established beyond the name | 1 | `ignition.globalIgnitionChanceMultiplier` |
| `globalFlashIgnitionThresholdMultiplier` | number | Meaning not established | 1 | `ignition.globalFlashIgnitionThresholdMultiplier` |
| `explosionChanceMultiplier` | damage map | Per damage type; meaning not established | thermal 0.25, rest 0 | `ignition.explosionChanceMultiplier[6]` |
| `projectileChanceMultiplier` | damage map | Per damage type | all 0 | `ignition.projectileChanceMultiplier[6]` |
| `collisionChanceMultiplier` | damage map | Per damage type | all 0 | `ignition.collisionChanceMultiplier[6]` |
| `fallbackChanceMultiplier` | damage map | Per damage type | all 0 | `ignition.fallbackChanceMultiplier[6]` |
| `damageTypeIgnitionModifiers` | damage map | Per damage type | thermal 1, rest 0 | `ignition.damageTypeIgnitionModifiers[6]` |
| `oxygenPressureRange` | `{min, max}` | Always present, may be empty | 0.1 – 0.15; unit not stated | `propagation.oxygenPressureRange.minimum/maximum` |
| `fireMassThreshold` | number | Meaning not established | 0.75 | `propagation.fireMassThreshold` |
| `maximumRadiationRadius` | number | Meaning not established | 4 | `propagation.maximumRadiationRadius` |
| `maximumConvectionDistance` | number | Meaning not established | 10 | `propagation.maximumConvectionDistance` |
| `standardConvectionTemperature` | number | Meaning not established | 900 | `propagation.standardConvectionTemperature` |
| `roomConnectorIgniteThreshold` | number | Meaning not established (MCsim reads it as the door ignite threshold) | 200 | `roomConnector.igniteThreshold` |
| `damageToPlayers` | object | `minimumDamageTemperature`, `baseDamage`, `referenceHealth`, `curveAngle`, `curveOffset`; always present. The [curve's form](../datacore/fire.md#damagetohealth-what-fire-does-to-a-person) is not in the records | 300, 12, 100, 7.3, 0.7 | `damageToHealth.*` |
| `extinguishing` | object | `oxygenReduction`, `heatTransferMultiplier`, `radiationAbsorption`; always present | 0.21, 3000, 500 | `extinguishing.*` |
| `radiativeFactor` | number | Inference: share of heat passed on by radiation | 0.3 | `propagation.radiativeFactor` |
| `minimumHeatIntensityOutput` | number | Inference: floor on a burning cell's heat output | 5 | `propagation.minimumHeatIntensityOutput` |
| `surfaceAreaBurnRateCurveVoxels`, `surfaceAreaBurnRateCurveEntities` | number | Burn-rate curve value for room surfaces and for entities; meaning not established | 1, 1 | `propagation.*` |
| `roomConnectorMaxVolumeRadius` | number | Radius lit on the far side of a connector | 1 | `roomConnector.maxVolumeRadius` |
| `maxHeatReleaseRate` | number | Top of the heat-release scale (where fire light saturates) | 10000 | `lightParams.maxHeatReleaseRate` |
| `maximumSmokeEmission` | number | Cap on smoke emission | 100 | `defaultEffects.maximumSmokeEmission` |
| `smoke` | object? | [What a fire adds to the air](../datacore/rooms-atmosphere.md#gases-and-compositions): `dynamicPart` (meaning not established), `gases[]` `{gas, parts, share}`, `particulate` `{gas, fogDensity}` | 100; CarbonDioxide 600, CarbonMonoxide 100, Methane 25, HydrogenCyanide 3; FineParticulateMatter 50 | `smoke.*`, joined to `roomsystem/gascompositiontemplates` and `gasparams` |

### `items[]`

| Field | Type | Meaning | Units/range (LIVE) | Source |
|---|---|---|---|---|
| `name` | string | Localised name, or the record short name when the name is a placeholder | 526/526 | `AttachDef.Localization.Name` (`item_identity`, helpers_items.rs:117) |
| `isTemplate` | true? | Set when the name is a placeholder | 61 | identity |
| `nameKey`, `descriptionKey` | string? | String-table keys | 526 / 475 | `Localization.Name/Description` |
| `nameStatus` | string? | `placeholder` / `unresolved` / `empty`; absent when real | `placeholder` 55, `unresolved` 3, no `empty` | `loc_refs` |
| `recordName`, `id` | string | `EntityClassDefinition.<short>`, record GUID | 526 | record |
| `type`, `subType` | string? | `AttachDef.Type` / `SubType` (`UNDEFINED` dropped) | `type` 526 (14 values, see `summary.byType`); `subType` 240 | `AttachDef` |
| `size`, `grade` | number? | `AttachDef.Size` / `Grade` | 526 / 526 | `AttachDef` |
| `manufacturer` | string? | Referenced manufacturer record name, upper case | 471 of 526 | `AttachDef.Manufacturer` |
| `health` | number? | Item [health pool](../datacore/damage-health.md#health-pool-shealthcomponentparams) | 25 – 420,000; absent on 2 | `SHealthComponentParams.Health` |
| `damageMultipliers` | damage map? | `DamageResistances.<Type>Resistance.Multiplier`, all six kept (unlike [game-ship-components](game-ship-components.md), which keeps only values ≠ 1) | 524 items, six keys each | fire.rs:1315 |
| `ignite[]` | array? | One entry per `FireHazardIgniteEvent` [on entering a state](../datacore/fire.md#ignite-roll-on-destruction-firehazardigniteevent) | 401 items; every LIVE entry has `state` "Destroyed" | fire.rs:815 |
| `ignite[].state` | string | `StateName` of the state the event fires on | "Destroyed" | |
| `ignite[].belowHealthRatio` | number? | The state's `stateRanges.max` from the state modifiers | 0.01 on LIVE | |
| `ignite[].chance` | number | `ignitionChance` ÷ 100 | 0.2 or 1 | converted |
| `ignite[].strength`, `ignite[].radius` | number? | `ignitionStrength`, `ignitionRadius` | strength 100 on every LIVE entry; radius 0.125 – 4 | |
| `deathExplosion` | explosion? | `DeathExplosionParams` with zero damage types dropped; omitted when nothing is dealt | 188 items, 155 with thermal | fire.rs:808 |
| `hitExplosion` | explosion? | Explosive's detonation on hit, from its missile / bomb / mine `explosionParams` | 72 items (67 missiles, 3 bombs, 2 mines) | fire.rs:1347 |
| explosion `.damage` | damage map | Non-zero types only | e.g. thunderball 12500 physical + 14500 energy | |
| explosion `.minRadius`, `.maxRadius` | number? | | metres not stated | |
| `misfire` | object? | Present when the item's misfire list includes an `SFireMisfireEffect` | 215 items | fire.rs:855 |
| `misfire.fireByLevel` | number[4] | Per misfire level, the weight share of picks that include the fire effect (rounded 4 dp) | 0 – 1, always 4 levels on LIVE | derived |
| `misfire.trigger` | object? | First `triggerConditions` entry: `degradation`, `damage`, `heat`, `distortion` | e.g. 1, 0.9, 0.6, 0.6 | |
| `misfire.window` | `{min, max}` | `minWindowLength` / `maxWindowLength` | 15 – 120 or 45 – 600 on LIVE | |
| `overheat` | object? | `warning`, `at`, `recovery` temperatures; only when `enableOverheat` is truthy | 248 items | `itemResourceParams.overheat*Temperature` |
| `misfireTemperature` | `{min, max}`? | Only when `max` is non-zero | 506 items | `temperature.misfireTemperatureRange` |
| `igniter` | object? | `EntityComponentFireIgniter`: `strength`, `radius`, `falloffExponent` of the sphere the item lights | 493 items, all 1 / 1 / 2 | fire.rs `igniter_of` |
| `criticalExplosion` | object? | Power plants only. `SHostExplosionEffect`: `chance`, `countdown` (seconds), `healthCancelRatio`. Not a fire: the countdown ends in the ship exploding | 89 items; 0.05, 20 – 854, 0.2 | fire.rs `critical_explosion_of` |
| `fireHazard` | bool? | `EntityTemperature.fireHazard.enable`: whether the item takes part in fire | true on every listed item | fire.rs `fire_flags` |
| `temperatureEnabled` | bool? | `EntityTemperature.enable`: whether the item tracks its own temperature. False on coolers, jump drives and tanks | | fire.rs `fire_flags` |
| `ignite[].offset` | number[3]? | Where on the item the fire starts; only when not the origin | never set on LIVE or PTU | `FireHazardIgniteEvent.offset` |
| `temperature` | object? | Cooling law: `enabled`, `coolingEqualizationRate`, `temperatureDifference`, `heatGen`, `minCoolingTemperature`. Present only when the record uses the rate form of cooling (`CoolingEqualizationRateAtTemperatureDifference`) | 409 items; `heatGen` 0 – 12.5 | fire.rs `temperature_of` |
| `cooling` | object? | The cooling law's form, on every item with a temperature block, whichever form it uses. It sits beside `temperature`, not in it, because `temperature` keeps its meaning (rate form only, which MCsim reads unguarded) | 526 items on LIVE, 539 on PTU | `temperature.coolingEqualizationParams` (fire.rs `cooling_of`) |
| `cooling.form` | string | `coolingEqualizationParams._Type_` as `rateAtDifference` (`CoolingEqualizationRateAtTemperatureDifference`) or `multiplier` (`CoolingEqualizationMultiplier`); an unknown struct keeps its type name. Every row with `temperature` reads `rateAtDifference`; every row without it reads `multiplier` | `rateAtDifference` 409; `multiplier` 117 (Missile 67, ExternalFuelTank 31, JumpDrive 12, Bomb 3, FuelTank 2, SpaceMine 2). PTU: 409 and 130 (Missile 80) | `coolingEqualizationParams._Type_` |
| `cooling.multiplier` | number? | `coolingEqualizationMultiplier`, multiplier form only: the multiplier on a base cooling rate that is not in the DataCore (inference from the name) | 1 on all 117 | `coolingEqualizationParams.coolingEqualizationMultiplier` |
| `heatGenByState[]` | array? | Every `stateHeatGenerationValues[]` entry, either cooling form: `state` (name of the `ItemResourceState` the entry points at), `resource` (the resource the heat is tied to), `value` (`baselineTemperatureChange`). `temperature.heatGen` stays the maximum of `value` on rate-form rows. Absent when the record has no entries (coolers, missiles, bombs, mines, tanks) | 337 items, 400 entries: `Online`/`Power` 325, `Travelling`/`Power` 63 (quantum drives), `Idle`/`Power` 12 (jump drives, value 0); value 0 – 12.5. Same on PTU | `temperature.itemResourceParams.stateHeatGenerationValues[]`, state joined to `ItemResourceComponentParams.states[]` by `_Pointer_` |
| `overheatEnabled` | bool? | `itemResourceParams.enableOverheat` as an explicit boolean, wherever the temperature block has it. `overheat` is still present only when this is true | 526 items: true on Radar 79, Shield 73, QuantumDrive 63, JumpDrive 12, LifeSupportGenerator 12, Battery 6, GravityGenerator 3; false on PowerPlant 89, Cooler 84, Missile 67, ExternalFuelTank 31, Bomb 3, FuelTank 2, SpaceMine 2 | `temperature.itemResourceParams.enableOverheat` |
| `misfireParams` | object? | The whole misfire chain of every listed item whose `EntityComponentMisfireParams` has a condition, level or effect, fire effect or not. `misfire` keeps its fire-only meaning | 418 items: PowerPlant 89, Cooler 84, Radar 79, Shield 73, QuantumDrive 63, JumpDrive 12, LifeSupportGenerator 12, Battery 6 | `EntityComponentMisfireParams` (fire.rs `misfire_params_of`) |
| `misfireParams.window` | `{min, max}` | `minWindowLength` / `maxWindowLength` | 15 – 120, or 45 – 600 on shields | |
| `misfireParams.conditions[]` | array? | One per `triggerConditions[]` entry: `type` (struct name) and its fields. `SMisfireStatCondition`: `degradation`, `damage`, `heat`, `distortion`. `SMisfireCriticalItemStateCondition`: `criticalConditions[]`, `effects[]`. `SMisfireFunctionalityCondition`: `functionalityMin`, `minTimeForTrigger`, `meanTimeForCondition`, `effects[]`. `effects` lists the struct types `misfireArray` points at; `nullEffects` counts null entries. Whether the stat numbers are thresholds or weights is not established | stat 412 (heat 0.8 on the 73 shields, 0.6 on the rest; degradation 1, damage 0.9, distortion 0.6 on all); critical 89 (`["Damage"]`, effect `SHostExplosionEffect` on 82, none on 7); functionality 6 (batteries: 0 / 60 / 1, `effects` empty, `nullEffects` 2 on one and 1 on five) | `triggerConditions[]` |
| `misfireParams.levelCount` | number | Length of `misfireLevels[]` | 4 on 215, 3 on 113, 2 on 84, 0 on 6 | |
| `misfireParams.levels[][]` | array? | Per level, its weighted picks `{weight, effects[]}` (an empty level is `[]`) | Only level 3 of radars, shields and quantum drives has a pick (weight 5, `SFireMisfireEffect`) | `misfireLevels[].misfireProbabilityArray[]` |
| `misfireParams.effects[]` | array? | One per `misfires[]` entry: `type`, `referenced` (whether a level pick or condition points at it), and for `SLegacyMisfireEventParams` `severity`, `duration`, `regenReductionRatio`, `healthReductionRatio` | `SFireMisfireEffect` 215 (all referenced), `SHostExplosionEffect` 89 (82 referenced), `SLegacyMisfireEventParams` 292 (four per shield, none referenced) | `misfires[]` |
| explosion `.minPhysRadius`, `.maxPhysRadius` | number? | Radii of the explosion's physics impulse (inference from the name) | death 0.5 – 250; hit 10 – 250 | `ExplosionParams.minPhysRadius` / `maxPhysRadius` |
| explosion `.pressure` | number? | `ExplosionParams.pressure`; unit not stated | death 0.5 – 273,280 (200 on 90); hit 1 – 273,280 | `ExplosionParams.pressure` |
| explosion `.friendlyFire` | string? | `None`, `Self` or `Team` | death `None` on all 188; hit `None` 71, `Team` 1 | `ExplosionParams.friendlyFire` |
| explosion `.hitType` | string? | Hit type the explosion deals | `explosion` on every death and hit explosion | `ExplosionParams.hitType` |
| `deathExplosion.delay`, `.randomDelay` | number? | The owner's `SHealthComponentParams.ExplosionDelayTime` and `ExplosionRandomDelayRange`: seconds between death and the explosion, and a random addition to it (inference; unit not stated). Death explosions only | delay 0 on 187, 587 on `POWR_VNCL_S04_Mauler`; randomDelay 0 on all 188 | `SHealthComponentParams.ExplosionDelayTime` / `ExplosionRandomDelayRange` |
| `deathGas[]` | array? | `SHealthComponentParams.DeathGasComposition[]`: `gas` (short name of the `GasParams` record, absent when the record's gas is null) and `mass`, released into the room on death (inference from the name) | No listed ship item has an entry on LIVE or PTU; the 38 LIVE entries sit on props, canisters and destructible tanks outside `entities/scitem/ships/` | `SHealthComponentParams.DeathGasComposition[]`, gas joined to `roomsystem/gasparams` |

### `rooms[]`

The [room classes](../datacore/rooms-atmosphere.md#rooms) that carry `EntityComponentFireArea` (8 on LIVE: `CarriageRoom`, `Room`, `RoomGravity`, `Room_EM_FPS_IR_FPS`, `Room_Interactable`, `Room_RN`, `Room_RN_Cockpit`, `Room_RN_WithSeparateVent`). Which rooms a ship has is in its object containers, not here.

| Field | Type | Meaning | LIVE | Source |
|---|---|---|---|---|
| `recordName` | string | `EntityClassDefinition.<room class>` | | record |
| `combustibility` | number? | How readily the room's surfaces burn | 1 on all 8 | `EntityComponentFireArea.combustibility` |
| `repairRate` | number? | Inference: rate burnt surface recovers by itself | 0 on all 8 | `EntityComponentFireArea.repairRate` |
| `cockpit` | bool? | `lifeSupport.isCockpitAtmosphere` | true on `Room_RN_Cockpit` | `SEntityComponentAtmosphereContainerParams` |
| `thermalCorrectionOverride` | number? | `lifeSupport.overrideThermalEnergyCorrectionRatePerCubicMetre`, when not zero (the global rate is 3,000) | 100000 on the cockpit | same |
| `air` | object? | The air the room starts with: `pressure`, `temperature`, `humidity` from its state template; `composition` (record short name) and `oxygenShare` (oxygen parts ÷ all parts) from its composition | 1, 294.15, 0.5, `EarthAtmosphere`, 0.2095 | joined to `roomsystem/atmospherestatetemplates` and `gascompositiontemplates` |

`oxygenShare` × `pressure` against `rules.oxygenPressureRange` (0.1 – 0.15) gives the oxygen margin of a room; that reading is inference, see [fire](../datacore/fire.md).

### `extinguishers[]`

Every [weapon](../datacore/fire.md#hand-extinguisher) with an `SWeaponActionFireExtinguisherParams` action (2: `kegr_fire_extinguisher_01` and its `_Igniter` twin, identical values).

| Field | Meaning | LIVE | Source |
|---|---|---|---|
| `range`, `coneAngle` | Reach and cone of the spray | 5, 20 | `extinguishingRange`, `coneAngle` |
| `minRadius`, `maxRadius` | Radius treated | 0.1, 3 | same names |
| `strength`, `maxRangeStrength`, `strengthFalloffDistance` | Strength at the nozzle, at full range, and the distance between | 2, 1, 5 | `extinguishStrength`, `maxRangeExtinguishStrength`, `extinguishStrengthFalloffDistance` |
| `agentPerSecond` | Agent used per second | 25 | `ammoPerSecond` |
| `detectionRange`, `detectionTemperature` | Fire sensor range, and the temperature the aim readout treats as fire | 10, 300 | `fireDetectionRange`, `aimFireDetectionTemperature` |
| `magazineCapacity` | `maxAmmoCount` of the weapon's `ammoContainerRecord` | 3000 | joined |
| `spraySeconds` | `magazineCapacity ÷ agentPerSecond` | 120 | derived |

### `ignitionOverrides[]`

Ammo whose `BulletProjectileParams.ignitionChanceOverride` is not −1: `{recordName, chance}`. Empty, and so absent, on both builds: no bullet can [start a fire](../datacore/fire.md#what-can-start-a-fire) today. The key appearing in a diff is the signal that one can.

### `network`

`ItemResourceNetworkGlobal`, the [resource network's constants](../datacore/item-resource-network.md#network-constants-itemresourcenetworkglobal), copied once. It sits in game-fire rather than game-ship-components because its gameplay fields (`misfireRepairGracePeriod`, the coolant ratio, the thruster coolant multiplier) belong with the heat and misfire data this dataset carries, and because game-ship-components' top level is one array per category, which consumers walk (MCsim `build_ordnance.py`, `build_fire.py` `comp_index`); a lone object there would be the only non-category key besides `summary`. It is not in `rules`, which is `FireHazardGlobalParams` only.

| Field | Type | Meaning | LIVE | PTU | Source (`ItemResourceNetworkGlobal.`) |
|---|---|---|---|---|---|
| `maxPowerToCoolantRatio` | number? | Meaning not established; inference from the name: a bound between power served and coolant | 2.5 | 2.5 | `maxPowerToCoolantRatio` |
| `thrusterCoolantMultiplier` | number? | Scales thruster coolant demand (inference from the name) | 1 | 1 | `thrusterCoolantMultiplier` |
| `powerBaseConversionRate` | number? | Meaning not established | 1 | 1 | `powerBaseConversionRate` |
| `misfireRepairGracePeriod` | number? | Seconds after a repair during which no misfire starts (inference from the name) | 1.5 | 1.5 | `misfireRepairGracePeriod` |
| `powerModifiers[]` | number[] | `powerParams.modifiers[].additiveModifier` in order; which quantity they add to is not established | 0, 1, 2, 3, 4 | same | `powerParams.modifiers[]` |
| `defaultPowerDistribution` | object? | `poolsFillMin`, `coolerMin`, `poolsProportion`, `poolDefaultWeapons`, `poolDefaultEngines`, `poolDefaultShields` | true, 0.5 × 5 | true, 0.2 × 5 | `defaultPowerDistributionParams.powerDist*` / `poolDefault*` |
| `resources[]` | array | One per `networkResources[]` entry: `index` (position in the array; that it is the engine's resource order is an inference, no field ties position to an enum), `nameKey` (`name` without `@`), `containerResources[]` (`ResourceType` short names), `isShared`, `affectsItemFunctionality`, `itemMustBeOnline` | 10 entries; Power is the only one with `isShared` false; Coolant the only one with `affectsItemFunctionality` and `itemMustBeOnline` false; Fuel holds `PlasmaFuel` | Fuel holds `HydrogenFuel` | `networkResources[]` |

### `thrusterDefaults`

Thrusters have no fire path and so are never `items[]`. Their [temperature blocks](../datacore/item-resource-network.md#temperature-cooling-and-overheat-entitytemperature) are published here once instead of per row: `thrusters` is the number of ship records with `SCItemThrusterParams` and a temperature block, and `sets[]` lists each distinct block with `count`, most common first, sets of equal count in the order of their grouping key. Blocks are grouped on the whole raw temperature block (`_Pointer_` keys dropped, each heat entry's state pointer replaced by the state's name), not on the published fields only, so a patch that changes any field of one thruster's block, published or not, shows as a second set. A set publishes the fields below; a split on an unpublished field (for example `initialTemperature`, `internalTemperatureGeneration`, `signatureParams.temperatureToIR`) shows as two sets whose published fields are equal.

| Field | Type | Meaning | LIVE | PTU | Source (`SEntityPhysicsControllerParams.PhysType.temperature.`) |
|---|---|---|---|---|---|
| `thrusters` | number | Thruster records counted | 1485 | 1485 | |
| `sets[].count` | number | Records with this block | one set, 1485 | one set, 1485 | |
| `sets[].enabled` | bool? | `enable` | true | true | `enable` |
| `sets[].coolingForm` | string? | As `cooling.form` | `multiplier` | `multiplier` | `coolingEqualizationParams._Type_` |
| `sets[].coolingEqualizationMultiplier` | number? | The multiplier on a base cooling rate that is not in the DataCore | 1 | 1 | `coolingEqualizationParams.coolingEqualizationMultiplier` |
| `sets[].coolingEqualizationRate`, `.temperatureDifference` | number? | Rate form only | absent | absent | `coolingEqualizationParams.*` |
| `sets[].minCoolingTemperature` | number? | | 300 | 300 | `itemResourceParams.minCoolingTemperature` |
| `sets[].overheatEnabled` | bool? | | true | true | `itemResourceParams.enableOverheat` |
| `sets[].overheat` | object? | `warning`, `at`, `recovery` as the record holds them | 370, 525, 350 | same | `itemResourceParams.overheat*Temperature` |
| `sets[].misfireTemperature` | `{min, max}`? | | 370 – 525 | same | `misfireTemperatureRange` |
| `sets[].heatGenByState[]` | array | As item `heatGenByState` | `Online` / `Fuel` / 1 | same | `itemResourceParams.stateHeatGenerationValues[]` |
| `sets[].fireHazard` | bool? | | false | false | `fireHazard.enable` |
| `sets[].irSignatureEnabled` | bool? | Whether temperature makes IR signature | false | false | `signatureParams.enable` |
| `sets[].useParentRoomOccupant` | bool? | Use the parent's room for ambient conditions (inference from the name) | false | **true** | `useParentRoomOccupant` |

The system note counts 1,486 thruster temperature blocks; the 1,486th is a `MainThruster`-typed record without `SCItemThrusterParams`, which this grouping does not count.

### `summary`

Since the [item-resource-network](../datacore/item-resource-network.md) pass: `withMisfireParams` 418, `withDeathGas` 0 (both channels).

New counts: `withIgniter` 493, `withCriticalExplosion` 89, `rooms` 8, `extinguishers` 2, `fireHazardOffByType` (ship items that track temperature with the fire flag off: MainThruster 429, ManneuverThruster 949, UNDEFINED 108; they are counted, not listed), `burnableCargo` 1339 (carryables of type `Cargo` with temperature and the fire flag on), `bulletIgnitionOverrides` 0.


`rules` (0/1), `items` 526, `withIgniteRoll` 401, `withThermalDeathExplosion` 155, `withFireMisfire` 215, `withHitExplosion` 72, `byType` {Battery 6, Bomb 3, Cooler 84, ExternalFuelTank 31, FuelTank 2, GravityGenerator 3, JumpDrive 12, LifeSupportGenerator 12, Missile 67, PowerPlant 89, QuantumDrive 63, Radar 79, Shield 73, SpaceMine 2}.

### Example (LIVE, one item)

```json
{
  "name": "FoxFire",
  "nameKey": "item_Name_QRDV_ACAS_S01_Foxfire",
  "descriptionKey": "item_Desc_QRDV_ACAS_S01_Foxfire",
  "recordName": "EntityClassDefinition.QDRV_ACAS_S01_FoxFire_SCItem",
  "id": "dadc9318-d0f2-48c2-aad4-f2dd0c5f7fd3",
  "type": "QuantumDrive", "size": 1, "grade": 2, "manufacturer": "ACAS",
  "health": 120,
  "damageMultipliers": {"physical": 0.85, "energy": 0.85, "distortion": 1, "thermal": 0.1, "biochemical": 1, "stun": 1},
  "ignite": [{"state": "Destroyed", "belowHealthRatio": 0.01, "chance": 0.2, "strength": 100, "radius": 0.5}],
  "misfire": {"fireByLevel": [0, 0, 0, 1], "trigger": {"degradation": 1, "damage": 0.9, "heat": 0.6, "distortion": 0.6}, "window": {"min": 15, "max": 120}},
  "overheat": {"warning": 353, "at": 372, "recovery": 367},
  "misfireTemperature": {"min": 369, "max": 372},
  "temperature": {"enabled": true, "coolingEqualizationRate": 3.75, "temperatureDifference": 400, "heatGen": 0.95, "minCoolingTemperature": 308}
}
```

## Derived, estimated and curated values

No `Estimate` fields, no `_assumptions`, no curated sources. Values the domain computes rather than copies:

- `ignite[].chance`: the record's percentage divided by 100.
- `ignite[].belowHealthRatio`: joined from the state machine's `StateModifiers[].stateRanges` by state pointer.
- `misfire.fireByLevel`: a [weight share](../datacore/item-resource-network.md#misfires-entitycomponentmisfireparams), Σ weight of picks naming the fire effect ÷ Σ all weights, per level (fire.rs:865).
- `temperature.heatGen`: the largest `stateHeatGenerationValues[].baselineTemperatureChange` across states (one per state, e.g. a quantum drive's Online and Travelling; the code assumes only one is active, fire.rs:923).
- Explosion damage maps drop zero entries; `damageMultipliers` keeps all six.
- `heatGenByState[].state`: the state pointer resolved to the state's `name` through `ItemResourceComponentParams.states[]._Pointer_`.
- `misfireParams.levelCount` counts `misfireLevels[]`; `misfireParams.effects[].referenced` is true when any level pick or trigger condition's `misfireArray` points at the effect's `_Pointer_`; condition and pick `effects[]` resolve pointers to struct types.
- `thrusterDefaults.sets[]`: thruster temperature blocks grouped by equality of the whole raw block (pointers dropped, state pointers resolved to names), with counts; ties ordered by the block's canonical JSON.
- `cooling.form`: the struct type shortened to `rateAtDifference` or `multiplier`.

## Redaction

[Nothing](README.md#redaction). `game-fire.json` is not in `PROSE_FIELDS`. Items carry `nameKey` / `descriptionKey` only, no text beyond `name`.

## Consumers

- **MCsim** `persim/scripts/build_fire.py`:
  - `:282` needs [game-ships](game-ships.md), [game-ship-components](game-ship-components.md), `game-fire` and [game-weapons](game-weapons.md) in one data dir; `:285-288` aborts unless `game-ships._build == game-fire._build`.
  - `rules()` `:54` reads every `rules` field listed above by name.
  - `item_fire()` `:86` reads `health`, `damageMultipliers`, `ignite[]` (`state`, `belowHealthRatio`, `chance`, `strength`, `radius`), `deathExplosion`, `overheat` (`warning`, `at`, `recovery`), `misfireTemperature`, `temperature` (`coolingEqualizationRate`, `temperatureDifference`, `heatGen`, `minCoolingTemperature`, `enabled`) and `misfire` (`fireByLevel`, `trigger`, `window`). It treats the presence of `misfire` as "can start a fire by misfiring", which is why the fuller chain is a separate `misfireParams` and `misfire` was not widened. It reads `temperature.coolingEqualizationRate` without a guard, which is why `temperature` is still emitted only for the rate form.
  - `fire_index()` `:121` keys items by lower-cased `recordName` stem.
  - `explosives()` `:143` reads `hitExplosion` (falling back to `game-weapons` missile damage), `deathExplosion` and `size`.
  - `ships()` `:163` joins game-ships loadout slots to these items; parts without `health` are skipped.
- Contracts from [consumer-datasets](../plans/specs/consumer-datasets.md): `game-ships._build` must equal `game-fire._build` (publish writes one extract, so this holds). [Sections 1](../plans/specs/consumer-datasets.md#1-game-fire-fuel-tanks-mcsim) (fuel tanks) and [2](../plans/specs/consumer-datasets.md#2-game-fire-hit-detonation-for-explosives-mcsim) (`hitExplosion`) are built and in the LIVE data above; keep `hitExplosion` and the fuel-tank rows in that shape.
- No other checked consumer reads this file.

## Derivable data

The game data is CIG's: we don't add to it, we derive from it. More that the shipped records already hold:

The record-level reference is [fire](../datacore/fire.md): every fire struct in the DataCore on LIVE and PTU. Its twelve gaps are built into this dataset; the lists below predate that, and the items they name under `firehazardglobalparams.json` (curve fields, radiative factor, burn-rate curves, radiation absorption, smoke, `maxHeatReleaseRate`) are now read. Still unread: `FireHazardIgniteEvent.offset` is read only when non-zero, and resistance `Threshold` / `DamageCap` / `DamageCapLimit` (see [damage-health](../datacore/damage-health.md)).

### Fields the source records carry that the dataset does not read

From `firehazardglobalparams.json` (`extracted-data`, dated 2026-11-23, build 4.10.201.48085):

- `damageToHealth.curveAngle` 7.3 and `damageToHealth.curveOffset` 0.7. They sit beside `baseDamage` / `referenceHealth`, which MCsim already reads for player damage; the curve shape they define is not established, but a player-damage model is incomplete without them.
- `propagation.radiativeFactor` 0.3, `propagation.minimumHeatIntensityOutput` 5.0, `propagation.surfaceAreaBurnRateCurveVoxels` 1.0 and `surfaceAreaBurnRateCurveEntities` 1.0. Spread inputs next to the ones already read.
- `extinguishing.radiationAbsorption` 500.0.
- `smoke.dynamicPart` 100.0 and the gas records `smoke.defaultSmokeComposition` (`roomsystem/gascompositiontemplates/defaultsmoke.json`), `particulateMatter`, `waterVapor` (`roomsystem/gasparams/*`). [Smoke composition](../datacore/rooms-atmosphere.md#gases-and-compositions) is a join into `roomsystem` records the dataset does not read.
- `lightParams.maxHeatReleaseRate` 10000.0. Possibly the heat-release ceiling, but it sits in the light block; meaning not established.

Per item:

- `FireHazardIgniteEvent.offset` (Vec3, 0,0,0 on the FoxFire): where on the item the fire starts.
- `SHealthComponentParams.DamageResistances.<Type>Resistance.Threshold`, `DamageCap` and `DamageCapLimit` (all 0.0 on the FoxFire's `PhysicalResistance`), beside the `Multiplier` already read.

### Values computable with other datasets

- **Fire-relevant parts per ship** ([reverse link](../plans/specs/cross-dataset-derivations.md#d5-per-ship-totals-from-loadout--components)): join [game-ships](game-ships.md) `loadout` slots (`powerPlants`, `coolers`, `shields`, `quantumDrives`, `jumpDrives`, `radars`, `lifeSupport`, `fuelTanks`, `quantumFuelTanks`, `missiles`) to `items[]` by record stem, with counts. MCsim builds exactly this in `build_fire.py:163`. Its `SLOTS` (`build_fire.py:39`) also asks for a `batteries` slot, which [game-ships](game-ships.md) never writes (`Battery` items have no arm in `parse_loadout`); no LIVE vehicle record references a `BATT_*` item, so nothing is lost today. Bombs (3 `Bomb` items here) are not in game-ships `loadout` either, see [game-ships](game-ships.md). Publishing the per-ship list upstream would let other tools show "what can burn on this ship" without the join.
- **Hit vs death damage per explosive**: `hitExplosion` vs `deathExplosion` per missile, bomb and mine. MCsim computes both totals in `explosives()`; the 67 missile hit totals equal [game-weapons](game-weapons.md) `missiles[].damageTotal` ([consumer-datasets section 2](../plans/specs/consumer-datasets.md#2-game-fire-hit-detonation-for-explosives-mcsim)).
- **Time to overheat** (estimate): `temperature.heatGen` with the [cooling law](../datacore/item-resource-network.md#what-the-records-say-about-the-cooling-law) (`coolingEqualizationRate`, `temperatureDifference`, `minCoolingTemperature`) and `overheat.at`. MCsim's comment at `build_fire.py:104` reads it as dT/dt = rate × (Tenv − T) / diff; that law is MCsim's reading, not stated by the record, so any time-to-overheat figure is an estimate.
- **Self-repair after a fire**: [game-ship-components](game-ship-components.md) `durability.selfRepair` joined by record stem (MCsim already joins `selfRepair` and `distortionMax` at `build_fire.py:196-210`).

### Parse gaps

- **Ship internal tanks.** 340 tanks (183 `FuelTank`, all 157 `QuantumFuelTank`, each ship's `HTNK_*` / `QTNK_*`) have no `SHealthComponentParams`, so they are not listed ([consumer-datasets section 1](../plans/specs/consumer-datasets.md#1-game-fire-fuel-tanks-mcsim)). That is the records, not the parse: there is nothing to read.
- **Placeholder names.** 61 of 526 items are `isTemplate` (the three gravity generators, `GRGN_S00/S01/S03_Template`, are all templates) (e.g. `MISC_FuelRefinery_L`, `BATT_AMRS_S00_FortCell`); MCsim falls back to its own `pretty()` names. game-ship-components or the string table may hold nothing better either.
- **Only "Destroyed" ignites.** Every LIVE `ignite[]` entry is on the `Destroyed` state. The parser reads any state, so this reflects the records.
- **Manufacturer missing** on 55 items, most of them placeholder-named templates.
- **Multiplier-form rows have no `temperature`.** `temperature` exists only for the rate form of cooling, because MCsim reads `temperature.coolingEqualizationRate` unconditionally. The multiplier-form items (missiles, bombs, mines, tanks, jump drives) carry their form in `cooling` and the jump drives' heat entries (`Idle` → Power, 0.0) in `heatGenByState`; the multiplier form has no rate or temperature difference to publish.
- **Empty [misfire](../datacore/item-resource-network.md#misfires-entitycomponentmisfireparams) shells.** 17 ship records carry an `EntityComponentMisfireParams` with no condition, level or effect (15 relays, `Fuse_subItem_standard`, `ARGO_ATLS_Battery`), and the 3 gravity generators carry the same empty shell. They get no `misfireParams`, and the relays and fuse are not listed.

Related specs: [consumer-datasets](../plans/specs/consumer-datasets.md) sections 1–3, [tool-data-sync](../plans/specs/tool-data-sync.md) step 6, [rust-pipeline](../plans/specs/rust-pipeline.md).

## Related

- [fire](../datacore/fire.md): every fire struct in the DataCore, the record-level reference for this file
- [item-resource-network](../datacore/item-resource-network.md): misfires, heat by state, the cooling law and the `network` constants
- [rooms-atmosphere](../datacore/rooms-atmosphere.md): room classes, gases and the oxygen a fire needs
- [damage-health](../datacore/damage-health.md): health pools, resistances and death explosions
- [game-ships](game-ships.md): loadout slots joined to `items[]`, and `fireParts`
- [game-ship-components](game-ship-components.md): the same ship items with their stats and `selfRepair`
- [game-weapons](game-weapons.md): missile damage totals that `hitExplosion` matches
- [game-ordnance](game-ordnance.md): missiles, bombs and mines with the same explosion block
- [game-atmosphere](game-atmosphere.md): the published gas rules, compositions and room classes
- [consumer-datasets](../plans/specs/consumer-datasets.md): sections 1 and 2, fuel tanks and `hitExplosion`
