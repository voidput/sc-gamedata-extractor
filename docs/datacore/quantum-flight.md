---
title: Quantum travel, interdiction, jump points and ship flight
tags: [docs, datacore]
updated: 2026-11-30
---

# Quantum travel, interdiction, jump points and ship flight

This note covers how a ship moves: the quantum drive and the global quantum rules, the devices that stop or pull a ship out of quantum (dampeners, snares, EMPs), the jump drive and jump point records, and the flight controller, thrusters and fuel items that define normal flight. The data sits in ship item entities under `entities/scitem/ships/`, a handful of global records (`globalquantumdriveparams`, `jumppoints`, `ifcs`), and the `starmap` folder. Builds compared: LIVE 4.10.201.48085 and PTU 5.0.202.46035. Record paths are relative to `libs/foundry/records/`.

## Records

| Folder | Root struct | LIVE | PTU | Holds |
|---|---|---|---|---|
| `entities/scitem/ships/quantumdrive/` | `SCItemQuantumDriveParams` (component) | 63 | 63 | Per-drive speed, acceleration, spool, cooldown, fuel, calibration |
| `globalquantumdriveparams/` | `QuantumDriveGlobalParams` | 1 | 1 | Global quantum rules, spline shaping, notifications, music |
| `squantumdriveeffecttagstemplate/` | `SQuantumDriveEffectTemplate` | 2 | 2 | VFX tag sets only |
| `entities/scitem/ships/quantumenforcementdevice/` | `SCItemQuantumInterdictionGeneratorParams` (component) | 6 | 6 | Player dampeners and snares |
| `entities/scitem/ships/weapons/qig/` | same | 1 | 1 | `qig_prototype`, the NPC interdiction device |
| `entities/scitem/ships/weapons/emp/` | `SCItemEMPParams` (component) | 7 | 7 | EMP generators |
| `entities/scitem/ships/jumpdrive/` | `SCItemJumpDriveParams` (12), `JumpDriveFlightParams` (5), `JumpTunnelForcesParams` (7) | 24 | 24 | Jump drives, tunnel flight tuning, tunnel forces |
| `jumppoints/` | `GlobalJumpDriveParams`, `GlobalJumpPointParams`, `GlobalJumpTunnelHostParams`, `JumpTravelCameraParams` | 4 | 4 | Global jump rules |
| `entities/jumppoints/` | `SJumpPointParams`, `SJumpTunnelHostParams`, `SJumpPointATCParams` | 5 | 5 | The jump point entity classes |
| `starmap/` | `StarMapObject` (2132 + 1 outside the folder), `StarMapObjectType` (21 / 22) | 2137 | 2137 | Locations and their quantum geometry |
| `starmappreset/` | `StarMapPreset` | 0 | 3 | PTU only, see below |
| `ssolarsystem/` | `SSolarSystem` | 3 | 3 | Stanton, Pyro, Nyx |
| `entities/scitem/ships/controller/` | `IFCSParams` (component of 277 / 275 flight controllers) | 493 | 491 | Flight model per ship |
| `entities/scitem/ships/thrusters/` | `SCItemThrusterParams` | 1485 | 1485 | Thrust and fuel burn |
| `entities/scitem/ships/fueltanks/` and others | `SCItemFuelTankParams` | 374 | 374 | Hydrogen and quantum tanks, fuel pods |
| `entities/scitem/ships/fuel_intakes/` | `SCItemFuelIntakeParams` | 159 | 159 | Intakes |
| `ifcs/` | `ESPParams`, `SIFCSEsp`, `SIFCSGameModeParams` | 7 | 7 | Aim assist (ESP) and game-mode flight switches |
| `capacitorassignment/` | `CapacitorAssignmentInputOutputDef` | 16 | 16 | Power-triangle curves the boost capacitor refers to |
| `landingpadsize/` | `LandingPadSize` | 6 | 6 | Pad size classes |
| `vehicle/` | careers, roles, labels | 76 | 77 | Vehicle career and role names |

Not ship data despite the names: `procedurallandingsetup/` (2 records) is character landing animation selection; `fuelparams/evathrusterfuel.json` is EVA suit fuel; `planetdaynighttemperatureparams/` (35 records) holds three cooling-rate numbers per planet or moon (`DayNightCoolingBaseRate`, `DayNightCoolingHumidityModifier`, `DayNightCoolingHumidityMultiplier`) and nothing about flight.

## Quantum drive

Each drive carries two copies of one struct, `SQuantumDriveParams`: `params` and `splineJumpParams`. All 63 drives are identical between LIVE and PTU.

| Field | Type | LIVE values/range | Meaning | In a dataset? |
|---|---|---|---|---|
| `quantumFuelRequirement` | float | 0.0049 – 0.14168; 1.0 on the four `qdrv_s0N_template` records | Fuel needed per unit of distance. Inference from the name; the distance unit is not stated | [game-ship-components](../datasets/game-ship-components.md) `quantumDrives[].stats` |
| `jumpRange` | float | 3.402823e38 on all 63 | Unbounded sentinel; unused | Read, then dropped as a sentinel |
| `disconnectRange` | float | 14,258 – 73,206 (12 distinct, grouped by manufacturer and size) | Meaning not established. Candidates from the name: party-link break distance | Read |
| `tracePoint` | string | empty on all 63 | Unused | No |
| `params.driveSpeed` | float | 161,410,900 – 1,262,910,000 | Top quantum speed; the unit (m/s) is inference | Read |
| `params.stageOneAccelRate` | float | 2,081,571 – 12,210,900 | First-stage acceleration | Read |
| `params.stageTwoAccelRate` | float | 4,218,356 – 28,659,150 | Second-stage acceleration | Read |
| `params.engageSpeed` | float | 1500 (S1), 84,000,000 (S2), 190,000,000 (S3), 200,000,000 (S4) | Meaning not established. On S2 to S4 it is a large fraction of `driveSpeed`, so it may be the speed at which stage one hands over to stage two (inference, weak) | Read |
| `params.spoolUpTime` | float | 3.6 – 10.1 s | Spool time before a jump | Read |
| `params.cooldownTime` | float | 7.4 – 35.2 s | Cooldown after a jump | Read |
| `params.interdictionEffectTime` | float | 1.3 – 3.3 s (15 distinct over the 63 drives) | Duration of the interdiction effect on this drive when it is pulled out. Inference from the name. On the named S1 to S3 drives it rises with the grade number (Grade 1: 1.3 – 1.7, Grade 4: 2.6 – 3.3); S4 drives and templates sit at 2.1 – 2.5 | game-ship-components `quantumDrives[].stats.interdictionEffectTime` (the spline copy stays `splineInterdictionEffectTime`) |
| `params.calibrationRate` | float | 1000 on all 126 struct instances | Calibration progress per second (inference) | Read |
| `params.minCalibrationRequirement` / `maxCalibrationRequirement` | float | 5000 / 10000 on all | Calibration amount needed. With rate 1000 this gives 5 to 10 s (inference) | Read |
| `params.calibrationProcessAngleLimit` / `calibrationWarningAngleLimit` | float | 5.0 / 8.0 degrees on all | Aim cone for calibration | game-ship-components `quantumDrives[].stats.calibrationProcessAngleLimit` / `calibrationWarningAngleLimit` |
| `params.calibrationDelayInSeconds` | float | 1.5 on all | Delay before calibration starts | game-ship-components `quantumDrives[].stats.calibrationDelayInSeconds` |
| `splineJumpParams.*` | same struct | `driveSpeed` 500,000 (S1) or 400,000 (S2 to S4); `stageOneAccelRate` 250; `stageTwoAccelRate` 50,000; `engageSpeed` 1500; `spoolUpTime` 4 / 6 / 7 / 9 by size; `cooldownTime` 0 – 41.4; `interdictionEffectTime` 5.0 on all 63 | A second, far slower drive profile. When the game uses it is not stated in the records | Read as `spline*` |
| `heatParams.*ThermalEnergyDraw` (5 fields) | float | 101 – 9,500,000 | All five fields hold the same value on every drive | `inFlightThermalEnergyDraw` only |
| `params.VFX*`, `ShaderNode*`, `effectTags` | | | Presentation only | No |

Fuel is drawn through the [resource network](item-resource-network.md), not through this struct. Every drive's `ItemResourceComponentParams` has two states, `Online` and `Travelling`. `Travelling` adds a `QuantumFuel` consumption of 4 to 56 `microResourceUnits` per second with `dynamicAmountOverride: ItemResourceDynamicAmountQuantumTravelFuel`, a marker struct with no fields. Inference: the engine replaces the listed amount at run time, using `quantumFuelRequirement` and the distance. Power draw is the same in both states (0 to 6 units).

Relationships: a ship's stock drive is the `hardpoint_quantum_drive` entry of its `SEntityComponentDefaultLoadoutParams`; the tank is a `QuantumFuelTank` item whose `ResourceContainer.capacity.standardCargoUnits` (0.6 – 65) is the fuel store.

Example, `entities/scitem/ships/quantumdrive/qdrv_wetk_s01_beacon_scitem.json`:

```json
{"_Type_": "SCItemQuantumDriveParams", "quantumFuelRequirement": 0.01862, "jumpRange": 3.402823e+38, "disconnectRange": 21656.0,
 "params": {"driveSpeed": 161410900.0, "cooldownTime": 11.9, "stageOneAccelRate": 9393000.0, "stageTwoAccelRate": 22045500.0,
            "engageSpeed": 1500.0, "spoolUpTime": 4.4, "interdictionEffectTime": 2.5, "calibrationRate": 1000.0,
            "minCalibrationRequirement": 5000.0, "maxCalibrationRequirement": 10000.0},
 "splineJumpParams": {"driveSpeed": 500000.0, "cooldownTime": 10.0, "stageOneAccelRate": 250.0, "stageTwoAccelRate": 50000.0,
                      "spoolUpTime": 4.0, "interdictionEffectTime": 5.0}}
```

### Global quantum rules

`globalquantumdriveparams/quantumdriveglobalparams.json` is identical on both channels. [game-quantum](../datasets/game-quantum.md) publishes 10 of its numbers and lists the rest. The ones a planner needs:

| Field | Value | Meaning | In a dataset? |
|---|---|---|---|
| `minimumAltitudeForQuantum` | 2000 | Minimum height above a surface | [game-quantum](../datasets/game-quantum.md) |
| `maximumAtmosphericPressureForQuantum` | 0.4 | Pressure ceiling for engaging | game-quantum |
| `maxLinkingRange` | 10000 | Party-jump link range | game-quantum |
| `splineTraversalParams.arrivalRadiusScalar` | 1.1 | Scales a destination's `arrivalRadius` (inference) | game-quantum |
| `interdictionNavPointClass` | `entities/navpoint_interdictedentity.json` | Entity placed where a ship is interdicted. It carries `SQuantumTracePointParams.lifeTime` 300 s | No |
| `inputDelay`, `scatterScale`, `maxRaycastDist`, `maxIconScaleRange` | 0.5, 1.0, 9000, 70,000,000 | Meaning not established | game-quantum |

Adjacent records: `entities/quantumtrail.json` (`SQuantumTrailParams`: `destructionTime` 300, `trailLength` 402,983.8, `viewableDistance` 10,000, `maxVisibleLength` 6000). `QuantumParams` inside each of the 24 game-mode records holds one value set everywhere: `quantumTargetThresholdAngle` 4.0, `lockingAngularSpeedThresholdPlayer` 3.0, `lockingLinearSpeedThresholdPlayer` 5.0 (AI: 10.0 and 40.0). `SWeaponActionFireTractorBeamTowingParams.quantumTowMassLimit` is 500,000 on both towing beams.

## Interdiction devices

One component type covers every device: `SCItemQuantumInterdictionGeneratorParams`, with a jammer sub-struct (the dampening field) and a pulse sub-struct (the snare). All items have `AttachDef.Type` `QuantumInterdictionGenerator`. All 7 records are identical between LIVE and PTU, field for field.

### Fields

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `jammerSettings.jammerRange` | float | 4000 – 12000 | Radius of the dampening field, metres (unit is inference) | [game-ship-components](../datasets/game-ship-components.md) `quantumEnforcement[].stats.jammerRange` |
| `jammerSettings.maxPowerDraw` | float | 200 on 6, 0 on `qig_prototype` | Jammer power draw | game-ship-components `quantumEnforcement[].stats.jammerMaxPowerDraw`; `maxPowerDraw` keeps the same jammer value as an alias |
| `jammerSettings.greenZoneCheckRange` | float | 4000 on 6, 0 on the prototype | Distance at which a nearby green zone (armistice) blocks the jammer (inference from the name) | game-ship-components `quantumEnforcement[].stats.jammerGreenZoneCheckRange` |
| `quantumInterdictionPulseSettings.radiusMeters` | float | 20000 (2 records), 10 (prototype), 1 (4 records) | Snare radius. 1 m is how a record says "no snare" | Read |
| `…chargeTimeSecs` | float | 90 on 6, 30 on the prototype | Time to charge the pulse | Read |
| `…dischargeTimeSecs` | float | 30 on 6, 10 on the prototype | Time a held charge takes to drain, or the time the pulse stays active. Which one is not established | Read |
| `…cooldownTimeSecs` | float | 1 on 6, 60 on the prototype | Cooldown after the pulse | Read |
| `…activationPhaseDuration_seconds` | float | 3 on 6, 1 on the prototype | Delay between triggering and the pulse taking effect (inference) | game-ship-components `quantumEnforcement[].stats.activationPhaseDuration_seconds` |
| `…disperseChargeTimeSeconds` | float | 5 on 6, 0.5 on the prototype | Time to dump a charge without firing (matches the `DisperseInteraction`) | game-ship-components `quantumEnforcement[].stats.disperseChargeTimeSeconds` |
| `…increaseChargeRateTimeSeconds` / `decreaseChargeRateTimeSeconds` | float | 3.5 (4.5 prototype) / 1.5 on all 7 | Ramp of the charge rate up and down; meaning beyond the name not established | game-ship-components `quantumEnforcement[].stats.increaseChargeRateTimeSeconds` / `decreaseChargeRateTimeSeconds` |
| `…maxPowerDraw` | float | 1100 on 6, 0 on the prototype | Pulse power draw at full (inference) | game-ship-components `quantumEnforcement[].stats.pulseMaxPowerDraw` |
| `…stopChargingPowerDrawFraction` | float | 0.2 on 6 | Below this share of power, charging stops (inference) | game-ship-components `quantumEnforcement[].stats.stopChargingPowerDrawFraction` |
| `…maxChargeRatePowerDrawFraction` | float | 0.85 on 6 | Power share for full charge rate (inference) | game-ship-components `quantumEnforcement[].stats.maxChargeRatePowerDrawFraction` |
| `…activePowerDrawFraction` | float | 0.95 on 6 | Power share while the pulse is active | game-ship-components `quantumEnforcement[].stats.activePowerDrawFraction` |
| `…tetheringPowerDrawFraction` | float | 0.8 on 6 | Power share while tethering a caught ship | game-ship-components `quantumEnforcement[].stats.tetheringPowerDrawFraction` |
| `…greenZoneCheckRange` | float | 30000 on 6, 0 on the prototype | Green-zone exclusion distance for the pulse (inference) | game-ship-components `quantumEnforcement[].stats.pulseGreenZoneCheckRange` |
| `basePowerDrawFraction` | float | 0.2 on 6, 0.18 on Reynie | Idle share of the device's power | game-ship-components `quantumEnforcement[].stats.basePowerDrawFraction` |
| `pulsePowerFraction` | float | 0.8 on 6, 0.82 on Reynie | Share reserved for the pulse | game-ship-components `quantumEnforcement[].stats.pulsePowerFraction` |
| `jammerPowerFraction` | float | 0.4 on 6, 0.18 on Reynie | Share reserved for the jammer | game-ship-components `quantumEnforcement[].stats.jammerPowerFraction` |
| `visualGraphParams` | struct | 9 states per device | Animation and effect state graph, see below | No |

### Per record (LIVE and PTU are the same)

| Record | Loc key | Size / Grade | `jammerRange` | `radiusMeters` | charge / discharge / cooldown (s) | Power segments online | EM signature | Health |
|---|---|---|---|---|---|---|---|---|
| `quantumenforcementdevice/qed_wetk_s03_reynie` | `@item_NameQED_WETK_S03_Reynie` | 1 / 1 | 12000 | 20000 | 90 / 30 / 1 | 1 | 17000 | none |
| `quantumenforcementdevice/qed_rsi_s03_scorpius` | `@item_NameQED_RSI_S04_Tidelock` | 3 / 3 | 5000 | 1 | 90 / 30 / 1 | 3 | 0 | none |
| `quantumenforcementdevice/qdmp_rsi_s03_captor` | `@item_NameQDMP_RSI_S03_Captor` | 3 / 3 | 4500 | 1 | 90 / 30 / 1 | 3 | 0 | 1100 |
| `quantumenforcementdevice/qdmp_wetk_s02_raven_x` | `@item_NameQDMP_WETK_S02_Raven_X` | 2 / 1 | 4750 | 1 | 90 / 30 / 1 | 3 | 0 | 1550 |
| `quantumenforcementdevice/qdmp_wetk_s01_burke` | `@item_NameQDMP_WETK_S01_Burke` | 1 / 1 | 4000 | 1 | 90 / 30 / 1 | 3 | 0 | none |
| `quantumenforcementdevice/qed_template` | `@LOC_PLACEHOLDER` | 1 / 1 | 12000 | 20000 | 90 / 30 / 1 | 3 | 0 | none |
| `weapons/qig/qig_prototype` | `@LOC_PLACEHOLDER` | 2 / 1 | 8000 | 10 | 30 / 10 / 60 | no resource component | – | none |

"Power segments" is `ItemResourceComponentParams.states[Online].deltas[Power].resourceAmountPerSecond.units` (`SPowerSegmentResourceUnit`), with `minimumConsumptionFraction` 1.0. How the 1100 and 200 `maxPowerDraw` figures relate to those segments is not stated. Reynie's file name says `s03` while its `AttachDef.Size` is 1, and the Mantis port takes Size 1; the Scorpius device's loc key says `S04` while the item is Size 3. Use `AttachDef`.

Only Reynie has a real snare among fitted devices. The four `radiusMeters` 1 records are dampeners: they jam, they do not pull ships out. The `startChargingIP` / `cancelChargingIP` / `disperseChargeIP` pointers are null on those four and set on Reynie, the template and the prototype, which agrees.

### Which ships carry what, and on which port

From `SEntityComponentDefaultLoadoutParams` of the vehicle entities (entries name the item by `entityClassName` or by `entityClassReference`; read both). Same on both channels except that the record `spaceships/drak_cutlass_blue_bis2950.json` does not exist on PTU.

| Device | Port name | Vehicles (LIVE count) | Port definition in the record |
|---|---|---|---|
| `qed_wetk_s03_reynie` | `hardpoint_interdiction_device` | RSI Mantis and 14 variants (`rsi_mantis*.json`, 15) | `SItemPortDef`, Size 1 – 1, type `QuantumInterdictionGenerator`, `Flags: uneditable` |
| `qed_rsi_s03_scorpius` | `hardpoint_spine` | `rsi_scorpius_antares` and 3 variants (4) | Port is not in the entity record (it is in the vehicle XML) |
| `qdmp_rsi_s03_captor` | `hardpoint_quantum_damp` | `mrai_guardian_qi` and 4 variants (5) | not in the record |
| `qdmp_wetk_s02_raven_x` | `hardpoint_qed` | `aegs_sabre_raven_ex` (1) | Size 2 – 2, `uneditable` |
| `qdmp_wetk_s01_burke` | `hardpoint_quantum_interdiction_generator` | `drak_cutlass_blue` and 3 variants (4; 3 on PTU) | not in the record |
| `qig_prototype` | `hardpoint_QIG` | 12 NPC ships: `aegs_avenger_stalker_pu_ai_bh`, `aegs_hammerhead_gs_pu_ai_nt_qig`, `anvl_valkyrie_pu_ai_{bh,nt}_qig`, `drak_cutlass_black_pu_ai_{advocacy,crim,nt,pir,sec_crusader}_qig`, `rsi_constellation_andromeda_gs_pu_ai_{nt,sec_blacjac,sec_crusader}_qig` | Size 2 – 2 on the Andromeda records |
| `qed_template` | – | none | – |

Every player port is `uneditable`, so the device cannot be swapped. Cockpit controls: `SDashboardQuantumInterdictionParams` exists on 605 dashboards and seats (602 PTU) and is non-null on 7: `toggleJammingIP` on the Scorpius Antares gunner and missile-control dashboards, the Sabre Raven EX pilot dashboard, the Guardian QI seat dashboard, the Cutlass Blue pilot seat, the Mantis pilot seat, and `anvl_hornet_f7c_mk2_dashboard_pilot` (a ship with no device in its loadout); `quantumInterdictionIP` on the Mantis pilot seat only. Inference: the Mantis is the only ship whose pilot can fire a pulse.

### State graph

`visualGraphParams.states` is an unnamed list of 9 states. Their transitions name these targets: `Idle`, `Charging`, `Discharging`, `Ready`, `Active`, `Tethering`, `Cooldown`, `Jamming`, `Off`. Transitions between charge states are driven by the variable `ChargePercentage`, cooldown by `CooldownPercentage`, the rest by fixed times (Idle to Jamming 5 s, Active to Tethering 1 s). This confirms that the device has distinct charging, ready, active, tethering and cooldown phases; the list order to name mapping is inference. The graph is presentation, the timings above come from the pulse settings.

Example, trimmed from `entities/scitem/ships/quantumenforcementdevice/qed_wetk_s03_reynie.json`:

```json
{"_Type_": "SCItemQuantumInterdictionGeneratorParams",
 "jammerSettings": {"jammerRange": 12000.0, "maxPowerDraw": 200.0, "greenZoneCheckRange": 4000.0},
 "quantumInterdictionPulseSettings": {"chargeTimeSecs": 90.0, "dischargeTimeSecs": 30.0, "cooldownTimeSecs": 1.0, "radiusMeters": 20000.0,
   "decreaseChargeRateTimeSeconds": 1.5, "increaseChargeRateTimeSeconds": 3.5, "activationPhaseDuration_seconds": 3.0,
   "disperseChargeTimeSeconds": 5.0, "maxPowerDraw": 1100.0, "stopChargingPowerDrawFraction": 0.2, "maxChargeRatePowerDrawFraction": 0.85,
   "activePowerDrawFraction": 0.95, "tetheringPowerDrawFraction": 0.8, "greenZoneCheckRange": 30000.0},
 "basePowerDrawFraction": 0.18, "pulsePowerFraction": 0.82, "jammerPowerFraction": 0.18}
```

### EMP generators

`SCItemEMPParams` on 7 items, type `EMP`, identical on both channels. game-ship-components publishes every number of the struct (`emp[].stats`).

| Record | Size | `chargeTime` | `unleashTime` | `cooldownTime` | `empRadius` / `minEmpRadius` | `physRadius` / `minPhysRadius` | `distortionDamage` | Fitted to |
|---|---|---|---|---|---|---|---|---|
| `aegs_emp_device_s4` | 4 | 20 | 1.5 | 22 | 750 / 250 | 1000 / 250 | 2750 | `aegs_avenger_warlock` (`hardpoint_weapon_emp`) |
| `aegs_emp_sentinel_s4` | 4 | 26 | 1.5 | 40 | 900 / 250 | 1201 / 250 | 3300 | `aegs_vanguard_sentinel` (`hardpoint_weapon_emp`) |
| `rsi_scorpius_emp_device` | 4 | 22 | 1.5 | 16 | 1100 / 250 | 1001 / 250 | 3300 | `rsi_scorpius_antares` (`hardpoint_EMP`) |
| `mxox_emp_device_s2` | 2 | 15 | 0.75 | 12 | 600 / 150 | 400 / 250 | 2750 | `aegs_sabre_raven` (both missile-rack ports) |
| `anvl_hawk_emp_device_s2` | 2 | 12 | 0.75 | 12 | 750 / 150 | 400 / 250 | 2475 | `anvl_hawk` (`hardpoint_missile_emp`) |
| `rsi_mantis_emp_device` | 2 | 12 | 0.75 | 12 | 750 / 250 | 400 / 250 | 1800 | no loadout |
| `tmbl_emp_device_s1` | 1 | 12 | 0.75 | 6 | 400 / 150 | 250 / 150 | 1000 | `tmbl_cyclone_aa` (`hardpoint_weapon_emp`) |

`pressure` is 0 on all 7. Each draws 1 power unit in state `Idle` and has 150 health. The difference between `empRadius` and `physRadius`, and how damage falls off between the minimum and maximum radius, is not stated. An EMP does not touch quantum travel in any field of these records.

### Monitored zones are not quantum devices

`entities/monitoredzone.json` (`MonitoredZoneParams.radiusKm` 50000, `strength` 1), `entities/scitem/mission_entities/monitorzonejammer.json` (40 km, −10) and the two `scramble_armisticezone_*` records (5 and 10 km, −1000) describe monitored (law/comms) coverage and things that cancel it. Nothing in them refers to quantum travel. [game-starmap](../datasets/game-starmap.md) already reads the first two for `monitoredRadius` / `jammerRadius`. They are identical on PTU.

## Jump drive, jump points, solar systems

### Jump drive

12 items (4 templates, 8 named), identical on both channels.

| Field | Type | LIVE values | Meaning | In a dataset? |
|---|---|---|---|---|
| `alignmentRate` | float | 0.33 (S1), 0.2 (S2 to S4) | Rate the alignment gauge fills | [game-ship-components](../datasets/game-ship-components.md) `jumpDrives[].stats` |
| `alignmentDecayRate` | float | 0.1 on all 12 | Decay when off-axis | Read |
| `tuningRate` | float | 0.2 / 0.22 / 0.24 / 0.26 for S1 to S4 | Rate the tuning gauge fills; needs `requiredTuningAmount` 20 (global) (inference; the records do not link the two) | Read |
| `tuningDecayRate` | float | 0.5 on all 12 | | Read |
| `fuelUsageEfficiencyMultiplier` | float | 1.0 / 1.5 / 4.5 / 8.0 for S1 to S4 | Multiplier on jump fuel cost | Read |
| `flightTuning` | ref | `jumpdriveflighttuning_s01…s04` | In-tunnel handling | game-ship-components `jumpDrives[].detail.flightTuning` and `jumpDrives[].stats.tunnel*` |
| `tunnelForces` | ref | `jumptunnelforces_s01…s04` | Forces the tunnel applies | **No** |
| `jumpDriveEffectParams.travelParams` | struct | `interactionStartDistance` 500, `reactionBurstTriggerDistance` 700, `tunnelResponseDistanceAheadRange` 100 – 600 on all 12 | Constant | No |
| `jumpDriveEffectParams.exitParams` | struct | `exitTrailTime` 10, `exitSpeedRange` 100 – 1500 on all 12 | Speed range leaving the tunnel (inference) | No |

The drive's resource state `Transiting` consumes `QuantumFuel` with `dynamicAmountOverride: ItemResourceDynamicAmountJumpTravelFuel` (listed amount 0). The jump point entity sets the base cost: `SJumpPointParams.requiredFuel` 240,000. Inference: fuel per jump = `requiredFuel` × `fuelUsageEfficiencyMultiplier`, in units the records do not name.

In-tunnel flight, `JumpDriveFlightParams` (5 records, same on PTU):

| Tuning | Linear accel per axis | `maxSpeed` | `linearAccelDecay` | Max angular velocity (x, y, z) | Steering accel / with boost |
|---|---|---|---|---|---|
| `s01` | 500 | 1300 | 2 | 60, 180, 60 | 450 / 600 |
| `s02` | 400 | 1300 | 4 | 40, 100, 40 | 416.67 / 683.33 |
| `s03` | 300 | 1300 | 5 | 35, 70, 35 | 383.33 / 766.67 |
| `s04` | 200 | 1300 | 8 | 35, 40, 35 | 350 / 850 |
| `default` | 250 | 1300 | 3 | 50, 175, 50 | 600 / 850 |

`respoolTime` 3 and `exitRecoverySpeed` 200 on all five; `steering.useSteeringParams` is false on all five, so the steering numbers may be unused. The tunnel boost (`SVehicleAfterburnerParams`) is separate from the ship's: `capacity` 5, `costPerSec` 1, `regenPerSec` 0.75, `regenDelayAfterUse` 2 on `s01`. `JumpTunnelForcesParams` (7 records): `linearAccelerationLimit` 400 and `angularSpeedLimit` 120 on all, `linearSpeedLimit` 1000 (1200 on one).

### Global jump rules (`jumppoints/`, identical on both channels)

| Record | Fields that govern play |
|---|---|
| `globaljumppointparams.json` | `alignmentAngle` 22.5, `alignmentTolerance` 10, `alignmentRange` 15000, `startClosingTime` 70, `shipPullInDelayTime` 1.5, `shipPullInBufferTime` 15, `debrisPushOutAcceleration` 50, `debrisPushOutMaximumSpeed` 200; nested opening (`openingTime` 3, `revealTime` 10), closing (`closingTime` 5, `shrinkTime` 5) and tuning (`requiredTuningAmount` 20) |
| `globaljumpdriveparams.json` | `checksPassedDelay` 2, `obstructionPaddingSize` 50, `wallRepelBounceVelocity` 850; the rest is audio, music, VFX |
| `globaljumptunnelhostparams.json` | `tunnelGenerationParams`: `tunnelRadius` 1000, `tunnelRadiusGameplayBuffer` 100, `tunnelLength` 110,000, `entranceLength` 15,000, `exitLength` 8000; `tunnelFailureParams`: `exitMaximumSpeed` 400, wear and distortion ratios 0.5 each, `teleportRangeOffset` 1,000,000 – 10,000,000; `tunnelExitParams.defaultDistanceRange` 50 – 80; `entityPullInAcceleration` 2000 |

With `tunnelLength` 110,000 and tunnel `maxSpeed` 1300, a clean transit takes at least about 85 s (estimate; the tunnel is generated in sections and the record does not state the travelled length).

### Jump point entity

`entities/jumppoints/jumppoint_permanent.json`, `SJumpPointParams`: `linkingRange` 80,000, `requiredFuel` 240,000, `largestShipSize` → `landingpadsize/landingpadsize.xlarge.json`, `entrancePushAreaParams` (`areaRadius` 7000, `softPushAreaDistance` 1000, `strength` 900). `jumpGateSuperGuid` is empty. PTU differs only in an added empty radar list.

`LandingPadSize` classes (ship x, y, z in metres): tiny 12×16×6, xsmall 24×32×12, small 48×48×16, medium 56×88×18, large 72×128×36, xlarge 160×272×64. Ground-vehicle sizes exist for small, medium and large only.

### Jump points on the star map

Jump points are ordinary `StarMapObject` records named `starmap/pu/**/jumppoint_*.json` (23 on LIVE, including one template). The usual values are `size` 313,900, `quantumTravelData.obstructionRadius` 10,500, `arrivalRadius` 18,000, `adoptionRadius` 500,000 (all four on 18 of 23; the two Hurston/microTech points and the wreck-site record differ in `adoptionRadius` or `arrivalRadius`); `jumppoint_nyx_castra` and `jumppoint_nyx_pyro` instead carry `obstructionRadius` 419,700 and `arrivalRadius` 1800. Their `type` is `Anomaly` for most, `JumpPoint` for the Stanton–Terra and Stanton–Magnus records, `PointOfInterest` for the two Hurston/microTech ones. `StarMapObjectType.validQuantumTravelDestination` is false for `JumpPoint` and `Anomaly`. No field on the object names the destination system: the link between the two ends of a jump is not in these records.

`SSolarSystem` (3 records, same on PTU): `Name`, `SolarSystemRecord` (the star map root), `DefaultLocation`, `galacticPosition` (Stanton 49.53, −2.63, 16.48; Pyro 40.13, 8.41, −17.22; Nyx 20.0, 8.41, −17.22), and two tint colours. [game-starmap](../datasets/game-starmap.md) publishes `galacticPosition` and `defaultLocation` in `systems[]`.

## Ship flight

### Flight controller (`IFCSParams`)

One per ship variant, in `entities/scitem/ships/controller/controller_flight_*.json` (277 LIVE, 275 PTU). The ship fits it through its default loadout.

| Field | Type | LIVE values/range | Meaning | In a dataset? |
|---|---|---|---|---|
| `scmSpeed` | float | 22 – 900 | SCM speed limit, m/s | [game-ships](../datasets/game-ships.md) `flight.scmSpeed` |
| `maxSpeed` | float | 523 – 1575 | NAV speed limit | `flight.maxSpeed` |
| `boostSpeedForward` / `boostSpeedBackward` | float | 220 – 1280 / 24 – 900 | Boosted speed limits | Read |
| `maxAngularVelocity` | Vec3 | per ship | Pitch (x), roll (y), yaw (z), deg/s | Read as `pitch`, `yaw`, `roll` |
| `speedProfile.angularVelocity` | Vec3 | differs from `maxAngularVelocity` on all 277 | A second rate set; which the game uses is not stated | Fallback only |
| `speedProfile.positiveLinearTimeToFullSpeed` / `negative…` | Vec3 | per ship (Gladius 1.85, 1.64, 1.85) | Seconds to reach full speed per axis | **No** |
| `positiveLinearScale` / `negativeLinearScale` | Vec3 | per ship | Per-axis scale on linear acceleration | **No** |
| `positiveAngularScale` / `negativeAngularScale` | Vec3 | per ship | Per-axis scale on angular acceleration | **No** |
| `accelerationData.*Scale` | Vec3 | equals the top-level scales on 117 of 277 | A second set under the newer model | **No** |
| `linearAccelDecay` / `angularAccelDecay` | float | 1.0 – 12.5 / 2.5 – 14.25 | Decay rates | **No** |
| `jerkProfile.linJerkTime` / `angJerkTime` | Vec3 | per ship | Acceleration onset time | **Built**: game-ships `flightControllers[].model.jerkProfile` |
| `afterburnerNew.capacitorMax` | float | 20 on 527 of 554 struct instances (both afterburner copies counted); 10 – 2800 | Boost capacitor size | `flight.boostCapacitor.max` |
| `afterburnerNew.capacitorRegenPerSec` | float | 0.75 on 541 | Regen per second | Read |
| `afterburnerNew.capacitorRegenDelayAfterUse` | float | 0.2 – 4.0 | Regen delay | Read |
| `afterburnerNew.capacitorAfterburnerIdleCost` | float | 1.0 on 541; up to 50 | Capacitor drain per second while boosting (inference) | **No** |
| `afterburnerNew.capacitorAfterburnerLinearCost` / `AngularCost` | float | 0 on 548 | Extra drain by input | **No** |
| `afterburnerNew.afterburnerCapacitorThresholdRatio` | float | 0.25 on 506 | Minimum charge to start boosting (inference) | **No** |
| `afterburnerNew.afterburnAccelMultiplierPositive` / `Negative` | Vec3 | per ship (Gladius 1.3, 1.55, 1.3) | Boost multiplier on acceleration per axis | **No** |
| `afterburnerNew.afterburnLinSpeedMultiplier*`, `afterburnAng*Multiplier` | Vec3 | per ship | Boost multipliers on speed and rotation | **No** |
| `afterburnerNew.afterburnerRampUpTime` / `RampDownTime` / `PreDelayTime` | float | 0.6 on 405 / 0.2 – 0.8 / 0 on 533 | Boost onset | **No** |
| `afterburner` | struct | differs from `afterburnerNew` on all 277 | Older copy; which is live is implied by the `New` suffix only | No |
| `ifcsCoreParams` | struct | `bootWaitTime` 4, `spoolUpTime` 3, `stunThresholdGs` 50 on all 277 | Constant | `stunThresholdGs` read |
| `authoredMotionLimits.linearMaxAcceleration` | float | 400 on all 277 | Global cap on linear acceleration | **No** |
| `fuelUsageParams.idleCost`, `fuelCostPer10KNewton` | units | 0 on all 277 | Unused; burn is set on the thrusters | No |
| `fuelUsageParams.noFuelThresholdRatio`, `noFuelParams.*` | float | 0.1 on all | Below 10 % fuel, acceleration and rotation scale to 0.1 (inference) | **No** |
| `atmosphericFlightParams.aerodynamicsParams` | struct | lift, drag and torque coefficients and curves; the same on all 277 controllers but one curve on 5 | Atmospheric model | **Built**: game-ships `rules.atmosphericFlight.aerodynamics`, `flightControllers` |
| `thrusterEfficiencyParams.atmosphericEfficiencyCurve` | Bezier | the same on all 277 | Thrust change with atmosphere | **Built**: game-ships `rules.atmosphericFlight.thrusterEfficiency` |
| `liftMultiplier`, `dragMultiplier`, `scmMaxDragMultiplier` | float | 7, 5, 4 on all 277 | Constant | **Built**: game-ships `rules.atmosphericFlight` |
| `precisionMinDistance` / `precisionMaxDistance`, `precisionLandingMultiplier` | float | 5 – 15 / 40 – 150, 0.65 – 1.0 | Precision (landing) mode | **No** |

The records carry no absolute acceleration. Acceleration per axis has to come from thruster `thrustCapacity` summed per direction, scaled by the IFCS scales, divided by ship mass (inference). Ship mass is [not in the DataCore](README.md#what-the-datacore-does-not-hold): the vehicle entity holds `VehicleComponentParams.vehicleDefinition`, a path to the vehicle XML where mass and port geometry live.

`SCItemFlightControllerParams` beside it holds interaction pointers and constants (`fuelWarningDisplayTime` 8, `passiveRefuelWarningThresholdPercentage` 80). `ifcs/ifcsgamemodeparams_default.json`: `enableNewModel` false, `allowDisablingIFCSCore` true, `cruiseModeOnByDefault` false, four `physicsDamping` entries (0.154321, 0, 0, 0.154321; `transitionTime` 4).

Example, trimmed from `entities/scitem/ships/controller/controller_flight_aegs_gladius.json`:

```json
{"_Type_": "IFCSParams", "scmSpeed": 226.0, "boostSpeedForward": 520.0, "boostSpeedBackward": 268.0, "maxSpeed": 1193.0,
 "maxAngularVelocity": {"x": 68.0, "y": 200.0, "z": 52.0},
 "positiveLinearScale": {"x": 1.0, "y": 1.0, "z": 1.036}, "negativeLinearScale": {"x": 1.0, "y": 1.0, "z": 0.518},
 "speedProfile": {"positiveLinearTimeToFullSpeed": {"x": 1.85, "y": 1.64, "z": 1.85}},
 "afterburnerNew": {"afterburnAccelMultiplierPositive": {"x": 1.3, "y": 1.55, "z": 1.3}, "capacitorMax": 20.0,
   "capacitorAfterburnerIdleCost": 1.0, "capacitorRegenDelayAfterUse": 0.2, "capacitorRegenPerSec": 0.75,
   "afterburnerCapacitorThresholdRatio": 0.25, "afterburnerRampUpTime": 0.6, "afterburnerRampDownTime": 0.3}}
```

### Thrusters

| Field | Type | LIVE values/range | Meaning | In a dataset? |
|---|---|---|---|---|
| `thrustCapacity` | float | 0 – 1e10 (0 on 3 Mustang aux thrusters; 1e10 on `orig_m80_thruster_main` and `_retro`, a placeholder) | Thrust in newtons (unit is inference from `…Per10KNewton`) | [game-ship-components](../datasets/game-ship-components.md) `thrusters[].stats`; game-ships sums it as `thrustMain` / `thrustRetro` / `thrustManeuver` |
| `thrustCapacityNew` | float | non-zero on 72 of 1485 | A second thrust value. Gladius main: 2,324,002 old, 2,123,176 new | **No** |
| `fuelBurnRatePer10KNewton` | float | 0.0047 – 0.37; 65 distinct, 0.125 on 676 | Fuel per second per 10 kN (inference) | Read |
| `fuelBurnRatePer10KNewtonRN` | `SStandardResourceUnit` (1459) or `SMicroResourceUnit` (26) | e.g. 2.37e-07 standard units on the Gladius | The same rate in resource-network units ("RN" reading is inference). Values are per ship and do not track the float field | **No** |
| `thrusterType` | enum | Maneuver 810, Main 380, Retro 295 | | Read |
| `onlyActiveInVTOL` | bool | true on 31 | VTOL-only thruster | **No** |
| `minHealthThrustMultiplier` | float | 0.25 on all 1485 | Thrust floor when damaged | Read |
| `noFuelThresholdRatio` | float | 0.1 on all | | No |

Each thruster's [resource state](item-resource-network.md#thrusters) `Online` consumes `Fuel` with `dynamicAmountOverride: ItemResourceDynamicAmountThrusterFuel` (listed amount 1 centi-unit). Inference: actual burn is computed from thrust output and one of the two burn-rate fields. Because `IFCSParams.enableNewModel` is false in the game-mode record while `thrustCapacityNew` and the `RN` field exist, which pair is live is an open question.

### Fuel tanks and intakes

`SCItemFuelTankParams` holds only `hydrogenMaxFlowMultiplier` and `quantumMaxFlowMultiplier` (1.0 on 347 of 374; 0.45 – 2.15 on the 27 fuel pods) and pump states. Capacity is `ResourceContainer.capacity.standardCargoUnits`: `FuelTank` 0.3 – 10,000 (183 records), `QuantumFuelTank` 0.6 – 65 (157), `ExternalFuelTank` 4.8 – 60 (31). game-ship-components reads the capacity; game-ships sums it as `fuel` and `quantumFuel`. The flow multipliers are not read.

`SCItemFuelIntakeParams`: `fuelPushRate` 0 on 72 of 159, otherwise 0.5 – 400; `minimumRate` 0.2 on 134. No dataset reads intakes (one intake appears in `fuelTanks` because it also has the tank component).

## How the pieces chain

Quantum jump:

1. Preconditions. The ship must be above `minimumAltitudeForQuantum` 2000 and below `maximumAtmosphericPressureForQuantum` 0.4. Stated by the data as values; that they gate the jump is inference from the names.
2. Target validity. The destination's `StarMapObjectType.validQuantumTravelDestination` must be true and `blockTravel` false; bodies along the line block it within `quantumTravelData.obstructionRadius`. Fields stated; the test is inference.
3. Calibration. Progress at `calibrationRate` 1000 per second toward a requirement between 5000 and 10000, while the aim stays inside `calibrationProcessAngleLimit` 5°, after `calibrationDelayInSeconds` 1.5. All values are constant across drives. Inference: 5 to 10 s, chosen by distance.
4. Spool. `params.spoolUpTime` seconds (3.6 – 10.1). Stated.
5. Travel. Acceleration at `stageOneAccelRate`, then `stageTwoAccelRate`, up to `driveSpeed`, and the reverse on arrival. The records state the three numbers and not the profile, so trip time is an estimate. A workable estimate: with distance d, top speed v and a mean acceleration a, time ≈ d/v + v/a when d > v²/a, else 2·√(d/a). On the Beacon v/a is 7 to 17 s depending on which stage rate is used, so on trips of millions of kilometres the d/v term dominates and the choice of profile changes the answer by seconds.
6. Arrival. The ship drops out at the destination's `arrivalRadius` (times `arrivalRadiusScalar` 1.1, inference).
7. Cooldown. `params.cooldownTime` (7.4 – 35.2 s). Stated.
8. Fuel. `quantumFuelRequirement` × distance in an unstated unit, drawn from the quantum tank during the `Travelling` state. Inference.

[No published dataset computes a trip time](../plans/specs/cross-dataset-derivations.md#d6-trip-quantum-and-fit-estimates-all-estimate). [game-ship-components](../datasets/game-ship-components.md) copies the drive inputs; [game-starmap](../datasets/game-starmap.md) adds `minimumQuantumStartEstimate` (`size` + 2000). The inputs it copies are the right ones for the estimate above, now including `params.interdictionEffectTime` and the calibration angle fields.

Interdiction:

1. Dampening. With the jammer switched on (`SetJammerSwitchOn`), the device affects a sphere of `jammerRange` metres. Inference from names and the `Jamming` state: ships inside cannot spool or engage. The records do not state the effect on a ship already in transit passing through.
2. Snare. `StartChargeInteraction` charges for `chargeTimeSecs` 90; the charge rate ramps over `increaseChargeRateTimeSeconds` 3.5 and needs at least 20 % power to continue, 85 % for full rate. Once `Ready`, triggering takes `activationPhaseDuration_seconds` 3 to become `Active`. Values stated; sequence inferred from the state graph.
3. Catch. While `Active`, a ship in quantum that comes within `radiusMeters` (20,000 on Reynie) of the device is pulled out. The radius is stated; that the test is distance from the device to the ship's path is inference. The caught ship's drive plays its interdiction effect for `params.interdictionEffectTime` (1.3 – 3.3 s), and the game spawns `navpoint_interdictedentity` there, a trace point that lasts 300 s.
4. Hold. The device enters `Tethering` (80 % power). What tethering does to the caught ship, and for how long, is not in the records; `dischargeTimeSecs` 30 is the likely duration of the active window (inference).
5. Reset. `cooldownTimeSecs` 1 on player devices, 60 on the NPC prototype. `DisperseInteraction` dumps a charge in 5 s.
6. Exclusion. `greenZoneCheckRange` 30,000 (pulse) and 4,000 (jammer): inference that the device will not operate that close to a green zone.

The NPC device `qig_prototype` has `radiusMeters` 10 and `jammerRange` 8000. A 10 m snare cannot be what stops players in NPC interdiction encounters; those are likely driven by mission logic, with the item present for its jammer and visuals (inference).

Jump: align within `alignmentAngle` 22.5° ± 10° inside `alignmentRange` 15,000 of the point, fill the alignment gauge at `alignmentRate`, tune at `tuningRate` to `requiredTuningAmount` 20 (77 to 100 s at 0.2 – 0.26 per second if the rate is per second; inference), the point opens (`openingTime` 3), the ship is pulled in after `shipPullInDelayTime` 1.5, flies a 110 km tunnel under the size-class tuning, and the point starts closing at `startClosingTime` 70.

## LIVE vs PTU

- Quantum drives (63), global quantum params, interdiction generators (7), EMPs (7), jump drives (12), jump flight tuning, global jump records, monitored-zone records, landing pad sizes, `ifcs/`, fuel intakes: identical.
- `SCOptionalThrustParams` (2142 instances on LIVE, none on PTU) is EVA suit thruster data, not ship data. It was the element type of `SCItemSuitThrusterPackParams.OptionalThrustParams`, a list of speed overrides keyed by an `activationTag` (`MaxLinearVelocity` 3.0 / 0.85 / 1.5 with boost 4.0 / 1.0 / 2.0). On PTU the field is still present and is an empty list on all 196 packs, and nothing replaces it: the only remaining speeds are `DefaultThrustParams` (6.0). PTU also removes the pack component from 554 armour records (727 → 196 packs; e.g. `entities/scitem/characters/human/armor/pu_armor/heavy/core/cds_combat_heavy_core_03_01_01.json` loses it), sets `fuelParams` to null on all packs (713 referenced `fuelparams/evathrusterfuel.json` on LIVE), and on `ksar_undersuit_01_02_11` changes `MaxLinearDeceleration` 10 → 7.5 and `LinearAccelerationDecay` 10 → 1000. PTU adds one struct that may relate: `InteractionConditionEntityIsInZeroG` (1).
- `StarMapObject.skipCollisionCheckIfInArrivalRadius` (PTU only) is true on 24 objects, all in `starmap/pu/mission_item/` (quantum, distress, patrol, refuel, bounty and rendezvous beacons, e.g. `mission_qt_quantum_beacon.json`, `arrivalRadius` 10,000). Inference: mission beacons no longer fail the route collision test when the ship is already inside their arrival radius.
- `starmappreset/` (PTU only): `general.json`, `hub.json`, `sector.json`. Each is a `StarMapPreset` bundling a type, visibility flags, display settings, `quantumTravelData` (`arrivalRadius` 20,000, `arrivalPointDetectionOffset` 10,000, `subPointRadiusMultiplier` 1.5 on all three), location params and radar settings. `general` is hidden and blocks travel; `hub` and `sector` are visible and use the new object type `Outpost_OnInteration`. No other PTU record references the folder, so what consumes the presets is not established; they read as templates for star map objects created at run time.
- `StarMapObjectType`: 21 → 22, adding `Outpost_OnInteration` (`validQuantumTravelDestination` true).
- `StarMapObject.overrideShowInRouteOnly` is `True` on 293 objects on PTU (0 on LIVE), 200 of them under `pyro1_l3`.
- `quantumTravelData` added on PTU to `nyx1`, `nyx2`, `nyx3` (e.g. `nyx1`: `obstructionRadius` 1,008,900, `arrivalRadius` 1,050,000, `adoptionRadius` 20,000,000); `nyx2.size` 1,000,000 → 599,500.
- Flight controllers: 277 → 275 (`controller_flight_anvl_liberator_blade_hnd` and `_spd` removed). Two changed: `controller_flight_anvl_lightning_f8c` (`maxAngularVelocity` 38, 140, 35 → 42, 150, 37) and `controller_flight_krig_s65_stingray` (angular scales).
- Thrusters: 13 `thrustCapacity` changes (seven `krig_s65_stingray_*`, five `anvl_lightning_f8_thruster_main*` 5,305,440 → 5,892,468, one Stinger) and `misc_starfarer_thruster_retro` `thrusterType` Maneuver → Retro. `anvl_liberator_thruster_template` replaces `anvl_liberator_thruster`.
- Hydrogen tanks: `ResourceContainer.inclusiveResources` changes from `ResourceType.PlasmaFuel` to `ResourceType.HydrogenFuel` on all 214 `FuelTank` / `ExternalFuelTank` records. Capacities are unchanged.
- `spaceships/drak_cutlass_blue_bis2950.json` is gone on PTU; it is the only difference in which vehicles carry an interdiction device.

## Dataset gaps

1. `SCItemQuantumInterdictionGeneratorParams.quantumInterdictionPulseSettings.{activationPhaseDuration_seconds, disperseChargeTimeSeconds, increaseChargeRateTimeSeconds, decreaseChargeRateTimeSeconds, greenZoneCheckRange, stopChargingPowerDrawFraction, maxChargeRatePowerDrawFraction, activePowerDrawFraction, tetheringPowerDrawFraction}` → [game-ship-components](../datasets/game-ship-components.md) `quantumEnforcement[].stats`, same names with `greenZoneCheckRange` as `pulseGreenZoneCheckRange`. Serves [snares](../consumers/snares.md): the full charge-to-fire timeline and the keep-out distance from armistice zones. Copy. **Built**: game-ship-components `quantumEnforcement[].stats.activationPhaseDuration_seconds`, `disperseChargeTimeSeconds`, `increaseChargeRateTimeSeconds`, `decreaseChargeRateTimeSeconds`, `pulseGreenZoneCheckRange`, `stopChargingPowerDrawFraction`, `maxChargeRatePowerDrawFraction`, `activePowerDrawFraction`, `tetheringPowerDrawFraction`.
2. `…quantumInterdictionPulseSettings.maxPowerDraw` → `pulseMaxPowerDraw`, and rename the existing value to `jammerMaxPowerDraw` (keep `maxPowerDraw` as an alias). Today the pulse value (1100) is lost to a key collision. Plus `basePowerDrawFraction`, `pulsePowerFraction`, `jammerPowerFraction`, `jammerSettings.greenZoneCheckRange` → `jammerGreenZoneCheckRange`. Serves snares (power budget). Copy. **Built**: `quantumEnforcement[].stats.pulseMaxPowerDraw` (1100), `jammerMaxPowerDraw` (200), `maxPowerDraw` unchanged (the jammer's 200), `basePowerDrawFraction`, `pulsePowerFraction`, `jammerPowerFraction`, `jammerGreenZoneCheckRange`.
3. `SCItemQuantumDriveParams.params.interdictionEffectTime` → game-ship-components `quantumDrives[].stats.interdictionEffectTime`. Serves snares: how long a caught ship is held by its own drive. Copy. Add `params.calibrationProcessAngleLimit`, `calibrationWarningAngleLimit`, `calibrationDelayInSeconds` in the same change. **Built**: `quantumDrives[].stats.interdictionEffectTime`, `calibrationProcessAngleLimit`, `calibrationWarningAngleLimit`, `calibrationDelayInSeconds`.
4. Device carriers: vehicle default loadout entry → game-ship-components `quantumEnforcement[].stockOn[]` as `{vehicle, port}`, with `uneditable` from the port where the record has it. [game-ships](../datasets/game-ships.md) already has `loadout.quantumEnforcement[].item`; the port name and the reverse list are missing. Serves snares and sc-telemetry. Join. **Built**: `quantumEnforcement[].stockPorts[]` as `{vehicle, port, uneditable?}`, joined from game-ships `loadout.quantumEnforcement[].ports[]` in the reverse-link pass, with `uneditable` from the port's `flags` (41 entries on LIVE, 40 on PTU). `stockOn[]` keeps its string form.
5. Interdiction role per device: `radiusMeters > 100` → `quantumEnforcement[].kind` `snare` / `dampener`. snares already applies this rule; publishing it stops each consumer re-deriving the 1 m convention. Estimate (a rule, not a field). **Built**: `quantumEnforcement[].kind`, with the rule stated in the dataset's `_assumptions`.
6. `IFCSParams.{positiveLinearScale, negativeLinearScale, positiveAngularScale, negativeAngularScale, speedProfile.positiveLinearTimeToFullSpeed, speedProfile.negativeLinearTimeToFullSpeed, linearAccelDecay, angularAccelDecay}` → game-ships `flight.*`. Serves [sc-telemetry](../consumers/sc-telemetry.md) and [MCsim](../consumers/mcsim.md): per-axis handling. Copy. **Built**: game-ships `flight.positiveLinearScale`, `negativeLinearScale`, `positiveAngularScale`, `negativeAngularScale`, `positiveLinearTimeToFullSpeed`, `negativeLinearTimeToFullSpeed`, `linearAccelDecay`, `angularAccelDecay`.
7. `IFCSParams.afterburnerNew.{capacitorAfterburnerIdleCost, afterburnerCapacitorThresholdRatio, afterburnAccelMultiplierPositive, afterburnAccelMultiplierNegative, afterburnLinSpeedMultiplierPositive, afterburnLinSpeedMultiplierNegative, afterburnAngAccelMultiplier, afterburnAngVelocityMultiplier, afterburnerRampUpTime, afterburnerRampDownTime}` → game-ships `flight.boost.*`. With `capacitorMax` and the idle cost this gives boost duration (20 s on a stock 20 / 1.0 ship). Serves sc-telemetry and MCsim. Copy; the duration is an estimate. **Built**: game-ships `flight.boost` (`idleCost`, `linearCost`, `angularCost`, `thresholdRatio`, `accelMultiplierPositive` / `Negative`, `linSpeedMultiplierPositive` / `Negative`, `angAccelMultiplier`, `angVelocityMultiplier`, `rampUpTime`, `rampDownTime`, and `durationEstimate` with its assumption in `_assumptions`).
8. `SCItemThrusterParams.{thrustCapacityNew, fuelBurnRatePer10KNewtonRN, onlyActiveInVTOL}` → game-ship-components `thrusters[].stats`. Serves sc-telemetry (fuel burn). Copy, marked as unresolved which pair is live. **Built**: game-ship-components `thrusters[].stats.thrustCapacityNew` (non-zero only), `fuelBurnRatePer10KNewtonRN` (standard units) or `fuelBurnRatePer10KNewtonRNMicro` (micro units), and `detail.onlyActiveInVTOL` (true only).
9. `SCItemJumpDriveParams.flightTuning` → `JumpDriveFlightParams` (linear acceleration, `maxSpeed`, angular limits) and `SJumpPointParams.requiredFuel` × `fuelUsageEfficiencyMultiplier` → game-ship-components `jumpDrives[].stats.tunnel*` and `jumpFuelEstimate`. Serves snares route planning across systems. Join; the fuel product is an estimate. **Built**: `jumpDrives[].stats.tunnelMaxSpeed`, `tunnelLinearAccelerationPositiveX` / `Y` / `Z` and `tunnelLinearAccelerationNegativeX` / `Y` / `Z` (always six keys; all six are equal on every LIVE and PTU record), `tunnelLinearAccelDecay`, `tunnelMaxAngularVelocityX` / `Y` / `Z`, `tunnelAngularAccelerationDecay`, `tunnelRespoolTime`, `tunnelExitRecoverySpeed`, `detail.flightTuning`, and `jumpFuelEstimate` with its `_assumptions` note.
10. `GlobalJumpPointParams` and `GlobalJumpTunnelHostParams.tunnelGenerationParams` → [game-quantum](../datasets/game-quantum.md) `jump{}` (`alignmentAngle`, `alignmentRange`, `requiredTuningAmount`, `startClosingTime`, `tunnelLength`, `tunnelRadius`). Serves snares. Copy. **Built**: game-quantum `jump{}` with those six plus `alignmentTolerance`, `shipPullInDelayTime`, `shipPullInBufferTime`, `openingTime`, `closingTime`, `tunnelRadiusGameplayBuffer`, `entranceLength`, `exitLength`, and the jump point entity's `linkingRange` and `requiredFuel`.
11. `SSolarSystem.galacticPosition` and `DefaultLocation` → [game-starmap](../datasets/game-starmap.md) `systems[]`. Serves snares (system layout). Copy. **Built**: game-starmap `systems[]` (`name`, `recordName`, `id`, `starMapRecord`, `defaultLocation`, `galacticPosition`).
12. `StarMapObject.skipCollisionCheckIfInArrivalRadius` and `overrideShowInRouteOnly` (PTU) → game-starmap `locations[]`. Serves snares routing. Copy. **Built**: game-starmap `locations[].skipCollisionCheckIfInArrivalRadius` (only when true; 24 on PTU) and `locations[].overrideShowInRouteOnly` (only when not `NoOverride`; `True` on 293 on PTU).
13. `SCItemFuelIntakeParams.{fuelPushRate, minimumRate}` → game-ship-components `fuelIntakes[]`; `SCItemFuelTankParams.{hydrogenMaxFlowMultiplier, quantumMaxFlowMultiplier}` on fuel pods. Serves sc-telemetry. Copy. **Built**: game-ship-components `fuelIntakes[].stats.fuelPushRate`, `minimumRate` (joined to ships through game-ships `loadout.fuelIntakes` and the `stockOn` it gives); `fuelTanks[]` / `quantumFuelTanks[]` `stats.hydrogenMaxFlowMultiplier`, `quantumMaxFlowMultiplier`.
14. Quantum trip time per route → not a dataset field until the acceleration profile is settled; if added, name it `travelTimeEstimate` with an `_assumptions` note. Estimate.

## Open questions

- The distance unit behind `quantumFuelRequirement`, and whether jump-drive fuel is `requiredFuel` × `fuelUsageEfficiencyMultiplier`.
- The quantum acceleration profile: when stage one hands over to stage two, and what `engageSpeed` does.
- When `splineJumpParams` applies instead of `params`.
- What `disconnectRange` measures.
- Whether a dampening field stops a ship already in transit, or only blocks spooling inside it.
- Whether the snare test is device-to-ship distance or device-to-route distance, and what `dischargeTimeSecs` and tethering do to the caught ship.
- How `maxPowerDraw` (200 / 1100) maps to the power segments (1 or 3) in the resource component.
- How NPC interdictions work given `qig_prototype.radiusMeters` 10.
- Which thruster values are live: `thrustCapacity` + `fuelBurnRatePer10KNewton`, or `thrustCapacityNew` + `fuelBurnRatePer10KNewtonRN`; and likewise `maxAngularVelocity` against `speedProfile.angularVelocity`, `afterburner` against `afterburnerNew`.
- Ship mass, and ports for ships whose record has no `SItemPortDef` for the device, are in the vehicle XML, outside the DataCore.
- Which system a jump point leads to: not in `StarMapObject`, `SJumpPointParams` or `SSolarSystem`.
- What reads the PTU `starmappreset` records.

## Related

- [game-quantum](../datasets/game-quantum.md): global quantum rules and the `jump{}` block
- [game-ship-components](../datasets/game-ship-components.md): quantum drives, interdiction devices, jump drives, thrusters, tanks and intakes
- [game-ships](../datasets/game-ships.md): `flight`, `flight.boost` and `rules.atmosphericFlight`
- [game-starmap](../datasets/game-starmap.md): `systems[]`, route flags and `minimumQuantumStartEstimate`
- [game-bodies](../datasets/game-bodies.md): body radius and atmosphere pressure behind the quantum and air-flight limits
- [item-resource-network](item-resource-network.md): quantum fuel, thruster fuel and heat through the network
- [ordnance-sensors](ordnance-sensors.md): EMP generators and the radar side of a ship
- [D6](../plans/specs/cross-dataset-derivations.md#d6-trip-quantum-and-fit-estimates-all-estimate): quantum start estimate and the full `spline*` drive set
- [backlog](../plans/next/backlog.md): atmospheric flight leftovers; trip time still waits on a formula
- [changelog 2026-11-27](../changelog.md#2026-11-27): interdiction, quantum drive and jump stats published
