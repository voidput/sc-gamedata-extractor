---
title: Stealth signature data
tags: [docs, plans, specs]
updated: 2026-12-13
status: draft
---

# Stealth signature data

The radar rules, cross-section globals, per-radar group modifiers, thruster items and per-item
signature fields a stealth and detection tool needs and no dataset carries. Raised by the
stealth-detection page spec in StarOrg Lab on 2026-12-13 (`starorg-lab/docs/plans/specs/stealth-detection.md`,
its data gaps 1 to 9). Draft: nothing here is built.

Rules, as in [dump-enhancements](dump-enhancements.md#rules-for-every-item): values come from
records, anything resting on an assumption is marked, no prose, size growth measured with
`publish-dry`. The extractor copies records. It does not publish a detection range, or a rule
for combining signatures, that the records do not state.

## Problem and consumers

The Lab page wants, per build: EM, IR and cross-section signatures, a per-component audit, and the
signal a chosen radar sees, pinged or passive. It gets item `em` / `ir`, armour `signals`,
`crossSection` and radar `signatureDetectionByType` from today's files. It cannot get:

- the ping factors, focus angles and lifetimes shared by every ship radar
  ([ordnance-sensors gap 11](../../datacore/ordnance-sensors.md#dataset-gaps));
- the cross-section globals and the per-signature ambient multiplier;
- the radar's contact-group modifier (gap 11);
- which thrusters a ship carries, so 67 ships' published EM total cannot be itemised;
- heat-to-IR per item (gap 12) and signature spikes (gap 13).

Interim, the Lab would read raw records, as its ordnance baker does. That path needs a raw dump
of the same build as the datasets, which CI does not have, and today the Lab's PTU dump is one
build ahead of `data-ptu/`.

Consumers: StarOrg Lab (stealth page, loadout workbench, ordnance page), [MCsim](../../consumers/mcsim.md)
(sensor view, the reason gap 11 was filed), [starorg-codex](../../consumers/starorg-codex.md) (radar
detection line, left out today because the slots were positional).

## What the records contain

Counted on 2026-12-13 from full DataCore dumps. Paths are under `libs/foundry/records/`.

| Dump | Build | Against the published data |
|---|---|---|
| `.tmp/dcb-live` | LIVE 4.10.201.48085 (63,440 records; no stamp in the tree, build per [docs/datacore](../../datacore/README.md)) | same build as `data/` |
| `.tmp/dcb-ptu` | PTU 5.0.202.46035 (66,346 records; no stamp, same source) | one build behind `data-ptu/` (5.0.203.55743) |
| StarOrg Lab `.tmp/records/live` | LIVE 4.10.201.48085 (`_build.json`) | same build |
| StarOrg Lab `.tmp/records/ptu` | PTU 5.0.204.35660 (`_build.json`; 66,643 records) | one build ahead of `data-ptu/` |
| `extracted-data-full` | no stamp; a September tree, 61,963 records, 76 radars | not used |
| `extracted-data`, `extracted-data-ptu` | 4.10.201.48085 / 5.0.203.55743 (`_build.json`) | partial trees, no `radarsystem/` folder; not usable |

No raw dump of PTU 5.0.203.55743 is on disk. The two PTU dumps bracket it and agree on every
count below except the number of vehicles.

### Verified

| # | Lead | Record and fields | Result |
|---|---|---|---|
| 1 | Radar rules | `radarsystem/vehicleradarsystemsharedparams.json` (`RadarSystemSharedParams`): `focusAngles[8]` (line 8) 360 … 2.8125; `radarParams.maxPassiveDistance` 0 (19); `pingParams.blobLifeTime` and `contactLifeTime`, each `{lifeTimeMin 5, lifeTimeMax 15}` (45, 55); `pingParams.pingTypeParams.pingSettingsParams` `maxActiveDistance` 0, `cooldownRate` 0.5, `detectionLevelParams[8]` each `contactSensitivityFactors[8]`, `blobSensitivityFactors[8]`, `pierceFactors[8]` (246-248); `pingWaveAcceleration` 30000, `pingWaveJerk` 20000, `pingWaveJerkDistance` 20000; `scanParams`; `applyNearbyAmbientSignatures` false (623); `occlusionParams`, `radarJammerParams`, `taggingParams` null | **Held.** Lifetimes are a min / max pair, not one number. Factor values as in [ordnance-sensors](../../datacore/ordnance-sensors.md#radar). All 79 ship radars point at this record (`sharedParams`) |
| 2 | Cross-section globals | `radarsystem/radarsystemglobalparams.json` `signatureSystemParams.crossSectionParams` (26-34): `globalCSFactor` 10, 10, 10 (a Vec3), `maxDistance` 10000, `lineOfSightAngle` 45. `signatureTypeParams[8].nearbyAmbientMultiplier` 1, 1, 0, 0, 0, 0, 0, 0. Also `globalDBFactor` 1, `globalAmbientIRFactor` 1, `dBSignaturePeakHoldTime` 2 | **Held.** The ambient multiplier is switched off for vehicle radars by `applyNearbyAmbientSignatures` false in the shared record (by name) |
| 3 | Radar group modifier | `SCItemRadarComponentParams.sensitivityModifiers[]`, one entry on each of 79: `modifierType` (`SCItemRadarSensitivityModifierTypeContactGroups`) `.contactGroups[]` → `radarsystem/radarcontactgroups.json` entry `GroundVehicle`; `sensitivityAddition` −0.65 ×21, −0.55 ×20, −0.7 ×17, −0.75 ×8, 0 ×13. Ecouter: lines 626-636, −0.55 | **Held.** By size: 0 → −0.75 (8) or 0 (12); 1 → −0.55; 2 → −0.65 (one 0); 3 and 4 → −0.7. The group has 40 LIVE vehicles by `contactType` (`GroundVehicleSmall` 4, `Medium` 27, `Large` 9), the same number as have `movementClass` `ArcadeWheeled` |
| 4 | Thrusters | 10 thruster records carry `EMSignature.nominalSignature` (1200 on 8 main thrusters, 600 on 2 retro; Avenger, Gladius and Starlifter families; Gladius main, line 374). The ship total includes them, the loadout lists counts only | **Held, exactly.** 67 vehicles on both channels have `totals.byStateEstimate.Online.em` above the sum of listed items; the gap is 1200 (23), 3600 (23), 6000 (6) or 10800 (15), and on all 67 it equals the EM of the thruster items in the vehicle's loadout record. Gladius: 37,929 against 34,329; 2 × `AEGS_Gladius_Thruster_Main` (1200) + 2 × `AEGS_Gladius_Thruster_Retro` (600) |
| 5 | Per-state signatures | `ItemResourceState.signatureParams` on every state (`ItemResourceSignatureParams` `{EMSignature, IRSignature}`, each `{nominalSignature, decayRate, functionalityCurve}`) | **Held as a field, empty as data.** 106 ship items have more than one state (63 quantum drives, 12 jump drives, 31 external fuel tanks). On none of them do the states differ in EM or IR, on any of the three builds. That is why only the `Online` key exists |
| 6 | Heat to IR | `EntityTemperature.signatureParams` (`EntityTemperatureSignature`) `{enable, minimumTemperatureForIR, temperatureToIR}` | **Held.** Enabled on 325 items under `entities/scitem/ships/` (power plants 89, radars 79, shields 73, quantum drives 63, life support 12, batteries 6, gravity generators 3); the note's 328 adds 3 elsewhere. Regulus 333 K / 6.0; Ecouter 333 K / 6.0 (213-214). Disabled on thrusters and coolers |
| 7 | Spikes | `SSCSignatureEmitterParams {activeSignature, fullDecayTime}`: 20 instances. 3 ballistic gatlings 50 / 1 s on `fireActions[]`; 4 laser repeaters 100 / 2 s on `fireActions[].sequenceEntries[].weaponAction`; 13 thrusters 20 / 1 s on the thruster component (Gladius 5, Pitbull 6, Meteor 2) | **Held.** The struct has no signature index: which signature the spike adds to is not stated |
| 8 | No cross-section | vehicle `SSCSignatureSystemParams.radarProperties.crossSectionParams` is `SSCSignatureSystemSDFCrossSectionParams`, a struct with no fields (`misc_hull_a.json:2461`) | **Held.** 51 of 1104 LIVE, 50 PTU. Intrepid, Golem, Syulen, Starlancer MAX and TAC, Hull A, Salvation, MDC, MTC, sentries, PDC monitors. Nothing to read |
| 9 | Power band and armour | `powerRanges.{low, medium, high}.modifier` sits beside `signatureParams` in the same state; `functionalityCurve` is null on all 9,220 signature entries; `SCItemVehicleArmorParams` has three scalars and nothing that says what they multiply | **Not answerable from records.** No field ties a band to a signature, or the armour multiplier to a sum |

### Found while checking

- **Vehicle base signatures.** `radarProperties.baseSignatureParams.signatures[8]` is set on 90
  vehicles in all three builds, not null on every vehicle as
  [ordnance-sensors](../../datacore/ordnance-sensors.md#where-a-ships-signature-comes-from) says.
  70 carry a fractional IR / EM / CS triple: Eclipse 0.75, 0.75, 0.5 (`aegs_eclipse.json:2198`),
  Sabre 0.8, 0.8, 0.5, Sabre Raven / Firebird / Peregrine 0.83, 0.83, 0.75, Prowler 0.76, 0.76,
  0.8, Talon 0.6, 0.6, 0.8, Razor EX 0.55, 0.55, 0.75, Mustang Delta 0.7 × 3, Nox and Dragonfly
  0.5, 0.5, 0. 16 sentries carry an ID value (8000 or 3750) and 4 probes 3000. The triples are
  not the armour `signals` (Eclipse armour is 0.6 × 3). By struct name they are added signatures;
  by size they look like multipliers. Meaning not established. In no dataset.
- **Signature decay.** `decayRate` per signature entry: 0.15 on every EM entry, 0.15 on IR except
  0.5 on the 84 coolers. In no dataset. The other decay fields are `fullDecayTime` (spikes) and,
  for ordnance, `emission.decayRate`, already in [game-ordnance](../../datasets/game-ordnance.md).
- **Dead reads.** The radar picker asks for `detectionLifetime` and `physicalRadarRange`
  (components.rs:545-547). `SCItemRadarComponentParams` has 12 keys and neither is one, so radar
  `stats` is `cooldownTime` alone on all 79.
- **Item base signatures.** EM 10 on shields (73), quantum drives (63), power plants (62); slot 7
  value 10 on coolers, radars, life support. Constant per type.

### Signal to distance

Confirmed: no record maps a signal to metres. The distance-like fields in this area are
`maxPassiveDistance` and `maxActiveDistance` (0 for vehicles; 50 and 35 in the FPS record; 50 and
0 for AP turrets), `crossSectionParams.maxDistance` 10000, the ping wave kinematics (how fast the
wave travels, not how far it detects), `visualMaxDistance` 200000 (VFX), `aimAssist` distances,
`jammedActiveDetectionRange` 10 (FPS), and missile `lockRangeMin` / `Max`. `RadarContactTypeEntry`
has `minimumInfluenceFactor` 2.0 with `minimumInfluenceOperation` `TimesGreater` on every type; by
name a threshold ratio, not a distance. `SRadarSenseComponentParams` (2,291) is on actors only.

### What the extractor reads and drops

| Source | Reads | Drops |
|---|---|---|
| `components.rs:520-554` radar picker | `signatureDetection[]` `sensitivity`, `piercing`, `permitPassiveDetection`, `permitActiveDetection`; `pingProperties.cooldownTime` | `sensitivityModifiers`, `sharedParams`, `deltaSignatureSensitivity`, `deltaSignaturePierce`, `aimAssist`, `aiProperties`, `contactGroups` |
| `components.rs:1084-1101` | `radarsystemglobalparams` for the slot names only (`ordnance.rs:92`, `RADAR_GLOBAL_FILTER` at 1108) | `crossSectionParams`, the ambient multipliers, every `*sharedparams*` record, `radarcontactgroups` |
| `helpers_ships/item_common.rs:117-176` | `Online` state (or the first) `nominalSignature` EM and IR; `resource_states` (132) keeps each named state's pair for the ship sum | `decayRate`; `EntityTemperature.signatureParams`; `SSCSignatureEmitterParams` |
| `item_common.rs:441` `network_states` | per state: consumption, generation, reflects | the state's signature pair |
| `ships.rs:1264-1286`, `1195-1227` | every stock item with states goes into `byStateEstimate`, thrusters included | which items were summed |
| `ships.rs:1352-1360`, `1485-1495` | thrusters counted as `main` / `retro` / `maneuver` | the thruster item names |
| `ships.rs:1743-1744` | `crossSectionParams.crossSection` | the params type; `baseSignatureParams`; `contactType` |
| `ships.rs:686` `parse_game_mode_rules` | `resourceNetworkParams` | `RadarOptionParams` |

## Dataset design

All additions. Record key names are kept where a struct is copied.

### game-ship-components: `rules`

A new top-level `rules` object, as [game-ships](../../datasets/game-ships.md) and
[game-ordnance](../../datasets/game-ordnance.md) have. The Lab spec first asked for it as `radarRules`
and now uses these names: `rules.radar` and `rules.signature`.

```json
"rules": {
  "radar": {
    "source": "radarsystem/vehicleradarsystemsharedparams",
    "radars": 79,
    "focusAngles": [360, 180, 90, 45, 22.5, 11.25, 5.625, 2.8125],
    "maxPassiveDistance": 0,
    "applyNearbyAmbientSignatures": false,
    "scan": {"enableManualFocusScan": true, "enablePingWaveScan": true, "enablePassiveScan": false, "requireLockedTarget": false},
    "ping": {
      "type": "BasicPingTypeParams",
      "maxActiveDistance": 0, "cooldownRate": 0.5,
      "contactLifeTime": {"min": 5, "max": 15}, "blobLifeTime": {"min": 5, "max": 15},
      "pingWaveAcceleration": 30000, "pingWaveJerk": 20000, "pingWaveJerkDistance": 20000,
      "detectionLevels": {
        "ir": {"contactSensitivityFactors": [1.01, 1.1, 1.2, 1.3, 1.4, 1.5, 1.75, 2],
               "blobSensitivityFactors": [2, 2.1, 2.2, 2.4, 2.8, 3.2, 3.8, 5],
               "pierceFactors": [1, 1, 1, 1, 1, 1, 1, 1]},
        "rs": {"contactSensitivityFactors": [2, 3, 4, 5, 6, 7, 8, 9],
               "blobSensitivityFactors": [10, 10, 10, 10, 10, 10, 10, 10],
               "pierceFactors": [1, 1, 1, 1, 1, 1, 1, 1]}
      }
    }
  },
  "signature": {
    "source": "radarsystem/radarsystemglobalparams",
    "crossSection": {"globalCSFactor": {"x": 10, "y": 10, "z": 10}, "maxDistance": 10000, "lineOfSightAngle": 45},
    "globalDBFactor": 1, "globalAmbientIRFactor": 1, "dBSignaturePeakHoldTime": 2,
    "types": [{"index": 0, "key": "ir", "nearbyAmbientMultiplier": 1, "allowDampening": true,
               "allowGenerateUnknownContacts": true, "allowVisibleContacts": true, "allowGenerateBlobs": true}]
  }
}
```

- `rules.radar` is the one shared record the ship radars reference. `radars` counts the published
  radars that point at it. A radar pointing anywhere else gets `detail.sharedParams` with that
  record's name, and the run warns; none does today. `detectionLevels` is keyed by signature with
  `keyed_by_signature` (ordnance.rs:114), all eight slots (the example shows two). Null blocks (`occlusionParams`,
  `radarJammerParams`) are left out.
- `rules.signature.types` repeats the index and key of `game-ordnance.rules.signatureTypes` and
  adds the five per-type fields. One file serves the detection baker.
- Cross-section globals live here, not in game-ships: the components domain already loads the
  record (components.rs:1089) and the Lab reads radars and rules together.
- New filters: `**/radarsystem/vehicleradarsystemsharedparams*`, `**/radarsystem/radarcontactgroups*`.

### game-ship-components: per item

```json
{"name": "Ecouter", "category": "radars", "em": 1800,
 "signatureDecay": {"em": 0.15},
 "irFromHeat": {"minTemperature": 333, "perKelvin": 6},
 "detail": {"sensitivityModifiers": [{"contactGroups": ["GroundVehicle"], "sensitivityAddition": -0.55}]}}
```

- `radars[].detail.sensitivityModifiers[]`: every entry, groups by name. A `modifierType` other
  than the contact-group one is published with its `_Type_` under `type` and warned about.
- `irFromHeat {minTemperature, perKelvin}` on any item whose `signatureParams.enable` is true
  (names from gap 12). 322 items in published categories; gravity generators are not a category.
- `signatureDecay {em?, ir?}`: `decayRate` of the headline state, a key only where the nominal
  value is above 0.
- `signatureEmitters[] {fireAction?, activeSignature, fullDecayTime}` on `weapons[]` (7) and
  `thrusters[]` (12; the thirteenth, `drak_pitbull_thruster`, has `AttachDef.Type` `UNDEFINED`
  and may not be a published row). Here rather than in game-weapons (gap 13's wording) because
  the audit reads this file and thrusters are only here.
- `states[].signature {em, ir}`: written only on a state whose pair differs from the item's
  `em` / `ir`. Zero rows today. `_assumptions` gains: "an item's `em` / `ir` hold for every state
  unless that state carries `signature`".

### game-ships: per vehicle

```json
{"recordName": "EntityClassDefinition.AEGS_Gladius",
 "crossSection": {"x": 6923, "y": 1731, "z": 8654}, "crossSectionType": "manual",
 "radarContact": {"type": "ShipCombatSmall", "groups": ["ShipSmall"]},
 "loadout": {"thrusters": {"main": 2, "retro": 2, "maneuver": 8, "items": [
   {"item": "AEGS_Gladius_Thruster_Main", "role": "main", "count": 2},
   {"item": "AEGS_Gladius_Thruster_Retro", "role": "retro", "count": 2},
   {"item": "AEGS_Gladius_Thruster_Mav_Joint_01", "role": "maneuver", "count": 4},
   {"item": "AEGS_Gladius_Thruster_Mav_Joint_02", "role": "maneuver", "count": 4}]}}}
```

- `loadout.thrusters.items[]`: every thruster entry, collapsed by item and role, role by the rule
  that already makes the counts (ships.rs:1352). All thrusters, not only the 10 with EM: the
  spikes and a later build's values need the names too. EM is joined from `thrusters[]`.
  `main` / `retro` / `maneuver` stay as they are.
- `crossSectionType`: `"manual"` or `"sdf"`. With `"sdf"` there is no `crossSection`, and a
  reader can tell "computed by the game from geometry" from "missing".
- `radarContact {type, groups[]}`: the vehicle's `contactType` name and every contact group that
  lists it, so a radar's `sensitivityModifiers` can be applied by group, not by `movementClass`.
- `baseSignature`: `baseSignatureParams.signatures` keyed by signature, non-zero slots only
  (Eclipse `{"ir": 0.75, "em": 0.75, "cs": 0.5}`). On 90 vehicles. No meaning is attached.
- `totals.byStateEstimate` is unchanged. Its `_assumptions` text (ships.rs:73) gains "thrusters
  are summed; they are listed in `loadout.thrusters.items`".

### `_schema` and back-compat

Every change adds an optional key, so by the [bump rule](dump-reuse.md#b-_schema-per-dataset)
`game-ship-components@1` and `game-ships@1` both stay. No value a reader has today changes.

Against [flight-model-blocks](flight-model-blocks.md), which takes game-ships to `@2`: **do not
tie these to that bump.** Reasons:

- The `@2` change is gated on an in-game check (the Gladius roll test) and on a PTU flag read.
  Nothing here is gated.
- starorg-codex pins `schemas: &[1]` for both datasets (`crates/starorg-mcp/src/prebuilt.rs:229-230`).
  At `@1` these fields reach it with no action; at `@2` it stops reading the ships dump until
  its row is updated.
- Additions carry into `@2` unchanged, so order does not matter.

If both are ready in the same week, publish them as one revision per channel to save a re-fetch,
in separate commits. The exception: if the owner wants `byStateEstimate` to change meaning (for
example to leave thrusters out), that is a meaning change and belongs in `@2`.

Readers of the affected fields, from a read-only grep of the sibling checkouts on 2026-12-13:

| Consumer | Reads | Effect |
|---|---|---|
| StarOrg Lab | `scripts/build_ordnance.py:293-325` `crossSection`, `armor.signals`, item `em` / `ir` over six slots (71); `build_fire.py:268-270`. No reader of `byStateEstimate`, `loadout.thrusters` or `signatureDetection` in shipped code | none |
| [starorg-codex](../../consumers/starorg-codex.md) | `starorg-core/src/model/ships.rs:125` `Thrusters {main, retro, maneuver}` (serde, unknown keys ignored); `starorg-data/src/gamedata/items.rs:313` `signatureDetection`; `starorg-mcp/src/tools.rs:984` `crossSection`. Its extractor copy has the same radar picker (`starorg-gamedata/src/domains/components.rs:279`) | none; port the picker change with [rust-pipeline](rust-pipeline.md#steps) step 6 |
| [sc-telemetry](../../consumers/sc-telemetry.md) | `sctelemetry/shipcaps.py:101` presence of `loadout.radars` | none |
| hullprint | `scripts/build_data.py:176` `crossSection` | none |
| [SCMCP](../../consumers/scmcp.md) | no field read; whole-object diffs will show the new keys once | none |
| [MCsim](../../consumers/mcsim.md), [Bindscape](../../consumers/bindscape.md), [snares](../../consumers/snares.md) | none of these fields | none |
| sc-gamedata | `changes.rs:285`, `notes.rs:240` list the `thrusters` category | none |

The golden comparison in `tests/live.rs` (`registered_domains_match_golden_on_live`) needs its
snapshot refreshed with each phase.

## Game data and consumer-side model

Published as recorded: every field above. Not published, because no record states it:

- a detection range, or any constant from signal to metres;
- the rule that sums item signatures into a ship signature, and whether armour multiplies the sum;
- whether a power band's `modifier` scales signature;
- where `globalCSFactor` enters and how three axes become one cross-section for an aspect;
- which signature a spike adds to; IR at a given load from `irFromHeat` (temperature is simulated).

Questions that need an in-game reading:

1. Range at first contact against HUD signature, for one radar at two focus levels, per signature.
2. HUD EM with a cooler or shield at low power against full power (band scaling).
3. HUD IR and EM of a ship against the item sum, on two armours (does armour scale the sum).
4. HUD signature of an Eclipse or Sabre against its item sum × armour (what `baseSignature` does).
5. HUD EM of a Gladius at rest and under thrust (are the 3,600 thruster EM always on; spikes).
6. HUD CS nose-on, side-on and from above against `crossSection` x / y / z and `globalCSFactor`.
7. A ship radar's contact range on a ground vehicle against a ship of equal signature (the group
   addition).

## LIVE vs PTU

| Count | LIVE 4.10.201.48085 | PTU 5.0.202.46035 | PTU 5.0.204.35660 |
|---|---|---|---|
| `vehicleradarsystemsharedparams`, `radarsystemglobalparams` | reference | identical | identical |
| Ship radars; `sensitivityModifiers` distribution | 79; as above | same | same |
| Thrusters with EM | 10 | 10 | 10 |
| Multi-state items whose states differ in EM / IR | 0 of 106 | 0 of 106 | 0 of 106 |
| `irFromHeat` enabled under `ships/` | 325 | 325 | 325 |
| Signature emitters | 20 | 20 | 20 |
| Vehicles: manual / SDF cross-section | 1053 / 51 | 1058 / 50 | 1065 / 50 |
| Vehicles with `baseSignatureParams` | 90 | 90 | 90 |

Published datasets: 1104 vehicles LIVE, 1110 PTU 5.0.203.55743 (1053 and 1060 with
`crossSection`); the EM gap is on 67 vehicles in both; 40 ground vehicles LIVE, 39 PTU. The
no-cross-section list differs by one vehicle, the Greycat MDC. PTU 5.0.202 also flips
`EntityTemperature.useParentRoomOccupant` on 1,486 items
([ordnance-sensors](../../datacore/ordnance-sensors.md#live-vs-ptu)), which touches item
temperature, not these fields.

## Tests

In `crates/sc-gamedata/src/domains/`, beside the existing fixtures, unless noted:

1. **Ecouter** (`components.rs`, beside `radar_signature_detection_gets_a_twin_keyed_by_signature`
   at 1570): a trimmed `RADR_GRNP_S01_Ecouter` with a contact-groups record gives
   `detail.sensitivityModifiers` = `[{contactGroups: ["GroundVehicle"], sensitivityAddition: -0.55}]`,
   `irFromHeat` 333 / 6, `signatureDecay.em` 0.15; a group id with no entry keeps the id and warns.
2. **Rules block**: a trimmed shared-params record gives `rules.radar.focusAngles` of 8,
   `detectionLevels.ir.contactSensitivityFactors[0]` 1.01 and `[7]` 2, `rs` `[0]` 2,
   `contactLifeTime {min 5, max 15}`; `rules.signature.crossSection.maxDistance` 10000. Without
   the record: no `rules.radar`, a warning, the domain still builds.
3. **Gladius** (`ships.rs`, fixture `gladius()` at 2073): `loadout.thrusters` keeps `main` and
   `retro` and gains `items` with roles; `crossSectionType` `manual`; an SDF fixture gives `sdf`
   and no `crossSection`; an Eclipse-shaped fixture gives `baseSignature {ir, em, cs}`.
4. **Per-state**: an item whose `Travelling` EM differs from `Online` gets `states[1].signature`;
   one whose states agree gets none.
5. **Reconciliation guard** (`tests/live.rs`, LIVE and PTU separately): for every vehicle with
   `byStateEstimate`, `Online.em` and `Online.ir` equal the sum of `em` / `ir` × `count` over the
   loadout lists plus `loadout.thrusters.items`, within 0.5 (the bound
   allows for float summing only). A failure names the vehicle and the gap, so a new emitting
   category cannot go unlisted. Today the guard without thruster items fails on exactly 67.
6. **Shared record guard** (`tests/live.rs`): every published radar's `sharedParams` is the
   vehicle record; `sensitivityModifiers` has only the contact-group type.
7. `pipeline::tests::every_domain_stamps_its_schema_after_build` stays at `@1` for both.

## Phases

Gap numbers are the Lab spec's.

| Phase | Work | Closes |
|---|---|---|
| 1 | `rules.radar`, `rules.signature`, `radars[].detail.sensitivityModifiers`; drop the two dead reads. Tests 1, 2, 6 | Lab gaps 1, 2, 3; [ordnance-sensors](../../datacore/ordnance-sensors.md#dataset-gaps) gap 11. Removes the Lab's raw-record interim path |
| 2 | game-ships `loadout.thrusters.items`, `radarContact`, `crossSectionType`, `baseSignature`, the assumption text. Tests 3, 5 | Lab gap 4; gap 8 as far as a label can (the value does not exist) |
| 3 | `irFromHeat`, `signatureDecay`, `signatureEmitters`, conditional `states[].signature`. Test 4 | Lab gaps 5, 6, 7; ordnance-sensors gaps 12, 13 |
| 4 | Truth notes from the diff: [game-ship-components](../../datasets/game-ship-components.md), [game-ships](../../datasets/game-ships.md), [ordnance-sensors](../../datacore/ordnance-sensors.md) (base signatures on 90 vehicles, lifetimes as pairs, gaps marked Built), changelog. `publish-dry` for sizes (game-ships is 22.1 MB and game-ship-components 6.9 MB unpublished today), then one revision per channel | |

The extractor cannot close Lab gap 9 (the range law) or supply the cross-section value gap 8
is about. Gaps 5 and 6 close as data only: what a state does in play, and the temperature an
item runs at, stay with the consumer's model.

## Related asks, not in this spec

- `RadarOptionParams` per game mode (`allowDeltaSignature` false on all 24) beside
  `rules.gameModes` in game-ships.
- The FPS, AP-turret and multitool shared-params records, and handheld radars (31).
- The StarOrg Lab ordnance baker still reads raw missile, countermeasure, rack and controller
  records (`scripts/build_ordnance.py:95-180`). Every field it reads is in
  [game-ordnance](../../datasets/game-ordnance.md) at `@1` (checked by key for missiles and
  countermeasure ammo; racks, launchers and controllers per the dataset note). That is a
  consumer-side switch, already in the [backlog](../next/backlog.md) for MCsim.
- The decoy decision rule and `piercing`: [ordnance-sensors open questions](../../datacore/ordnance-sensors.md#open-questions).
- Weapons in or out of a ship's EM total: the Lab ordnance page sums six slots, the dataset total
  sums everything with a state. A consumer choice.

## Open questions

- `rules` in game-ship-components (as specced) or a small dataset of its own, given game-ships,
  game-ordnance and game-ship-components would each carry some radar-system globals?
- `loadout.thrusters.items` for every thruster (about 4 rows a ship) or only the EM-carrying
  ones (10 records, 67 ships)?
- Publish `baseSignature` with no stated meaning, or hold it until reading 4 is taken?
- `signatureEmitters` on the game-ship-components `weapons[]` rows, or in
  [game-weapons](../../datasets/game-weapons.md) per fire action as gap 13 worded it?
- Should the three gravity generators with `irFromHeat` become a category, or stay unlisted?
- Who takes the seven in-game readings, and on which channel?
- Republish as soon as phase 1 is in, or wait for phase 2 so the Lab re-fetches once?

## Related

- [ordnance-sensors](../../datacore/ordnance-sensors.md): the records, and gaps 11 to 13
- [item-resource-network](../../datacore/item-resource-network.md): states, power ranges, temperature
- [game-ship-components](../../datasets/game-ship-components.md), [game-ships](../../datasets/game-ships.md), [game-ordnance](../../datasets/game-ordnance.md): the datasets this extends
- [flight-model-blocks](flight-model-blocks.md): the `game-ships@2` change this stays clear of
- [cross-dataset-derivations D5](cross-dataset-derivations.md#d5-per-ship-totals-from-loadout--components): `byStateEstimate`
- [dump-reuse](dump-reuse.md#b-_schema-per-dataset): the bump rule
- [backlog](../next/backlog.md): where this is queued
