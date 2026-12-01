---
title: "Item resource network: power, coolant, heat, fuel, life support, misfires and wear"
tags: [docs, datacore]
updated: 2026-11-30
---

# Item resource network: power, coolant, heat, fuel, life support, misfires and wear

The item resource network is the system that moves power, coolant, fuel, quantum fuel, shield charge and life support between the items fitted to a vehicle or a station, and decides from that how well each item works. One global record names the resources and a few network-wide constants. Everything else is on the item records: an `ItemResourceComponentParams` component lists the item's states and what each state consumes, generates, converts or stores; the `temperature` block inside the physics controller holds heat generation, cooling and overheat; `EntityComponentMisfireParams` holds the misfire chain; `SDegradationParams` holds wear; `SDistortionParams` holds distortion. The fire side (ignition, fire areas, rooms, gases, extinguishing) is in [fire](fire.md) and is only referenced here.

All counts are LIVE 4.10.201.48085 unless a PTU 5.0.202.46035 figure is given. Record paths are relative to `libs/foundry/records/`.

## Records

| What | Where | Root or host struct | LIVE | PTU |
|---|---|---|---|---|
| Network constants | `itemresourcenetwork/itemresourcenetworkglobal.json` | `ItemResourceNetworkGlobal` | 1 | 1 |
| Per-item states and deltas | `entities/**`, component `ItemResourceComponentParams` | `EntityClassDefinition.Components[]` | 4,487 | 4,483 |
| Item states | inside the component | `ItemResourceState` | 4,610 | 4,606 |
| Temperature block | `SEntityPhysicsControllerParams.PhysType.temperature` | `EntityTemperature` | 20,455 (3,226 with `enable` true) | 21,338 (3,232) |
| Heat generation entries | `temperature.itemResourceParams.stateHeatGenerationValues[]` | `EntityTemperatureResourceHeatGeneration` | 1,886 | 1,886 |
| Misfire component | `entities/**` | `EntityComponentMisfireParams` | 438 | 438 |
| Wear component | `entities/**` | `SDegradationParams` | 2,232 | 2,247 |
| Distortion component | `entities/**` | `SDistortionParams` | 1,287 | 1,303 |
| Weapon misfire definitions | `weaponmisfiredef/*.json` | `WeaponMisfireDef` | 5 | 5 |
| Game-mode switches | `gamemode/*.json`, `SStandardParams.resourceNetworkParams` | `ResourceNetworkParams` | 24 | 24 |
| Power pools per vehicle | `SItemPortContainerComponentParams` | `ResourceNetworkPowerPoolSetup` | 17,125 | 18,242 |
| Legacy heat connection | `entities/**` | `EntityComponentHeatConnection` | 3 | 4 |
| Legacy power connection | `entities/**` | `EntityComponentPowerConnection` | 5 | 6 |

Item counts by `AttachDef.Type` among records that carry `ItemResourceComponentParams` (LIVE): ManneuverThruster 949, Seat 468, MainThruster 429, FlightController 277, Door 257, SeatDashboard 231, WeaponGun 196, FuelTank 188, QuantumFuelTank 157, MissileLauncher 151, ShieldController 146, Display 140, TurretBase 129, UNDEFINED 111 (108 of them thrusters), PowerPlant 90, Cooler 84, Radar 79, Shield 73, QuantumDrive 63, ExternalFuelTank 31, WeaponMining 24, Relay 18, LifeSupportGenerator 13, JumpDrive 12, Battery 7, GravityGenerator 3, LifeSupportVent 2.

## Network constants (`ItemResourceNetworkGlobal`)

| Field | Type | LIVE value | Meaning | In a dataset? |
|---|---|---|---|---|
| `networkResources[]` | 10 × `ItemResourceCompositionMap` | see next table | One entry per network resource, addressed by position | [game-fire](../datasets/game-fire.md) `network.resources[]` |
| `resourcePairs[]` | 7 × `ItemRoomResourcePair` | Ammonia, Argon, Helium, CarbonDioxide, Oxygen, Nitrogen, Methane | Maps a `ResourceType` gas to a `roomsystem/gasparams` record, so a gas held by an item can become room gas | No |
| `itemResourceTypeData[]` | 4 × `ItemResourceTypeData` | All, Vent, Relay, Light | UI filter categories (`resourceTypeName` is a localisation key) | No |
| `maxPowerToCoolantRatio` | float | 2.5 | Meaning not established. Inference from the name and from every coolant consumer carrying a zero amount with a dynamic override: an upper bound on power served per unit of coolant, or the reverse | game-fire `network.maxPowerToCoolantRatio` |
| `thrusterCoolantMultiplier` | float | 1.0 | Scales thruster coolant demand (inference from the name); 1.0 is neutral | game-fire `network.thrusterCoolantMultiplier` |
| `powerBaseConversionRate` | float | 1.0 | Meaning not established; 1.0 is neutral | game-fire `network.powerBaseConversionRate` |
| `powerParams.modifiers[]` | 5 × `ItemResourceNetworkPowerModifier` | `additiveModifier` 0, 1, 2, 3, 4 | Five steps of an additive modifier; which quantity they add to is not established | game-fire `network.powerModifiers` |
| `defaultPowerDistributionParams.powerDistPoolsFillMin` | bool | true | Default power distribution fills each pool's minimum first (inference from the name) | game-fire `network.defaultPowerDistribution` |
| `…powerDistCoolerMin` | float | 0.5 | Default share for coolers | game-fire `network.defaultPowerDistribution` |
| `…powerDistPoolsProportion` | float | 0.5 | Default share for the pools | game-fire `network.defaultPowerDistribution` |
| `…poolDefaultWeapons` / `poolDefaultEngines` / `poolDefaultShields` | float | 0.5 each | Default fill of the three pools | game-fire `network.defaultPowerDistribution` |
| `misfireRepairGracePeriod` | float | 1.5 | Seconds after a repair during which no misfire starts (inference from the name; unit not stated) | game-fire `network.misfireRepairGracePeriod` |
| `uiParams` | `ItemResourceNetworkUIParams` | 194 per-type icon rows, `healthRanges` [0.8, 0.25, 1e-08, 0.0], `wearRanges` [0.0, 0.6, 0.8, 1.0] | Engineering-screen presentation. The two range lists are the only place the records put thresholds on health and wear ratios; they drive UI state, not stated to drive gameplay | No |

### Resource types and which are shared

`networkResources[]` has ten entries and carries three flags per resource. The entry order is the engine's resource enumeration; the names below come from each entry's `name` key and `containerResources`. `ItemResourceDeltaAmount.resource` uses the strings `Power`, `Fuel`, `Coolant`, `Shield`, `QuantumFuel`, `LifeSupport` and `CPU` (5,914 deltas: Fuel 2,272, Coolant 1,954, Power 1,030, QuantumFuel 398, Shield 219, LifeSupport 40, CPU 1).

| # | `name` | `containerResources` | `isShared` | `affectsItemFunctionality` | `itemMustBeOnline` |
|---|---|---|---|---|---|
| 0 | `@RN_resource_Power` | Electricity | **false** | true | true |
| 1 | `@RN_resource_Fuel` | PlasmaFuel (PTU: HydrogenFuel) | true | true | true |
| 2 | `@RN_resource_Coolant` | cold | true | **false** | **false** |
| 3 | `@RN_resource_Shield` | none | true | true | true |
| 4 | `@RN_resource_Gravity` | none | true | true | true |
| 5 | `@RN_resource_QuantumFuel` | QuantumFuel | true | true | true |
| 6 | `@LOC_EMPTY` | none | true | true | true |
| 7 | `@RN_resource_Gas` | CarbonDioxide, Oxygen, Nitrogen, Argon, Methane | true | true | true |
| 8 | `@LOC_EMPTY` | none | true | true | true |
| 9 | `@LOC_EMPTY` | LifeSupport | true | true | true |

Power is the only resource with `isShared` false. Coolant is the only resource that does not affect item functionality and does not need the item online. Inference from the flag names: a shared resource is drawn from one common supply by every consumer, while power is assigned to each consumer separately (the power segments below); a coolant shortfall does not reduce an item's output directly, it acts through temperature. Entries 6 and 8 are unnamed; entry 9 is LifeSupport by its container resource, and CPU (one delta, `CommsController`) is one of the unnamed two. `RelayFilterParams.allowedResources` (3 records) is a list of ten booleans in the same order.

## Item states and deltas (`ItemResourceComponentParams`)

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `isResourceNetworked` | bool | true ×4,487 | Constant | No |
| `isRelay` | bool | true ×25 (Relay 18, FuelTank 5, Cargo 2) | The item passes resources on | No |
| `filterParams` | `RelayFilterParams`? | null ×4,484 | Which of the ten resources a relay passes | No |
| `isConnectedToRoom` | bool | true ×2 (`Room_RN`, `Room_RN_Cockpit`, both `LifeSupportVent`) | Item exchanges with its room | No |
| `wirelessConnection` | bool | false ×4,487 | Constant | No |
| `states[]` | `ItemResourceState` | 0–4 per item | See below | [game-ship-components](../datasets/game-ship-components.md) `states[]` (all states); `power`, `em`, `ir` and outputs from `Online` |
| `controlParameters`, `controlBlocks` | list | empty ×4,487 | Unused | No |
| `defaultPriority` | int | 50 ×3,748, 100 ×340, 52 ×220, 30 ×84, 10 ×62, others ≤16 | Priority when a resource is short. Fuel and quantum fuel tanks 100, coolers 30, quantum drives 10. Which end wins is not stated | Yes (game-ship-components `powerPriority`) |
| `functionalityModifiers`, `powerPlantOverride` | — | null ×4,487 | Unused | No |
| `selfRepair.maxRepairCount` | int | 1 ×4,487 | Constant | Yes (`durability.selfRepair.count`) |
| `selfRepair.timeToRepair` | float | 8.23–4,060 | Seconds for the self-repair | Yes (`durability.selfRepair.seconds`) |
| `selfRepair.healthRatio` | float | 0.2 ×4,487 | Constant; the same 0.2 appears as `healthCancelRatio` on power-plant explosions | Yes |
| `repairRestoreRatio` | float | 0.1 ×4,487 | Constant | Yes |

`ItemResourceState` fields: `name`, `deltas[]`, `linkedInteractionStates[]` (131, ties a resource state to an interaction state), `signatureParams` (`EMSignature` / `IRSignature`, each `nominalSignature`, `decayRate` 0.15 ×9,136 or 0.5 ×84, `functionalityCurve` null ×9,220) and `powerRanges`. State names: Online 4,172, Idle 198, Travelling 63, Closed / Open / Pumping 31 each, empty 27, Default 21, Transiting 12, Powered / Unpowered / PowerConnection 3 each. Other structs point at a state through its `_Pointer_` (heat generation entries, misfire effects, fuel tank params).

### Delta kinds

| Struct | Count | Fields that matter | Meaning |
|---|---|---|---|
| `ItemResourceDeltaConsumption` | 4,652 | `consumption {resource, resourceAmountPerSecond}`, `minimumConsumptionFraction`, `dynamicAmountOverride` | The state draws a resource. The override, when present, replaces the authored amount at run time |
| `ItemResourceDeltaGeneration` | 96 | `generation`, `composition`, `noOverGeneration` false ×96 | The state produces a resource |
| `ItemResourceDeltaConversion` | 169 | `consumption`, `generation`, `minimumConsumptionFraction` (0.25–1.0, never 0) | One resource in, another out (cooler, shield, life support) |
| `ItemResourceDeltaStorage` | 414 | `consumption` (fill rate), `generation` (drain rate), `discharge`, `dynamicResourceOverride` | Tank or battery |
| `ItemResourceDeltaNetworkReflection` | 1,472 | `resource` Power ×1,472, `binaryEvaluation` true ×1,256 | The item consumes nothing; it mirrors whether the network has power. Seats, doors, dashboards, displays, turret bases, missile racks |

Dynamic overrides are structs with no fields; they select code. `ItemResourceDynamicAmountCoolant` 1,865, `…ThrusterFuel` 1,763, `…QuantumTravelFuel` 63, `…FuelNozzleFuel` 18, `…JumpTravelFuel` 12, `…LifeSupport` 4, and `ItemResourceDynamicResourceFuelTank` 62 on storage. `dynamicConversionModifier`, `generationModifiers`, `dynamicCompositionOverride` and `transferModifiers` are null on every record.

Amount units are four structs: `SPowerSegmentResourceUnit.units` (integer power segments, 687), `SStandardResourceUnit.standardResourceUnits` (float, 5,691), `SCentiResourceUnit.centiResourceUnits` (1 ×1,486, only on the thruster fuel placeholder) and `SMicroResourceUnit.microResourceUnits` (3–56, quantum fuel). The scale between them is implied by the names only.

### State to power, coolant and fuel, per item type

All rows are LIVE and the same on PTU unless noted.

| Type (n) | States and deltas | Authored numbers |
|---|---|---|
| PowerPlant (89 flight items) | `Online`: generate Power; consume Coolant (dynamic) | 10–10,000 segments generated (20 distinct); coolant amount 0.0 |
| Cooler (84) | `Online`: convert Power → Coolant | 0–6 segments in; 14–102 standard units of Coolant out; `minimumConsumptionFraction` 0.25–1.0 |
| Shield (73) | `Online`: convert Power → Shield; consume Coolant (dynamic) | 0–6 segments; Shield 228–232,320 per second (PTU 296.4–290,400) |
| Radar (70 of 79) | `Online`: consume Power; consume Coolant (dynamic) | 2–12 segments; fraction 0.125–1.0 |
| QuantumDrive (63) | `Online`: consume Power, Coolant (dynamic). `Travelling`: the same plus QuantumFuel (dynamic) | Power 0–11 in **standard** units, not segments, fraction 1.0; quantum fuel placeholder 4–56 micro units |
| LifeSupportGenerator (12) | `Online`: convert Power → LifeSupport; consume Coolant (dynamic) | 1–5 segments; 0.033–1.69 LifeSupport per second |
| Battery (6) | `Online`: store Power; consume Coolant (dynamic) | fill and drain 0–2 segments |
| JumpDrive (12) | `Idle`: network reflection. `Transiting`: consume QuantumFuel (dynamic) | amounts 0.0 |
| GravityGenerator (3) | `Online`: consume Power; consume Coolant (dynamic) | 1–3 segments, fraction 1.0 |
| Main / maneuvering thrusters (1,486 with the UNDEFINED ones) | `Online`: consume Fuel (dynamic), consume Coolant (dynamic) | Fuel placeholder 1 centi unit, fraction 1.0 (0.0 on three Gladius thrusters); no Power delta at all |
| FlightController (277) | `Online`: consume Power; consume Fuel (dynamic, amount 0.0) | 2–10 segments; fraction 0.1–0.5, which is one segment on every record |
| WeaponGun (193) | `Online`: consume Power | 0.1–5.6 standard units; fraction 0.0 ×132, 1.0 ×61; no Coolant delta |
| ShieldController (146) | `Online`: consume Shield | 1,000,000 per second, fraction 0.0: takes whatever the generators supply |
| FuelTank (188) / QuantumFuelTank (157) | `Online`: store | Fuel fill 10 / drain 10; QuantumFuel 0.25 / 0.25 |
| ExternalFuelTank (31) | `Closed`: nothing. `Open`: drain 1.15, `discharge` true. `Pumping`: fill 1.15 | `SCItemFuelTankParams.openState` / `closedState` / `pumpingState` point at these |
| LifeSupportVent (2) | `Maintaining`: consume LifeSupport 0.1. `Storing`: generate 0.1. `Purging`: reflection | all dynamic |

Three things follow from the table. First, every coolant consumer is authored as 0.0 with the dynamic override, so no record states how much coolant an item needs; only supply (cooler output) is a number. Second, power for components is counted in whole segments, while guns and quantum drives use fractional standard units. Third, thrusters do not draw power; their flight controller does.

### Power ranges (`PowerRangeParams`)

Each state has `powerRanges.low`, `.medium`, `.high`, each a `ResourceRangeParams {start, modifier, registerRange}`. Values: `modifier` is 0.7, 0.85, 1.0 on 377 states (coolers, shields, radars, quantum drives, life support, gravity generators) and 1.0, 1.0, 1.0 on the other 4,233; `start` is 0–8; `registerRange` is true on 579 ranges. On `SHLD_GODI_S01_AllStop_SCItem` (3 segments) the ranges start at 1, 2, 3; on a 6-segment shield they start at 1, 4, 6. Inference from the layout: `start` is the number of assigned segments at which a band begins and `modifier` scales output in that band, so a shield at one of three segments works at 0.7. `registerRange` false with `start` 0 marks a band the item does not have. The record does not say what the modifier multiplies. `minimumConsumptionFraction × segments` is often but not always the first registered `start` (57 of 157 cooler and shield states), so the two are separate inputs.

### Power pools

`ResourceNetworkPowerPoolSetup.itemPools[]` on a vehicle's port container lists `DynamicPowerPool {itemType, maxItemCount}` (6,628; Shield, TractorBeam, TowingBeam, WeaponMining, SalvageHead ×1,104 each with `maxItemCount` −1, FlightController ×1,064 with 2) and `FixedPowerPool {itemType WeaponGun, poolSize}` (1,146; 4 ×503, 6 ×264, 10 ×156, 8 ×139). These are the weapons, engines and shields pools that `defaultPowerDistributionParams` fills. `maxDefaultDistribution` is true on 53.

Example, trimmed from `entities/scitem/ships/shieldgenerator/shld_godi_s01_allstop_scitem.json`:

```json
{"_Type_": "ItemResourceState", "name": "Online",
 "deltas": [
  {"_Type_": "ItemResourceDeltaConversion", "minimumConsumptionFraction": 0.3333333,
   "consumption": {"resource": "Power", "resourceAmountPerSecond": {"_Type_": "SPowerSegmentResourceUnit", "units": 3}},
   "generation": {"resource": "Shield", "resourceAmountPerSecond": {"_Type_": "SStandardResourceUnit", "standardResourceUnits": 602.0}}},
  {"_Type_": "ItemResourceDeltaConsumption", "minimumConsumptionFraction": 0.0,
   "consumption": {"resource": "Coolant", "resourceAmountPerSecond": {"_Type_": "SStandardResourceUnit", "standardResourceUnits": 0.0}},
   "dynamicAmountOverride": {"_Type_": "ItemResourceDynamicAmountCoolant"}}],
 "powerRanges": {"low": {"start": 1, "modifier": 0.7, "registerRange": true},
                 "medium": {"start": 2, "modifier": 0.85, "registerRange": true},
                 "high": {"start": 3, "modifier": 1.0, "registerRange": true}}}
```

## Temperature, cooling and overheat (`EntityTemperature`)

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `enable` | bool | true ×3,226 of 20,455 | The item has a simulated temperature | [game-fire](../datasets/game-fire.md) `temperature.enabled` |
| `initialTemperature` | float | −1.0 ×20,455 | Constant; a sentinel | No |
| `coolingEqualizationParams` | one of two structs | `CoolingEqualizationMultiplier {coolingEqualizationMultiplier 1.0}` ×20,046; `CoolingEqualizationRateAtTemperatureDifference {coolingEqualizationRate 3.75, temperatureDifference 400.0}` ×409 | How fast the item moves toward its surroundings. Both forms hold one value set across every record | game-fire `temperature.coolingEqualizationRate`, `.temperatureDifference` (rate form only); `items[].cooling {form, multiplier}` (both forms) |
| `signatureParams` | `EntityTemperatureSignature` | `enable` true ×328; `minimumTemperatureForIR` 250–333; `temperatureToIR` 0–13 | IR signature from temperature | No |
| `misfireTemperatureRange` | `Range` | components: `[overheat − 3, overheat]`; thrusters `[370, 525]`; default `[370, 600]` | Temperature span over which the heat input to the misfire chain rises (inference; see the misfire section) | game-fire `misfireTemperature` |
| `internalTemperatureGeneration` | float | 0.0 ×20,455 | Unused | No |
| `fireHazard` | `EntityFireHazard` | see [fire](fire.md) | | game-fire |
| `useParentRoomOccupant` | bool | false ×20,455 (PTU: true ×1,486) | Use the parent's room for ambient conditions (inference from the name) | No |
| `itemResourceParams.poweredAmbientCoolingMultiplier` | float | 1.0 ×20,455 | Constant | No |
| `…minOperatingTemperature` | float | 0.0 ×20,455 | Constant | No |
| `…minCoolingTemperature` | float | 300 ×20,146, 303 ×269, 308 ×39, 810 ×1 | Coolant does not cool the item below this (inference from the name) | game-fire `temperature.minCoolingTemperature` |
| `…enableOverheat` | bool | true ×1,740 | The overheat state exists for this item | game-fire `items[].overheatEnabled` (and gate for `overheat`) |
| `…overheatTemperature` | float | 0–900 | Overheat threshold, kelvin by magnitude | game-fire `overheat.at` |
| `…overheatWarningTemperature` | float | 370 ×20,041; components 353–413 | Warning threshold | game-fire `overheat.warning` |
| `…overheatRecoveryTemperature` | float | 0–580 | Temperature at which an overheated item recovers | game-fire `overheat.recovery` |
| `…stateHeatGenerationValues[]` | `EntityTemperatureResourceHeatGeneration {state, resource, baselineTemperatureChange}` | 1,886 entries; `resource` Fuel ×1,486, Power ×400 | Heat generated while the item is in `state`, tied to `resource` | game-fire `temperature.heatGen` (max over states; the resource and the state are dropped) and `items[].heatGenByState[]` (both kept) |
| `…degradationTemperatureMultipliers` | list | empty ×20,455 | Unused | No |

### Heat generation by state

`state` points at one of the item's `ItemResourceState` entries, so heat is generated only in that state. `resource` names the resource the heat follows. Inference from the name `baselineTemperatureChange` and from the pairing with a resource: the value is the temperature change per second at full use of that resource, scaled by actual use. The unit is not stated.

| Type | State → resource | `baselineTemperatureChange` |
|---|---|---|
| PowerPlant (89) | Online → Power | 0.45–1.0 (16 distinct) |
| Shield (73) | Online → Power | 0.45–1.1 |
| Radar (79) | Online → Power | 0.45–0.9; 0.72 ×54 |
| QuantumDrive (63) | Online → Power and Travelling → Power, same value in both | 0.45–1.0 |
| LifeSupportGenerator (12) | Online → Power | 0.8 ×10, 0.5 ×2 |
| Battery (6) | Online → Power | 10.0 ×4, 12.5 ×2 |
| GravityGenerator (3), JumpDrive (12) | Online / Idle → Power | 0.0 |
| Thrusters (1,486) | Online → **Fuel** | 1.0 ×1,486 |
| Cooler (84) | none | — |

A quantum drive generates the same heat spooled-idle and travelling as far as this block goes. `QuantumDriveHeatParams` (63 records, `preRampUpThermalEnergyDraw` … `postRampDownThermalEnergyDraw`, 101–9,500,000) is a second set of heat numbers on the [drive params](quantum-flight.md#quantum-drive) from the older heat model; whether it still acts is not established.

### Thresholds

Within the flight components the thresholds come in fixed sets tied to `baselineTemperatureChange`: (0.72, min cooling 303, warning 373, recovery 399, overheat 405) on 79 items, (0.8, 303, 373, 378, 383) on 34, (0.45, 303, 413, 447, 453) on 31, (0.76, 303, 373, 389, 394) on 22. Recovery is above warning on most components and 4–6 K below overheat, so an overheated item returns after a small drop. Hotter-running items (higher heat generation) have lower overheat thresholds.

Which items have the model switched on:

| Type | `enable` | `enableOverheat` | Note |
|---|---|---|---|
| Thrusters (1,486) | true | true | Overheat 525, warning 370, recovery 350, min cooling 300 on every one |
| Shield 73, Radar 79, QuantumDrive 63, LifeSupportGenerator 12, Battery 6, GravityGenerator 3 | true | true | |
| PowerPlant 88 | true | **false** | Temperature is simulated and feeds misfires and IR, but the overheat state is off. `overheatTemperature` is still filled (363–825) and equals the top of the misfire range on 84 of 93 records |
| Cooler 84 | **false** | false | No temperature at all; the thresholds on the record (overheat 525–900) are inert |
| JumpDrive 12 | **false** | true | Temperature off, so the overheat flag cannot act (inference) |
| Missile 67, Bomb 3, SpaceMine 2 | true | false | See [fire](fire.md) and the [ordnance note](ordnance-sensors.md) |
| Everything else with the block (guns, doors, seats, tanks) | false | false | Default values 450 / 370 / 350, misfire range 370–600 |

### What the records say about the cooling law

[MCsim](../consumers/mcsim.md) reads the cooling law as dT/dt = rate × (Tenv − T) / diff. The records support less than that.

- Stated: the struct is named `CoolingEqualizationRateAtTemperatureDifference` and holds `coolingEqualizationRate` 3.75 and `temperatureDifference` 400.0. That is one point: the equalization rate is 3.75 when the temperature difference is 400. The unit of the rate is not stated. Both numbers are the same on all 409 records (89 power plants, 84 coolers, 79 radars, 73 shields, 63 quantum drives, 12 life support, 6 batteries, 3 gravity generators), so they are a class default, not a per-item stat.
- Not stated: the shape between that point and zero. Linear through the origin ([MCsim](../consumers/mcsim.md)'s form, 0.009375 per second per kelvin) is the simplest curve through one point and is an assumption. Not stated either: what the difference is measured against (room air, the ship, `minCoolingTemperature`), and how coolant enters. `poweredAmbientCoolingMultiplier` 1.0 says ambient cooling and powered (coolant) cooling are separate terms.
- The other 20,046 records, including every thruster, use `CoolingEqualizationMultiplier` 1.0: a multiplier on a base rate that is not in the DataCore. A thruster's cooling curve cannot be built from records.
- A consistency check on the linear form, with the environment set to `minCoolingTemperature`: steady state is T = Tmin + heat × 400 / 3.75. Of 324 components with temperature enabled and the rate form, 93 would reach their overheat temperature with no coolant and 231 would not (for example 0.72 → 379.8 K against overheat 405; 0.45 → 351 K against 453). Batteries (10–12.5) would run to over 1,300 K. So under MCsim's reading most components can never overheat from their own baseline heat, which either means the reading is incomplete (heat scales above baseline, or ambient is hotter) or that overheat is meant to need an outside cause. The records do not settle which.

A time-to-overheat figure is therefore an estimate with three free assumptions: the curve shape, the reference temperature and the coolant term.

Example, trimmed from `entities/scitem/ships/quantumdrive/qdrv_arcc_s01_burst_scitem.json`:

```json
{"_Type_": "EntityTemperature", "enable": true, "initialTemperature": -1.0,
 "coolingEqualizationParams": {"_Type_": "CoolingEqualizationRateAtTemperatureDifference",
   "coolingEqualizationRate": 3.75, "temperatureDifference": 400.0},
 "itemResourceParams": {"minCoolingTemperature": 303.0, "enableOverheat": true,
   "overheatTemperature": 394.0, "overheatWarningTemperature": 373.0, "overheatRecoveryTemperature": 389.0,
   "stateHeatGenerationValues": [
     {"state": "→ Online", "resource": "Power", "baselineTemperatureChange": 0.76},
     {"state": "→ Travelling", "resource": "Power", "baselineTemperatureChange": 0.76}]},
 "misfireTemperatureRange": {"minimum": 391.0, "maximum": 394.0}}
```

### Legacy heat and power connections

`EntityComponentHeatConnection` (3 LIVE, 4 PTU) and `EntityComponentPowerConnection` (5 LIVE, 6 PTU) are the previous heat and power model. They survive on two Constellation missile racks (`entities/scitem/ships/missile_racks/rsi/mrck_s06_rsi_constellation_mk5_left.json` and `_right`), two Tiburon remote turret seats (power only) and a base-building crafting-bench cargo grid (PTU adds its 1 SCU variant). The heat struct holds one value set on all three (`ThermalEnergyBase` 10, `ThermalEnergyDraw` 20, `SpecificHeatCapacity` 13, `Mass` 200, `MaxCoolingRate` 1.0, `OverheatTemperature` 370, `RecoveryTemperature` 350, `MisfireMinTemperature` 370, `MisfireMaxTemperature` 600), the same defaults the new block carries on unconfigured items. The power struct's `MisfireEvents` (`SMisfireEvents`: Minor, Major, Critical lists) are empty on all. `SCItemCoolerControllerParams` (1 record, the same thermal field names) looks like the same generation (inference). None of this should be read by a dataset.

## Misfires (`EntityComponentMisfireParams`)

438 records, identical on PTU: PowerPlant 89, Cooler 84, Radar 79, Shield 73, QuantumDrive 63, Relay 15, LifeSupportGenerator 12, JumpDrive 12, Battery 6, GravityGenerator 3, fuses 2 (`entities/scitem/ships/subitem/fuses/`), and 0 on thrusters, guns, tanks and flight controllers.

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `itemLocId` | loc | `@item_TypeShield` ×73, `@item_TypeLifeSupportGenerator` ×1, placeholder ×364 | Item name in the warning | No |
| `minWindowLength` / `maxWindowLength` | float | 15 / 120 ×365; 45 / 600 ×73 (shields) | Bounds of the time window in which one misfire roll happens (inference; seconds by magnitude) | Yes (`durability.misfireWindow`, [game-fire](../datasets/game-fire.md) `misfire.window`) |
| `triggerConditions[]` | 0–2 of three structs | below | What makes the item eligible | game-fire `misfireParams.conditions[]` (all entries, on 418 items); `misfire` reads the first entry's four numbers, only on items with a fire misfire |
| `misfireLevels[]` | 0–4 × `SMisfireLevelParams` | below | Per severity level, the weighted effects to pick from | game-fire `misfire.fireByLevel`; `misfireParams.levelCount`, `levels` |
| `misfires[]` | 0–5 effects | below | The effect objects the levels and conditions point at | game-fire `misfireParams.effects[]`; `misfire` detects `SFireMisfireEffect` only |

Trigger condition structs:

| Struct | Count | Fields | Values |
|---|---|---|---|
| `SMisfireStatCondition` | 412 | `degradation`, `damage`, `heat`, `distortion` | 1.0, 0.9, 0.6 (0.8 on the 73 shields), 0.6. One value set per item class |
| `SMisfireCriticalItemStateCondition` | 89 (power plants only) | `criticalConditions[]`, `misfireArray[]` | `["Damage"]` on all; the array points at the item's `SHostExplosionEffect` on 82 and is null on 7 |
| `SMisfireFunctionalityCondition` | 6 (batteries only) | `functionalityMin` 0.0, `minTimeForTrigger` 60.0, `meanTimeForCondition` 1.0, `misfireArray` | The array is `[null]` on 5 and `[null, null]` on 1, so the condition has no effect to fire |

The four `SMisfireStatCondition` numbers are not labelled as thresholds or as weights. Two readings fit: each is the ratio of that stat (wear, missing health, heat, distortion) above which misfires start, or each is that stat's weight in a combined misfire chance. `degradation` 1.0 would mean "only at full wear" under the first reading and "full weight" under the second. Meaning not established; the simulator must pick one and say so.

Effects:

| Struct | Count | Fields | Values |
|---|---|---|---|
| `SFireMisfireEffect` | 215 (Radar 79, Shield 73, QuantumDrive 63) | none besides `effectTrigger`, `effectTag` (null) | Starts a fire; the fire itself is in [fire](fire.md) |
| `SHostExplosionEffect` | 89 (power plants) | `explosionChance` 0.05 ×89; `explosionCountdown` 20–854; `healthCancelRatio` 0.2 ×89; `degradationAdditionalRollsFactor` 0.0 ×89; `criticalMalfunctionStates {safeState, selfDestructState, criticalMalfunctionState}` | The three state pointers resolve to interaction states named `Safe`, `SelfDestruct` and `CriticalMalfunction` on the same item |
| `SLegacyMisfireEventParams` | 292 (4 on each of 73 shields) | `uiSeverity`, `duration`, `itemParams {regenReductionRatio, healthReductionRatio}`, `warningLocId` | Minor: 5 s, 0.0 / 0.0. Major: 5 s, 0.3 / 0.6. Major: 8 s, 0.6 / 0.3. Critical: 15 s, 0.9 / 0.6 |

### The chain per item type

`misfireLevels` is a positional list. No field names the levels; the shield's legacy events use Minor, Major and Critical, and the legacy struct `SMisfireEvents` has the same three lists, so with four entries the likely order is none, minor, major, critical (inference). Each level has a `misfireProbabilityArray` of `{weight, misfireArray}` picks.

| Type | Trigger | Window | Levels | Effect |
|---|---|---|---|---|
| Radar 79, QuantumDrive 63 | stat condition 1.0 / 0.9 / 0.6 / 0.6 | 15–120 | 4 levels; levels 0–2 empty; level 3 has one pick, weight 5.0 → `SFireMisfireEffect` | Only the top level does anything, and it always starts a fire (the sole pick, so its weight share is 1.0) |
| Shield 73 | stat condition 1.0 / 0.9 / **0.8** / 0.6 | **45–600** | Same 4 levels, fire at level 3 | Fire at level 3. The four legacy events sit in `misfires[]` but no level or condition points at them (they carry no `_Pointer_`), so the records do not show them being picked |
| PowerPlant 89 | stat condition 1.0 / 0.9 / 0.6 / 0.6, plus critical item state `Damage` → explosion effect | 15–120 | 3 levels, all empty | Ordinary misfire levels have no effect. The critical `Damage` condition leads to `SHostExplosionEffect`: chance 0.05, then a countdown, cancellable (`healthCancelRatio` 0.2) |
| Cooler 84 | stat condition 1.0 / 0.9 / 0.6 / 0.6 | 15–120 | 2 levels, both empty | None. `misfires[]` is empty |
| LifeSupportGenerator 12, JumpDrive 12 | stat condition 1.0 / 0.9 / 0.6 / 0.6 | 15–120 | 3 levels, all empty | None |
| Battery 6 | functionality condition (`functionalityMin` 0.0, 60 s, mean 1.0) with a null effect | 15–120 | none | None |
| GravityGenerator 3, Relay 15, fuses 2 | none | 15–120 | none | None; the component is an empty shell |

So in both builds the only component misfires with an authored effect are a fire on radars, shields and quantum drives at the top level, and the power-plant explosion.

Power-plant explosion details. `explosionChance` 0.05 is the same on all 89. `explosionCountdown` tracks the item's `selfRepair.timeToRepair`: it is 1.5 × that value on most (68.0 against 45.8 on `POWR_AEGS_S01_Charger_SCItem`; 90 against 60.7; 158 against 106) and 0.75 × on a few (26.0 against 34.7), so a repair started promptly finishes before the countdown. By size the countdown is 32–48 (size 0), 26–78 (size 1), 45.5–130 (size 2), 20–262 (size 3), 262–854 (size 4). Inference from the field names: when the plant enters the critical `Damage` condition the game rolls 5 %; on success the item goes to `CriticalMalfunction`, counts down, and goes to `SelfDestruct` unless it is brought to `Safe`; `healthCancelRatio` 0.2 equals `selfRepair.healthRatio`, so restoring 20 % health cancels it. What "critical Damage" is measured against (zero health, or the 0.9 `damage` number) is not stated. `ResourceNetworkParams.enableCriticalMisfires` gates this per game mode.

How heat enters. `misfireTemperatureRange` on components is the 3 K below overheat (402–405 for overheat 405). Inference: the heat input to the stat condition is the item's position in that range, 0 at the minimum and 1 at the maximum, so `heat` 0.6 is reached 1.8 K above the minimum, and a component can misfire from heat just before it overheats. Thrusters have a range (370–525) but no misfire component, so the range is unused there.

Example, trimmed from `entities/scitem/ships/powerplant/powr_aegs_s01_charger_scitem.json`:

```json
{"_Type_": "EntityComponentMisfireParams", "maxWindowLength": 120.0, "minWindowLength": 15.0,
 "triggerConditions": [
  {"_Type_": "SMisfireStatCondition", "degradation": 1.0, "damage": 0.9, "heat": 0.6, "distortion": 0.6},
  {"_Type_": "SMisfireCriticalItemStateCondition", "criticalConditions": ["Damage"], "misfireArray": ["_PointsTo_:ptr:2"]}],
 "misfireLevels": [{"misfireProbabilityArray": []}, {"misfireProbabilityArray": []}, {"misfireProbabilityArray": []}],
 "misfires": [{"_Pointer_": "ptr:2", "_Type_": "SHostExplosionEffect", "explosionChance": 0.05,
   "explosionCountdown": 68.0, "degradationAdditionalRollsFactor": 0.0, "healthCancelRatio": 0.2,
   "criticalMalfunctionStates": {"safeState": "→ Safe", "selfDestructState": "→ SelfDestruct",
                                 "criticalMalfunctionState": "→ CriticalMalfunction"}}]}
```

### Weapon misfires

Weapon misfires are a separate, smaller system. `WeaponMisfireDef` has five records (`weaponmisfiredef/beam_misfire.json`, `burst_`, `charge_`, `rapid_`, `single_`), all with the same numbers: `minorMisfireDuration` 0.2, `minorMisfireCooldown` 3.0, `majorMisfireCooldown` 10.0, and three `SWeaponMisfireEntry` blocks (minor, major, critical) whose `misfireProbabilityCurve` has no points, `damage` null and `hitType` `punish`. Fire actions reference a definition through `misfire` (`SWeaponActionFireSingleParams` 195, `…Rapid` 135, `…Beam` 36, burst as well); only personal weapons do (321 `WeaponPersonal` records). No ship gun references one. Every weapon also has `SCItemWeaponComponentParams.misfireParams` (`SWeaponMisfireParams`, 934 LIVE, 951 PTU) with `majorMisfireEffects` and `criticalMisfireEffects` empty on all. With empty probability curves and empty effect lists the records give a weapon misfire no chance and no effect; the cooldowns are the only live numbers. Game modes carry `SStandardParams.enableWeaponMisfires` true ×24.

## Wear (`SDegradationParams`) and distortion

`SDegradationParams` has `StopDegradingIfDestroyed` (true ×9) and `accumulators[]` of `SWearAccumulatorParams` (0 or 1 entry; 2,212).

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `MaxLifetimeHours` | float | 25 ×1,202, 0 ×828, 720 ×102, 100 ×28, 1,440 ×16, 2,160 ×15 | Hours of accumulation to full wear; 0 means no time-based wear (inference) | Yes (`durability.wear.maxLifetimeHours`) |
| `DamageConversionRate` | float | 0.01 ×1,807, 0.5 ×403, 2.0 ×1, 0.1 ×1 | Share of damage taken that becomes wear (inference from the name) | Yes |
| `HeatMultipliers.NormalTemperatureMultiplier` | float | 1.0 ×2,212 | Constant | No |
| `HeatMultipliers.OverheatTemperatureMultiplier` | float | 2.0 ×403, 1.0 ×1,809 | Wear rate multiplier while overheated | Yes (`durability.wear.overheatMultiplier`) |
| `AtmosphereMultiplier` | float | 1.0 ×1,189, 1.5 ×1,023 | Wear rate multiplier in atmosphere | Yes (`durability.wear.atmosphereMultiplier`) |
| `AccumulateOnlyWhenAttached` | bool | true ×604 | Wears only while fitted | Yes (`durability.wear.onlyWhenAttached`) |
| `InitialAccumulationRatio` | float | 0 ×2,204, 0.5 ×8 | Starting wear | No |
| `AccumulationEventThreshold` | float | 1.0 ×2,212 | Constant | No |
| `FunctionalityMultiplier.UsePowerRatio` | bool | true ×2,212 | Constant | No |
| `FunctionalityMultiplier.FunctionalityMultiplyCurve`, `EffectCurve` | `BezierCurve` | no points ×2,212 | Wear-to-effect curves are empty everywhere | No |
| `InitialAgeRatio`, `InitialUsageRatio`, `UseAsTimer`, `AccumulateOnlyAfterTractorBeam`, `degradeFromParentParams` | — | 0 / false / null ×2,212 | Unused | No |

Two profiles cover the flight components. Power plants (88), coolers (83), radars (72), shields (73), quantum drives (63), life support (12) and jump drives (12) have lifetime 0, damage conversion 0.5, overheat multiplier 2.0, attached-only: their wear comes from damage, doubled while overheated, and not from time. Vehicle bodies (`NOITEM_Vehicle` 973), turrets, doors and eleven Aurora retro thrusters have lifetime 25 h (720–2,160 h on turret items), damage conversion 0.01 and atmosphere multiplier 1.5 on most. Only 11 of 1,486 thrusters have a wear component.

Game modes carry `SStandardParams.enableDegradationThroughUsage` false ×24 and `enableDegradationArmorMitigationLoss` false ×24 on both builds. With the effect curves empty, the records show wear as a number that accumulates and feeds the misfire condition (`degradation` 1.0) and the UI (`wearRanges` 0.6 / 0.8 / 1.0), with no authored effect on output.

`SDistortionParams` (1,287): `Maximum` 10–500,000, `DecayRate` (equal to `Maximum` / 15 on the components checked), `DecayDelay` 0–6, `WarningRatio` 0.75 ×1,287, `RecoveryRatio` 0 ×1,188 / 0.7 ×98, `PowerRatioAtMaxDistortion` 0.0 ×1,287, `PowerChangeOnlyAtMaxDistortion` true ×161 (all 89 power plants) and false on the rest. [game-ship-components](../datasets/game-ship-components.md) reads this component (`distortionMax`, `distortion`). The misfire `distortion` 0.6 is a ratio of this pool by the same reasoning as heat (inference).

## Game-mode switches (`ResourceNetworkParams`)

| Field | LIVE | Meaning |
|---|---|---|
| `enableItemResourceNetwork` | true ×24 | Constant |
| `enableMisfires` | true ×24 | Constant |
| `enableCriticalMisfires` | true ×23, false on `gamemode.none.json` | Gates the power-plant explosion chain |
| `doorsIgnoreRN` | false ×23, true on `gamemode.none.json` | Doors work without power |
| `enableSalvageItemRepair` | true ×24 | Constant |
| `shipDestructionHealthThreshold` | 0.5 ×24 (PTU 1.22 ×23) | Outside this note; see [damage-health](damage-health.md) |

No dataset reads the network and misfire switches; [game-ships](../datasets/game-ships.md) `rules.gameModes` carries `shipDestructionHealthThreshold`. Every playable mode (`sc_default`, all `ea_*`) has the same values, so a simulator can treat misfires and critical misfires as always on.

## How the pieces chain

1. Stated: an item is in one `ItemResourceState` at a time; each state lists its deltas. Stated: the 24 game modes all enable the network.
2. Stated: power plants generate Power in segments; consumers request segments (or standard units for guns and quantum drives). Stated: Power is not shared. Inference: segments are assigned per item, by pool (`ResourceNetworkPowerPoolSetup`, default shares 0.5) and by `defaultPriority`, and an item below `minimumConsumptionFraction` of its request does not run.
3. Inference: the number of segments an item holds selects a `powerRanges` band, whose `modifier` (0.7, 0.85, 1.0) scales its output.
4. Stated: coolers convert Power to Coolant (14–102 per second) and Coolant is shared. Stated: every consumer's coolant amount is dynamic. Not stated: the demand formula; `maxPowerToCoolantRatio` 2.5 and `thrusterCoolantMultiplier` 1.0 are its only visible constants.
5. Stated: while in a listed state an item with temperature enabled generates heat, `baselineTemperatureChange` per second, tied to Power (components) or Fuel (thrusters). Inference: scaled by how much of that resource it is using.
6. Stated: the item equalizes toward its surroundings at a rate given by one point, 3.75 at a 400 difference (components), or by an unpublished base rate × 1.0 (thrusters, everything else). Inference: coolant adds cooling down to `minCoolingTemperature`. The equation is not in the records.
7. Stated: with `enableOverheat`, the item has warning, overheat and recovery temperatures. Inference: at `overheatTemperature` it stops working until it falls to `overheatRecoveryTemperature`. Stated: while overheated, wear accumulates at `OverheatTemperatureMultiplier` (2.0 on components). What else overheating does (shutdown, damage) is not in these structs.
8. Stated: wear accumulates from damage at `DamageConversionRate` and, where `MaxLifetimeHours` is set, from time, with atmosphere and overheat multipliers.
9. Stated: an item with a stat condition has four numbers for degradation, damage, heat and distortion. Inference: when the item's ratios meet them, a window of `minWindowLength`–`maxWindowLength` seconds opens and one misfire is rolled in it; a level is chosen, then a weighted pick from that level's array.
10. Stated: the only picks are a fire at the top level on radars, shields and quantum drives. From there see [fire](fire.md).
11. Stated: power plants have a second condition, critical `Damage`, pointing at an explosion effect with chance 0.05, a countdown of 20–854 and a 0.2 health cancel ratio, with Safe / SelfDestruct / CriticalMalfunction states.
12. Stated: `misfireRepairGracePeriod` 1.5 and `selfRepair` (one repair, to 0.2 health, in `timeToRepair` seconds) are the recovery side.

### Thrusters

Thrusters differ from components on every step. They draw no Power; their state consumes Fuel and Coolant, both dynamic. Inference: the [fuel amount](quantum-flight.md#thrusters) comes from `SCItemThrusterParams.fuelBurnRatePer10KNewtonRN` and thrust. Heat generation is tied to Fuel with `baselineTemperatureChange` 1.0 on all 1,486, so heat follows thrust. They use the multiplier form of cooling (base rate unknown), one threshold set (warning 370, overheat 525, recovery 350, min cooling 300), and `enableOverheat` true. `fireHazard.enable` is false on all 1,486, so [a thruster cannot ignite](fire.md#the-fire-flag-entityfirehazard). They have no `EntityComponentMisfireParams`, no `SDistortionParams`, and (bar 11 Aurora retro thrusters) no wear component, so overheat is the only failure the records give a thruster. Temperature IR is off (`signatureParams.enable` false); their IR comes from elsewhere. PTU sets `useParentRoomOccupant` true on the thruster records (1,486) and changes nothing else on them.

## LIVE vs PTU

- `networkResources[1]` (Fuel): container resource `ResourceType.PlasmaFuel` on LIVE, `ResourceType.HydrogenFuel` on PTU.
- `defaultPowerDistributionParams`: `powerDistCoolerMin`, `powerDistPoolsProportion`, `poolDefaultWeapons`, `poolDefaultEngines`, `poolDefaultShields` all 0.5 on LIVE and 0.2 on PTU.
- `uiParams.typeData`: 194 rows LIVE, 197 PTU.
- `EntityTemperature.useParentRoomOccupant`: false on all 20,455 LIVE; true on 1,486 PTU records, which are the thrusters.
- Shield generation (`Conversion.generation` of Shield) is higher on 70 of 73 shields on PTU by about 1.25–1.3× (`SHLD_GODI_S01_SecureHyde_SCItem` 570 → 741; `SHLD_GODI_S04_Bengal_SCItem` 232,320 → 290,400).
- `ResourceNetworkParams.shipDestructionHealthThreshold` 0.5 → 1.22 on 23 game modes.
- Legacy connections: PTU adds one crafting-bench cargo grid variant (heat 3 → 4, power 5 → 6).
- Record counts move with new and removed items only (`ItemResourceComponentParams` 4,487 → 4,483, `SDegradationParams` 2,232 → 2,247, `SWeaponMisfireParams` 934 → 951).
- Identical on both: every misfire field and count, every temperature threshold, heat generation value and cooling parameter, every wear field on shared records, the weapon misfire definitions, power draws, power ranges, cooler output, priorities and self-repair times.

## Dataset gaps

1. `temperature.itemResourceParams.stateHeatGenerationValues[].{state → name, resource, baselineTemperatureChange}` → [game-fire](../datasets/game-fire.md) `temperature.heatGenByState[] {state, resource, value}`. Copy. MCsim needs the resource to tell thrust-driven heat (Fuel) from power-driven heat; the current `heatGen` maximum hides it. **Built**: `game-fire` `items[].heatGenByState[]` on every listed item with entries, either cooling form (337 items, including the 12 multiplier-form jump drives), beside `temperature` rather than in it so that `temperature` keeps its rate-form meaning; and `thrusterDefaults.sets[].heatGenByState[]`.
2. `EntityComponentMisfireParams.triggerConditions[]` in full, with the struct type, plus `misfireLevels[]` length and `misfires[]` types → game-fire `misfire.conditions[]`, `misfire.levelCount`, `misfire.effects[]`, emitted for every item with the component (438), not only the 215 with a fire effect. Copy. MCsim can then show that coolers, life support, jump drives and batteries have no misfire effect and that shields use 0.8 for heat. **Built**: `game-fire` `items[].misfireParams` (`conditions[]`, `levelCount`, `levels[][]`, `effects[]`, `window`) on the 418 listed items whose component has a condition, level or effect; `misfire` is unchanged. The other 20 records with the component (15 relays, a fuse, `ARGO_ATLS_Battery`, 3 gravity generators) hold an empty shell and get none.
3. `SHostExplosionEffect.{explosionChance, explosionCountdown, healthCancelRatio}` and the three state names → game-fire `criticalExplosion {chance, countdown, healthCancelRatio}` on power plants. Copy. This is the power-plant failure chain and is in no dataset. **Built**: `game-fire` `items[].criticalExplosion`. In game this is the host ship exploding, not a fire (see [fire](fire.md)).
4. `temperature.coolingEqualizationParams._Type_` and `coolingEqualizationMultiplier` → game-fire `temperature.coolingForm` (`rateAtDifference` or `multiplier`). Copy. It tells MCsim which items have no numeric cooling law, so it does not apply the 3.75 / 400 pair to thrusters. **Built**: `game-fire` `items[].cooling {form, multiplier}` on every listed item with a temperature block (LIVE 409 `rateAtDifference`, 117 `multiplier`; PTU 409 and 130), outside `temperature`, which MCsim reads unguarded and which exists only for the rate form; and `thrusterDefaults.sets[].coolingForm` with `coolingEqualizationMultiplier`.
5. Thruster temperature rows (overheat 525 / 370 / 350, heat generation Fuel 1.0, `fireHazard.enable` false) → one game-fire `thrusterDefaults` object, since all 1,486 are equal, or a `thermal` block on [game-ship-components](../datasets/game-ship-components.md) `thrusters`. Copy. **Built**: `game-fire` `thrusterDefaults` (`thrusters`, `sets[]` with counts). Sets are grouped on the whole raw temperature block, not only the published fields. The 1,485 records with `SCItemThrusterParams` hold one set on each channel; LIVE and PTU differ only in `useParentRoomOccupant`.
6. `ItemResourceState.powerRanges` and `minimumConsumptionFraction` → game-ship-components `powerBands [{start, modifier}]` and `powerMin`. Copy. Serves MCsim and any loadout tool that models running a shield or cooler on partial power. **Built**: `game-ship-components` `powerBands[] {band, start, modifier, registered}` (all three bands, `registerRange` kept as `registered`, so the unregistered bands with a non-neutral modifier are not lost) and `powerMin`.
7. All states, not only `Online` → game-ship-components `states[] {name, consumption, generation}`. Copy. The quantum drive `Travelling` state and external tank `Open` / `Pumping` rates are dropped today (already noted in the dataset doc). **Built**: `game-ship-components` `states[]`.
8. `defaultPriority` → game-ship-components `powerPriority`. Copy. **Built**: `game-ship-components` `powerPriority`.
9. `ItemResourceNetworkGlobal` constants (`maxPowerToCoolantRatio`, `thrusterCoolantMultiplier`, `misfireRepairGracePeriod`, default distribution, per-resource `isShared` / `affectsItemFunctionality` / `itemMustBeOnline`) → a `network` object in game-ship-components or game-fire `rules`. Copy. **Built**: `game-fire` `network` (top level, beside `rules`; the reason is in the dataset doc).
10. `enableOverheat` and `temperature.enable` as explicit booleans on every component → game-fire. Copy. Power plants have a temperature but no overheat, coolers have neither; today that is only visible as an absent key. **Built**: `game-fire` `items[].overheatEnabled`; `temperature.enable` was already `temperatureEnabled`.
11. `SWearAccumulatorParams.AtmosphereMultiplier`, `AccumulateOnlyWhenAttached` → game-ship-components `durability.wear`. Copy. **Built**: `game-ship-components` `durability.wear.atmosphereMultiplier` and `.onlyWhenAttached`.
12. Coolant balance per ship: Σ cooler `coolantOutput` against Σ component power × a demand factor → game-ships. Estimate, and only once the demand formula is known; the records do not give it.
13. Time to overheat → MCsim. Estimate, with the three assumptions listed under the cooling law.

## Open questions

- The coolant demand formula behind `ItemResourceDynamicAmountCoolant`, and what `maxPowerToCoolantRatio` 2.5 bounds.
- The cooling curve: its shape, its reference temperature, the base rate behind `CoolingEqualizationMultiplier`, and how coolant supply changes it.
- Whether `baselineTemperatureChange` scales with resource use, and its unit.
- Whether the four `SMisfireStatCondition` numbers are thresholds or weights, how they combine, and how a misfire level is chosen.
- The names of the misfire levels, and why power plants, life support and jump drives have three and coolers two.
- Whether the shield's four `SLegacyMisfireEventParams` still fire; nothing in the record points at them.
- What "critical `Damage`" means numerically for the power-plant explosion, and whether the 5 % is rolled once or repeatedly.
- What an overheated item does besides wearing twice as fast.
- What `powerRanges.modifier` multiplies, and how segments are divided when supply is short (`defaultPriority` direction, pool rules).
- Whether power plants are meant to have overheat off, and whether `QuantumDriveHeatParams` still acts.
- The scale between standard, centi and micro resource units.

## Related

- [fire](fire.md): what a level-3 misfire and the igniter component start
- [damage-health](damage-health.md): health pools, the distortion pool and death explosions the misfire chain ends in
- [rooms-atmosphere](rooms-atmosphere.md): the `LifeSupport` resource as rooms and generators use it
- [quantum-flight](quantum-flight.md): quantum and thruster fuel drawn through the network
- [game-fire](../datasets/game-fire.md): `network`, `misfireParams`, `heatGenByState`, `cooling` and `thrusterDefaults`
- [game-ship-components](../datasets/game-ship-components.md): `states[]`, `powerBands`, `powerPriority` and `durability.wear`
- [game-ships](../datasets/game-ships.md): `rules.gameModes` and per-state power and coolant totals
- [D5](../plans/specs/cross-dataset-derivations.md#d5-per-ship-totals-from-loadout--components): per-ship power, coolant and signature sums by state
- [backlog](../plans/next/backlog.md): coolant balance and time to overheat, still waiting on a formula
- [changelog 2026-11-27](../changelog.md#2026-11-27): misfire chain, heat by state and network constants published
