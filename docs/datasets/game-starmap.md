---
title: game-starmap (game-starmap.json)
tags: [docs, datasets]
updated: 2026-12-23
---

# game-starmap (game-starmap.json)

Every `StarMapObject` record (star systems, stars, planets, moons, stations, outposts, points of interest, asteroids), with its parent chain, type, jurisdiction, amenities, [quantum-travel geometry](../datacore/quantum-flight.md#how-the-pieces-chain) and, where the solar-system object containers place it, a position in metres. On LIVE 4.10.201.48085 it holds 2132 locations (958 visible, 1174 flagged `hiddenInStarmap`). The extract is 1,372,107 bytes minified (`jq -c . | wc -c`); with `description` stripped as publish does, 1,160,902 bytes (`build.json` LIVE r8).

## Source

- DataCore records, selected by the filters in `crates/sc-gamedata/src/domains/starmap.rs:560`:
  - `StarMapObject` under `**/starmap/**` and `**/starmapobject/**` (one per location).
  - `StarMapObjectTypes.types[]` (`_RecordId_` → `name`) for `type` (`build_type_names`, starmap.rs:277).
  - `StarMapAmenityTypes.amenityTypes[]` for `amenities` (`build_amenity_names`, starmap.rs:282).
  - `QuantumDriveGlobalParams` under `**/globalquantumdriveparams/**` for `minimumQuantumStartEstimate` (`quantum_start_estimates`, starmap.rs:369).
  - `Jurisdiction` records under `**/lawsystem/jurisdictions/**`, so `jurisdiction` names match [game-law](game-law.md).
  - `SSolarSystem` records under `**/ssolarsystem/**` (Stanton, Pyro, Nyx) for `systems[]` (`parse_solar_systems`, starmap.rs).
  - `EntityClassDefinition.MonitoredZone` and `MonitorZoneJammer` for [zone reach](../datacore/quantum-flight.md#monitored-zones-are-not-quantum-devices) (`entity_radius`, starmap.rs:201). The module comment (starmap.rs:15) says the `**/entities/monitoredzone` filter never selects anything, so `monitoredRadius` is always the 50,000 km default (`DEFAULT_MONITORED_KM`, starmap.rs:196).
- Archive files: `**/ObjectContainers/PU/system/*/*system.socpak` and the containers they reference (`Domain::files`, starmap.rs:575), read by `crates/sc-gamedata/src/domains/socpak.rs` (`Containers::extract` :676, `load_placements` :823, `load_zones` :868, `load_spins` :890). DataCore places nothing in space; positions, rotation and zone radii come only from these containers, joined to the record by id.
- Code: `parse_location` (starmap.rs:294), `build_locations` (starmap.rs:398), `Domain::parse` (starmap.rs:584).
- Derives from no other dataset. `build_locations` is shared with [game-mining-spawns](game-mining-spawns.md), which calls it without containers.

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_schema`, `_assumptions[1]` (the `minimumQuantumStartEstimate` note, `QUANTUM_START_ASSUMPTIONS`), `locations[]`, `systems[]` (left out when no `SSolarSystem` record is extracted), `byType{}`, `summary{}`. `_schema: "game-starmap@1"` since tags 4.10.201.48085 / 5.0.202.35026.

`summary` gains `contained` (locations with a `containerParent`; 997 on LIVE 5.0.205.33738) after `turning`.

`summary` (LIVE): `locations` 2132, `visible` 958, `hidden` 1174, `positioned` 459, `turning` 548, `rotating` 27, `armistice` 26, `monitored` 101, `jammed` 1, `typeNamesResolved` 21.

`byType`: count of **visible** locations per `type`, largest first (Outpost 459, Asteroid 187, Manmade 83, Asteroid_ValidQT 70, PointOfInterest 68, Manmade_VisibleOnInteraction 42, Moon 19, Planet 14, LandingZone 4, Anomaly 4, Star 3, NavPoint 3, QuantumTracePoint 1, YouAreHere 1).

### `locations[]`

| Field | Type | Meaning | Units/range | Source |
|---|---|---|---|---|
| `name` | string | Display name, or the record short name when the name is a placeholder | 2132/2132 | `name` via string table, else record short name |
| `recordName` | string | `StarMapObject.<short>` | 2132 | record |
| `id` | string | Record GUID; join key to the object containers | 2132 | `_RecordId_` |
| `displayName` | string? | Localised name when it is real | 1980 | `name` |
| `description` | string? | Localised description (stripped on publish) | 1901 | `description` |
| `nameKey`, `descriptionKey` | string? | String-table keys | 2072 / 1939 | `name` / `description` refs |
| `nameStatus` | string? | `placeholder`, `unresolved` or `empty`; absent when the name is real | empty 69, unresolved 66, placeholder 17 | `loc_refs` (localization.rs:357) |
| `parent` | string? | `recordName` of the containing object | 2038 | `parent` (`file://` path) |
| `type` | string | Object type name; the raw UUID when the lookup misses | 2132 | `type` → `StarMapObjectTypes` |
| `affiliation` | string? | Short name of the referenced record (lower case: `citizensforpyro`, `headhunters`, `outcasts`, `privatesecurity`, `xenothreat`) | 53 | `affiliation`; meaning not established beyond the reference |
| `jurisdiction` | string? | Short name of the `Jurisdiction` record, same as [game-law](game-law.md) `jurisdictions[].name` | 101; 13 distinct | `jurisdiction` |
| `size` | number | Read as is; the Rust source does not say what it measures | 0.1 to 696,000,000 | `size`. On planets and moons it is the body radius in metres as authored for the star map: it equals the radius the game measures altitude from ([game-bodies](game-bodies.md) `radius`, from the body's planet file) on 21 of 32 bodies and is within 833 m on 8 Stanton bodies; LIVE Nyx I–III read 1,000,000 against 578,600 (placeholders). On other object types its meaning is not established. [snares](../consumers/snares.md) reads it as a planet/moon radius (see Consumers) |
| `isScannable` | bool | Copied | 2132 | `isScannable` |
| `hiddenInStarmap` | true? | Present only when `hideInStarmap` is true | 1174 | `hideInStarmap` |
| `amenities` | string[]? | Amenity names | 281; 22 distinct (e.g. Vehicle Services 348, Commodity Trading - Freight Elevator 225, Hangar L 204) | `amenities[]` → `StarMapAmenityTypes` |
| `quantum` | object? | Quantum-travel geometry, metres from the centre (struct doc, starmap.rs:91) | 1638 | `quantumTravelData` |
| `quantum.obstructionRadius` | number? | A route passing closer is blocked (starmap.rs:44) | m | same |
| `quantum.arrivalRadius` | number? | Drop-out distance from the centre (starmap.rs:47) | m | same |
| `quantum.adoptionRadius` | number? | Within it, the object's children become targets (starmap.rs:50) | m | same |
| `quantum.arrivalPointDetectionOffset` | number? | Meaning not established | m (per struct doc) | same |
| `quantum.subPointRadiusMultiplier` | number? | Meaning not established | unitless; 1.5 on 1634, else 1.512, 7.5 or 25 | same |
| `rotationHours` | number? | Hours per turn, planets and moons only | 27; float32 noise (`3.1099999`) | container `planetRotationSpeed` (socpak.rs `BodySpin`) |
| `rotationAxis` | {x,y,z}? | The axis the body turns about, as written in the body's own container; not turned into the system frame. Present with `rotationHours` when the container writes three numbers | LIVE 5.0.205.33738: 28 of 28 rotating bodies, every one `0,0,1` | container `planetAxis` (`read_spin`, socpak.rs) |
| `gridRadius` | number? | Radius of the body's rotating zone | m; 27 | container `gridRadius` |
| `local` | {x,y,z}? | Offset from the body centre for places inside the body's grid radius | m, rounded to mm; 548 | container position minus parent position |
| `turnsWith` | string? | With `local`: `recordName` of that body | 548 | container parent |
| `containerParent` | string? | `recordName` of the nearest star map location whose object container holds this one's. Absent when the system container holds the place directly, or no container places it. Not limited by distance, unlike `turnsWith` | LIVE 5.0.205.33738: 997; equal to `parent` on 881, different on 116 | `PlacedContainer.parent_record` (socpak.rs), the enclosing `<Child>` with a `starMapRecord` |
| `position` | {x,y,z}? | Absolute position, system frame, star at origin | m, rounded to mm; 459 | container position. Left out for places inside their body's obstruction radius |
| `armisticeRadius` | number? | Armistice zone radius | m; 26 | container zones |
| `monitoredRadius` | number? | Monitored zone reach | always 50,000,000 m (default, see Source); 101 | container has a MonitoredZone |
| `jammerRadius` | number? | Comms-jammer reach | m; 1 | container jammer, else `MonitorZoneJammer` entity, else 40 km default |
| `path` | string[]? | Names from the root down to the parent | 2038 | walk of `parent` |
| `system` | string? | First entry of `path` | Stanton 960, Pyro 584, Nyx 494, none 94 | walk of `parent` |
| `minimumQuantumStartEstimate` | number? | **Estimate.** Planets and moons: `size` + `minimumAltitudeForQuantum`, metres from the centre at which a quantum jump may start; terrain and atmosphere not counted (`_assumptions`) | m; 33 (14 Planet, 19 Moon), e.g. Aberdeen 276,000 | `size` + `QuantumDriveGlobalParams.minimumAltitudeForQuantum` (starmap.rs:369) |
| `skipCollisionCheckIfInArrivalRadius` | true? | Present only when the record's flag is true. Inference: the route collision test is skipped when the ship is already inside the object's arrival radius | absent on LIVE (the field does not exist there); PTU 5.0.202.46035: 24, all under `starmap/pu/mission_item/` (quantum, distress, patrol, refuel, bounty and rendezvous beacons) | `skipCollisionCheckIfInArrivalRadius` |
| `overrideShowInRouteOnly` | string? | The record's enum value, present only when it is not `NoOverride`. Meaning beyond the name not established | absent on LIVE (all 2132 are `NoOverride`); PTU: `True` on 293, 200 of them under `starmap/pu/system/pyro/pyro1/lagrange/pyro1_l3/` plus `pyro1_l3` itself | `overrideShowInRouteOnly` |

### `systems[]`

One entry per `SSolarSystem` record, sorted by name. The same 3 on LIVE and PTU, with the same values.

| Field | Type | Meaning | LIVE values | Source path |
|---|---|---|---|---|
| `name` | string | The record's `Name` (not localized) | Nyx, Pyro, Stanton | `SSolarSystem.Name` |
| `recordName`, `id` | string | `SSolarSystem.<short>`, GUID | 3 | record |
| `starMapRecord` | string? | `recordName` of the system's root star map object | `StarMapObject.NyxSolarSystem`, `.PyroSolarSystem`, `.StantonSolarSystem` | `SolarSystemRecord` (`file://` path) |
| `defaultLocation` | string? | `recordName` of the star map object the record names as the default location | Nyx `StarMapObject.Nyx_Levski`, Pyro `StarMapObject.RR_P2_L4`, Stanton `StarMapObject.Stanton2_Orison` | `DefaultLocation` (`file://` path) |
| `galacticPosition` | {x,y,z}? | The system's position in the galaxy; the unit is not stated in the record | Stanton 49.53472, −2.63396, 16.47529; Pyro 40.12613, 8.414866, −17.2174; Nyx 20, 8.414866, −17.2174 | `galacticPosition` |

A reference whose target was not extracted falls back to the referenced file's name. The two tint colours (`organicFallbackBedrockTint`, `organicFallbackSoilTint`) and `landingZoneInventory` are not read.

Example (trimmed, real):

```json
{"name":"Port Tressler","recordName":"StarMapObject.RR_MIC_LEO","id":"233238ee-adeb-4405-8045-49fa07370f37",
 "displayName":"Port Tressler","nameKey":"Stanton4_Transfer","descriptionKey":"Stanton4_Transfer_Desc",
 "parent":"StarMapObject.Stanton4","type":"Manmade","size":1200,"isScannable":true,
 "amenities":["Hangar L","Landing Pad M","Vehicle Services","Docking","Clinic"],
 "quantum":{"obstructionRadius":8000,"arrivalRadius":24000,"adoptionRadius":25000,"arrivalPointDetectionOffset":10000,"subPointRadiusMultiplier":1.5},
 "local":{"x":-561471.046,"y":-545853.017,"z":808831.763},"turnsWith":"StarMapObject.Stanton4",
 "position":{"x":22461523781.439,"y":37185199111.813,"z":808831.763},
 "armisticeRadius":12000,"monitoredRadius":50000000,"path":["Stanton","microTech"],"system":"Stanton"}
```

## Derived, estimated and curated values

- `monitoredRadius` is a constant default (50,000 km), not read per zone: the entity record is never in scope (starmap.rs:15). `jammerRadius` falls back to a 40 km default (`DEFAULT_JAMMER_KM`, starmap.rs:198) when neither the container nor the entity gives one.
- `local`/`turnsWith` versus `position` is a rule of the domain, not a record field: a place is "turning" when its distance from the parent container is under the parent's `gridRadius`, and it loses `position` when that distance is under the parent's `obstructionRadius` (starmap.rs:435-483).
- `containerParent` is read, not derived: it is the enclosing container's `starMapRecord`, the same link `turnsWith` uses, without the grid-radius test. So `turnsWith`, where present, always equals it (568 of 568 on LIVE 5.0.205.33738), and 429 places have it without `turnsWith`. It is a second hierarchy beside `parent` (the record's own field). Where they differ on LIVE 5.0.205.33738 (116: 51 Asteroid, 27 Manmade_VisibleOnInteraction, 13 Asteroid_ValidQT, 12 Outpost, 7 Manmade, 6 JumpPoint):
  - Lagrange stations: `RR_HUR_L1` has `parent` `StantonStar` and `containerParent` `Stanton1_L1`; `RR_CRU_L1` → `Stanton2_L1`, `RR_HUR_L5` → `Stanton1_L5`. Its position is the Lagrange point's plus the offset in that container (HUR L1: −3,998,772.25, −262,923.20, −484,614.27 m).
  - Gateways: the nesting runs the other way from `parent`. `RR_JP_StantonPyro` has `parent` `StantonStar` and `containerParent` `JumpPoint_Stanton_Pyro`; the jump point has `parent` `RR_JP_StantonPyro` and `containerParent` `StantonStar`. The same on all seven gateway stations of Stanton, Pyro and Nyx.
  - Low-orbit stations are unchanged: `RR_HUR_LEO` → `Stanton1`, `RR_CRU_LEO` → `Stanton2`, as `parent` and `turnsWith` already say.
  - That quantum routes follow this hierarchy (a far jump to a Lagrange station stops at the Lagrange point first) is [snares](../consumers/snares.md)' in-game observation of 2026-12-23, not something the records state.
  - Only two container levels are read (the system document, with plain containers folded in, and each located child's own document), so a place nested deeper has no entry at all rather than a wrong one.
- `path` and `system` come from walking `parent` with a cycle guard (starmap.rs:506).
- `byType` counts visible locations only.
- No curated sources. The one estimate is `minimumQuantumStartEstimate`, explained in `_assumptions`. `systems[]` and the two route flags are copied as is.

## Redaction

`description` is [removed everywhere in the file](README.md#redaction) and listed in `_redacted: ["description"]` (`PROSE_FIELDS`, localization.rs:445). `descriptionKey` stays. The published string table keeps only name-shaped keys (see [game-strings-english](game-strings-english.md)); only 374 of the 2072 starmap `nameKey`s survive it (most are bare record codes like `Stanton2b`), so the dataset's own `name`/`displayName` is the published name.

## Consumers

- **snares** `scripts/build-data.mjs`: reads `locations[]` (`:33`), refuses a file with no `position` (`:52`), and uses `type`/`name` (`kindOf`, `:40`), `system`, `parent`, `position`, `quantum.arrivalRadius`/`obstructionRadius`/`adoptionRadius` (`:77`), `size` as a planet/moon radius (`:80`), `hiddenInStarmap` (`:82`), `amenities` (`Refinery`, `Hospital`, `Hangar XL`, `Commodity Trading - Loading Dock`, `:84-88`), `armisticeRadius`, `monitoredRadius`, `jammerRadius`, `local`/`turnsWith` (`:61`), `rotationHours`, `gridRadius` (`:95`), and `_build`/`_extracted` (`:209`, `:230`). `containerParent` and `rotationAxis` were added at its request (2026-12-23); the pinned commit does not read them yet.
- **[SCMCP](../consumers/scmcp.md)** `src/versions.ts:42`: diffs `locations` between builds, keyed by `recordName` (`keyOf`, `:340`).
- **[starorg-codex](../consumers/starorg-codex.md)** (branch `dev`) `crates/starorg-mcp/src/prebuilt.rs:234`: needs `locations`, `byType`, `summary`; accepts `description` stripped; takes dumps only from 2026-11-26 on (positions for plain containers at system level, sc-gamedata `350e7053b`).
- Contracts that must not break ([consumer-datasets](../plans/specs/consumer-datasets.md)): keep `_build` (snares reads `starmap._build`); `_build` equals the tag and, once added, `_schema` starts with `game-starmap` ([sc-telemetry](../consumers/sc-telemetry.md) hub reader rules).

## Derivable data

Fields the records carry that the domain does not read (counts over the 2132 `StarMapObject` records in `~/git/sc-gamedata/extracted-data/libs/foundry/records/starmap`):

- `respawnLocationType`: `None` 1780, `Hospital` 266, `Other` 82, and one each of `Prison`, `PrisonExit`, `CriminalLocation`, `CriminalHospital`. Gives a "where can I respawn" list joined with `amenities`.
- `navIcon` (`Default` 1361, `Outpost` 624, `Station` 105, `Moon` 19, `Planet` 14, `LandingZone` 6, `Star` 3): a second classification snares could use instead of its name regexes in `kindOf`.
- `blockTravel` (true on 7), `hideInWorld` (true on 1052), `onlyShowWhenParentSelected`, `hideWhenInAdoptionRadius`: visibility and travel flags beside `hiddenInStarmap`.
- `locationParams.exposeForPlayerCreatedMissions` (true on 347).
- `locationHierarchyTag` (a `Tag` reference on 599 records, e.g. `Tag.65ae3316-…` on 54): resolvable through the tag database to group places the way missions select them.
- `radarProperties` (an object on 106), `asteroidRings` (2 records with one ring), `overrideRotationSpeed` (true on 15, with `overrideRotationSpeedValue`), `callout1-3` (real text on 6).

Values computable by combining datasets:

- Effective jurisdiction for every place by walking `parent` until a location with `jurisdiction` is found (only 101 carry one). Estimate: the records do not state that a jurisdiction is inherited down the hierarchy. Consumer: starorg-codex, SCMCP.
- Jurisdiction → crimes/fines/prohibited goods by joining `jurisdiction` to [game-law](game-law.md) `jurisdictions[].name` (all 13 names match).
- Distances between positioned locations (exact for the 459 with `position`); surface places only through their body (`turnsWith`), since `local` turns with it. Consumer: snares route weights.
- Missions offered per place: [game-missions](game-missions.md) records carry `locationMissionAvailable` (unread there, see that note), which points at starmap records (Stanton star 537, Hurston 361, microTech 338, Crusader 265, ArcCorp 209).
- Refinery locations joined with [game-refining](game-refining.md) via the `Refinery` amenity (31 places).

Parse gaps:

- 94 locations have no `parent`, so no `path`/`system` (36 Outpost, 32 Manmade, 5 PointOfInterest, 5 Asteroid, 4 SolarSystem, 3 Anomaly, 3 Star, and templates such as `StarMapObject.ASD_TEMPLATE`).
- Of the 958 visible locations, 271 have neither `position` nor `local` (88 Outpost, 68 PointOfInterest, 40 Manmade, 31 Asteroid…): no container placed them.
- Nyx I, II and III have `size` 1,000,000, no `quantum`, no `rotationHours`; meaning not established (they may be unfinished records).
- `rotationHours` carries float32 noise (`3.1099999`, `5.0300002`); positions are rounded to the millimetre but rotation is not.
- `monitoredRadius` is a default for every monitored zone (see Derived values).
- `type` falls back to the raw UUID when `StarMapObjectTypes` misses; `typeNamesResolved` is 21, and `CardinalPoint`, `SolarSystem`, `Outpost_InvalidQT` appear only on hidden locations.

Related specs: [dump-enhancements](../plans/specs/dump-enhancements.md) (items 1, 2, 4b), [dump-reuse](../plans/specs/dump-reuse.md), [tool-data-sync](../plans/specs/tool-data-sync.md).

## Related

- [game-bodies](game-bodies.md): exact body radius; shares `build_locations`
- [game-mining-spawns](game-mining-spawns.md): calls `build_locations` for mining places
- [game-law](game-law.md): `jurisdiction` names join `jurisdictions[]`
- [game-quantum](game-quantum.md): `minimumAltitudeForQuantum` behind the start estimate
- [game-missions](game-missions.md): `offeredAt` joins locations by record
- [game-search-index](game-search-index.md): place rows built from `locations`
- [quantum-flight](../datacore/quantum-flight.md#jump-points-on-the-star-map): jump points and solar systems
- [live-vs-ptu](../datacore/live-vs-ptu.md): PTU `StarMapObject` route fields
- [cross-dataset-derivations D6](../plans/specs/cross-dataset-derivations.md#d6-trip-quantum-and-fit-estimates-all-estimate): `minimumQuantumStartEstimate`
- [changelog 2026-11-14](../changelog.md#2026-11-14): positions and zones from object containers
