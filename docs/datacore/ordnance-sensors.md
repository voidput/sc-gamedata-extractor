---
title: Guided ordnance and sensors
tags: [docs, datacore]
updated: 2026-11-30
---

# Guided ordnance and sensors

This note covers the raw DataCore records behind missiles, torpedoes, bombs, mines, the racks and controllers that launch them, countermeasures, radar, signatures and target selection. The ordnance itself is one entity record per missile under `entities/scitem/ships/weapons/missiles/`; racks, controllers, countermeasure launchers and radars are ship items under `entities/scitem/ships/`; flare and chaff behaviour is in `ammoparams/vehicle/`; the shared radar and signature rules are a handful of singleton records in `radarsystem/`. The records give every per-item number a simulator needs for flight, lock and blast. They do not give the formula that turns a signature and a sensitivity into a detection range, nor the rule by which a seeker chooses between a target and a decoy.

All paths below are relative to `libs/foundry/records/`. LIVE is 4.10.201.48085, PTU is 5.0.202.46035.

## Records

| What | Folder / file | Root struct (component) | LIVE | PTU |
|---|---|---|---|---|
| Missiles, torpedoes, rockets | `entities/scitem/ships/weapons/missiles/*.json` | `SCItemMissileParams` | 67 | 80 |
| FPS launcher rounds | `entities/scitem/weapons/magazines/apar_special_ballistic_02_missile.json`, `none_special_ballistic_01_rocket.json` | `SCItemMissileParams` | 2 | 2 |
| Bombs | `.../missiles/bomb_s03_fski_thunderball.json`, `bomb_s05_fski.json`, `bomb_s10_fski_colossus.json` | `SCItemBombParams` | 3 | 3 |
| Mines | `.../missiles/mine_test.json`, `mine_test_placeable.json` | `SCItemSpaceMineParams` | 2 | 2 |
| Missile racks | `entities/scitem/ships/missile_racks/**` (163 files; the component is on 158: `mrck_*` 148, `gmrck_*` 9, `vncl_*` 1) | `SCItemMissileRackParams` | 158 | 158 |
| Bomb racks | `entities/scitem/ships/bombcompartments/**` (`bmbrck_*`) | `SCItemMissileRackParams` | 15 | 13 |
| Missile controllers | `entities/scitem/ships/controller/controller_missile*.json` (16) and two Idris turrets under `entities/scitem/ships/turret/` | `SCItemMissileControllerParams` | 18 | 18 |
| Countermeasure launchers | `entities/scitem/ships/countermeasures/*.json` | `SAmmoContainerComponentParams` + a fire action | 198 | 198 |
| Countermeasure ammo | `ammoparams/vehicle/` (6 files) | `CounterMeasureProjectileParams` | 6 | 6 |
| Ship radars | `entities/scitem/ships/radar/*.json` | `SCItemRadarComponentParams` | 79 | 79 |
| Handheld / suit radars | `entities/scitem/weapons/fps_weapons/` (28), `entities/scitem/suit/` (3) | `SCItemRadarComponentParams` | 31 | 31 |
| Radar shared rules | `radarsystem/*sharedparams*.json` (5 files) | `RadarSystemSharedParams` | 5 | 5 |
| Signature globals | `radarsystem/radarsystemglobalparams.json` | `RadarSystemGlobalParams` | 1 | 1 |
| Contact types and groups | `radarsystem/radarcontacttypes.json`, `radarcontactgroups.json` | `RadarContactTypeEntry` / `RadarContactGroupEntry` | 60 / 21 | 66 / 21 |
| Signature on any entity | every entity with a radar presence | `SSCSignatureSystemParams` → `SSCRadarContactProperites` | 7039 / 7117 | 7351 / 7429 |
| EMP generators | `entities/scitem/ships/weapons/emp/*.json` | `SCItemEMPParams` | 7 | 7 |
| Target selection | `targetselector/**` (5 files) | `STargetSelectorGlobalTargetingParams`, `STargetableItemTypesRecord`, `STargetingMethodRecord` | 5 | 5 |
| AI targetable limits | `aiprofile/aitargetablesettings/*.json` (11), `aitargetablesettings/heavynoncombatshiptargetablesettings.json` | `AITargetableSettings` | 12 | 12 |
| Transponders | `transponder/*.json` | entity with `STransponderObjectMetadataParams` | 3 | 3 |
| Game-mode radar switches | `gamemode/*.json` | `RadarOptionParams` | 24 | 24 |
| Ordnance ping visuals | `explosiveordnance/explosiveordnancepingglobalparams.json` | `ExplosiveOrdnancePingGlobalParams` | 1 | 1 |

`SMissileLauncher` is not a ship struct. It occurs only in the two FPS launcher records `entities/scitem/weapons/fps_weapons/apar_special_ballistic_02.json` and `..._mat01.json` (6 instances, all identical: `detachVelocityForward` 20, `detachVelocityUp` 1, `canFireWithoutLock` true, `igniteOnPylon` false). Ship launch behaviour is entirely in `SCItemMissileRackParams` and `SCItemMissileControllerParams`.

The folder `explosiveordnance` holds one record with three sphere materials and colours for a "ping" visual (ghost, desired, predicted). It has no gameplay numbers.

## Missile (`SCItemMissileParams`)

One component on the missile entity. Counts are over the 69 LIVE instances (67 ship + 2 FPS).

| Field | Type | LIVE values/range | Meaning | In a dataset? |
|---|---|---|---|---|
| `requiresLauncher` | bool | true on 69 | Constant. | no |
| `enableLifetime` | bool | true on 69 | Lifetime limit is on. | [game-ordnance](../datasets/game-ordnance.md) `missiles[].enableLifetime` |
| `maxLifetime` | float s | 10 – 165 (30 on 17, 60 on 10, 15 on 9) | Time after which the missile is removed. Whether it detonates or just disappears is not established. | [game-weapons](../datasets/game-weapons.md) `missiles[].maxLifetime`; [game-ship-components](../datasets/game-ship-components.md) `missiles` |
| `armTime` | float s | 0 – 5 (1.5 on 21, 1.25 on 12, 1.0 on 12) | Arming delay after launch (inference from the name; no neighbour field says what an unarmed hit does). | game-ordnance `missiles[].armTime` |
| `maxArmableOverride` | int | 0 on 69 | Constant; unused. | no |
| `igniteTime` | float s | 0.05 – 0.8 (0.2 on 22, 0.5 on 14, 0.8 on 14) | Delay between release and motor ignition (inference from the name and from `igniteOnPylon` on the rack). | game-ordnance `missiles[].igniteTime` |
| `collisionDelayTime` | float s | 0.5 on 67, 0.3 on 2 | Meaning not established; by name, a window after release in which collision is ignored. | game-ordnance `missiles[].collisionDelayTime` |
| `explosionSafetyDistance` | float m | 5 on 41, 1500 on 21, 700 on 5, 15 on 1, 0 on 1 | Minimum distance from the launcher before the warhead may detonate (inference from the name). 1500 is every size 9, 10 and 12 torpedo; 700 is the size 5 and size 7 ship missiles. | game-ordnance `missiles[].explosionSafetyDistance` |
| `projectileProximity` | float m | 0.5 on 66, 0.2 on 1 (Venom rocket), 0 on 2 (FPS) | Proximity fuse distance (inference; the two mines carry 50 in the same field). | game-ordnance `missiles[].projectileProximity` |
| `explosionParams` | `ExplosionParams` | `damage.Damage*`, `minRadius` 0.5 – 45, `maxRadius` 0.8 – 65 | Warhead. Damage falls from full at `minRadius` to zero at `maxRadius` (inference from the pair; the falloff curve is not in the record). | game-weapons `damage`, `damageTotal`, `explosionRadius` (max only); game-ordnance `missiles[].explosion` (both radii); [game-fire](../datasets/game-fire.md) `hitExplosion` |
| `clusterParams` | `SOrdnanceClusterParams` or null | struct on 2 (`misl_s02_ir_novp_rattler`, `gmisl_s03_ir_novp_viper`) | Cluster munition: `launchDetachTime` 2, `impactDetachTime` 5, `detachDelay` 0.1, `detachSpeed` 50, `detachAngleIncrement` 51. The submunition record is not referenced from this struct. | game-ordnance `missiles[].cluster` |
| `emissionsParams` | list of 8 `SOrdnanceEmissionsParams` | one entry `active` per record | The missile's own emission per signature type, index order as in "Signatures" below. See the table after this one. | game-ordnance `missiles[].emission` |
| `GCSParams` | `SGuidanceAndControlParams` | below | Flight model. | yes: game-ordnance `missiles[]` |
| `targetingParams` | `STargetingParams` | below | Seeker and lock. | yes: game-ordnance `missiles[]` |
| `audioParams`, `shakeParams` | structs | | Audio and camera shake; no gameplay numbers. | no |

### Emissions (`SOrdnanceEmissionsParams`)

| Field | LIVE values | Meaning |
|---|---|---|
| `active` | true on 74 of 592 | Exactly one of the 8 entries is active on each of the 69 missiles, 3 bombs and 2 mines. |
| `minValue`, `maxValue` | 15000 / 50000 on 62; 50000 / 100000 on 8; 40000 / 80000 on 7; the inactive default is 1500 / 1500 | Emission range of the ordnance in that signature (inference: it ramps between the two while the motor runs). |
| `riseRate`, `decayRate` | 7500 on 70; 10000 on 7; inactive default 100 | Rate of change per second (inference from the names). |

The active entry is index 0 (infrared) on 67 of 69 missiles and both mines. It is index 1 (electromagnetic) on the 3 bombs, and on `misl_s01_em_behr_pioneer` and `gmisl_s01_em_behr_pioneer`, where the active entry still carries the inactive default 1500 / 1500 / 100. Missile entities have `baseSignatureParams` null and `crossSectionParams` null in their `SSCSignatureSystemParams` (72 of 72 records in the folder), so `emissionsParams` is the only signature the records give a missile.

### Guidance (`SGuidanceAndControlParams`, field `GCSParams`)

| Field | Type | LIVE values/range | Meaning | In a dataset? |
|---|---|---|---|---|
| `isDumbMissile` | bool | false on 69 | Constant. | game-ordnance `missiles[].isDumbMissile` |
| `dumbfireRotationScale` | float | 0.5 on 69 | Constant. | game-ordnance `missiles[].dumbfireRotationScale` |
| `linearSpeed` | float m/s | 230 – 1500 (1029 on 12, 1372 on 9) | Cruise speed. Whether it is relative to the launcher is not established. | game-weapons `speed`; game-ordnance `missiles[].linearSpeed` |
| `boostPhaseDuration` | float s | 0.5 on 24, 1.5 on 21, 2.0 on 21, 1.0 on 3 | Length of the boost phase. Every ground-vehicle missile (`gmisl_*`) has 0.5 except `gmisl_s02_ir_fski_ignite` (1.0). | game-weapons `boostDuration`; game-ordnance `missiles[].boostPhaseDuration` |
| `terminalPhaseEngagementTime` | float s | 1.5 on 54; 0.5, 0.8, 1.0, 2.5, 3.0 on the rest | Time-to-impact at which the terminal phase starts (inference from the name). | game-ordnance `missiles[].terminalPhaseEngagementTime` |
| `terminalPhaseEngagementAngle` | float deg | 45 on 65, 120 on 3, 80 on 1 | Angle condition for entering the terminal phase (inference; whether it is off-boresight or aspect is not established). | game-ordnance `missiles[].terminalPhaseEngagementAngle` |
| `fuelTankSize` | float | 10 – 130 (130 on 18, 40 on 12, 30 on 9) | Fuel amount. No burn-rate field exists in any missile struct, so the burn time cannot be computed from the record. | game-ordnance `missiles[].fuelTankSize` |
| `pidProportionalTerm`, `pidIntegralTerm`, `pidDerivativeTerm` | float | 100, 0.5, 10 on 69 | Constant controller gains. | game-ordnance `missiles[].pid` |
| `boostPhase`, `interceptPhase`, `terminalPhase` | `SGuidanceAndControlPhaseParams` | below | Per-phase limits. | game-ordnance `missiles[].phases` |

`SGuidanceAndControlPhaseParams` (207 instances):

| Field | LIVE range | Meaning |
|---|---|---|
| `angularSpeed` | 1 – 720 deg/s | Turn-rate limit in that phase. |
| `maxLinearAccelerationPositive`, `maxLinearAccelerationNegative` | Vec3 m/s² | Acceleration limits per body axis. In the boost phase the y component is the large one (Viper III: +260 / −240 against ±75 on x and z), so y is the forward axis. In intercept and terminal the three axes are usually equal. |
| `maxRotationAccel` | 1 – 850 deg/s² | Angular acceleration limit. |
| `pidAggression` | 1 on 184, 10 on 22, 5 on 1 | Gain scale. Non-default on 7 records: the Pathfinder IV terminal phase (both variants), the two LIVE templates, the Venom rocket, `gmisl_s03_em_fski_thunderbolt` and `gmisl_s03_cs_fski_arrester`. |

Turn rate rises through the phases on small missiles (size 2: 200 / 450 / 500 deg/s) and stays low on torpedoes (size 12 Calamity: 8 / 12.5 / 28.5 deg/s).

### Seeker and lock (`STargetingParams`, field `targetingParams`)

71 LIVE instances: 69 missiles plus the `SWeaponActionLockOnParams.targetingParams` of the two FPS launcher records.

| Field | Type | LIVE values/range | Meaning | In a dataset? |
|---|---|---|---|---|
| `trackingSignalType` | enum | Infrared 27, CrossSection 26, Electromagnetic 18 | The signature the seeker reads. | game-weapons `trackingSignal` |
| `trackingSignalMin` | float | 4 – 300 (11.2 on 23) | Minimum signal for tracking. The unit is not established: target signatures in the records are in the thousands, so this is not a raw signature value. | game-ordnance `missiles[].trackingSignalMin` |
| `lockSignalAmplifier` | float | 5.0 on 37, 2.5 on 26, 8.0 on 4, 6.0 on 4 | Multiplier on the signal during lock (inference). 2.5 is the ship-launched missiles of size 1 – 5; 5.0 is ground-vehicle missiles and size 9 – 12 torpedoes. | game-ordnance `missiles[].lockSignalAmplifier` |
| `lockTime` | float s | 0 – 10 (size 1 – 2: 0.1 – 0.9; size 9: 5; size 10: 7; size 12: 10) | Time to acquire lock. | game-weapons `lockTime` |
| `lockingAngle` | float deg | 20 on 27, 60 on 19, 45 on 12, 12 on 11, 30 on 2 | Cone in which the launcher can lock. Whether it is a half-angle or a full angle is not established. | game-weapons `lockingAngle` |
| `minRatioForLock` | float | 1.0 on 67, 0.25 on 4 (FPS) | Meaning not established. | game-ordnance `missiles[].minRatioForLock` |
| `lockIncreaseRate` | float | 0.15 – 4.0 (0.6 on 40) | Rate at which lock progress grows (inference). | game-ordnance `missiles[].lockIncreaseRate` |
| `lockDecreaseRate` | float | 9999 on 67, 0.25 on 4 (FPS) | Rate at which lock progress decays; 9999 means it drops at once. | game-ordnance `missiles[].lockDecreaseRate` |
| `lockRangeMin` | float m | 50 on 23 (ground and Ballista missiles), 1700 – 3500 on ship missiles, 0 on 1, −1 on 7 | Minimum lock range. −1 occurs on the Venom rocket, the two templates and the FPS rounds; the meaning of −1 is not established. | game-weapons `lockRangeMin` |
| `lockRangeMax` | float m | 5000 – 40000, −1 on 7 | Maximum lock range. | game-weapons `lockRangeMax` |
| `lockResolutionRadius` | float m | 700 on 67, 750 on 2, 4000 on 2 | Meaning not established (by name, the radius inside which two sources are not resolved as separate). | game-ordnance `missiles[].lockResolutionRadius` |
| `lockResolutionFalloffPower` | float | 4.5 on 67, 1.0 on 4 | Exponent paired with the radius above. | game-ordnance `missiles[].lockResolutionFalloffPower` |
| `signalResilienceMin`, `signalResilienceMax` | float | 1.0 / 1.7 on 67, 1.05 / 1.15 on 4 (FPS) | Meaning not established; by name, how much stronger a competing signal must be to pull the seeker off. | game-ordnance `missiles[]` |
| `allowDumbFiring` | bool | true on 71 | Constant. | game-ordnance `missiles[].allowDumbFiring` |
| `maxTimesCanMiss` | int | −1 on 69, 0 on 2 (`misl_s05_em_taln_scimitar`, `misl_s07_ir_taln_hellion`) | Number of passes allowed after a miss; −1 is unlimited (inference). | game-ordnance `missiles[].maxTimesCanMiss` |

The record name does not always match the seeker. `gmisl_s03_em_fski_thunderbolt` and `misl_s10_ir_vncl_cleaver` both carry `trackingSignalType` CrossSection.

The 72 records in the folder also carry `SHealthComponentParams` (`Health` 25 on 31, 667 on 21, 50 on 8, 1000 on 8, 200 on 2, absent on 2), `SDistortionParams` (`Maximum` 1000, `DecayDelay` 1.5 on the Viper III), `AITargetableComponentParams` pointing at `aiprofile/aitargetablesettings/ordnancetargetablesettings.json`, and a radar contact type of `Missile` (50 records) or `Torpedo` (22). A missile can therefore be detected, targeted, shot and distorted.

### Example

`entities/scitem/ships/weapons/missiles/misl_s03_ir_novp_viper.json` (identical in PTU):

```json
{"_Type_": "SCItemMissileParams", "maxLifetime": 35.0, "armTime": 1.5, "igniteTime": 0.3,
 "collisionDelayTime": 0.5, "explosionSafetyDistance": 5.0, "projectileProximity": 0.5,
 "explosionParams": {"minRadius": 7.0, "maxRadius": 11.0, "damage": {"DamagePhysical": 2650.0}},
 "emissionsParams": [{"active": true, "minValue": 15000.0, "maxValue": 50000.0, "riseRate": 7500.0, "decayRate": 7500.0}, "... 7 inactive"],
 "GCSParams": {"linearSpeed": 857.5, "boostPhaseDuration": 2.0, "terminalPhaseEngagementTime": 1.5,
   "terminalPhaseEngagementAngle": 45.0, "fuelTankSize": 45.0,
   "boostPhase": {"angularSpeed": 165.0, "maxLinearAccelerationPositive": {"x": 75.0, "y": 260.0, "z": 75.0}, "maxRotationAccel": 105.0},
   "interceptPhase": {"angularSpeed": 400.0, "maxLinearAccelerationPositive": {"x": 550.0, "y": 550.0, "z": 550.0}, "maxRotationAccel": 550.0},
   "terminalPhase": {"angularSpeed": 475.0, "maxLinearAccelerationPositive": {"x": 725.0, "y": 725.0, "z": 725.0}, "maxRotationAccel": 775.0}},
 "targetingParams": {"trackingSignalType": "Infrared", "trackingSignalMin": 19.7, "lockSignalAmplifier": 2.5,
   "lockTime": 1.0, "lockingAngle": 60.0, "minRatioForLock": 1.0, "lockIncreaseRate": 1.3, "lockDecreaseRate": 9999.0,
   "lockRangeMin": 1900.0, "lockRangeMax": 25000.0, "lockResolutionRadius": 700.0, "lockResolutionFalloffPower": 4.5,
   "signalResilienceMin": 1.0, "signalResilienceMax": 1.7, "maxTimesCanMiss": -1}}
```

## Bombs and mines

`SCItemBombParams` (3 records) shares the first block of missile fields and has no `GCSParams` and no `targetingParams`. A bomb is unguided.

| Field | LIVE values | Meaning | In a dataset? |
|---|---|---|---|
| `maxLifetime` | 300 on 3 | | [game-ordnance](../datasets/game-ordnance.md) `bombs[].maxLifetime` |
| `armTime` | 0.5 (size 3), 3.0 (size 5), 5.0 (size 10) | Arming delay after release. | game-ordnance `bombs[].armTime` |
| `igniteTime` | 0.1, 0.2, 0.2 | Present although a bomb has no motor; meaning not established. | game-ordnance `bombs[].igniteTime` |
| `explosionSafetyDistance` | 50 on 3 | | game-ordnance `bombs[].explosionSafetyDistance` |
| `projectileProximity` | 0.5 on 3 | | game-ordnance `bombs[].projectileProximity` |
| `explosionParams` | radius 40 / 40, 100 / 100, 250 / 250; damage physical + energy: 12500 + 14500, 22346 + 24356, 45676.59 + 522620.4 | `minRadius` equals `maxRadius`, so there is no falloff band. | game-ordnance `bombs[].explosion`; [game-fire](../datasets/game-fire.md) `hitExplosion` |
| `dragAreaRadius` | 0.5, 0.5, 0.9 | Drag reference radius for the fall (inference). | game-ordnance `bombs[].dragAreaRadius` |
| `centreOfPressureOffsetY` | 1.5, 1.5, 3.5 | Aerodynamic stability offset. | game-ordnance `bombs[].centreOfPressureOffsetY` |
| `maximumDropAngleFromFlatFlight` | 90 on 3 | Constant. | game-ordnance `bombs[].maximumDropAngleFromFlatFlight` |
| `altitudeRtpc`, `maxAltitudeForAudioRtpc` | | Audio. | no |

`AttachDef` of a bomb is `Type` Bomb, `SubType` Utility, `Size` 3, 5 or 10.

`SCItemSpaceMineParams` (2 records, `mine_test` and `mine_test_placeable`) has the common block only: `enableLifetime` false, `armTime` 1.5, `igniteTime` 0.52, `explosionSafetyDistance` 55, `projectileProximity` 50, explosion radius 12 / 15.13, damage 26065.49 physical + 395620.4 energy. The names and the fact that their damage equals the missile template's say these are test records. `AttachDef` is `Type` SpaceMine, `SubType` UNDEFINED, `Size` 3.

No missile, bomb or mine in either channel has a non-zero `DamageDistortion`. Damage types present are Physical (all), Energy (bombs, mines, templates, Cleaver, the CitizenCon Tempest, the Venom rocket, one FPS round) and Thermal (one FPS round).

## Racks and controllers

### `SCItemMissileRackParams` (173 LIVE: 158 missile racks + 15 bomb racks; 171 PTU)

| Field | Type | LIVE values/range | Meaning | In a dataset? |
|---|---|---|---|---|
| `launchDelay` | float s | 0.125 on 154, 0.1 on 6, 0.2 on 6, 0.5 on 3, 0 on 3, 1.0 on 1 | Delay between successive releases from the same rack (inference; [MCsim](../consumers/mcsim.md) reads it this way). | [game-ordnance](../datasets/game-ordnance.md) `racks[].launchDelay` |
| `detachVelocityForward` | float m/s | 0 on 72, 10 on 18, 35 on 14, 5 on 13, 60 on 12, 50 on 11, up to 100 | Ejection velocity along the rack's forward axis. | game-ordnance `racks[].detachVelocityForward` |
| `detachVelocityUp` | float m/s | 0 on 100, −2.5 on 36, −10 on 17, up to 20 | Ejection velocity up; negative drops the missile. | game-ordnance `racks[].detachVelocityUp` |
| `detachVelocityRight` | float m/s | 0 on 168, ±5 / ±10 on 5 | Sideways ejection. | game-ordnance `racks[].detachVelocityRight` |
| `relativeDetachType` | enum | Weapon 163, Ordnance 8, WeaponHost 2 | Frame in which the detach velocity is applied (inference). WeaponHost is the two Idris racks; Ordnance is the Firebird, Ironclad and Perseus torpedo silos, the Guardian MX, the Aurora Mk2 module and `mrck_s04_gama_quad_s02`. | game-ordnance `racks[].relativeDetachType` |
| `igniteOnPylon` | bool | false on 132, true on 41 | The motor lights while still attached, so the missile leaves under thrust (inference from the name). True on all 8 `GroundVehicleMissileLauncher` racks and 33 of 149 `MissileLauncher` racks; false on every bomb rack. | game-ordnance `racks[].igniteOnPylon` |
| `detachTrigger` | tag reference | set on 173 | Animation trigger. | no |
| `rackTag`, `slotTags` | strings | `slotTags` 0 – 12 entries | Slot naming for animation. | no |
| `fragReadyUp`, `fragStowAway` | strings | "select" / "deselect" on 172 | Animation fragments. | no |

The slots are `SItemPortContainerComponentParams.Ports[]` on the rack record. Each port has `MinSize`, `MaxSize` and `Types[]` with `Type` "Missile" and `SubTypes` ("Missile", "Torpedo", "GroundVehicleMissile") or `Type` "Bomb" with `SubTypes` ["Utility"]. Example: `mrck_s05_drak_ironclad_torpedo_silo_l` has 5 ports, each size 5 – 5, `Missile` / `Torpedo`. Rack `AttachDef.Type` is `MissileLauncher` (149), `BombLauncher` (16) or `GroundVehicleMissileLauncher` (8).

### `SCItemMissileControllerParams` (18, identical in PTU)

| Field | LIVE values | Meaning | In a dataset? |
|---|---|---|---|
| `maxArmedMissiles` | 4 on 8, 8 on 4, 5 on 2, and 2, 3, 6, 16 once each | Missiles that can be armed for one launch. | game-ordnance `controllers[].maxArmedMissiles` |
| `launchCooldownTime` | 4.0 on 14, 3.0 on 2, 0.1 on 1 (`controller_missile_tmbl_storm_aa`), 0 on 1 (`controller_missile_a2_bomber`) | Cooldown between launches, s. | game-ordnance `controllers[].launchCooldownTime` |
| `lockAngleAtMin` | 18 on 18 | Constant. Lock cone at minimum range, deg (inference). | game-ordnance `controllers[].lockAngleAtMin` |
| `lockAngleAtMax` | 18 on 16, 8 on 2 (the Idris turrets) | Lock cone at maximum range, deg (inference). | game-ordnance `controllers[].lockAngleAtMax` |

The missile carries `lockingAngle` (12 – 60) and the controller carries `lockAngleAtMin` / `lockAngleAtMax` (18 / 18). Which one bounds the lock cone in play is not established.

### How a ship points at them

A vehicle's `SEntityComponentDefaultLoadoutParams.loadout.entries[]` names the rack by `entityClassName` on a hardpoint (`hardpoint_missilerack_left_wing_inner` → `MRCK_S03_BEHR_Single_S03` on `entities/spaceships/aegs_gladius.json`), and the rack's nested `loadout.entries[]` names each missile (`missile_01_attach` → `MISL_S03_CS_FSKI_Arrester`). `entityClassReference` is null on these entries, so the join is by class name to the record of that name. Other entries leave `entityClassName` empty and set `entityClassReference` to a `file://` path instead: `entities/spaceships/aegs_eclipse.json` names its torpedo rack as `.../missile_racks/aegs/mrck_s09_aegs_eclipse.json` and its controller as `.../controller/controller_missile.json`. Over every LIVE vehicle, 2,057 rack and controller entries use the class name and 2,093 use the reference. [game-ships](../datasets/game-ships.md)' `loadout_entries` reads the class name and falls back to the referenced file name, and `game-ordnance.ships[]` uses it. The controller is named the same way in the loadout (`controller_missile*`).

## Countermeasures

### Ammo (`CounterMeasureProjectileParams.typeParams`)

Six records, identical in PTU apart from one new root field (`impactAIStimulusDistance` 20) and the empty `taggedEmissionModifierParams` list.

| Record | Type | `speed` m/s | `lifetime` s | Start/End IR | Start/End EM | Start/End CS | Chaff volume | `radarObjectParams` signatures [IR, EM, CS] | Used by launchers |
|---|---|---|---|---|---|---|---|---|---|
| `ammoparams.behr_flare` | Flare | 65 | 8 | 20000 | 20000 | 6500 | | 14000, 10000, 3000 | 81 |
| `ammoparams.jokr_flare` | Flare | 90 | 12 | 40000 | 60000 | 20000 | | 3300, 60000, 20000 | 19 |
| `ammoparams.vehiclecountermeasureflares` | Flare | 0 | 1 | 50000 → 20000 | 100000 | 1000 | | 6000, 7000, 3000 | 0 |
| `ammoparams.taln_chaff` | Chaff | 180 | 0.8 | 30000 | 30000 | 20000 | radius 400, delay 1, life 8 | none (`radarObjectParams` null) | 78 |
| `ammoparams.jokr_chaff` | Chaff | 180 | 0.8 | 80000 | 150000 | 100000 | radius 800, delay 1, life 12 | none | 18 |
| `nova_chaff` | Chaff | 250 | 2.5 | 30000 | 30000 | 20000 | radius 400, delay 1, life 8 | none | 2 |

| Field | Meaning | In a dataset? |
|---|---|---|
| `StartInfrared` / `EndInfrared`, `StartElectromagnetic` / `EndElectromagnetic`, `StartCrossSection` / `EndCrossSection` | Signature the decoy presents at the start and end of its life (inference: linear between them). Start equals End everywhere except the infrared of `vehiclecountermeasureflares`. | [game-ordnance](../datasets/game-ordnance.md) `countermeasureAmmo[]` `startInfrared` … `endCrossSection` |
| `StartDecibel`, `EndDecibel` | 0 on 6. Constant. | game-ordnance `countermeasureAmmo[]` `startDecibel`, `endDecibel` |
| `volumeSpawnDelay`, `volumeLifetime`, `radiusRange` (chaff only) | The chaff projectile flies for `lifetime`, then a volume of `radiusRange` metres appears after `volumeSpawnDelay` and lasts `volumeLifetime` (inference from the names). `minimum` equals `maximum` on all three. | game-ordnance `countermeasureAmmo[]` |
| root `speed`, `lifetime`, `inheritVelocity` (1.0 on 6) | Ejection speed, projectile life, share of the launcher's velocity inherited. | [game-ammo](../datasets/game-ammo.md) `speed`, `lifetime`; game-ordnance `countermeasureAmmo[]` all three |
| `radarObjectParams.radarProperties.baseSignatureParams.signatures` | A second signature set on the flare as a radar object (8 entries). Present on the 3 flares, absent on the 3 chaff. | game-ordnance `countermeasureAmmo[].radarSignatures` |

A flare therefore carries two different signature triples (`typeParams` Start/End and `radarObjectParams` signatures). Inference: the first is what a missile seeker reads and the second is what a radar shows as a contact, because `radarObjectParams` is the same `SSCSignatureSystemParams` struct every radar contact uses. The records do not state this.

### Launchers (`entities/scitem/ships/countermeasures/`, 198)

`AttachDef` is `WeaponDefensive` / `CountermeasureLauncher`, size 1 on 175, 2 on 19, 0 on 4. The ammo link is `SAmmoContainerComponentParams.ammoParamsRecord` (a `file://` reference) with `initialAmmoCount` = `maxAmmoCount` (5 on 75, 48 on 74, 25 on 12, up to 60). The fire action is one of four shapes:

| Count | Action | `fireRate` | `cooldownTime` | `shotCount` | spread min / max |
|---|---|---|---|---|---|
| 98 | `SWeaponActionFireSingleParams` | 50 | absent | absent | 0 / 0 |
| 80 | `SWeaponActionFireBurstParams` | 450 | 0.5 | 1 | 4 / 10 |
| 19 | `SWeaponActionFireBurstParams` | 300 | 1.0 | 1 | 4 / 10 |
| 1 | `SWeaponActionFireBurstParams` | 450 | 0.5 | 3 | 4 / 10 |

[game-ships](../datasets/game-ships.md) `loadout.countermeasures[]` already gives `ammo` and `capacity` per launcher. The fire action is in game-ordnance `countermeasureLaunchers[].fireAction`.

NPC use of countermeasures is in `Aiming` (22 AI profiles, all identical): `countermeasureReactionDelayMin` / `Max` 1 / 5 s, `countermeasureCooldownMin` / `Max` 10 / 20 s, `countermeasureLaunchChanceMin` 0.3, `countermeasureLaunchChanceIncreaseRatio` 0.5, `missileCooldownMin` / `Max` 30 / 240 s.

## Signatures

### The eight signature slots

Every per-signature list in these records has 8 entries. `radarsystem/radarsystemglobalparams.json` → `signatureSystemParams.signatureTypeParams[8]` names them by `displayName`:

| Index | `displayName` | Signature | `nearbyAmbientMultiplier` | Notes |
|---|---|---|---|---|
| 0 | `@hud_scanning_info_ir_signature` | Infrared (IR) | 1.0 | |
| 1 | `@hud_scanning_info_em_signature` | Electromagnetic (EM) | 1.0 | |
| 2 | `@hud_scanning_info_cs_signature` | Cross section (CS) | 0 | |
| 3 | `@hud_scanning_info_db_signature` | Decibel (DB) | 0 | |
| 4 | `@hud_scanning_info_rs_signature` | RS (resource; mineables carry their value here) | 0 | |
| 5 | `@hud_scanning_info_id_signature` | ID | 0 | |
| 6 | `@LOC_EMPTY` | unnamed | 0 | `allowVisibleContacts` false |
| 7 | `@LOC_EMPTY` | unnamed | 0 | `allowDampening`, `allowGenerateUnknownContacts`, `allowGenerateBlobs` false |

That the same order applies to `baseSignatureParams.signatures`, `SCItemRadarComponentParams.signatureDetection`, `emissionsParams` and the ping factor lists is inference. The evidence: all are length 8; mineable entities put their value at index 4 and `mining_spawns.rs` reads it there; every ship radar has `piercing` 1.0 only at index 4; flares fill indices 0 – 2 only; missiles activate index 0 and the EM-named Pioneer activates index 1. This settles the open point in `docs/datasets/game-ship-components.md` ("which signal each index is, is not established").

### Where a ship's signature comes from

| Source | Record path | LIVE values | In a dataset? |
|---|---|---|---|
| Cross section | vehicle `SSCSignatureSystemParams.radarProperties.crossSectionParams` (`SSCSignatureSystemManualCrossSectionParams.crossSection` Vec3 on 1090; `SSCSignatureSystemSDFCrossSectionParams`, no fields, on 394) | Gladius 6923 / 1731 / 8654 | [game-ships](../datasets/game-ships.md) `crossSection` |
| Cross-section globals | `CrossSectionGlobalParams` | `globalCSFactor` 10 / 10 / 10, `maxDistance` 10000, `lineOfSightAngle` 45 | no |
| Item EM | item `ItemResourceState.signatureParams.EMSignature.nominalSignature` | power plants 3250 – 14400, quantum drives 7500 – 54500, shields 250 – 2970, coolers 250 – 2970, radars 375 – 4050, guns 27.3 – 3020; `decayRate` 0.15 | [game-ship-components](../datasets/game-ship-components.md) `em` |
| Item IR | same struct, `IRSignature.nominalSignature` | non-zero on coolers only: 2270 – 15000; `decayRate` 0.5 | game-ship-components `ir` |
| Heat to IR | item `EntityTemperature.signatureParams` (`EntityTemperatureSignature`) | `enable` true on 328 items (power plants 89, radars 79, shields 73, quantum drives 63, life support 12, batteries 6, gravity generators 3, misc 3); `minimumTemperatureForIR` 311 – 333 K on those; `temperatureToIR` 2.5 – 13 | no |
| Armour multipliers | `SCItemVehicleArmorParams.signalInfrared` 0.12 – 1.5, `signalElectromagnetic` 0.3 – 3.0, `signalCrossSection` 0.55 – 1.5 | | game-ships `armor.signals` |
| Weapon and thruster spikes | `SSCSignatureEmitterParams` (`activeSignature` 20, 50 or 100; `fullDecayTime` 1 or 2 s) on the fire action of 7 guns and on 13 thrusters | | no |
| Fixed base signature | `radarProperties.baseSignatureParams.signatures[8]` | null on vehicles; on ship items only EM 10 on shields, quantum drives and power plants | [game-mining-spawns](../datasets/game-mining-spawns.md) reads index 4 for mineables |

The vehicle record itself holds only the cross section. `baseSignatureParams` is null on `aegs_gladius`. IR and EM are [sums over fitted items](../plans/specs/cross-dataset-derivations.md#d5-per-ship-totals-from-loadout--components) (stated by where the numbers are; the summing rule is inference). `EntityTemperatureSignature` reads as: IR = `temperatureToIR` × (temperature − `minimumTemperatureForIR`) above the minimum (inference from the two names; the default pair on the 20127 disabled instances is 250 K and 6.0). `globalDBFactor` and `globalAmbientIRFactor` are 1.0.

`SSCRadarContactProperites.emissionModifierParams` is null on all 7117 LIVE instances, and `deathParams` is null on all. `ItemSuitArmorSignatureParams` (3347) is the FPS equivalent and is read by [the armour dataset](../datasets/game-armor.md).

## Radar

### Ship radar item (`SCItemRadarComponentParams`, 79 under `ships/radar/`)

| Field | Type | LIVE values (ship radars) | Meaning | In a dataset? |
|---|---|---|---|---|
| `signatureDetection[8]` | `SCItemRadarSignatureDetection` | below | Per-signature sensitivity. | [game-ship-components](../datasets/game-ship-components.md) `signatureDetection[]` (`sensitivity`, `piercing`, `passive`, `active`) |
| `pingProperties.cooldownTime` | float s | 2.5 on 78, 0 on 1 | Ping cooldown. | game-ship-components `cooldownTime` |
| `sensitivityModifiers[]` | 0 or 1 entry | one entry on all 79: contact group `GroundVehicle`, `sensitivityAddition` −0.65 on 21, −0.55 on 20, −0.7 on 17, −0.75 on 8, 0 on 13 | Sensitivity added for one contact group. Ship radars are less sensitive to ground vehicles. | no |
| `deltaSignatureSpike[8]` | `DeltaSignatureSpikeParams` | `Add` 1.0 on every entry of every ship radar | Default; unused on ships. | no |
| `aimAssist` | `SRadarAimAssistData` | 74 distinct triples; `distanceMinAssignment` 500 / `distanceMaxAssignment` 700 / `outsideRangeBufferDistance` 100 on 31 | Aim-assist assignment distances, m. Not a detection range. | no |
| `sharedParams` | reference | `radarsystem/vehicleradarsystemsharedparams.json` on 79 | Shared rules. | no |
| `aiProperties` | struct | `allowPingWave` false on 110; `forceActiveWhenAIControlled` true on 1 | | no |
| `contactGroups`, `scanTags` | | Filter lists. | no |

`SCItemRadarSignatureDetection` over the 79 ship radars:

| Index | Signature | `sensitivity` | `piercing` | `permitPassiveDetection` | `permitActiveDetection` |
|---|---|---|---|---|---|
| 0 | IR | 0.75 (11 + 1), 0.8 (19), 0.9 (21), 0.95 (17), 1.0 (10) | 0.25 on 78, 1.0 on 1 | true | true |
| 1 | EM | 0.75 (12), 0.8 (19), 0.9 (21), 0.95 (17), 1.0 (10) | 0.25 | true | true |
| 2 | CS | 0.5 (12), 0.8 (19), 0.9 (21), 1.0 (27) | 0.25 | false | true |
| 3 | DB | 0 on 79 | 0.25 | false | false |
| 4 | RS | 1.0 on 74; 0.6 – 0.85 on 5 | 1.0 | true | true |
| 5 | ID | 1.0 on 79 | 0.25 | true | true |
| 6 | unnamed | 1.0 on 79 | 0.25 | true | true |
| 7 | unnamed | 0 on 79 | 0.25 | false | false |

`deltaSignatureSensitivity` is 0 and `deltaSignaturePierce` 0.25 on every ship radar. Cross section is detected only actively; IR and EM are detected passively and actively (stated by the two flags). What "active" and "passive" mean in terms of player action is inference: active is a ping or a focused scan, passive is always on.

### Shared rules (`radarsystem/vehicleradarsystemsharedparams.json`)

| Field | LIVE value | Meaning |
|---|---|---|
| `focusAngles[8]` | 360, 180, 90, 45, 22.5, 11.25, 5.625, 2.8125 | The eight focus levels of the scan cone, degrees. |
| `radarParams.maxPassiveDistance` | 0 | No passive distance cap is set for vehicles (inference: 0 means no cap; the FPS record has 50). |
| `pingParams.pingTypeParams.pingSettingsParams.maxActiveDistance` | 0 | Same for active (FPS: 35). |
| `...pingSettingsParams.cooldownRate` | 0.5 | |
| `...detectionLevelParams[8]` | per signature: `contactSensitivityFactors[8]`, `blobSensitivityFactors[8]`, `pierceFactors[8]` | One entry per signature index, each list indexed by focus level (inference: the lists rise monotonically as the cone narrows). |
| `pingParams.contactLifeTime`, `blobLifeTime` | 5 – 15 s each | How long a pinged contact or blob stays. |
| `pingParams.pingWaveAcceleration`, `pingWaveJerk`, `pingWaveJerkDistance` | 30000, 20000, 20000 | Ping wave front kinematics. |
| `scanParams` | `enableManualFocusScan` true, `enablePingWaveScan` true, `enablePassiveScan` false, `requireLockedTarget` false | |
| `radarJammerParams`, `occlusionParams`, `taggingParams`, `roomSharedParams` | null | Not used for vehicles. |
| `deltaSignatureBaseSpike[8]`, `deltaSignatureSensitivityParams[8]` | `Add` 1.0; 1.0 / 1.0 | Defaults. |

Ping factors for vehicles, by focus level 360° → 2.8125°:

| Signature index | `contactSensitivityFactors` | `blobSensitivityFactors` | `pierceFactors` |
|---|---|---|---|
| 0, 1, 2, 3, 5, 6 | 1.01, 1.1, 1.2, 1.3, 1.4, 1.5, 1.75, 2.0 | 2.0, 2.1, 2.2, 2.4, 2.8, 3.2, 3.8, 5.0 | 1.0 × 8 |
| 4 (RS) | 2, 3, 4, 5, 6, 7, 8, 9 | 10 × 8 | 1.0 × 8 |
| 7 | 1.0 × 8 | 1.0 × 8 | 1.0 × 8 |

A ping therefore multiplies sensitivity by 1.01 at full sphere up to 2.0 at the narrowest cone for a full contact, and by 2.0 to 5.0 for an unidentified blob (inference from the names "contact" and "blob" and `allowGenerateBlobs`).

Other global records: `RadarContactTypeEntry` (60) has `minimumInfluenceFactor` 2.0 and `minimumInfluenceOperation` "TimesGreater" on all 60 (constant; meaning not established), `onlyDetectableFromSameZone` true on 1, and `trackerType` Missile on the `Missile` and `Torpedo` types. `radarcontactgroups.json` has a group `Ordnance` with children Missile, Torpedo, Turret, Flare, Mine. `radardeltasignaturetypes.json` defines three delta-signature events (SCM → NAV "indicates QT drive powering", NAV → SCM "indicates shields and weapons charging", scan wave received), each `expireTime` 5 s; `RadarOptionParams.allowDeltaSignature` is false in all 24 game modes, so they are switched off. `RadarJammerSharedParams.jammedActiveDetectionRange` 10 exists only in the two FPS shared records.

### Example

`entities/scitem/ships/radar/radr_grnp_s01_ecouter.json`, entry 2 of `signatureDetection` (cross section):

```json
{"_Type_": "SCItemRadarSignatureDetection", "sensitivity": 0.8, "deltaSignatureSensitivity": 0.0,
 "piercing": 0.25, "deltaSignaturePierce": 0.25, "permitPassiveDetection": false, "permitActiveDetection": true}
```

## Targeting, transponder, EMP

`SSCItemTargetSelectorComponentParams` (497 instances on seats and controllers) is constant where it matters: `outerAngle` 45, `innerAngle` 5, `autoSelectionTimer` 0.5, `maxPinnedTargets` 3 on 496. `targetselector/targetableitemtypes/vehicle_combat.json` lists what can be targeted: `NOITEM_Vehicle` (with sub-targets MainThruster, TurretBase, WeaponGun, Shield, PowerPlant, QuantumDrive, QuantumInterdictionGenerator, EMP, Turret), Turret, Missile, Bomb, SpaceMine, AirTrafficController. Combat and scanning select by `STargetByLineIntersection` with `angle` 15; mining selects by `STargetByRaycast` with `rayLength` 1000.

`AITargetableSettings` (12 records) caps what AI may send at a target: `maxIndividualIncomingMissileSize` 0 – 10, `maxTotalIncomingMissileSize` 0 – 30, `suggestedAttackerCapacity` 1 – 25, `maxAttackerShootingTokens` 3 – 25. Ordnance has 0 / 0, so AI does not fire missiles at missiles.

Gun-side lock parameters are in `vehiclecombat` (`SAimableTargetAuto.trackingAngle` 5 on 6, `SAimableTargetPainting.trackingAngleMin` 8 and `trackingAngleBuffer` 2 on 6). No ship weapon mount carries a lock time, lock range or lock angle; those exist only on the missile (`STargetingParams`) and the missile controller.

The three `transponder/` records are entities of `AttachDef.Type` Transponder whose `SSCSignatureSystemParams.radarProperties` is null. The names (`trns_transponder_em_100`, `_em_3000`) suggest an EM value, but no number in the record carries it. Meaning not established.

`SCItemEMPParams` (7 records under `ships/weapons/emp/`): `chargeTime` 12 – 26 s, `unleashTime` 0.75 or 1.5 s, `cooldownTime` 6 – 40 s, `distortionDamage` 1000 – 3300, `empRadius` 400 – 1100 m, `minEmpRadius` 150 or 250 m, `physRadius` 250 – 1201, `pressure` 0 on 7. [game-ship-components](../datasets/game-ship-components.md) `emp` reads every numeric field. The [receiving side](damage-health.md#distortion-sdistortionparams) is `SDistortionParams` on each item (`Maximum`, `DecayDelay`, `DecayRate`, `RecoveryRatio`), also already read.

## How the pieces chain

1. **Fit (stated).** The vehicle loadout names a rack on a hardpoint; the rack's ports name a missile each. A port accepts a missile when `MinSize ≤ Size ≤ MaxSize` and the missile's `AttachDef.SubType` is in the port's `SubTypes`.
2. **Lock (stated fields, inferred rule).** The launcher needs the target between `lockRangeMin` and `lockRangeMax`, inside a cone (`lockingAngle` on the missile; `lockAngleAtMin` / `lockAngleAtMax` on the controller), with a signal of `trackingSignalType` above `trackingSignalMin`. Lock progress grows at `lockIncreaseRate` and completes after `lockTime`; it drops at `lockDecreaseRate` (9999, at once) when a condition fails. `lockSignalAmplifier` scales the signal during this phase.
3. **Arm and salvo (stated).** The controller allows `maxArmedMissiles` at once and enforces `launchCooldownTime` between launches. The rack releases successive missiles `launchDelay` apart.
4. **Release (stated fields, inferred rule).** The missile leaves with the rack's `detachVelocityForward` / `Up` / `Right` in the frame named by `relativeDetachType`. With `igniteOnPylon` true the motor is already lit; otherwise it lights `igniteTime` seconds after release. `collisionDelayTime` (0.5 s) runs from release.
5. **Boost (stated fields).** For `boostPhaseDuration` seconds the missile is limited by `boostPhase`: mostly forward acceleration (y), low turn rate.
6. **Intercept (stated fields).** After boost the `interceptPhase` limits apply and the missile steers at up to `linearSpeed`, emitting in its active `emissionsParams` slot between `minValue` and `maxValue`.
7. **Terminal (inferred rule).** When time-to-impact falls to `terminalPhaseEngagementTime` and the geometry is inside `terminalPhaseEngagementAngle`, `terminalPhase` limits apply (higher turn rate and acceleration on small missiles).
8. **Fuse (inferred rule).** The warhead can fire once `armTime` has passed and the missile is more than `explosionSafetyDistance` from the launcher. It detonates on contact or within `projectileProximity` (0.5 m; 50 m on mines) and applies `explosionParams.damage` with falloff between `minRadius` and `maxRadius`.
9. **Miss (inferred rule).** `maxTimesCanMiss` −1 lets the missile come round again; 0 ends it on the first miss.
10. **End of life (stated fields).** The missile is removed at `maxLifetime`, or earlier when `fuelTankSize` is spent; the burn rate is not in the records.

**Which signature a seeker tracks.** Stated: `trackingSignalType` is Infrared, Electromagnetic or CrossSection. The target's value in that signature is the sum described under "Where a ship's signature comes from".

**How countermeasures compete.** Stated: a flare or chaff round presents `Start*` / `End*` values in all three signatures at once, so no decoy is specific to one seeker type; a flare is a point that lives `lifetime` seconds (8 or 12), chaff becomes a volume of radius 400 or 800 m for 8 or 12 s. Not stated: the decision rule. The seeker fields that must drive it are `signalResilienceMin` / `Max` (1.0 / 1.7), `lockResolutionRadius` (700 m) with `lockResolutionFalloffPower` (4.5), and `minRatioForLock` (1.0). A reading consistent with the names: a decoy within `lockResolutionRadius` of the line of sight competes with the target, weighted by distance with exponent 4.5, and captures the seeker when its signal exceeds the target's by a factor drawn between 1.0 and 1.7. This is inference from names only and must be fitted against play before a simulator relies on it. For scale: a Behring flare offers 20000 IR / 20000 EM / 6500 CS; a Gladius has cross section 6923 / 1731 / 8654 before the 1.13 armour multiplier.

**What a radar detects at what range.** Stated: per radar and per signature, a `sensitivity` (0 – 1), a `piercing`, and whether passive and active detection are permitted; per contact group, a `sensitivityAddition`; per ping focus level, a sensitivity multiplier 1.01 – 2.0 for a contact and 2.0 – 5.0 for a blob; cross section has `maxDistance` 10000 and `globalCSFactor` 10. Not stated: any constant or curve that maps (signature × sensitivity) to metres. Vehicle `maxPassiveDistance` and `maxActiveDistance` are 0. A simulator can compute an effective signal `signature × armour multiplier × (sensitivity + group addition) × ping factor` from the records, and must take the range law from measurement. The magnitudes (item EM in the thousands to tens of thousands, missile lock ranges 10000 – 40000 m) are compatible with range in metres equal to effective signal, but that is a hypothesis, not a record fact.

## LIVE vs PTU

Every field of `SCItemMissileParams`, `STargetingParams`, `SGuidanceAndControlParams`, `SCItemBombParams`, `SCItemSpaceMineParams`, `SCItemMissileRackParams`, `SCItemMissileControllerParams`, `SCItemRadarComponentParams`, `SCItemEMPParams` and the six countermeasure ammo `typeParams` is identical on every record present in both channels. The five radar shared-params files, `radarsystemglobalparams.json`, `radardeltasignaturetypes.json`, `explosiveordnancepingglobalparams.json` and the targeting-method records are identical.

PTU adds 13 `SCItemMissileParams` records (69 → 82), all in `entities/scitem/ships/weapons/missiles/`:

| Record | `AttachDef` | Notes |
|---|---|---|
| `bomb_s03_template`, `bomb_s05_template`, `bomb_s10_template` | Missile / Torpedo, size 9 | Carry `SCItemMissileParams`, not `SCItemBombParams`; name key `@item_NameMISL_S09_CS_TALN_Argos`; lock range −1 / −1. |
| `gmisl_s01_template`, `gmisl_s02_template`, `gmisl_s03_template`, `gmisl_s04_template`, `gmisl_s05_template`, `gmisl_s07_template`, `gmisl_s09_template`, `gmisl_s10_template`, `gmisl_s12_template` | Missile / GroundVehicleMissile, size as named | `lockRangeMin` 50; `lockRangeMax` 10000 (S1 – 2), 25000 (S3 – 4), 30000 (S5), 35000 (S7), 40000 (S9 – 12); `lockSignalAmplifier` 5 (S1 – 5) or 6 (S7 – 12). |
| `misl_s02_cs_fski_tempest_turret` | Missile / Missile, size 2 | Copy of `misl_s02_cs_fski_tempest` with explosion `minRadius` 0.001, `maxRadius` 0.01 and `lockRangeMin` 0. Referenced by `entities/scitem/weapons/turret_unmanned/turret_automated_taln_aa_ground_missiles_destructible_securitynetwork.json`. |

All 12 templates share one body: damage 26065.49 physical + 395620.4 energy, radius 12 / 15.13, `linearSpeed` 450, `maxLifetime` 30, `armTime` 1.5, `igniteTime` 0.52, `fuelTankSize` 10, CrossSection seeker, `trackingSignalMin` 11.2, `lockTime` 3. They are authoring templates, not usable ordnance. [game-weapons](../datasets/game-weapons.md) lists 80 missiles on PTU against 67 on LIVE. Its `isTemplate` flag is set on 1 row in both channels (`MISL_S09_CS_TALN_Argos_2`) and not on `misl_s10_template` or `misl_s12_template`, so the 12 new templates appear as ordinary rows until the rule is changed to match the `_template` record name.

Other PTU changes in this area:

- `SSCRadarContactProperites.taggedEmissionModifierParams`: new list field on all 7429 instances, empty on every one. The sibling `emissionModifierParams` stays null on all. By name it will hold emission modifiers keyed by tag, parallel to the existing `baseSignatureParams.taggedSignatures` (6 LIVE uses, on grenades and the LTP mine); in this build it carries no data.
- `RadarOptionParams.allowFPSPingWave`: new bool on all 24 game modes, true only in `gamemode/gamemode.none.json`. The other six flags are unchanged (`allowDeltaSignature` false and `allowEmissionsHUD` false on 24).
- `radarcontacttypes.json`: 60 → 66 types. The six new ones are `CareerBoard`, `NoticeBoard`, `MissionBoard`, `SurveyTower`, `CommsTower`, `Compound`, all `trackerType` BlobContact, added as children of group `Other`.
- `vehicle_combat.json` and `vehicle_scanning.json` targetable types gain `Creature_Large`.
- `entities/scitem/suit/fps_defaultradar.json`: `signatureDetection[3].permitPassiveDetection` true → false (DB, FPS only).
- Bomb racks 15 → 13: `bmbrck_crus_starl_s03_left` and `_right` are removed. `rackTag` "slot_01" (2 LIVE records) no longer occurs.
- `EntityTemperature.useParentRoomOccupant`: false on all LIVE, true on 1486 of 21338 in PTU. This affects item temperature and therefore heat-to-IR; it belongs to the [heat system](item-resource-network.md#temperature-cooling-and-overheat-entitytemperature).
- Every item `AttachDef` gains `attachAxesToAlign`, and `attachCheckCenterOfMass` flips to true; missile `inventoryOccupancy*` bounds change on 69 records. No gameplay effect on ordnance.
- Ammo records gain `impactAIStimulusDistance` (20 on the countermeasure ammo).

## Dataset gaps

Ranked by value to [MCsim](../consumers/mcsim.md).

1. **Missile seeker and fuse fields** — `SCItemMissileParams.targetingParams.{trackingSignalMin, lockSignalAmplifier, minRatioForLock, lockIncreaseRate, lockDecreaseRate, lockResolutionRadius, lockResolutionFalloffPower, signalResilienceMin, signalResilienceMax, maxTimesCanMiss}` and `SCItemMissileParams.{armTime, igniteTime, collisionDelayTime, explosionSafetyDistance, projectileProximity}` → `game-ordnance.missiles[]` under the same names. MCsim reads all of these raw today. **copy** **Built:** `game-ordnance.missiles[]` `trackingSignalMin`, `lockSignalAmplifier`, `minRatioForLock`, `lockIncreaseRate`, `lockDecreaseRate`, `lockResolutionRadius`, `lockResolutionFalloffPower`, `signalResilienceMin`, `signalResilienceMax`, `maxTimesCanMiss`, `armTime`, `igniteTime`, `collisionDelayTime`, `explosionSafetyDistance`, `projectileProximity` (with the rest of `targetingParams` and `enableLifetime`, `maxLifetime`, `health`).
2. **Missile flight phases** — `GCSParams.{terminalPhaseEngagementTime, terminalPhaseEngagementAngle, fuelTankSize}` and `GCSParams.{boostPhase, interceptPhase, terminalPhase}.{angularSpeed, maxLinearAccelerationPositive, maxLinearAccelerationNegative, maxRotationAccel}` → `game-ordnance.missiles[].phases.{boost, intercept, terminal}`. The [spec](../plans/specs/consumer-datasets.md#3-game-ordnance-mcsim-new-dataset) asks only for two angular speeds; the acceleration limits are what a flight model needs to compute time to speed and turn radius. **copy** **Built:** `game-ordnance.missiles[].terminalPhaseEngagementTime`, `terminalPhaseEngagementAngle`, `fuelTankSize`, `linearSpeed`, `boostPhaseDuration`, `pid`, and `phases.{boost, intercept, terminal}.{angularSpeed, maxLinearAccelerationPositive, maxLinearAccelerationNegative, maxRotationAccel, pidAggression}`.
3. **Missile own emission** — `SCItemMissileParams.emissionsParams[active]` → `game-ordnance.missiles[].emission {signature, min, max, riseRate, decayRate}` with `signature` resolved from the index. Needed to model a missile being detected or decoyed. **copy** (index → name is a **join** against `signatureTypeParams`) **Built:** `game-ordnance.missiles[].emission {index, signature, min, max, riseRate, decayRate}`, also on `bombs[]` and `mines[]`; the names are in `game-ordnance.rules.signatureTypes`.
4. **Explosion inner radius** — `explosionParams.minRadius` → `game-ordnance.missiles[].explosionMinRadius` ([game-weapons](../datasets/game-weapons.md) has only the max). **copy** **Built:** `game-ordnance.missiles[].explosion {damage, minRadius, maxRadius}` (one object, not a flat `explosionMinRadius`).
5. **Bombs** — `SCItemBombParams` records → `game-ordnance.bombs[]` with `armTime`, `explosionSafetyDistance`, `projectileProximity`, `dragAreaRadius`, `centreOfPressureOffsetY`, `maxLifetime`, damage, radii. Bombs are in no dataset except [game-fire](../datasets/game-fire.md) `hitExplosion`, and the spec's "skip any record with no `targetingParams`" drops them. **copy** **Built:** `game-ordnance.bombs[]` (with `maximumDropAngleFromFlatFlight`, `emission` and the fuse block); the two mines are in `game-ordnance.mines[]`.
6. **Countermeasure ammo signatures** — `projectileParams.typeParams.{Start,End}{Infrared,Electromagnetic,CrossSection}`, chaff `radiusRange`, `volumeSpawnDelay`, `volumeLifetime`, root `inheritVelocity`, and `radarObjectParams...signatures[0..2]` → `game-ordnance.countermeasureAmmo[]`. **copy** **Built:** `game-ordnance.countermeasureAmmo[]` `startInfrared` … `endCrossSection`, `startDecibel`, `endDecibel`, `radiusRange {min, max}`, `volumeSpawnDelay`, `volumeLifetime`, `speed`, `lifetime`, `inheritVelocity`, `radarSignatures` (all 8 slots keyed by signature; absent on chaff), plus `kind`, `ammo` and `launchers`. `radarObjectParams` sits on the `AmmoParams` root, not under `projectileParams`.
7. **Countermeasure launcher fire action** — first `SWeaponActionFire{Single,Burst}Params` in the launcher record: `_Type_`, `fireRate`, `cooldownTime`, `shotCount`, `launchParams.spreadParams.{min,max}` → `game-ordnance.countermeasureLaunchers[]`. **copy** **Built:** `game-ordnance.countermeasureLaunchers[].fireAction {type, fireRate, cooldownTime?, shotCount?, spread {min, max}}`, with `ammo`, `initialAmmoCount`, `maxAmmoCount`.
8. **Racks** — `SCItemMissileRackParams.{launchDelay, igniteOnPylon, detachVelocityForward, detachVelocityUp, detachVelocityRight, relativeDetachType}` and per-port `MinSize`, `MaxSize`, `SubTypes` → `game-ordnance.racks[]`. The spec lists `launchDelay` and ports only; `igniteOnPylon` and the detach velocity set the first half second of flight. **copy** **Built:** `game-ordnance.racks[]` `launchDelay`, `igniteOnPylon`, `detachVelocityForward`, `detachVelocityUp`, `detachVelocityRight`, `relativeDetachType`, `ports[] {name, minSize, maxSize, types[] {type, subTypes}}` (Missile and Bomb port types; 173 racks including the 9 ground and 16 bomb racks).
9. **Controllers** — `SCItemMissileControllerParams.{maxArmedMissiles, launchCooldownTime, lockAngleAtMin, lockAngleAtMax}` → `game-ordnance.controllers[]`, plus per ship the controller and rack ids from the loadout tree. **copy** + **join** (by `entityClassName`) **Built:** `game-ordnance.controllers[]` (18, including the two Idris turrets) and `game-ordnance.ships[] {recordName, racks[] {item, count}, controllers[] {item, count}}` (871 vehicles on LIVE; a leaf loadout entry also counts its item's own default loadout, one level, which adds `GRIN_MDC` and the two `RSI_Bengal_PU_AI_UEE` variants). The rack name is the record short name; join it to [game-ships](../datasets/game-ships.md) `loadout.missiles[].rack` case-insensitively.
10. **Signature index names** — `signatureTypeParams[i].displayName` → label the 8 `game-ship-components.radars[].signatureDetection` entries (`ir`, `em`, `cs`, `db`, `rs`, `id`, two unnamed). **join** **Built:** `game-ship-components.radars[].detail.signatureDetectionByType` (keys `ir`, `em`, `cs`, `db`, `rs`, `id`, `6`, `7`; the array is unchanged).
11. **Radar group modifier and ping factors** — `sensitivityModifiers[0].sensitivityAddition` with the group name → `game-ship-components.radars[].groundVehicleSensitivity`; `vehicleradarsystemsharedparams` `focusAngles` and `detectionLevelParams` → a `radarRules` block in the same dataset. Serves MCsim's sensor view. **copy** / **join**
12. **Heat-to-IR** — `EntityTemperature.signatureParams.{enable, minimumTemperatureForIR, temperatureToIR}` → [game-ship-components](../datasets/game-ship-components.md) per item `irFromHeat {minTemperature, perKelvin}`. Today MCsim's IR total is cooler nominal IR only. **copy**; the resulting IR at a given load is an **estimate**
13. **Signature spikes** — `SSCSignatureEmitterParams.{activeSignature, fullDecayTime}` on guns and thrusters → `game-weapons.shipWeapons[].firingSignature`. Low value: 20 records. **copy**
14. **Detection range** — no source field. Any `detectionRange` in a dataset would be an **estimate** and must carry an `Estimate` suffix and its assumption.

### `game-ordnance` spec, field by field

Source: `docs/plans/specs/consumer-datasets.md` [section 3](../plans/specs/consumer-datasets.md#3-game-ordnance-mcsim-new-dataset). "Yes" means the field is present on every record the rule selects, in both channels.

| Spec item | Records satisfy it? |
|---|---|
| Missiles source `misl_*.json`, skip templates and records with no `targetingParams` | Yes, with caveats. The glob excludes the 21 `gmisl_*` ground missiles and the Venom rocket (`novp_rocket_venom_s1_strike_tl_ir`). No `SCItemMissileParams` record lacks `targetingParams`; the rule only drops bombs and mines. LIVE `misl_*` is 45 files, 2 of them templates. |
| `AttachDef.Size`, `SubType`, `Type` | Yes. |
| `trackingSignalType`, `trackingSignalMin`, `lockSignalAmplifier`, `minRatioForLock` | Yes (69 / 69). |
| `lockTime`, `lockingAngle`, `lockRangeMin`, `lockRangeMax`, `lockResolutionRadius`, `lockResolutionFalloffPower` | Yes. `lockRangeMin` / `Max` are −1 on templates and the rocket. |
| `signalResilienceMin`, `signalResilienceMax`, `maxTimesCanMiss`, `lockIncreaseRate`, `lockDecreaseRate` | Yes. |
| `explosionSafetyDistance`, `igniteTime`, `maxLifetime`, `armTime` | Yes. |
| `GCSParams.linearSpeed`, `interceptPhase.angularSpeed`, `terminalPhase.angularSpeed`, `terminalPhaseEngagementTime`, `terminalPhaseEngagementAngle` | Yes. |
| `explosionParams` non-zero `damage.Damage*`, `maxRadius` | Yes. |
| CM ammo source `*flare*` and `*chaff*`, not `vehiclecountermeasure` | Yes: 5 records (`behr_flare`, `jokr_flare`, `taln_chaff`, `jokr_chaff`, `nova_chaff`). |
| CM root `speed`, `lifetime`, `inheritVelocity` | Yes. |
| CM `typeParams` six Start/End values | Yes. |
| Chaff `radiusRange.maximum`, `volumeSpawnDelay`, `volumeLifetime` | Yes (3 / 3). |
| `radarObjectParams.radarProperties.baseSignatureParams.signatures[0..2]` | Flares only. `radarObjectParams` is null on all 3 chaff records; the field must be optional. |
| CM launchers: first fire action with a `fireRate`: `_Type_`, `fireRate`, `cooldownTime`, `shotCount`, spread min / max | Yes for `_Type_`, `fireRate` and spread (198 / 198). `cooldownTime` and `shotCount` exist only on the 100 burst actions; the 98 single actions have neither. |
| Launcher `ammo`, `count`, `capacity` from game-ships | Yes, already published. |
| Controllers source `controller/controller_missile*.json` | 16 of 18. The Idris turrets `turret/aegs_idris_k_turret_large.json` and `aegs_idris_scitem_turret_upper_front.json` carry the component themselves (and are the only ones with `lockAngleAtMax` 8). Select by component, not by path. |
| `maxArmedMissiles`, `launchCooldownTime`, `lockAngleAtMin`, `lockAngleAtMax` | Yes (18 / 18). |
| Per ship controller ids | Yes, from the loadout tree: by `entityClassName`, or by the file name of `entityClassReference` where the class name is empty. |
| Racks source `missile_racks/**/mrck_*.json` | Partial. Misses 9 `gmrck_*` ground racks in the same folder and all 15 bomb racks in `bombcompartments/`. Select by `SCItemMissileRackParams`. |
| `SCItemMissileRackParams.launchDelay` | Yes (173 / 173). |
| `Ports[]` `MinSize`, `MaxSize`, `Types[]` with `Type == "Missile"` → `SubTypes` | Yes for missile racks. Bomb racks use `Type` "Bomb" with `SubTypes` ["Utility"], so the `Type == "Missile"` filter returns nothing for them. |
| Per ship every rack id | Yes for the stock racks, from the loadout tree in the same way. A rack a player can fit but the stock loadout does not name is not linked. |
| "Resolve links from record references" | Partly. About half of the rack and controller entries carry `entityClassReference` (a `file://` path) and leave `entityClassName` empty; the others have the class name and a null reference. Resolve by class name, falling back to the referenced file name, as game-ships' `loadout_entries` does. |

What MCsim guesses today (`~/git/persim/scripts/build_ordnance.py`): which of the flare's two signature sets the seeker reads (comment at line 163), whether paired launchers fire together (line 201), and the ship IR and EM totals as plain sums of stock item `em` / `ir`. The records settle none of the three.

## Open questions

- The detection-range law. No record maps signature and sensitivity to distance.
- The decoy decision rule: how `signalResilienceMin` / `Max`, `lockResolutionRadius`, `lockResolutionFalloffPower` and `minRatioForLock` combine, and which flare signature set (`typeParams` or `radarObjectParams`) the seeker reads.
- The unit of `trackingSignalMin` (4 – 300) against signatures in the thousands, and what `lockSignalAmplifier` multiplies.
- What `piercing` does (0.25 on almost everything, 1.0 for RS); probably occlusion or dampening penetration, not established.
- Fuel burn rate: `fuelTankSize` has no consumption field beside it, so powered flight time is unknown; `maxLifetime` is the only stated limit.
- Whether `linearSpeed` is absolute or added to the launcher's velocity, and whether a missile at `maxLifetime` detonates.
- Whether an unarmed missile (before `armTime` or inside `explosionSafetyDistance`) deals impact damage.
- Whether `lockingAngle` (missile) or `lockAngleAtMin` / `lockAngleAtMax` (controller) bounds the lock cone, and half-angle versus full angle.
- The meaning of −1 in `lockRangeMin` / `lockRangeMax`.
- `collisionDelayTime`, `minimumInfluenceFactor` 2.0 "TimesGreater", and `CrossSectionGlobalParams.lineOfSightAngle` 45.
- How cross section is reduced to one number from the three-axis Vec3 for a given aspect, and how `SSCSignatureSystemSDFCrossSectionParams` (no fields) computes it.
- The submunition of the two cluster missiles: `clusterParams` holds timing and angles but no reference to what detaches.
- The transponder records carry no value; their role is not established.

## Related

- [game-ordnance](../datasets/game-ordnance.md): missiles, bombs, mines, racks, controllers and countermeasures built from these records
- [game-ship-components](../datasets/game-ship-components.md): radar `signatureDetection`, item EM and IR, EMP stats
- [game-ships](../datasets/game-ships.md): loadout racks and countermeasures, cross section, armour signal multipliers
- [game-weapons](../datasets/game-weapons.md): missile speed, lock time, angle and range
- [damage-health](damage-health.md): `ExplosionParams` warheads and the distortion pool an EMP fills
- [item-resource-network](item-resource-network.md): state EM and IR signatures and the temperature behind heat-to-IR
- [consumer-datasets item 3](../plans/specs/consumer-datasets.md#3-game-ordnance-mcsim-new-dataset): the spec game-ordnance was built from
- [D5](../plans/specs/cross-dataset-derivations.md#d5-per-ship-totals-from-loadout--components): per-ship EM and IR sums from stock components
- [backlog](../plans/next/backlog.md): radar ping factors, heat-to-IR and signature spikes (gaps 11–13) still open
- [changelog 2026-11-27](../changelog.md#2026-11-27): game-ordnance and named radar signature slots published
