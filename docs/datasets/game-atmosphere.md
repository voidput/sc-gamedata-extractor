---
title: game-atmosphere (game-atmosphere.json)
tags: [docs, datasets]
updated: 2026-11-27
---

# game-atmosphere (game-atmosphere.json)

The room-system reference: the global rates that move gas and heat between rooms and price life support, every gas, gas composition and atmosphere state template, the room entity classes with their state, gas mix and life support, the helmet rooms, the distinct door and airlock connector parameter sets, and the actor thresholds for pressure, oxygen, body temperature and radiation together with the breathing parameters and a profile of which status records lack which stats. On LIVE 4.10.201.48085 it holds 16 gases, 30 compositions, 67 states, 8 single-property states, 45 room classes, 683 helmet rooms in 3 sets, 694 connector classes in 139 sets and 25 status-record profiles; the file is 92,331 bytes minified. PTU 5.0.202.46035 has 33 compositions, 71 states, 46 room classes, 763 helmet rooms, 697 connector classes in 140 sets and 34 profiles (95,390 bytes). The record-level background is [rooms-atmosphere](../datacore/rooms-atmosphere.md). [game-fire](game-fire.md) keeps its own `rooms[]` for the 8 burnable room classes; this dataset does not replace it.

## Source

- DataCore records, picked by the filters in `crates/sc-gamedata/src/domains/atmosphere.rs` (`filters`):
  - `roomsystem/globalgasparams.globalgasparams.json` (`GlobalGasParams`) → `gasRules` (`parse_gas_rules`).
  - `roomsystem/gasparams/` (`GasParams`) → `gases` (`parse_gas`).
  - `roomsystem/gascompositiontemplates/` (`AtmosphericCompositionTemplate`) → `compositions` (`parse_composition`).
  - `roomsystem/atmospherestatetemplates/` (`AtmosphereStateTemplate` → `states`; `AtmosphereStatePressureTemplate`, `AtmosphereStateTemperatureTemplate`, `AtmosphereStateHumidityTemplate` → `stateProperties`) (`parse_state`).
  - `EntityClassDefinition` records under `entities/roomsystem`, `entities/environment`, `entities/objectcontainers`, `entities/rastar`, `entities/area`, `entities/scitem/airlocks`, `entities/scitem/doors` and `entities/scitem/characters`. A class with `SEntityComponentRoomParams` or `SEntityComponentAtmosphereContainerParams` becomes a `roomClasses[]` row (`parse_room`), unless it is a helmet (`roomType` `Helmet`, or any such class under `entities/scitem/characters/`), which goes into `helmetRooms[]`. Any of these classes with `SEntityComponentRoomConnectorParams` feeds `connectors[]` (`connector_sets`); on both channels all of them sit under `entities/scitem/doors`, `entities/scitem/airlocks` or `entities/roomsystem`.
  - `actorstatuscomponent/` (`ActorStatusComponent`): `playerstatuspu` → `actorThresholds.stats[]`; every record → `actorThresholds.profiles[]` (`parse_actor_thresholds`).
  - `actorstaminacomponent/actorstaminacomponent.playerstamina.json` (`ActorStaminaComponent`, picked by that path; the build warns when it is missing) → `actorThresholds.breathing[]` and `hudWarnings`.
- Localization for the gas symbols (`needs_localization`).
- `prune` keeps only the three room components of each entity record, so the 7,000-odd door and character records held in memory are small.
- Derives from no other dataset. Maps are keyed by record short name (the `_RecordName_` after its type prefix, e.g. `EarthAtmosphere`) and sorted by that name; references elsewhere in the file use the same short names. A reference to a record that is not loaded falls back to the referenced file stem, which matches no map key; the build warns for each such reference (`dangling_refs`). No reference dangles on LIVE or PTU.

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_schema: "game-atmosphere@1"`, `_assumptions[]`, `gasRules{}`, `gases{}`, `compositions{}`, `states{}`, `stateProperties{}`, `roomClasses[]`, `helmetRooms[]`, `connectorRules{}`, `connectors[]`, `actorThresholds{}`, `summary{}`. A field is left out when the record has no value for it.

Units are as the records give them; the records never name a unit. Pressure reads as atmospheres, room temperature as kelvin, humidity as a 0..1 fraction, and actor temperatures as degrees Celsius. All four are inferences, argued in [rooms-atmosphere#Units](../datacore/rooms-atmosphere.md).

### `gasRules`

Every "meaning" is inference from the field name; [the record](../datacore/rooms-atmosphere.md#global-gas-and-heat-rates) states none.

| Field | Type | Meaning | LIVE value | Source (`GlobalGasParams.`) |
|---|---|---|---|---|
| `transferRatePerAtmSqm` | number | Gas flow between two connected rooms per atmosphere of pressure difference per square metre of open aperture; the unit of the quantity moved is not established | 20 | `transferRatePerAtmosphereSquareMetre` |
| `minimumTransferRate` | number | Floor on that flow | 10 | `minimumTransferRate` |
| `mixRatePerSqm` | number | Composition exchange between rooms at near-equal pressure, per square metre of aperture | 50 | `mixRatePerSquareMetre` |
| `mixPressureThreshold` | number | Absolute pressure difference below which rooms mix instead of flowing | 0.05 | `mixAbsPressureDifferenceThreshold` |
| `addRatePerM3` | number | Life support adds a gas of the target mix, per cubic metre of room per second | 0.25 | `massAdditionRatePerCubicMetre_MatchingGases` |
| `removeRatePerM3Matching` | number | Life support removes excess of a target-mix gas | 0.05 | `massSubtractionRatePerCubicMetre_MatchingGases` |
| `removeRatePerM3Foreign` | number | Life support removes a gas not in the target mix | 0.05 | `massSubtractionRatePerCubicMetre_ForeignGases` |
| `costPerKg` | number | `LifeSupport` resource per kilogram of gas corrected | 10 | `resourceCostPerKilogramCorrected` |
| `thermalRatePerM3` | number | Heat corrected per cubic metre of room per second (joules, inferred) | 3000 | `thermalEnergyCorrectionRatePerCubicMetre` |
| `costPerJoule` | number | `LifeSupport` resource per joule of thermal correction | 0.001 | `resourceCostPerJoule` |
| `humidityRate` | number | Humidity fraction corrected per second | 0.05 | `humidityCorrectionRate` |
| `costPerHumidity` | number | `LifeSupport` resource per unit of humidity corrected | 0.01 | `resourceCostPerHumidity` |
| `apparentTemperature` | object | `heatIndexBlendThreshold`, `heatIndexHardThreshold`, `windChillBlendThreshold`, `windChillHardThreshold`, `maxPressureForScaling`, `defaultTemperatureForPressureScaling`, named as in the record. Felt-temperature parameters; the formula is not established | 60, 90, −60, −90, 1, 0 | `apparentTemperatureParams.*` |

Identical on PTU.

### `gases`

Keyed by `GasParams` short name (16 on both channels: `Ammonia`, `Argon`, `CarbonDioxide`, `CarbonMonoxide`, `FineParticulateMatter`, `Helium`, `Hydrogen`, `HydrogenCyanide`, `HydrogenDioxide`, `Methane`, `Nitrogen`, `Oxygen`, `Sarin`, `SodiumChloride`, `SulphurDioxide`, `SulphurMonoxide`).

| Field | Type | Meaning | LIVE values | Source (`GasParams.`) |
|---|---|---|---|---|
| `chemicalSymbolKey` | string | String-table key of the display symbol, without `@` | `ui_chemsymbol_<Name>` on all 16 | `chemicalSymbol` |
| `chemicalSymbol` | string? | The symbol text as the string table gives it, UI markup included (`O<font size="%d">2</font>`); left out when the key does not resolve | resolved on all 16 | string table |
| `fogDensity` | number | How much the gas fogs a room (inference from the name; scale not established) | 0 on 14; 50 `FineParticulateMatter`; 20 `HydrogenDioxide` | `fogDensity` |
| `fogColor` | `{r, g, b}` | Fog tint, channels 0..1 (inferred) | black on 14 | `fogColor` |

A [gas record](../datacore/rooms-atmosphere.md#gases-and-compositions) has no toxicity, flammability, density or molar-mass field; none is published.

### `compositions`

Keyed by `AtmosphericCompositionTemplate` short name (30 LIVE, 33 PTU: PTU adds `Nyx1`, `Nyx2`, `Nyx3`).

| Field | Type | Meaning | LIVE values | Source |
|---|---|---|---|---|
| `group` | string? | Folder below `gascompositiontemplates/`, when the record is not at its root | `system/stanton` 13, `system/pyro` 12, `system/nyx` 1 | record path |
| `totalParts` | number? | Sum of `parts`; left out for an empty list | 10001 `EarthAtmosphere`, 728 `DefaultSmoke`, 100 most planets | computed |
| `gases[]` | `{gas, parts, share}` | Each gas by `gases` key, its raw `parts`, and `share` = parts / totalParts rounded to 6 places. Empty on `VacuumAtmosphere` and `Delamar` | `EarthAtmosphere`: Nitrogen 7809 (0.780822), Oxygen 2095 (0.209479), Argon 93, CarbonDioxide 4 | `composition.gases[].gasParams`, `.parts` |

Whether `parts` are by mass or by volume is not established (`_assumptions`). No DataCore record references the planet templates under `system/`; [which body uses which](game-bodies.md) is decided outside DataCore.

### `states` and `stateProperties`

`states` is keyed by `AtmosphereStateTemplate` short name (67 LIVE, 71 PTU: PTU adds `Nyx1`, `Nyx2`, `Nyx3` and `ServerRoom_P_High_T_Med_H_Low`). `stateProperties` holds the 8 single-property templates gas clouds reference (`GasCloud_Pressure`, `GasCloud_Temperature_*`, `GasCloud_Humidity_*`), each with only its one value and `group` `gascloudproperties`.

| Field | Type | Meaning | LIVE range | Source (`AtmosphereStateTemplate.state.`) |
|---|---|---|---|---|
| `group` | string? | Folder below `atmospherestatetemplates/` | `system/stanton`, `system/stanton/stanton1b`, `system/pyro` (PTU adds `system/nyx`) | record path |
| `pressure` | number | Room pressure, atmospheres (inferred) | 0 .. 3 (PTU 0 .. 7, `Nyx3`) | `pressure` |
| `temperature` | number | Room temperature, kelvin (inferred) | 3 .. 523 | `temperature` |
| `humidity` | number | Relative humidity fraction | 0 .. 1 | `humidity` |
| `pressureMod`, `temperatureMod`, `humidityMod` | string | How the value combines with the enclosing room | `Override` on all 67 | `*Mod` |

Named [templates](../datacore/rooms-atmosphere.md#atmosphere-state): `Default` 1 / 294.15 / 0.5, `Vacuum` 0 / 3 / 0, `Helmet` 0.25 / 288.15 / 0.5, `GasCloudDefault_AtmosphereState` 0 / 30 / 0.5.

### `roomClasses[]`

One row per entity class with a [room or atmosphere component](../datacore/rooms-atmosphere.md#rooms) that is not a helmet, sorted by `className`. 45 LIVE (`Area` 32, `AsteroidField` 7, `GasCloud` 3, `NavPoint` 1, `Planet` 1, no room component 1: `RoomGroup`); PTU adds `SecurityNetworkActionArea`.

| Field | Type | Meaning | LIVE values | Source |
|---|---|---|---|---|
| `className` | string | Record short name | | `_RecordName_` |
| `roomType` | string? | Kind of room | `Area`, `AsteroidField`, `GasCloud`, `NavPoint`, `Planet` | `SEntityComponentRoomParams.roomType` |
| `isPhysical` | bool? | false on what read as signature-only and location volumes (inferred from the class names) | false on 5 | `SEntityComponentRoomParams.isPhysical` |
| `atmosphereType` | string? | `Dynamic` rooms simulate gas and heat, `Static` rooms hold their state (inference from the names) | `Dynamic` on `Room_RN`, `Room_RN_Cockpit`, `Room_RN_WithSeparateVent`; `Static` on the rest | `SEntityComponentAtmosphereContainerParams.atmosphereType` |
| `state` | string? | `AtmosphereStateRef`: the `states` key | `Default`, `Vacuum` (13 airlocks), `GasCloudDefault_AtmosphereState` | `.state.stateTemplate` |
| `stateProperties` | `{pressure?, temperature?, humidity?}` | `AtmosphereStateMultiRef`: one `stateProperties` key per property | the two `GasCloudVDB` classes | `.state.{pressure,temperature,humidity}Template` |
| `stateInline` | object | `AtmosphereState` written on the class: the `states` fields without `group` | `ProceduralEntity`, `RoomGroup` (Override), the `RoomModifier*` classes (Inherit) | `.state` |
| `composition` | string? | `SAtmosphericCompositionTemplateRef`: the `compositions` key; left out when the reference is null (`StingRoom`) | `EarthAtmosphere`, `DefaultGasCloudAtmosphere` | `.atmosphericComposition.compositionRecord` |
| `compositionInherit` | true? | `SAtmosphericCompositionInherit`: the gas mix of the enclosing room | the `RoomModifier*` classes with an atmosphere | `.atmosphericComposition._Type_` |
| `compositionInline` | `[{gas, parts, share}]` | `SAtmosphericCompositionParams` written on the class. Published even when empty, since an empty list is an explicit "no gas" | `[]` on the 13 airlocks and `RoomGroup` | `.atmosphericComposition.gases` |
| `lifeSupport` | object? | `maintainingResourceState`, `storingResourceState`, `purgingResourceState`, `isCockpitAtmosphere`, `disableRequiresResources`, `overrideThermalEnergyCorrectionRatePerCubicMetre`, named as in the record | on the 3 Dynamic classes only; cockpit: true, true, 100000; the other two: false, false, 0 | `.lifeSupport` |

### `helmetRooms[]`

[Helmets are rooms](../datacore/rooms-atmosphere.md#suit-and-helmet) (682 LIVE, 762 PTU with `roomType` `Helmet`, plus one helmet with an atmosphere and no room component). They collapse into one row per distinct room set, sorted by `count`.

| Field | Type | Meaning | LIVE values | Source |
|---|---|---|---|---|
| `count` | number | Classes with this exact set | 678, 4, 1 | computed |
| `example` | string | First class of the set by name | `basl_combat_light_helmet_01_01_01` | `_RecordName_` |
| (room fields) | | As in `roomClasses[]` | 678: Static, `Helmet` state, pure Oxygen; 4 (`rsi_explorer_armor_light_helmet_dmg_*`): room component only, no atmosphere; 1 (`vgl_armor_light_helmet_01_01_10`): atmosphere without room component | as above |

### `connectorRules` and `connectors[]`

`connectorRules.audioSoundProofing` holds a connector field that has one value on every connector (−20 on all 694 LIVE and 697 PTU); when it varies it moves onto each set instead.

`connectors[]` is one row per distinct `SEntityComponentRoomConnectorParams` set, sorted by `count` descending. 139 sets LIVE (140 PTU) over 694 classes (697). Without the bounds the sets collapse to six [behaviours](../datacore/rooms-atmosphere.md#connectors-doors-airlocks-docking): 0.85 s / `AutoDetectWidest` / bridging on 133 sets, and five more over six sets: 4.0 s (Zeus ramp; Constellation Mk5 and Perseus cargo lifts), 3.8 s (Pisces C8R), 1.2 s (Zeus ladder gate), `RightLeft` (two Prowler utility cargo doors) and bridging off (two station docking doors).

| Field | Type | Meaning | LIVE values | Source (`SEntityComponentRoomConnectorParams.`) |
|---|---|---|---|---|
| `defaultAreaBounds` | `[x, y, z]` | Box of the opening in metres; the thinnest axis reads as the depth through the wall (inference). That is y on 556 of 694 classes, but not on hangar doors and lifts, e.g. `Hangar_door_top_xl_a` (300, 192, 2) and `DRAK_Caterpillar_SideElevator` (0.25, 9, 6) | (2.25, 1, 2.5) on 412 classes | `defaultAreaBounds` |
| `apertureAreaSqmEstimate` | number | Product of the two largest axes, the aperture area under that inference, rounded to 4 places (estimate, `_assumptions`) | 1 .. 57,600, median 10.5 over the sets; 5.625 on the 412-class set | computed |
| `apertureAnimateTime` | number | Seconds for the aperture to open (inference from the name) | 0.85, 1.2, 3.8, 4 | `apertureAnimateTime` |
| `orientationMode` | string | How the connector axis is chosen | `AutoDetectWidest`; `RightLeft` on 2 classes | `orientationMode` |
| `enableConnectorBridging` | bool | Meaning not established | false on `Station_DockingDoor_A`, `_B` | `enableConnectorBridging` |
| `audioSoundProofing` | number? | Only when it varies across sets | absent (constant) | `audioSoundProofing` |
| `count` | number | Classes with this set | 412 .. 1 | computed |
| `classes` | string[] | Their short names, sorted | | `_RecordName_` |

Not read: `boundsOffset` (per-class placement of the box), and PTU's new `rotation` (zero on all but one).

### `actorThresholds`

| Field | Type | Meaning | Source |
|---|---|---|---|
| `record` | string | The status record the stats come from: `PlayerStatusPU` | `actorstatuscomponent/playerstatuspu.json` |
| `stats[]` | object | Each environmental stat the record defines, in the order `Pressure`, `GasSaturationO2`, `GasSaturationCO2`, `GasSaturationCO`, `BodyTemperature`, `SuitTemperature`, `BodyRadiation`, `SuitRadiation` (the CO2 and CO stats are in no status record on either channel, so they are absent; they are listed so a build that adds them shows up) | `actorStats[]` |
| `stats[].stat`, `initial`, `min`, `max` | | Stat type, `initialValue`, `minimumStatValue`, `maximumStatValue` | `ActorStatData` |
| `stats[].statuses[]` | `{status, min, max, effects[]}` | A status is active while the stat is inside `[min, max]` (inferred from the field names) | `effectSetup.actorStatuses[]` (`actorStatusType`, `statusTrigger.trigger{Min,Max}Threshold`) |
| `statuses[].effects[]` | object | `effect`, its own band `min` / `max`, `kind` (the value struct type without `StatusEffect`: `DamageOverTime`, `DamageToDeathOverTime`, `ValueLinear`, `ValueAbsolute`), then the value struct's scalar fields named as in the record (`effectMin`, `effectMax`, `damageAtMin`, `damageAtMax`, `valueAtMin`, `valueAtMax`, `value`, `ignoresMultiplier`, `damageCurveMultiplier`) and `damagedParts` (body-part file stems) when non-empty | `statusEffectTriggers[]` |
| `stats[].linkedStats[]` | object | `stat` (the linked stat), `rule` and `pass` (struct types without `LinkedStatRule` / `LinkedStatPass`), then their scalar fields (`threshold`, `targetValue`) | `linkedStats[]` |
| `breathing[]` | object | `source` (`oxygenGasParams` or `breathableGasesParams`), `gasToInhale`, `gasToExhale` (`gases` keys), `gasMasRatio`, `gasConversionRate`, `gasPressureMaxEffect`, `actorStatusToAffect`, `gasLowQualityPercentage`, named as in the record | `ActorStaminaComponent.PlayerStamina` |
| `hudWarnings` | object | The numeric lists of `hudFeedbackParams`: `staminaWarning` [0.15], `atmosphereQualityWarning` [0.95, 0.75], `atmospherePressureWarning` [0.23, 0.15] | `hudFeedbackParams` |
| `profiles[]` | `{record, stats[], lacks[]?, differs[]?}` | Every `ActorStatusComponent` record: the environmental stats it defines, the player stats it lacks, and those it defines differently (any field of the stat differs) | `actorstatuscomponent/*` |

LIVE values (identical on PTU):

| Stat | Range, initial | Status and band | Effects |
|---|---|---|---|
| `Pressure` | 0..100, 1 | `Depressurization` 0..0.15 | `DepressurizationDamage` `DamageOverTime` from `effectMin` 0.15 (0) to `effectMax` 0 (4), `ignoresMultiplier` true |
| `GasSaturationO2` | 0..1, 1 | `PoorAtmosphereQuality` 0..0.95 | `Suffocation` 0..0.9 `ValueAbsolute` 0.012; `SuffocationDamage` 0..0.1, 0.1 (0) to 0 (2) |
| `BodyTemperature` | 0..100, 36.5 | `Hypothermia` 0..35; `Hyperthermia` 38..100 | ramps and `DamageToDeathOverTime` from 31 (to 24, parts both arms and legs) and from 42 (to 44), `damageCurveMultiplier` 1.5 |
| `SuitTemperature` | −1000..1000, 21 | none | |
| `BodyRadiation` | 0..10000, 0 | `RadiationSicknessMild` 1000..3299, `Moderate` 3300..6599, `Severe` 6600..10000 | `RadiationDamageHigh` 0.35 → 3.5 and 3.5 → 140; six `linkedStats` raising `WearHead` to 100 / 230 / 350 and `WearTorso` to 115 / 270 / 420 at 1000 / 3300 / 6600 |
| `SuitRadiation` | 0..55000, 0 | none | |

[Profiles](../datacore/rooms-atmosphere.md#actor-side-status-records) on LIVE: every NPC record (`PlayerStatusAI` and its boss, captain, elite, juggernaut, Vlk, Yormandi variants), `PlayerStatusCreature` and `PlayerStatusCorpse` lack `BodyTemperature` and `SuitTemperature`, which suggests NPCs do not take temperature effects; that is not established, since game code may handle a missing stat in other ways. `PlayerStatusEA` and `PlayerStatus` have only `Pressure` and `GasSaturationO2`. `PlayerStatusAI_Vanduul` differs on `Pressure` and `GasSaturationO2` (ranges 0..150 and 0..37). `PlayerStatusAI_VlkApex_irridatated` adds a different `BodyTemperature` (initial −300). `PlayerStatusAI_Unconscious_RescueMission` matches the player. `PowerSuitStatus`, `PowerSuitStatus_Combat` and `TransportStatus` have none. That the damage figures are per second is inferred, not stated (`_assumptions`).

### `summary`

Counts: `gasRules`, `gases`, `compositions`, `states`, `stateProperties`, `roomClasses`, `helmetRooms` (classes), `helmetRoomSets`, `connectorClasses`, `connectorSets`, `statusRecords`, and `roomClassesByType` (`none` for a class with no room component).

## Derived, estimated and curated values

`_assumptions` lists four entries. Values the domain computes rather than copies:

- `compositions{}.totalParts` and every `share`: parts over the sum of parts of that list, rounded to 6 places.
- `connectors[].apertureAreaSqmEstimate`: the product of the two largest `defaultAreaBounds` axes, on the inference that the thinnest axis is the wall depth. A fixed x · z would be wrong by up to about 100x on the 138 LIVE classes (140 PTU) whose thinnest axis is not y.
- `connectors[]` and `helmetRooms[]` grouping and counts; `connectorRules` hoisting.
- `actorThresholds.profiles[]`: set comparison of each record's environmental stats against the player record.

No curated sources.

## Redaction

[Nothing](README.md#redaction). The file carries no prose; `chemicalSymbol` is a short symbol string.

## Consumers

None yet. Proposed in the [system note](../datacore/rooms-atmosphere.md#dataset-gaps) for the [MCsim](../consumers/mcsim.md) fire page (how fast a room vents, equalises and recovers; what smoke, vacuum and heat do to crew) and for a starmap consumer (planet air).

## Not built

- [System-note gap 10](../datacore/rooms-atmosphere.md#dataset-gaps), `radiation` (the one hazardous room template, the 14 radiation emitters and the `HazardComponentParams` rows): skipped. The emitters and hazards sit on entities spread across `entities/vfx`, props and mission entities, which would widen the scope well past the room system for a low-priority reference.
- Gaps 6 to 9 and 11 belong to other datasets ([game-ship-components](game-ship-components.md), [game-armor](game-armor.md), [game-fire](game-fire.md)) or to `socpak.rs` (room volumes and the door graph). `connectors[]` here covers the connector half of gap 6; door breach fields (`SCItemDoorParams`) and airlock timers (`SCItemAirlockParams`) are not read.
- `AtmosphereBehavior` (presentation), `GlobalRoomStateParams`, `RadiationStateTemplate` and room radiation volumes are not read.

## Related

- [rooms-atmosphere](../datacore/rooms-atmosphere.md): the room-system records, units and gaps this file publishes
- [fire](../datacore/fire.md): how fire uses room oxygen, smoke and connectors
- [game-fire](game-fire.md): its own `rooms[]` for the 8 burnable room classes, and smoke
- [game-bodies](game-bodies.md): planet atmospheres and gas mixes from the planet files
- [game-armor](game-armor.md): suit and helmet protection against the actor thresholds
- [game-ship-components](game-ship-components.md): life support generators that feed rooms
- [dump-enhancements](../plans/specs/dump-enhancements.md): decision that no codex port is expected for this file
- [changelog](../changelog.md): new on 2026-11-27 in the DataCore pass
