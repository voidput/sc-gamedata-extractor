---
title: game-bodies (game-bodies.json)
tags: [docs, datasets]
updated: 2026-11-30
---

# game-bodies (game-bodies.json)

Planets and moons as physical bodies: radius, gravity, rotating-zone radius, atmosphere height, [atmosphere state](../datacore/rooms-atmosphere.md#atmosphere-state) (pressure, temperature, humidity), gas mix and wind. It also carries a **derived** pressure and density curve per body (`atmosphere.model`), which is an estimate: see [Derived, estimated and curated values](#derived-estimated-and-curated-values). On LIVE 4.10.201.48085 it holds 32 bodies (Stanton 16, Pyro 12, Nyx 3, and `ellis3`), all named by the star map, 28 with their state from a DataCore template; the published file is 43,714 bytes (`build.json` LIVE r8).

It answers "how big is this body", "how thick is its air", and "how high before [a quantum drive may engage](../datacore/quantum-flight.md#global-quantum-rules)". It does **not** give a ship's top speed in atmosphere: the drag law is in the executable and has not been read ([Open questions](#open-questions)).

## Source

- Archive files, glob `**/ObjectContainers/PU/system/*/*.socpak`: every container directly in a system folder (45 on LIVE). A `.socpak` is a zip. Two entries are read (`body_of`, `crates/sc-gamedata/src/domains/bodies.rs`):
  - `<body>.ale`: a `CrChF` chunk file (u32 version `0x746`, u32 chunk count, u32 table offset; 16-byte rows of u16 type, u16 version, u32 id, u32 size, u32 offset). Chunk type `0x11` is the planet definition as plain JSON text, 28 to 40 MB per body. Only the fields below are deserialised (`PlanetFile`), so the rest is skipped without being built.
  - `<body>/pivot.entxml`: CryXmlB, the planet entity (`EntityClass="ProceduralEntity"`). Its `EntityComponentAtmosphereContainer` names the atmosphere state and gas mix by DataCore record id; `ProceduralEntity/Weather` and `/Room` carry wind and ranges.
  - A container with no planet chunk (`stantonsystem`, `stantonstar`, `stanton_skybox`, `aaronhalo`, …) is not a body and is skipped silently.
- DataCore records, by filter: `**/roomsystem/atmospherestatetemplates/**` (`AtmosphereStateTemplate`), `**/roomsystem/gascompositiontemplates/**` (`AtmosphericCompositionTemplate`), `**/roomsystem/gasparams/**` (gas names), `**/entities/environment/**` (only `EntityClassDefinition.ProceduralEntity` is kept, for the class defaults), `**/starmap/**` (name, system, type, `size`), `**/globalquantumdriveparams/**` (the pressure ceiling).
- Shares `build_locations` with [game-starmap](game-starmap.md). The join is by name: container `stanton1` ↔ `StarMapObject.Stanton1`. The JSON `GUID` inside the `.ale` and the pivot's `EntityCryGUID` are shared by 20+ bodies and are not identifiers.
- Not read: the legacy `*_planet_only.socpak` containers (2020 copies with a `.pla`; stale) and the Arena Commander planets under `ObjectContainers/EA/`.

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_schema: "game-bodies@1"`, `_assumptions[9]`, `quantumPressureCeiling`, `quantumMinimumAltitude`, `planetResources[]` (builds with a planet resource library: PTU 5.0 on), `bodies[32]`, `summary{6}`.

`quantumPressureCeiling` is `maximumAtmosphericPressureForQuantum` (0.4), repeated from [game-quantum](game-quantum.md) because `model.quantumPressureAltitude` rests on it; left out when the record is missing.

`quantumMinimumAltitude` is `minimumAltitudeForQuantum` (2,000 m) from the same record, also repeated from [game-quantum](game-quantum.md): the other half of the quantum gate. A reader wanting "how high before quantum" takes the higher of it and a body's `model.quantumPressureAltitude` (an estimate, see below); the dataset does not compute that. Left out when the record has no such number.

`summary` keys: `bodies`, `named`, `withRadius`, `withModel`, `stateFromTemplate`, `withResources` (bodies whose planet file has resource rows: its presence says the extractor writes `resources`).

`planetResources[]` is the planet resource library, `Data/Libs/Planets/resources/<name>.resource` (one small JSON file each: `guid`, `name`, `bMinable`, `tintPalettePath`). Rows are `{name, minable, resource, bodies[]}`: `resource` is the library guid a planet file's `planetResourceGUID` names, `bodies` the body keys whose planet file places it. An empty `bodies` means the resource is defined and no planet file read here places it. PTU 5.0.202.46035 has 24: 13 ship ores and 4 plants on `nyx1`; **Aphorite, Beryl, Hadanite, Lindinium, Platinum, Sadaryx and Taranite are on no body.** The folder does not exist on LIVE 4.10.201, so the key is absent there.

### `bodies[]`

Sorted by `key`. Every field but `key`, `container` and `atmosphere` is optional.

| Field | Type | Meaning | Units/range | Source |
|---|---|---|---|---|
| `key` | string | Container file name, lower-cased | `stanton1`, `pyro5a` | archive name |
| `container` | string | Archive path of the container, `/` separated | | archive name |
| `name` | string? | Localized body name | 32 | star map |
| `starmapRecord` | string? | `StarMapObject.<Key>` | 32 | star map |
| `system` | string? | Star map system | `ellis3` ("Green") reads `Stanton` | star map |
| `type` | string? | `Planet` or `Moon` | 14 / 18 | star map |
| `gasGiant` | true? | Present only when true | Crusader, Pyro V | `General.tSphere.bGasGiant` |
| `radius` | number? | The radius the game measures altitude from | m; 213,000 (Euterpe) to 7,812,300 (Pyro V) | `General.tSphere.fPlanetTerrainRadius` |
| `starmapSize` | number? | The star map `size`, for comparison | m; equals `radius` on 21, within 833 m on 8 Stanton bodies, 1,000,000 vs 578,600 on Nyx I–III | star map `size` |
| `gravity` | number? | Negative: towards the centre | −9.81 on planets and all Pyro bodies, −3.5 on Stanton moons, −9.867072 on Nyx II/III; unit not stated (reads as m/s²) | `…physProperties.fGravity` |
| `gravityDecayAltitude` | number? | Altitude where gravity starts to fall off (name) | m; 10,000 on all 32 | `…physProperties.fGravityDecayAltitude` |
| `gridRadius` | number? | Radius of the body's rotating zone | m; 2 × the design radius on most | `…physProperties.fInteriorGridRadius` |
| `rotationHours` | number? | Hours per turn | 2.48 Hurston, 4.12 microTech | `General.fRotationSpeed` |
| `atmosphere` | object | Below | | |
| `weather` | object? | `maxWindSpeed` (0 to 120; Ita 120, Euterpe 100; unit not stated), `temperatureRange`, `humidityRange` | | pivot `Weather.maximumWindSpeed`, `Room.TemperatureRange` / `HumidityRange`, else the class default |

### `bodies[].resources[]`

What the planet file scatters over the surface: `data.General.resourceDistributions[]`, one row per `distributions[]` entry, in file order. Present only on bodies built with the newer planet format (`bV5Planet: "eV5"`). On PTU 5.0.202.46035 that is `nyx1` alone, 19 rows; on LIVE 4.10.201 `nyx1` has one placeholder row naming nothing.

| Field | Type | Meaning | Values (PTU 5.0.202.46035) | Source |
|---|---|---|---|---|
| `name` | string? | The resource's library name | `gold`, `bexalite`, `pouchweed` … | library `name`, by `planetResourceGUID` |
| `minable` | bool? | Library `bMinable` | true on the 13 ores (15 rows), false on the 4 plants | library |
| `resource` | string? | `planetResourceGUID`. Rows sharing it are one resource on different ground (Gold and Bexalite have two rows each) | | planet file |
| `rock` | string? | The row's `entityClass` resolved to its record's short name: the `rock` of [game-mining-spawns](game-mining-spawns.md) `rocks[]`. Absent when the row names no class (the plant rows) | `MineableRock_SurfaceRare_Gold_v5` … 13 distinct, all ship rocks | `entityClass` |
| `ground` | string? | The row's `name`: the ground it is tied to, or a tag set | `granite_01`, `granite_02`, `limestone_02` (type `Geology`); `arid_01`, `semi_arid_01`, `balanced_01` (type `Substate`); `Bush`, `Stagnant Water`, `Fauna Sustaining, Deciduous Tree, Tall Tree`, `Unknown Tag set` (type `TagSet`) | `name` |
| `type` | string? | `eDistType` without its `e` | `Geology` 8, `Substate` 7, `TagSet` 4 | `eDistType` |
| `density` | number? | `fDensity` as written. **Unit not stated** | ores 0.00832 (Savrilium) to 0.145 (Copper); plants 10 or 100 | `fDensity` |
| `portion` | number? | `fSubDistributionPortion`. Meaning not stated | 0.75 on ores, 1 on plants | |
| `sizeRange` | number[2]? | `assetSizeRange` | ores about 10 to 100 (Gold to 50); plants 1 to 10 | |
| `biomeMask` | number? | `biomeMask`, left out when 0 | set on 3 plant rows | |

Not read: `distGUID` (the geology set, soil or tag set the row is tied to, files under `Data/Libs/Planets/geology_sets` and `soil_sets`), `harvestableSetupRecord` (one `HarvestableSetup` record, `MineableRockHarvestableSetup`, on every row: despawn after 600 s, respawn in slot 3,600 s), and `creatureDistributions[]` (4 rows on `nyx1`; their `creatureGUID`s name `Data/Libs/Planets/creatures/*.creature` files).

### `bodies[].atmosphere`

| Field | Type | Meaning | Units/range | Source |
|---|---|---|---|---|
| `height` | number? | Top of the atmosphere above the radius | m; 4,500 (Ita) to 800,000 (Pyro V) | `atmoParams.General.AtmoHeight` (km) × 1000 |
| `pressure` | number? | Atmosphere state pressure | atm; 0.05 (Adir) to 3.0 | state |
| `temperature` | number? | Atmosphere state temperature | K; 140 (Terminus) to 523 (Aberdeen) | state |
| `humidity` | number? | | 0..1 | state |
| `stateSource` | string | `template`: the DataCore record the entity names. `inline`: the entity's own values. `classDefault`: the entity class | 28 / 3 / 1 | pivot `state` |
| `stateRecord` | string? | `AtmosphereStateTemplate.<Name>`, when `template` | 28 | pivot `state.stateTemplate` |
| `compositionRecord` | string? | The gas mix record; the class default (`…EarthAtmosphere`) when the body names none | | pivot `atmosphericComposition.compositionRecord` |
| `composition[]` | object[] | `gas` (gas record short name, as [game-atmosphere](game-atmosphere.md) `gases[]`), `parts`, `share` (parts / sum, 6 places) | 1 to 5 gases | the mix record |
| `model` | object? | **Derived.** Below | 32 | computed |

### `bodies[].atmosphere.model` (derived)

| Field | Type | Meaning | Units/range |
|---|---|---|---|
| `scaleHeight` | number | Altitude over which pressure falls by a factor e | m, 1 place; Daymar 574.7, Hurston 8,786.4 |
| `surfaceDensity` | number? | Density at altitude 0 and the state temperature | kg/m³, 4 places; Hurston 0.9831, microTech 1.4597 |
| `quantumPressureAltitude` | number? | Where modelled pressure falls to `quantumPressureCeiling`; 0 when the body never exceeds it | m; Hurston 7,125, microTech 3,479, Daymar 233, 0 on 7 thin moons |
| `curve[]` | object[] | `altitude` (m above the radius), `pressure` (atm, 6 places), `density` (kg/m³, 4 places) at 0, 500, 1,000, 2,000, 5,000, 10,000, 20,000, 50,000, 100,000 and 200,000 m where below `height`, then at `height` | last row always `pressure` 0.0001 |

### Example (Daymar, trimmed curve)

```json
{"key":"stanton2b","container":"Data/ObjectContainers/PU/system/stanton/stanton2b.socpak","name":"Daymar",
 "starmapRecord":"StarMapObject.Stanton2b","system":"Stanton","type":"Moon","radius":295000,"starmapSize":295167,
 "gravity":-3.5,"gravityDecayAltitude":10000,"gridRadius":590000,"rotationHours":2.48,
 "atmosphere":{"height":5000,"pressure":0.6,"temperature":433,"humidity":0,"stateSource":"template",
  "stateRecord":"AtmosphereStateTemplate.Stanton2b","compositionRecord":"AtmosphericCompositionTemplate.Stanton2b",
  "composition":[{"gas":"Nitrogen","parts":98,"share":0.983936},{"gas":"Methane","parts":1.4,"share":0.014056},
                 {"gas":"Hydrogen","parts":0.2,"share":0.002008}],
  "model":{"scaleHeight":574.7,"surfaceDensity":0.4891,"quantumPressureAltitude":233,
   "curve":[{"altitude":0,"pressure":0.6,"density":0.4891},{"altitude":1000,"pressure":0.105322,"density":0.0859},
            {"altitude":5000,"pressure":0.0001,"density":0.0001}]}},
 "weather":{"maxWindSpeed":15,"temperatureRange":25,"humidityRange":0}}
```

## Derived, estimated and curated values

`_assumptions` has nine entries (`ASSUMPTIONS`, bodies.rs). In short:

1. **Units.** `radius`, `gridRadius`, `gravityDecayAltitude`: metres. `gravity` and `maxWindSpeed`: unit not stated anywhere. `atmosphere.height`: the file's km × 1000, the km from the editor label `Atmo Height (km)` in the executable.
2. **State.** Pressure is standard atmospheres and temperature kelvin (the executable multiplies pressure by 101325 and divides by 287.058 × temperature). That the state is the value at altitude 0 is **inferred**.
3. **`atmosphere.model` is an estimate, not file data.** It applies a law read by disassembling `StarCitizen.exe` (LIVE 4.10.201.48085):
   - `pressure(h) = pressure × exp(−h / scaleHeight)`, `scaleHeight = height / ln(pressure / 0.0001)`: pressure reaches 0.0001 atm at the atmosphere height. The linear-falloff blend weight (`PressureLinearFalloffInterpolation`) is 0 on every body.
   - `density = pressure × 101325 / (287.058 × temperature)`: the dry-air gas constant on every body, whatever its gas mix.
   - Three struct-member mappings behind it are inferred, one agent read it, and **nothing was checked against the running game**. One in-game reading of `Ship_Planet_AtmosphericDensity` at a known altitude would confirm or correct it.
4. **One temperature.** Density uses the single state temperature at every altitude; the game varies temperature by place and time of day.
5. **Altitude datum.** Model altitudes count from `radius`. The game subtracts a further per-body offset (inferred to be the ocean level), not applied here.
6. **`quantumPressureAltitude`** assumes the quantum gate compares against this same pressure (inferred). `minimumAltitudeForQuantum` (2,000 m) applies as well and governs where this is lower (Daymar).
7. **Star map join** by container name. `starmapSize` is authored separately from `radius`.
8. **Float cleaning.** The planet file writes 32-bit floats with 9 digits (`-9.81000042`); they are published as the shortest decimal giving the same float (`-9.81`). [game-starmap](game-starmap.md) `rotationHours` keeps the raw digits (`2.5999999`), so the two files differ in the last digits there.
9. **`resources` and `planetResources`** are the files row for row. Not stated anywhere: the unit of `density`, how `portion` and `biomeMask` apply, what a ground or tag-set name selects. A library resource on no body is defined but placed by no planet file read here, whatever the star map text says; whether the game places it another way is not known.

## Redaction

Nothing. No prose fields.

## Consumers

[game-mining-spawns](game-mining-spawns.md) reads the same planet files through `bodies::planet_resources` and turns each body with rows into a location (`source: "planetFile"`). `bodySize` there is still the star map `size`; `radius` here is the exact one.

## Open questions

- **Top speed in atmosphere is not derivable.** The executable's drag and lift law, how `aeroSurfaces`, `flatPlateMultiplier` and `dragMultiplier` combine, and the x-axis of `atmosphericEfficiencyCurve` are unread. The ship-side constants are the same on all [277 flight controllers](../datacore/quantum-flight.md#flight-controller-ifcsparams) (`liftMultiplier` 7, `dragMultiplier` 5, `scmMaxDragMultiplier` 4, `baseDragCoefficient` 1.2).
- **No per-area speed limit** exists in the DataCore or in the Lorville, Area18 and New Babbage containers (swept 2026-11-29).
- **Hand mineables on Nyx I are not placed by any file read.** The PTU 5.0.202.46035 star map text for Nyx I lists Aphorite, Dolivine and Sadaryx as hand mineables and Beryl as a ship mineable. New rock records `MineableRock_FPS_Sadaryx_v5` and `MineableRock_FPS_Aphorite_v5` exist and nothing references them (no DataCore record, no planet file); `sadaryx`, `aphorite` and `beryl` are in the resource library and on no body; Dolivine has neither a `_v5` rock nor a library file. Either this build does not place them or they are placed by something not read (checked 2026-11-30: the DataCore, the `nyx1` planet file, `Data/Libs/Planets`).
- Which ground an ore favours is not a field. A reader can take the row with the highest `density` per rock; whether `portion` or `biomeMask` should weigh in is not known.
- LIVE Nyx I–III are placeholders (`nyx2` and `nyx3` are byte-identical). PTU 5.0.202 makes Nyx I a real planet (radius 1,000,000, `AtmoHeight` 64) and removes II and III.
- `ellis3` ("Green") is a microTech-derived body with the star map system `Stanton`; whether it is reachable in game is not established.
- `Weather.airDensity` (1.0 everywhere) is a wind-area parameter, not the flight air density, and is not published. `terrainHeightMapParams.MaxTerrainHeight` is 4.0 on all 32 bodies including gas giants (an untouched default) and is not published.
- Gravity falloff: the executable sets the gravity area's outer radius to `radius + atmosphere.height` and an inner ratio of `(gravityDecayAltitude + radius) / (radius + height)`; the shape of the decay between them is unread.

## Related

- [game-starmap](game-starmap.md): shared `build_locations`, star map `size` vs `radius`
- [game-mining-spawns](game-mining-spawns.md): turns planet-file resource rows into locations
- [game-quantum](game-quantum.md): the quantum pressure ceiling and minimum altitude
- [game-atmosphere](game-atmosphere.md): gas records the composition names
- [game-ships](game-ships.md): raw atmospheric flight values that use air density
- [rooms-atmosphere](../datacore/rooms-atmosphere.md#gases-and-compositions): state and gas-mix templates
- [quantum-flight](../datacore/quantum-flight.md#global-quantum-rules): quantum gate constants
- [live-vs-ptu](../datacore/live-vs-ptu.md): PTU widens the atmosphere-state pressure range
- [changelog 2026-11-29](../changelog.md#2026-11-29): added as a new dataset
