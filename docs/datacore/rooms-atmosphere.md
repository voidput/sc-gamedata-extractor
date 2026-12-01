---
title: Rooms and atmosphere
tags: [docs, datacore]
updated: 2026-11-30
---

# Rooms and atmosphere

A room is a volume that carries state: an atmosphere (pressure, temperature, humidity and a gas mix), a radiation level, and optionally an electrical charge or an asteroid debris density. Anything inside a room is a "room occupant" and reads that state. This note covers the room records, the connectors (doors, airlocks) that join rooms, the global rates that move gas and heat, ship life support, the suit and helmet, and the actor side: what low pressure, low oxygen, heat, cold and radiation do to a person. Fire rules are in [fire](fire.md); this note documents what fire leans on (oxygen, smoke gases, connectors, venting).

The data is spread over the `roomsystem` folder (templates and global rates), entity classes under `entities/roomsystem/`, `entities/scitem/doors/`, `entities/scitem/airlocks/`, `entities/scitem/ships/lifesupport/` and `entities/scitem/characters/` (helmets, undersuits), and four actor-side folders: `actorstatuscomponent`, `actorstaminacomponent`, `actorenvironmentcomponent`, `hazardawarenessparams`.

Ship interior room layout (which room is where, its volume, which door joins which rooms) is [not in DataCore](README.md#what-the-datacore-does-not-hold): rooms and connectors are placed in object containers (`.socpak`). No DataCore record references `Room_RN`, `Room_RN_Cockpit` or `RoomConnector` by name.

## Records

| Where | Root struct | LIVE | PTU |
|---|---|---|---|
| `roomsystem/globalgasparams.globalgasparams.json` | `GlobalGasParams` | 1 | 1 (identical) |
| `roomsystem/globalroomstateparams.json` | `GlobalRoomStateParams` | 1 | 1 (identical) |
| `roomsystem/gasparams/` | `GasParams` | 16 | 16 (identical) |
| `roomsystem/gascompositiontemplates/` | `AtmosphericCompositionTemplate` | 30 | 33 |
| `roomsystem/atmospherestatetemplates/` | `AtmosphereStateTemplate` (67 / 71) plus single-property `AtmosphereState{Pressure,Temperature,Humidity}Template` (8) | 75 | 79 |
| `roomsystem/atmospherebehaviors/` | `AtmosphereBehavior` | 25 | 27 |
| `roomsystem/radiationstatetemplates/` | `RadiationStateTemplate` | 60 | 60 |
| `roomsystem/radiationbehaviors/` | `RadiationBehavior` | 3 | 3 |
| `roomsystem/electricalchargebehaviors/`, `electricalchargestatetemplates/` | `ElectricalBehavior`, `ElectricalStateTemplate` | 2, 1 | 3, 1 |
| `roomsystem/asteroidbehaviors/`, `asteroidstatetemplates/` | `AsteroidBehavior`, `AsteroidStateTemplate` | 4, 1 | 4, 1 |
| `roomsystem/firehazard/` | `FireHazardGlobalParams` (see [fire](fire.md)) | 1 | 1 (identical) |
| `entities/roomsystem/` | `EntityClassDefinition` (30 classes: rooms, connectors, modifiers, test items) | 30 | 30 |
| any entity | `SEntityComponentRoomParams` | 726 | 807 |
| any entity | `SEntityComponentAtmosphereContainerParams` | 710 | 790 |
| any entity | `SEntityComponentRoomConnectorParams` | 694 | 697 |
| any entity | `EntityComponentRoomOccupantParams` (no fields) | 7,577 | 6,514 |
| any entity | `EntityComponentRadiationVolumeParams` | 20 | 20 |
| `entities/scitem/ships/lifesupport/` | items of `AttachDef.Type` `LifeSupportGenerator` | 12 | 12 (identical values) |
| `itemresourcenetwork/itemresourcenetworkglobal.json` | `ItemResourceNetworkGlobal.resourcePairs[]` (`ItemRoomResourcePair`, 7) | 1 | 1 (pairs identical) |
| `actorstatuscomponent/` | `ActorStatusComponent` (+ `ActorStatusGlobalParams`, medical tier config) | 25 (+2) | 34 (+2) |
| `actorstaminacomponent/actorstaminacomponent.playerstamina.json` | `ActorStaminaComponent` (breathing lives here) | 1 | 1 (identical) |
| `actorenvironmentcomponent/actorenvironment.json` | `ActorEnvironmentComponent` | 1 | 1 (identical) |
| `hazardawarenessparams/playerhazardawarenessparams.json` | `HazardAwarenessParams` | 1 | 1 (identical) |
| `fuelparams/evathrusterfuel.json` | `SCItemSuitFuelParams` | 1 | 1 (identical) |

## Units

The records never name a unit. What they support:

- **Pressure** is in atmospheres (inference). The default room template is `pressure` 1.0 with the earth gas mix; the global transfer rate is named `transferRatePerAtmosphereSquareMetre`; `ApparentTemperatureParams.maxPressureForScaling` is 1.0. Vacuum is 0.0, a helmet 0.25, the densest planet template 3.0 (LIVE) or 7.0 (PTU `nyx3`).
- **Room temperature** is in kelvin (inference). Default is 294.15, vacuum 3.0, helmet 288.15. The actor stat `SuitTemperature` starts at 21.0, which is 294.15 K in Celsius, so the actor side (body, suit, clothing resistance) is in degrees Celsius (inference from that match and from `defaultBodyTemperature` 36.5).
- **Humidity** is a 0..1 fraction (67 templates, values 0.0 to 1.0).
- **Gas `parts`** are relative proportions, not a fixed scale (inference): templates sum to 10,001 (earth), 728 (smoke), 100 (most planets), 207 (`pyro5a`), 2 (gas cloud) or 1 (helmet, pure oxygen). A gas's share is `parts / sum(parts)`. Whether the share is by mass or by volume is not established.
- **Gas partial pressure** = room pressure × share (inference). Three unrelated records use numbers that only make sense on that scale: breathing reaches full effect at oxygen 0.2 (`gasPressureMaxEffect`), fire needs `oxygenPressureRange` 0.1..0.15, and earth air at pressure 1.0 gives 2095 / 10001 = 0.2095. A helmet (pure oxygen at 0.25) gives 0.25.
- **Gas mass** is in kilograms (inference from `resourceCostPerKilogramCorrected`). `GasParams` carries no molar mass or density, so the records give no way to convert a mass of gas to a pressure in a room of known volume.
- **Thermal energy** is in joules (inference from `resourceCostPerJoule`).

## Gases and compositions

`GasParams` (16 records, identical on PTU):

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `chemicalSymbol` | loc key | 16 distinct `@ui_chemsymbol_*` | Display symbol | [game-atmosphere](../datasets/game-atmosphere.md) `gases.*.chemicalSymbolKey`, `chemicalSymbol` |
| `fogDensity` | float | 0.0 on 14; 50.0 `fineparticulatematter`; 20.0 `hydrogendioxide` | How much this gas fogs a room (inference from name; scale not established) | game-atmosphere `gases.*.fogDensity` |
| `fogColor` | RGB | black on 14; dark grey-brown for particulates; grey-green for `hydrogendioxide` | Fog tint | game-atmosphere `gases.*.fogColor` |
| `debugColor` | RGB | | Debug only | No |

The 16 gases: ammonia, argon, carbondioxide, carbonmonoxide, fineparticulatematter, helium, hydrogen, hydrogencyanide, hydrogendioxide, methane, nitrogen, oxygen, sarin, sodiumchloride, sulphurdioxide, sulphurmonoxide. A gas record has no toxicity, flammability, density or molar-mass field. What a gas does to a fire or an actor is defined on the consuming side, by reference to the gas record.

`AtmosphericCompositionTemplate.composition.gases[]` is a list of `SGasAtmosphereEntryParams {gasParams, parts}`. The same struct is inlined on entities (763 entries LIVE, 855 PTU).

| Template | Parts | Used by |
|---|---|---|
| `atmosphericcompositiontemplate.earthatmosphere` | N2 7809, O2 2095, Ar 93, CO2 4 (sum 10,001; O2 20.95%) | Every room class in `entities/roomsystem/` with an atmosphere, `proceduralentity` (planet) |
| `defaultsmoke` | CO2 600, CO 100, methane 25, HCN 3 (sum 728; 82.4% / 13.7% / 3.4% / 0.41%) | `FireHazardGlobalParams.smoke.defaultSmokeComposition` only |
| `vacuumatmosphere` | empty list | No record references it; the 13 airlocks inline an empty list instead |
| `defaultgascloudatmosphere` | hydrogen 1, helium 1 | Gas cloud entities |
| `system/stanton/*` (13), `system/pyro/*` (12), `system/nyx/delamar` (empty) | per body, e.g. `stanton1` N2 78, O2 21, CO2 0.08, CO 0.7, SO2 0.02 | No DataCore record references any of them; the link to a planet or location is made outside DataCore (object containers, inference) |

`ItemRoomResourcePair` (7, in `itemresourcenetworkglobal.json`) maps a [resource-network](item-resource-network.md#network-constants-itemresourcenetworkglobal) gas (`ResourceType.*` in `resourcetypedatabase`) to its room gas: Ammonia, Argon, Helium, CarbonDioxide, Oxygen, Nitrogen, Methane. The network resource named `@RN_resource_Gas` lists five container resources (CO2, O2, N2, Ar, methane). This is the join a consumer needs to turn a piped resource into a room gas; no shipped item uses it for room air today (life support is a separate `LifeSupport` resource, below).

## Atmosphere state

`AtmosphereStateTemplate.state` is an `AtmosphereStateTemplateInternal`:

| Field | Type | LIVE values/range | Meaning | In a dataset? |
|---|---|---|---|---|
| `pressure` | float | 0.0..3.0 (PTU 0.0..7.0) | Room pressure, atmospheres (inference) | [game-atmosphere](../datasets/game-atmosphere.md) `states.*.pressure` |
| `temperature` | float | 3.0..523.0 | Room temperature, kelvin (inference) | game-atmosphere `states.*.temperature` |
| `humidity` | float | 0.0..1.0 | Relative humidity fraction | game-atmosphere `states.*.humidity` |
| `pressureMod`, `temperatureMod`, `humidityMod` | enum | `Override` on all 67 templates | How the value combines with the enclosing room. Entity-inline `AtmosphereState` also uses `Inherit` (3 of 5, the `roommodifier_*` classes) | game-atmosphere `states.*` |

Named templates worth knowing: `default` 1.0 / 294.15 / 0.5; `vacuum` 0.0 / 3.0 / 0.0; `helmet` 0.25 / 288.15 / 0.5; `gasclouddefault_atmospherestate` 0.0 / 30.0 / 0.5. There are 27 gas-cloud presets on a 3×3×3 grid (pressure 0.001 / 0.01 / 0.1, temperature 173.15 / 273.15 / 373.15, humidity 0.1 / 0.5 / 1.0), 28 planet and moon templates under `system/stanton` and `system/pyro` (hottest `stanton1b` 523.0 K at 1.45; coldest `pyro6` 140.0 K), and two `stanton1b` interior templates (prison cell block 1.0 / 303.0 / 0.5). The same holds for these as for the planet gas mixes: no DataCore record references any template under `atmospherestatetemplates/system/`, the `gascloud_p_*` presets or `radiationstatetemplates/pu/`, so which place uses which template cannot be read from DataCore.

`AtmosphereBehavior` (25 LIVE, 27 PTU) is presentation: engine trails, weather effects, turbulence, audio RTPCs. Two booleans may matter to a simulation and are constant or near-constant: `enableAtmosphericHeating` and `enableActorVectorFields` (false on `default`, `helmet`, `planetdefault`).

`GlobalRoomStateParams.typeRanges` holds ten `Range` entries with ten matching `typeDebugColors`: `[0,1] [0,2] [0,373.15] [0,3] [0,1] [0,1] [0,100000] [0,100000] [0,100000] [0,1]`. The room state structs carry exactly ten properties (atmosphere: pressure, temperature, humidity; radiation: distortion, IR, EM, CS, hazardousRadiationRate; electrical: charge; asteroid: debrisDensity), so each index is one property (inference from the count). No record lists the enum order. Index 2 (max 373.15) is temperature and indices 6 to 8 are the three signatures (inference from the values); the rest are not established. The ranges look like debug display scales, not gameplay clamps: templates exceed them (temperature 523.0, IR up to 5,000,000).

## Rooms

`SEntityComponentRoomParams` (726 LIVE, 807 PTU):

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `roomType` | enum | Helmet 682, Area 32, AsteroidField 7, GasCloud 3, NavPoint 1, Planet 1 (PTU: Helmet 762) | Kind of room | [game-atmosphere](../datasets/game-atmosphere.md) `roomClasses[]`, `helmetRooms[]` |
| `isPhysical` | bool | true 721, false 5 | false on signature-only and location volumes (`rastarlocationentity`, `room_securitynetworkexterior`, 3 asteroid clusters) | game-atmosphere `roomClasses[]`, `helmetRooms[]` |
| `roomExtensions` | list | empty on all 726 | Unused in entity classes | No |
| `minimumVolumeStrength` | float | 0.0 on all 726 | Constant | No |
| `roomName`, `interiorMapSection` | loc, ref | `@LOC_EMPTY`, null on all 726 | Set per instance in object containers (inference) | No |

`SEntityComponentAtmosphereContainerParams` (710 LIVE, 790 PTU):

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `atmosphereType` | enum | Static 707, Dynamic 3 | Dynamic rooms simulate gas and heat; static rooms hold their template (inference from the names and from which classes are Dynamic) | game-atmosphere `roomClasses[]` |
| `state` | struct | `AtmosphereStateRef` 703 (points at a template), inline `AtmosphereState` 5, `AtmosphereStateMultiRef` 2 (separate pressure, temperature, humidity templates; gas clouds) | Initial or fixed state | game-atmosphere `roomClasses[]` `state` / `stateProperties` / `stateInline` |
| `atmosphericComposition` | struct | inline `SAtmosphericCompositionParams` 693, `SAtmosphericCompositionTemplateRef` 14, `SAtmosphericCompositionInherit` 3 | Gas mix | game-atmosphere `roomClasses[]` `composition` / `compositionInline` / `compositionInherit` |
| `behavior` | ref | `atmospherebehaviors/*` 704, null 6 | Presentation | No |
| `lifeSupport` | struct | `AtmosphereLifeSupportParams` on 3, null on 707 | Present only on the three Dynamic room classes | game-atmosphere `roomClasses[].lifeSupport` |

The three Dynamic classes are `entities/roomsystem/room_rn.json`, `room_rn_cockpit.json` and `room_rn_withseparatevent.json`. All three start at the `default` state with the earth mix. Every other `Area` room (`room`, `roomgravity`, `carriageroom`, `room_interactable`, the two `room_em_*`, 13 airlocks) is Static.

`AtmosphereLifeSupportParams` (3 records, identical on PTU):

| Field | Type | Values | Meaning | In a dataset? |
|---|---|---|---|---|
| `maintainingResourceState`, `storingResourceState`, `purgingResourceState` | string | `Maintaining`, `Storing`, `Purging` on all 3 | Names of the room's `ItemResourceState`s that select the three life-support modes | game-atmosphere `roomClasses[].lifeSupport` |
| `isCockpitAtmosphere` | bool | true on `room_rn_cockpit` only | Marks a cockpit room | game-atmosphere `roomClasses[].lifeSupport` |
| `disableRequiresResources` | bool | true on `room_rn_cockpit` only | The cockpit keeps its atmosphere without drawing the resource (inference from the name) | game-atmosphere `roomClasses[].lifeSupport` |
| `overrideThermalEnergyCorrectionRatePerCubicMetre` | float | 100000.0 on `room_rn_cockpit`, 0.0 on the other two | Replaces the global 3000.0; 0.0 means no override (inference) | game-atmosphere `roomClasses[].lifeSupport` |

Each room class also carries `EntityComponentRadiationVolumeParams` (state `radiationstatetemplates/default`, all zero), `EntityComponentFireArea {repairRate 0.0, combustibility 1.0}` (8 records, both fields constant) and a navigation cost extension for fire.

Other room kinds: `roommodifier_atm` / `_rad` / `_ast` / `_astatm` are sphere volumes (radius 10.0, `fadeZone` 2.0) that overlay inherited state inside another room. `proceduralentity` is the `Planet` room with `PlanetRoomParams {TemperatureRange 50.0, HumidityRange 0.5}` and a day-night temperature block (35 `PlanetDayNightTemperatureTemplate` records exist; not covered here).

Example, trimmed from `entities/roomsystem/room_rn_cockpit.json`:

```json
{"_Type_": "SEntityComponentAtmosphereContainerParams", "atmosphereType": "Dynamic",
 "state": {"_Type_": "AtmosphereStateRef", "stateTemplate": ".../atmospherestatetemplates/default.json"},
 "atmosphericComposition": {"_Type_": "SAtmosphericCompositionTemplateRef",
   "compositionRecord": ".../gascompositiontemplates/atmosphericcompositiontemplate.earthatmosphere.json"},
 "lifeSupport": {"_Type_": "AtmosphereLifeSupportParams", "maintainingResourceState": "Maintaining",
   "storingResourceState": "Storing", "purgingResourceState": "Purging", "isCockpitAtmosphere": true,
   "disableRequiresResources": true, "overrideThermalEnergyCorrectionRatePerCubicMetre": 100000.0}}
```

## Connectors: doors, airlocks, docking

`SEntityComponentRoomConnectorParams` (694 LIVE, 697 PTU). Holders by `AttachDef.Type` (LIVE): Door 652 (24 of them subtype `AirlockPart`), DockingAnimator 28, other 14. 668 live under `entities/scitem/doors/`, 24 under `entities/scitem/airlocks/`. Door classes named `door_rn_noroomconnector_*` (23) are doors without this component.

| Field | Type | LIVE values/range | Meaning | In a dataset? |
|---|---|---|---|---|
| `defaultAreaBounds` | Vec3 | 137 distinct; (2.25, 1.0, 2.5) on 415; y is 1.0 on 494 and the thinnest axis on 556 of 694; product of the two largest axes from 1 to 57,600 | Box of the opening in metres. The thinnest axis reads as the depth through the wall, so the product of the other two is the aperture area (inference from the value pattern). y is not that axis on 138 classes (hangar doors such as `Hangar_door_top_xl_a` (300, 192, 2), lifts such as `DRAK_Caterpillar_SideElevator` (0.25, 9, 6)), so x·z is not a safe reading | [game-atmosphere](../datasets/game-atmosphere.md) `connectors[]` |
| `boundsOffset` | Vec3 | non-zero on 609 | Offset of that box from the entity origin | No |
| `orientationMode` | enum | AutoDetectWidest 692, RightLeft 2 (two Prowler utility cargo doors) | How the connector axis is chosen | game-atmosphere `connectors[]` |
| `enableConnectorBridging` | bool | true 692, false 2 (`station_dockingdoor_a`, `_b`) | Meaning not established | game-atmosphere `connectors[]` |
| `apertureAnimateTime` | float | 0.85 on 689; 4.0 on 3 (Zeus ramp, Constellation Mk5 and Perseus cargo lifts); 3.8 Pisces C8R; 1.2 Zeus ladder gate | Seconds for the aperture to go from closed to open, so the open area ramps over this time (inference from the name) | game-atmosphere `connectors[]` |
| `audioSoundProofing` | float | −20.0 on all 694 | Constant | game-atmosphere `connectorRules.audioSoundProofing` |
| `rotation` | Ang3 | absent | PTU only: present on all 697, zero on 696, (135, 0, 0) on 1 | No |

The connector does not name the two rooms it joins; that is resolved from placement. The same door items carry `SCItemDoorParams` (1,144 LIVE), whose breach fields matter for venting: `BreachedDoorOpenAmount` (0.15 on 676, 1.0 on 378), `BreachingDoorAnimationSpeed`, `BreachedDoorAnimationSpeed`. Inference: a breached door is a connector held partly open, so its effective aperture is `BreachedDoorOpenAmount` of the full area. The fire rule `FireHazardGlobalParams.roomConnector.igniteThreshold` 200.0 (already in [game-fire](../datasets/game-fire.md) as `roomConnectorIgniteThreshold`) is the only fire field on connectors.

`SCItemAirlockParams` (13, identical on PTU): `CycleTime` 3.0 on 11, 5.0 and 9.0 on one each; `MaxTimeToWaitForDoors` 3.0 on 11, 9.0 on 2; `MinTimeToWaitAfterDoorsClosed` 0.0 and `InitializationUpdateTimerLength` 5.0 on all 13; `GreenzoneParams` and `AreaOverride` null on all 13. Each of the 13 airlock items is itself a Static `Area` room with the `vacuum` state and an empty gas list (`entities/scitem/airlocks/lt_a_airlock_greenzone.json`). Inference: an airlock chamber is modelled as a fixed vacuum room that swaps state on a timer, not as a room that pumps down through the global rates.

## Global gas and heat rates

`roomsystem/globalgasparams.globalgasparams.json`, one record, identical on PTU. [game-atmosphere](../datasets/game-atmosphere.md) publishes it as `gasRules`. Every "meaning" below is inference from the field name unless marked.

| Field | Value | Meaning |
|---|---|---|
| `transferRatePerAtmosphereSquareMetre` | 20.0 | Gas flow between two connected rooms, per atmosphere of pressure difference, per square metre of open aperture. The unit of the quantity moved (kg/s or m³/s) is not established |
| `minimumTransferRate` | 10.0 | Floor on that flow, so a small pressure difference still equalises |
| `mixAbsPressureDifferenceThreshold` | 0.05 | Below this absolute pressure difference the rooms stop flowing and start mixing |
| `mixRatePerSquareMetre` | 50.0 | Composition exchange rate between two rooms at near-equal pressure, per square metre of aperture |
| `massAdditionRatePerCubicMetre_MatchingGases` | 0.25 | Life support adds gas that belongs to the room's target mix, per cubic metre of room, per second |
| `massSubtractionRatePerCubicMetre_MatchingGases` | 0.05 | Life support removes excess of a gas that belongs to the target mix |
| `massSubtractionRatePerCubicMetre_ForeignGases` | 0.05 | Life support removes a gas that is not in the target mix (smoke gases, sarin) |
| `resourceCostPerKilogramCorrected` | 10.0 | `LifeSupport` resource units spent per kilogram of gas added or removed |
| `thermalEnergyCorrectionRatePerCubicMetre` | 3000.0 | Heat the life support moves toward the target temperature, per cubic metre of room, per second (joules, by the next field) |
| `resourceCostPerJoule` | 0.001 | `LifeSupport` resource units per joule of thermal correction |
| `humidityCorrectionRate` | 0.05 | Humidity fraction corrected per second |
| `resourceCostPerHumidity` | 0.01 | `LifeSupport` resource units per unit of humidity corrected |
| `apparentTemperatureParams` | `heatIndexBlendThreshold` 60.0, `heatIndexHardThreshold` 90.0, `windChillBlendThreshold` −60.0, `windChillHardThreshold` −90.0, `maxPressureForScaling` 1.0, `defaultTemperatureForPressureScaling` 0.0 | Converts room temperature to a felt temperature using humidity (heat index), wind (wind chill) and pressure. The pressure pair suggests felt temperature is blended toward 0.0 as pressure falls from 1.0 to 0, so vacuum does not freeze an actor at 3 K. Formula not established |

Foreign gases leave five times slower than matching gases arrive (0.05 against 0.25). There is no separate heat-exchange rate between two rooms: heat moves with the gas (inference from the absence of any such field), plus whatever fire adds (see [fire](fire.md)).

## Life support

Three kinds of record take part.

**Generators.** 12 items under `entities/scitem/ships/lifesupport/` (identical on PTU) convert power into the `LifeSupport` [network resource](item-resource-network.md#state-to-power-coolant-and-fuel-per-item-type) in their `Online` state through an `ItemResourceDeltaConversion`. [game-ship-components](../datasets/game-ship-components.md) already publishes the output as `lifeSupportOutput`.

| Item | Size | Power (segments) | `LifeSupport` per second | `minimumConsumptionFraction` |
|---|---|---|---|---|
| `lfsp_tydt_s00_comfortairlite` | 0 | 1 | 0.033 | 1.0 |
| `lfsp_tydt_s01_comfortair` | 1 | 1 | 0.05 | 1.0 |
| `lfsp_tydt_s02_comfortairplus` | 2 | 2 | 0.075 | 0.5 |
| `lfsp_tydt_s03_comfortairmax` | 3 | 3 | 0.113 | 0.3333333 |
| `lfsp_s00_template` .. `lfsp_s04_template` | 0..4 | 1, 1, 2, 3, 4 | 0.333, 0.5, 0.75, 1.13, 1.69 | 1.0 .. 0.5 |
| `lfsp_s04_orig_890`, `_rsi_polaris`, `_aegs_idris` | 4 | 4, 5, 5 | 0.408, 0.571, 0.942 | 0.5, 0.4, 0.4 |

The four purchasable Tyler Design units produce exactly one tenth of the same-size template. All 12 also carry a `Coolant` consumption of 0.0 with a dynamic override, `defaultPriority` 50, and self-repair.

**Rooms as consumers.** `room_rn` and `room_rn_cockpit` carry `ItemResourceComponentParams` with `isConnectedToRoom` true (the only two entity classes with that flag) and three states named as the room's `AtmosphereLifeSupportParams` expects:

| State | Deltas | Reading |
|---|---|---|
| `Maintaining` | Consume `LifeSupport` 0.1 per second, `minimumConsumptionFraction` 0.0, `dynamicAmountOverride: ItemResourceDynamicAmountLifeSupport` | The 0.1 is a placeholder; the real draw is computed from the corrections the room needs at the `GlobalGasParams` costs (inference from the dynamic override and the three `resourceCostPer*` fields) |
| `Storing` | Generate `LifeSupport` 0.1 per second (same dynamic override), reflect `Power` | The room's air is pulled back into the network and the resource is returned (inference) |
| `Purging` | Reflect `Power` only | The room is emptied with nothing returned (inference) |

`room_rn_withseparatevent` has the life-support params but no resource component; what supplies it is not established (no vent entity with a room link exists in DataCore). `ItemResourceNetworkGlobal.itemResourceTypeData` does list a resource item type `Vent`. Fire-extinguisher cabinets (`entities/scitem/storage/gadget/`, 24) also consume `LifeSupport` at 0.01 per second.

**Direct gas producers.** `SCItemGasProducerConsumerParams` (229 LIVE, 968 PTU) adds or removes named gases in the item's room:

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `producerConsumerParams[].gas` | ref | `gasparams/*` | Gas | No |
| `producerConsumerParams[].massExchange` | float | −0.1..0.5 | Mass per second; positive produces, negative removes (inference from sign and item names) | No |
| `producerConsumerParams[].isDependency` | bool | false on all 685 | Constant | No |
| `autoAssignToRoom` | bool | true on 3, false on 226 | true: acts on the room the item sits in. false: the suit items, which act on the helmet room | No |
| `atmosphericPressureRange` | struct | `minRange` / `maxRange`: 0.2 / 1000.0 on 226; 0.0 / 1.0; 0.0 / 0.1; null on 1 | The item only works while room pressure is inside the range (inference) | No |
| `duration` | float | 0.0 on all 229 | Constant | No |

The three room-level users are test classes in `entities/roomsystem/`: `life_lifesupport_s1` (N2 +0.078, O2 +0.021, CO2 +0.004, Ar +0.0009, works from 0.0 to 1.0, so it stops at one atmosphere), `testairfilter` (CO2 −0.1, sarin −0.1) and `sarinproducer` (sarin +0.5, only below pressure 0.1). `life_lifesupport_s1` has a placeholder name and item type `UNDEFINED`; nothing in DataCore references it.

**What life support costs, as arithmetic on the fields above (estimate, not a record value).** A ComfortAir size 1 gives 0.05 units per second. At 10 units per kilogram that pays for 0.005 kg of gas correction per second; at 0.001 units per joule it pays for 50 J of thermal correction per second. The per-volume rate caps are far higher (0.25 kg and 3000 J per cubic metre per second), so on these numbers the generator supply, not the rate cap, limits how fast a ship room recovers. This rests on the inferred meaning of the cost fields and on resource units being directly comparable.

## Gas released by destruction

`SHealthComponentParams.DeathGasComposition[]` (`SGasMass {Gas, Mass}`; 38 entries LIVE on 7,796 health components) releases gas into the room when the item dies (inference from the name): sarin 0.5 (14 props and canisters), `fineparticulatematter` 25.0 (4 destructible fuel tanks; 6 on PTU), hydrogen 1500.0 (`col_a_storage_tank_gas_a`), and 19 entries with a null gas. Not in a dataset.

## Suit and helmet

Every helmet is a room. 682 items of type `Char_Armor_Helmet` (762 PTU) carry `SEntityComponentRoomParams {roomType: Helmet}`, and 679 carry a Static atmosphere container with pure oxygen (`parts` 1.0), the `helmet` state (0.25 / 288.15 / 0.5) and the `helmet` behaviour (`entities/scitem/characters/human/starwear/helmet/sw_light_helmet.json`).

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `SCItemSuitHelmetParams.atmosphereCapacity` | float | 0.02 on 704, 0.0015 on 1 | Size of the helmet atmosphere; unit not established | No |
| `SCItemSuitHelmetParams.punctureMaxArea`, `punctureMaxNumber` | float, int | 0.0001 and 10 on all 705 | A helmet can take up to 10 punctures of up to 0.0001 (square metres, inference) each, which leak the helmet room | No |
| `SCItemGasTankParams.tankComposition[]` | `SGasMass` | oxygen 0.00625 on 224, empty on 2 | Suit oxygen tank contents, kilograms (inference) | No |
| `SCItemGasTankParams.recipientIdealPressure` | float | 0.25 on all 226 | The tank feeds the helmet room up to this pressure; equals the `helmet` template pressure | No |
| `SCItemGasTankParams.recipientTransferRate`, `selfRefillRate` | float | 0.0002 on all 226 | Mass per second into the helmet, and refill from a breathable room (inference) | No |

On LIVE the tank and a gas scrubber sit on the 226 undersuits (`Char_Armor_Undersuit`). The scrubber is an `SCItemGasProducerConsumerParams` with CO2 −0.0001, N2 −0.0001, Ar −0.000001, active from pressure 0.2 (`entities/scitem/characters/human/armor/pu_armor/clda_env_heavy_unified_01_iae2023_01.json`).

Related records: `GasTankFillerParams` (9 oxygen stations and kiosks; `transferSpeed` 0.000005 to 0.0002976, `maxCapacity` 0.00021 to 0.00875, `updateSeconds` 0.2); the `Oxygen` consumable subtype gives 0.00018 of oxygen per microSCU (`ConsumableEffectGas`); `fuelparams/evathrusterfuel.json` burns `secondaryFuelBurnRateGrams` 0.1 of suit oxygen as EVA thruster fuel once primary fuel is gone, at `massConversionRatio` 1.0.

## Actor side: status records

An actor entity points at three status records (`actorStatusRecord`, `actorStatusRecordEA`, `actorStatusRecordSQ42`), a stamina record, an environment record and a hazard-awareness record. For `actor/actors/player.json` these are `playerstatuspu`, `playerstatusea`, `playerstatus`, `actorstaminacomponent.playerstamina`, `actorenvironment` and `playerhazardawarenessparams`.

An `ActorStatusComponent` lists `actorStats[]`. Each stat has a range and `effectSetup.actorStatuses[]`: a status is active while the stat is inside `[triggerMinThreshold, triggerMaxThreshold]`, and each `statusEffectTriggers[]` entry is active inside its own band and yields a value. `StatusEffectDamageOverTime` maps the stat linearly from `effectMin` to `effectMax` onto `damageAtMin` to `damageAtMax` (inference from the field names; per second is also inference). `StatusEffectDamageToDeathOverTime` has no damage figures, only a band and `damageCurveMultiplier`; its rate is not established. The player's `HealthPool` is 0..100.

Environmental stats in `actorstatuscomponent/playerstatuspu.json` (identical on PTU):

| Stat | Range, initial | Status and band | Effects |
|---|---|---|---|
| `Pressure` | 0..100, 1.0 | `Depressurization` at 0.0..0.15 | `DepressurizationDamage`: 0.0 at 0.15 rising to 4.0 at 0.0, `ignoresMultiplier` true |
| `GasSaturationO2` | 0..1, 1.0 | `PoorAtmosphereQuality` at 0.0..0.95 | `Suffocation` at 0.0..0.9, absolute value 0.012 (what the value drives is not established); `SuffocationDamage` at 0.0..0.1: 0.0 at 0.1 rising to 2.0 at 0.0, `ignoresMultiplier` true |
| `BodyTemperature` | 0..100, 36.5 | `Hypothermia` at 0.0..35.0 | `MuffledAudio` and `Shivering` ramp 0 to 1 from 35.0 down to 31.0; `LightSensitivity` 35.0 to 29.0; `HungerDecay` 0.0222 to 0.0741 from 35.0 to 25.0; `HypothermiaDamage` (to death) below 31.0, band 31.0 to 24.0, multiplier 1.5, parts: both arms and both legs |
| | | `Hyperthermia` at 38.0..100.0 | `HeadacheAudio` and `OcularMigraine` ramp 0 to 1 from 38.0 to 42.0; `ThirstDecay` 0.167 to 0.911 from 38.0 to 43.0; `HyperthermiaDamage` (to death) from 42.0, band 42.0 to 44.0, multiplier 1.5 |
| `SuitTemperature` | −1000..1000, 21.0 | none | Holds the suit's internal temperature |
| `BodyRadiation` | 0..10000, 0.0 | `RadiationSicknessMild` 1000..3299 | `MacularDegeneration` 1.0. Crossing 1000 raises `WearHead` to 100 and `WearTorso` to 115 |
| | | `RadiationSicknessModerate` 3300..6599 | `RadiationDamageHigh` 0.35 at 3300 to 3.5 at 6599. Crossing 3300: `WearHead` 230, `WearTorso` 270 |
| | | `RadiationSicknessSevere` 6600..10000 | `RadiationDamageHigh` 3.5 at 6600 to 140.0 at 10000. Crossing 6600: `WearHead` 350, `WearTorso` 420 |
| `SuitRadiation` | 0..55000, 0.0 | none | Radiation absorbed by the suit before it reaches the body (inference) |

On those figures a 100-point health pool at zero pressure lasts 25 seconds on pressure damage alone, and 50 seconds at zero oxygen saturation (arithmetic on the table; assumes the rates are per second).

How other records differ, checked by comparing each stat definition across all 25 LIVE and 34 PTU records:

| Record | Used as | Difference from the player PU record |
|---|---|---|
| `playerstatusai` (4,431 references LIVE) and the boss, captain, elite, juggernaut, vlk and PTU `playerstatusai_110`..`_190` variants | NPC `actorStatusRecord` | `Pressure`, `GasSaturationO2`, `BodyRadiation`, `SuitRadiation` are identical to the player. No `BodyTemperature` or `SuitTemperature`: an NPC cannot get hypothermia or hyperthermia. Variants differ only in health |
| `playerstatusea` (2,285 references), `playerstatus` | Arena Commander and SQ42 records | `Pressure` and `GasSaturationO2` only, identical thresholds. No temperature, no radiation |
| `playerstatusai_vanduul` | Vanduul | Same thresholds, but `Pressure` runs 0..150 starting at 150 and `GasSaturationO2` 0..37 starting at 37 |
| `playerstatusai_vlkapex_irridatated` | One creature | Adds `BodyTemperature` starting at −300 with `useIdealStatValue` false; −300 is outside the 0..35 hypothermia band |
| `playerstatuscreature`, `playerstatusai_yormandi` | Creatures | Pressure, oxygen and radiation as the player; no temperature |
| `playerstatuscorpse`, `playerstatusai_unconscious_rescuemission` | Corpses, rescue targets | The rescue record has all 25 player stats; the corpse has no temperature |
| `powersuitstatus`, `powersuitstatus_combat`, `transportstatus` | Power suits, transport | Health stats only, or none: no environmental stat at all |

`ActorStatusComponent.toxicGasParams` is an `ActorToxicGasParams` with a `toxicGases` list. The list is empty on every record that has it (22 LIVE, 31 PTU; null on 3). No per-gas toxicity is authored anywhere in the status records.

## Actor side: breathing

`actorstaminacomponent/actorstaminacomponent.playerstamina.json` (identical on PTU) holds the only records that tie a gas to an actor.

| Field | Oxygen (`oxygenGasParams`) | CO2 (`breathableGasesParams[0]`) | CO (`breathableGasesParams[1]`) | Meaning |
|---|---|---|---|---|
| `gasToInhale` | oxygen | carbondioxide | carbonmonoxide | Gas taken from the room the head is in |
| `gasToExhale` | carbondioxide | carbondioxide | carbonmonoxide | Gas returned to that room |
| `gasMasRatio` | 1.0 | 0.0 | 0.0 | Mass exhaled per mass inhaled (inference): breathing turns oxygen into the same mass of CO2 |
| `gasConversionRate` | 0.05 | 1.0 | 1.0 | Meaning and unit not established |
| `gasPressureMaxEffect` | 0.2 | 0.17 | 0.03 | Partial pressure at which the gas has full effect on its stat (inference) |
| `actorStatusToAffect` | `GasSaturationO2` | `GasSaturationCO2` | `GasSaturationCO` | Stat driven by this gas |
| `gasLowQualityPercentage` | 50.0 | | | Meaning not established |

Readings:

- Oxygen saturation tracks oxygen partial pressure and is full at 0.2 (inference; a linear `saturation = min(1, pO2 / 0.2)` fits the fields but is not stated). Earth air at 1.0 gives 0.2095 and a helmet 0.25, both just above full.
- `GasSaturationCO2` and `GasSaturationCO` appear in no status record on either channel: the only file in the whole DataCore containing those strings is the stamina record. No stat, status or damage is attached to them, so on the shipped records CO2 and CO have no direct effect on an actor.
- Methane, hydrogen cyanide, sarin and particulates have no actor-side record at all.
- `hudFeedbackParams`: `atmosphereQualityWarning` [0.95, 0.75], `atmospherePressureWarning` [0.23, 0.15], which line up with the status bands above. `StatusPriorityOxygen` in `radarsystem` uses 0.5 and 0.2 for scan readouts.
- The breathing helper (`actorbreathinghelper.json`) is a room occupant attached to the `Head` bone, so the head's room decides what is breathed: the helmet room when a helmet is worn (inference).

What each smoke gas therefore does, on the records: CO2, CO, methane and HCN dilute oxygen and nothing else; `fineparticulatematter` fogs the room (`fogDensity` 50.0). Smoke hurts an actor only by pushing oxygen partial pressure down.

## Actor side: temperature and radiation

`actorenvironmentcomponent/actorenvironment.json` (identical on PTU):

| Field | Value | Meaning (inference unless marked) |
|---|---|---|
| `temperatureParams.bodyDefaultMinTemperatureThreshold` | 4.0 | Coldest felt temperature, °C, an unclothed body tolerates |
| `temperatureParams.bodyDefaultMaxTemperatureThreshold` | 35.0 | Hottest it tolerates |
| `suitTempLossRateModifier` | 500.0 | Scales how fast suit temperature follows the environment |
| `suitTempRegenRateModifier` | 5.0 | Scales how fast suit temperature recovers |
| `bodyTempIncreaseRateModifier`, `bodyTempDecreaseRateModifier` | 4500.0, 2500.0 | Scale body heating and cooling once outside tolerance |
| `bodyTempRegenRateModifier`, `minRegenRate` | 2500.0, 0.2 | Scale and floor of body temperature recovery |
| `frostedVisorParams` | frost from suit temperature 0.0 down to −20.0 | Visor frost; cosmetic |
| `geigerCounter*` | sensitivity 1.0, min frequency 0.1, limit 1000.0 | Audio |

The formula joining these modifiers is not established. Clothing extends the tolerance: `SCItemClothingParams.TemperatureResistance.MinResistance` (−225.0..10.0) and `MaxResistance` (0.0..225.0) on 4,445 items (5,123 PTU), already published in [game-armor](../datasets/game-armor.md) as `temperatureMin` / `temperatureMax`. That note says to take the lowest minimum and highest maximum across worn pieces; the records do not state the combination rule. `bodyResistanceWeights` in the status record (head 0.25, body 0.35, arms 0.125, hands 0.025, legs 0.2, feet 0.05; sum 1.0) reads as per-body-part weights for combining worn resistances, which would contradict a plain min/max; not established.

Radiation reaches an actor from three sources:

- **Room radiation.** `RadiationStateTemplateInternal.hazardousRadiationRate` is 0.0 on 59 of 60 templates; the one hazardous template is `pu/stormageddon/radiationstatetemplate_stormbreaker_pyro1_storm` at 175.0. The `IR`, `EM`, `CS` and `distortion` properties on the same struct are signature and sensor modifiers, not actor hazards.
- **Emitters.** `RadiationEmitterComponentParams` (14): `emissionStrength` 15.0..175.0, full strength inside `emissionRangeMinimum`, fading to `emissionRangeMaximum` (1.0..120.0 m) along `falloffCurve` (`EaseInCubic` 7, `EaseOutQuad` 7), `useRaycasts` on 7 (line of sight, inference).
- **Hazard areas.** `HazardComponentParams` (39 LIVE, 41 PTU): `damagePerHit` (a `DamageInfo`) every `damagePeriod` (0.1..0.75 s) inside a sphere (28) or box (8); `ignoreShields` true on all 39; `hazardRadiation.strength` 100.0 on one. The fire VFX hazards (`entities/vfx/pu/pu_fire*.json`) deal thermal 1.0 every 0.1 s; these are scripted fires separate from the [room fire system](fire.md).

Suit protection is `SCItemClothingParams.RadiationResistance` (`MaximumRadiationCapacity` 0..52800, `RadiationDissipationRate` 0..251.1), in `game-armor`. The stat ceilings match: `SuitRadiation` max 55000, `BodyRadiation` max 10000. The global buff `BodyRadiationDecay` is 1000.0 for 0.0833.

`hazardawarenessparams/playerhazardawarenessparams.json`: `windHazardMinSpeed` 12.0 and `fireHandRaiseDistance` 6.0, then hand-raise animation limits. Presentation only.

## How the pieces chain

1. A ship interior is a set of Dynamic `Area` rooms (`room_rn`, one `room_rn_cockpit`) joined by doors that carry a room connector. Stated: the classes and their components. Not in DataCore: which rooms, their volumes, the door graph.
2. Each room starts at pressure 1.0, 294.15 K, humidity 0.5 with the earth mix, so oxygen partial pressure is 0.2095. Stated.
3. While powered and in `Maintaining`, a room draws `LifeSupport` from the ship's generators and is pushed back toward its template: target gases added at up to 0.25 per m³ per second, foreign gases removed at 0.05, heat corrected at 3000 J per m³ per second (100000 in a cockpit), each paid for at the `resourceCostPer*` rates. Inference from field names; the cockpit is exempt from needing the resource (`disableRequiresResources`).
4. A fire consumes oxygen and emits the `defaultsmoke` mix plus particulates and water vapour into the room. Stated in the fire record; rates are in [fire](fire.md). Fire needs oxygen partial pressure between 0.1 and 0.15 (`propagation.oxygenPressureRange`), and extinguishing has `oxygenReduction` 0.21.
5. Through an open connector, gas flows from the higher-pressure room at 20.0 per atmosphere of difference per m² of aperture (floor 10.0). Once the difference is under 0.05 the rooms mix composition at 50.0 per m². The aperture opens over `apertureAnimateTime` (0.85 s for most doors). Inference from field names; the quantity unit is not established.
6. Venting is the same flow into a room at pressure 0.0 (an airlock chamber or space), so the rate is 20.0 × room pressure × aperture area and falls as the room empties; `minimumTransferRate` keeps the tail from stalling. Inference. `Purging` is the deliberate version; its rate is not in the records.
7. An actor's head occupies a room (the helmet if worn). Stat `Pressure` follows room pressure and `GasSaturationO2` follows oxygen partial pressure against 0.2. Inference for the mapping; the stats and thresholds are stated.
8. Damage starts at pressure below 0.15 (up to 4.0) and at oxygen saturation below 0.1 (up to 2.0); the warning status starts at saturation below 0.95. Stated.
9. With a helmet on, the suit tank holds the helmet at 0.25 of pure oxygen, feeding 0.0002 per second from 0.00625 of oxygen (LIVE), while the scrubber removes CO2 and nitrogen. Stated values, inferred roles.
10. Room temperature becomes a felt temperature (humidity, wind, pressure), is compared with the body tolerance 4.0..35.0 °C widened by clothing, drives `SuitTemperature` and then `BodyTemperature`; damage starts below 31.0 or from 42.0 °C body temperature. Thresholds stated; the path between room and body is inference and its rates are not established. Players only: NPC records have no temperature stat.

Consequences for a fire model, on the inferred linear oxygen mapping: a fire stops spreading when oxygen partial pressure reaches 0.1, at which point saturation would be 0.5, well inside the warning band but far from the 0.1 damage threshold (partial pressure 0.02). A sealed room's fire starves long before unsuited crew take suffocation damage. Venting a room to stop a fire passes through pressure 0.15, where depressurization damage starts, when the room is at 15% of an atmosphere.

## LIVE vs PTU

- **Identical:** `GlobalGasParams`, `GlobalRoomStateParams`, all 16 `GasParams`, every gas composition and state template present in both, all radiation records, `FireHazardGlobalParams`, the 12 life-support generators, the three Dynamic room classes, the stamina (breathing), environment and hazard-awareness records, `ActorStatusGlobalParams`, and every environmental stat definition in every status record.
- **Status records:** 25 to 34. PTU adds `playerstatusai_110` to `_190` (health pool 110..190, otherwise `playerstatusai`) and `playerstatus_aibosselite`; drops `playerstatus_aibosssuper`. Every record present in both changes only `speedThresholds` (10 entries to 39, inventory-weight slowdown), plus the health pool of `playerstatusai_vlkapex` (400,000 to 17,640,000). Nothing in this note's scope moved.
- **Suit oxygen:** `SCItemGasTankParams` and the scrubber go from 226 undersuits to 965 items: 783 helmets and 182 undersuits. Tank oxygen halves from 0.00625 to 0.003125 on every one, so helmet plus undersuit totals the LIVE figure. Rates are unchanged.
- **Helmets:** 682 to 762 helmet rooms; `hasFirstPersonGeometry` flips from false on all to true on 783 of 785.
- **Connectors:** 694 to 697; new `rotation` field (zero on all but one).
- **Hazard areas:** 39 to 41; both shape structs gain `positionParams` (`SRootPositionParams` on all but one box); the new values are one `ignoreShields` false, one 500.0 m sphere radius and one `falloffStartRadius` 50.0.
- **Radiation resistance:** 1,757 items now carry `MaximumRadiationCapacity` 50.0 and `RadiationDissipationRate` 5.0 (mostly clothing: legs 394, torso 364, feet 327, hats 235, backpacks 182); 1,372 of them had 0.0 on LIVE.
- **Templates:** PTU adds `serverroom_p_high_t_med_h_low` (1.0 / 290.0 / 0.1), state and composition templates for `nyx1`, `nyx2`, `nyx3` (earth mix; pressure 1.1, 3.2, 7.0), behaviours `nyx1`, `nyx2` and an electrical behaviour `nyx1`. Eleven atmosphere behaviours change; by struct count, `WeatherEffects_Atmosphere_PlanetRain` (5) and `PlanetSnow` (3) appear while `WeatherEffects_Atmosphere_Property` (4) and `MultiPropertyValue` (2) disappear. Presentation only.
- **Other:** new `InteractionConditionEntityIsInAtmosphere` (1). `EntityComponentRoomOccupantParams` drops from 7,577 to 6,514 holders. The [network fuel resource](item-resource-network.md#live-vs-ptu) is renamed (`PlasmaFuel` to `HydrogenFuel`), outside this note.

## Dataset gaps

[game-atmosphere](../datasets/game-atmosphere.md) now reads `roomsystem` (gas rules, gases, compositions, states) with the room, connector and actor status records; [game-fire](../datasets/game-fire.md) reads `roomsystem/firehazard` and the default air, and [game-bodies](../datasets/game-bodies.md) the planet air. [game-armor](../datasets/game-armor.md) has the clothing resistances and [game-ship-components](../datasets/game-ship-components.md) has `lifeSupportOutput`. Proposed, most useful first:

1. **`game-atmosphere.gasRules`** (copy). `GlobalGasParams.*` (all 12 scalars and `apparentTemperatureParams`) → `gasRules {transferRatePerAtmSqm, minimumTransferRate, mixRatePerSqm, mixPressureThreshold, addRatePerM3, removeRatePerM3Matching, removeRatePerM3Foreign, costPerKg, thermalRatePerM3, costPerJoule, humidityRate, costPerHumidity, apparentTemperature{}}`. [MCsim](../consumers/mcsim.md) fire page: how fast a room vents, equalises and recovers. **Built:** `game-atmosphere.gasRules`, with these key names; `apparentTemperature` keeps the record's field names.
2. **`game-atmosphere.actorThresholds`** (copy). `actorstatuscomponent/playerstatuspu.json` stats `Pressure`, `GasSaturationO2`, `BodyTemperature`, `BodyRadiation` with status bands and damage ramps, plus `oxygenGasParams` and `breathableGasesParams` from the stamina record → `actorThresholds {pressure{}, oxygen{}, bodyTemperature{}, radiation{}, breathing[]}` with a `profiles` map naming which stats each status record has (player PU, NPC, EA). [MCsim](../consumers/mcsim.md): what smoke, vacuum and heat do to crew; the NPC profile shows crew AI ignores temperature. **Built:** `game-atmosphere.actorThresholds` as `{record, stats[], breathing[], hudWarnings{}, profiles[]}`: `stats[]` holds `Pressure`, `GasSaturationO2`, `BodyTemperature`, `SuitTemperature`, `BodyRadiation`, `SuitRadiation` with `statuses[].effects[]` and `linkedStats[]`, the value fields named as in the record; `profiles[]` gives `stats`, `lacks` and `differs` for all 25 LIVE (34 PTU) status records.
3. **`game-atmosphere.gases` and `.compositions`** (copy). `GasParams {chemicalSymbol, fogDensity, fogColor}` by record name; every `AtmosphericCompositionTemplate` as `{gas: share}` normalised from `parts`, keeping raw parts. MCsim: starting oxygen share and smoke make-up. A starmap consumer gets planet air for free. **Built:** `game-atmosphere.gases` (`chemicalSymbolKey`, `chemicalSymbol`, `fogDensity`, `fogColor`) and `game-atmosphere.compositions` (`group`, `totalParts`, `gases[] {gas, parts, share}`).
4. **`game-atmosphere.states`** (copy). Every `AtmosphereStateTemplate` → `{pressure, temperatureK, humidity}`, with `default`, `vacuum`, `helmet` called out. MCsim: initial conditions and the vacuum sink. **Built:** `game-atmosphere.states` (`pressure`, `temperature` as the record gives it, `humidity`, the three `*Mod` fields, `group`) plus `game-atmosphere.stateProperties` for the 8 single-property templates.
5. **`game-rooms.roomClasses`** (copy). The room entity classes → `{className, roomType, atmosphereType, stateTemplate, composition, lifeSupport{isCockpit, requiresResources, thermalRateOverride}, resourceStates[]}`. MCsim: cockpit rooms behave differently from other rooms. **Built:** in `game-atmosphere`, not a separate `game-rooms`: `roomClasses[]` (`className`, `roomType`, `isPhysical`, `atmosphereType`, `state` / `stateProperties` / `stateInline`, `composition` / `compositionInherit` / `compositionInline`, `lifeSupport` with the record's field names) and `helmetRooms[]` (helmets collapsed into sets). `resourceStates[]` is not built.
6. **`game-rooms.connectors`** (copy). Per door or airlock item: `defaultAreaBounds`, derived `apertureAreaSqm` (product of the two largest bounds axes, estimate), `apertureAnimateTime`, `BreachedDoorOpenAmount`, airlock `CycleTime`. Joined by class name to the door instances `socpak.rs` already reads for `build_fire_layout.py` (join). MCsim: per-door venting and spread rate. **Partly built:** `game-atmosphere.connectors[]` lists the 139 distinct connector sets (`defaultAreaBounds`, `apertureAreaSqmEstimate`, `apertureAnimateTime`, `orientationMode`, `enableConnectorBridging`, `count`, `classes`) and `connectorRules.audioSoundProofing`; `BreachedDoorOpenAmount`, airlock `CycleTime` and the `socpak` join are not built.
7. **`game-ship-components.lifeSupport`** additions (copy). `minimumConsumptionFraction` and power segments next to the existing `lifeSupportOutput`; combined with `gasRules.costPerKg` this gives kilograms of air per second per generator (estimate). **Partly built:** `game-ship-components` `lifeSupport[].power`, `powerMin` (the `minimumConsumptionFraction`) and `powerBands`, from the [item-resource-network change](item-resource-network.md#dataset-gaps); the kilograms-per-second estimate is not built.
8. **`game-armor`** additions (copy). `SCItemGasTankParams {tankComposition, recipientIdealPressure, recipientTransferRate, selfRefillRate}`, the scrubber entries, and helmet `atmosphereCapacity`, `punctureMaxArea`, `punctureMaxNumber` → `oxygenTankKg`, `oxygenFeedKgPerSec`, `helmetPressure`. Serves any suit-endurance readout; the PTU move of tanks onto helmets changes the totals.
9. **`game-fire`** addition (copy). `SHealthComponentParams.DeathGasComposition` per item → `deathGas {gas, mass}`. MCsim: destroyed fuel tanks add 25.0 of particulates to a room. **Built**: `game-fire` `items[].deathGas[]`. No listed ship item has an entry on LIVE or PTU: the destroyed fuel tanks named here are environment and gameplay-interactable records outside `entities/scitem/ships/`.
10. **`game-atmosphere.radiation`** (copy). The one hazardous room template, the 14 emitters and `HazardComponentParams` rows. Low priority for MCsim; useful for an FPS hazard reference. Not built: the emitters and hazards sit on entities outside the room-system folders.
11. **Room volumes and the door graph** (join, from `.socpak`). Needed to turn any per-cubic-metre or per-square-metre rate into seconds. Not a DataCore field; an extension of `socpak.rs`.

## Open questions

- The unit of the quantity moved by `transferRatePerAtmosphereSquareMetre` and `mixRatePerSquareMetre` (mass or volume per second), and how gas mass relates to pressure when `GasParams` has no molar mass.
- Whether `parts` are mass or mole fractions.
- The exact function from oxygen partial pressure to `GasSaturationO2`, and what `gasConversionRate` 0.05 and `gasLowQualityPercentage` 50.0 do. How much oxygen a person removes from a room per second is therefore not established, nor how long the 0.00625 suit tank lasts.
- What the `Suffocation` effect value 0.012 drives, and the damage rate of the two `StatusEffectDamageToDeathOverTime` effects (hypothermia, hyperthermia).
- Whether status damage figures are per second.
- The formula combining room temperature, apparent-temperature parameters, clothing resistance, the 4.0..35.0 body tolerance and the five rate modifiers into `SuitTemperature` and `BodyTemperature`; and whether worn resistances combine by min/max or by `bodyResistanceWeights`.
- Whether heat crosses a connector by any path other than moving gas.
- The index order of `GlobalRoomStateParams.typeRanges`.
- What `enableConnectorBridging` does, and what feeds `room_rn_withseparatevent`.
- What rate `Purging` and `Storing` empty a room at, and what `Storing` returns.
- Whether `GasSaturationCO2` and `GasSaturationCO` are handled in code without a stat record. The records give them no effect; a build that adds those stats, or fills `toxicGases`, would change the smoke model.
- Whether the Static rooms (stations, `room`, `roomgravity`) ever change state at runtime, for example when a fire burns in one.

## Related

- [game-atmosphere](../datasets/game-atmosphere.md): gas rules, gases, compositions, states, room classes, connectors and actor thresholds
- [fire](fire.md): the fire rules that use these rooms, gases and connectors
- [item-resource-network](item-resource-network.md): the `LifeSupport` resource, generators and the room-connected states
- [damage-health](damage-health.md): `DeathGasComposition` on health pools and hazards that skip shields
- [game-fire](../datasets/game-fire.md): fire room classes, default air and `deathGas`
- [game-bodies](../datasets/game-bodies.md): planet air from the composition and state templates
- [game-armor](../datasets/game-armor.md): clothing temperature and radiation resistance
- [game-ship-components](../datasets/game-ship-components.md): `lifeSupportOutput`, power and power bands of the generators
- [backlog](../plans/next/backlog.md): radiation emitters, room resource states, door breach, airlock cycle, room volumes and door graph (gaps 5, 6, 10, 11)
- [changelog 2026-11-27](../changelog.md#2026-11-27): game-atmosphere published as the room-system reference
