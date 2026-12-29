---
title: Changelog
tags: [docs]
updated: 2026-12-28
---

# Changelog

What changed in the extractor and the published data, by day. Built from `git log` on `main`;
merges and "published sizes" doc commits are left out. Per-field detail lives in each
[dataset note](datasets/README.md); plan progress in the [specs](plans/README.md).

## 2026-12-28

- **Cargo grid data ([spec](plans/specs/cargo-grid-data.md) phase 1).** Asked for by the
  [starorg-codex](consumers/starorg-codex.md) MCP `cargo` tool and the StarOrg Lab cargo viewer, which baked
  these from raw records. [game-containers](datasets/game-containers.md): `cells` (1.25 m cells, when every
  side is whole), `minPermittedItemSize` / `maxPermittedItemSize` (as listed: not a tested limit),
  `isExternalContainer`, `gridPosOffset`, and the closed containers' own `capacity`.
  [game-ship-components](datasets/game-ship-components.md) `cargoGrids[].detail`: the same, plus
  `noContainer`. [game-ships](datasets/game-ships.md): each `loadout.cargoGrids[]` entry carries
  `container`, `dimensions`, `cells`, `scu`, the two item sizes, `isExternalContainer` and `noContainer`;
  `vehicles[].cargoHandling` (`requiresDocking` true on the five Hull C records, batch amounts, `entrySize`);
  top-level `landingPadSizes[]` (the six `LandingPadSize` records). On LIVE 5.0.205.51942 all 885 ship grid
  entries with a container are whole cells, so `totals.cargoScu` is exact on all 439 gridded vehicles.
  Reverse links no longer read a grid's `container` name as an item (it gave the Taurus tail grid a false
  `stockOn`). `boundingBox` axis order is documented as not uniform (z is the long axis on 33 vehicles).
  Additive: all three stay `@1`. game-ships +344 kB (2.9 %), game-containers +49 kB (29 %),
  game-ship-components +20 kB (0.5 %), minified. Published in LIVE 5.0.205.51942 revision 4
  (2026-12-28); not published for PTU.
- **[game-ships](datasets/game-ships.md): `flight.speedWall`.** Per vehicle, how far the boosted speed
  limits sit above `scmSpeed`: `headroomForward` / `headroomBackward` (m/s) and `ratioForward` /
  `ratioBackward`, arithmetic on three record fields. Gladius: SCM 226, boosted forward 520 = +294 (×2.301),
  backward 268 = +42 (×1.186). On all 1035 vehicles with `flight` (LIVE 5.0.205.51942); backward headroom is
  negative on 67. Acceleration, time to the limit and the fall back to SCM are not in the records and are
  not derived. Additive: stays `@1`. +173 kB (0.75 %). Published in LIVE 5.0.205.51942 revision 3 and PTU 5.0.205.26720 revision 2 (2026-12-28).
- **[game-ships](datasets/game-ships.md): `flightControllers[].model`, the rest of the flight controller
  record.** Per controller (275, joined by `vehicles[].flight.controller`): the two limiter types,
  `bootWaitTime` / `spoolUpTime`, `speedProfile` (its rate set and limiters), `accelerationData` (scales,
  limiters, the two thrust power curves), `jerkProfile`, and `boostLegacy`, the `afterburner` block that
  `flight.boost` does not read (Gladius: `angVelocityMultiplier` 1.2 / 1.2 / 1.2 against 1.15 / 1 / 1.15 in
  `flight.boost`). Copied as recorded; which set the game uses is still the open question of
  [flight-model-blocks](plans/specs/flight-model-blocks.md), which this does not settle or replace.
  `vehicles[]` is unchanged. Every controller now has an entry (was 268 of 275). Additive: stays `@1`.
  +975 kB (4.2 %; 4.98 % with `speedWall`). Published in LIVE 5.0.205.51942 revision 3 and PTU 5.0.205.26720 revision 2 (2026-12-28).
- **Dumps repo: releases are made by a workflow.** `make publish` no longer runs `gh release create` /
  `edit` / `upload`. Its script starts the dumps repo's new `release.yml` (`gh workflow run`, with the
  title, notes and flags the publish computed), and that job creates or rewrites the release as
  `github-actions[bot]`, uploads the tag's `build.json` and starts `fanout`. A release another login
  created is deleted (tag kept) and created again by the job; every existing release was put through it
  on 2026-12-28. The workflow run itself is still started by the publisher's login.
- **Dumps repo: commits and tags are by a bot.** `sc-gamedata publish` now writes every commit and
  annotated tag in [sc-gamedata-dumps](https://github.com/voidput/sc-gamedata-dumps) as
  `sc-gamedata-bot <bot@starorg.tools>` (override: `SC_DUMPS_AUTHOR_NAME`, `SC_DUMPS_AUTHOR_EMAIL`), unsigned,
  whatever git identity and signing config the machine running it has. The published history (43 commits,
  47 tags) was rewritten to the same identity on 2026-12-28: trees, dates and messages are unchanged, every
  commit and tag sha is new, and the tag signatures are gone. A reader that cached a sha must resolve the
  tag again. The push itself and the GitHub release still come from the publisher's GitHub login. First
  publishes under it: LIVE 5.0.205.51942 revision 3 and PTU 5.0.205.26720 revision 2.

## 2026-12-23

- **[game-starmap](datasets/game-starmap.md): `containerParent` and `rotationAxis`.** Each placed location now
  names the star map location whose object container holds it (997 on LIVE 5.0.205.33738; different from
  `parent` on 116). HUR-L1 Green Glade Station has `parent` StantonStar and `containerParent` `Stanton1_L1`;
  a gateway station sits inside its jump point, the reverse of `parent`. Planets and moons gain
  `rotationAxis`, the container's `planetAxis` as written (`0,0,1` on all 28). `summary.contained` counts
  the first. Asked for by [snares](consumers/snares.md), whose in-game route plots stop at the container
  parent. Additive: stays `@1`. Published in LIVE 5.0.205.51942 revision 2 (2026-12-23).

## 2026-12-21

- **[game-ships](datasets/game-ships.md): insurance and hull repair per vehicle.** `insurance` copies the claim
  wait, mandatory wait and expedite fee. `repair` gives the summed hull part health, the part count and
  `canistersEstimate`: RMC canisters a repair tool needs for the whole hull (an estimate, see `_assumptions`;
  not checked in game). **[game-salvage](datasets/game-salvage.md)** gains `tools[]` (Cambio SRT, multitool,
  ship salvage heads with their Repair and Salvage numbers), `canisters[]` and `repairServices[]`. Vehicles
  that repair ships landed on them (Idris, Liberator, Polaris, Carrack and others, 86 records) get `services`,
  and every vehicle `repair.shipServiceEstimate`: RMC units that service spends on the whole hull
  (`hullHealth / 2250`; the unit is not stated in the records). No aUEC repair price: the records read hold none.
  For rearm maths, **[game-ammo](datasets/game-ammo.md)** rounds gain `resource` and `conversionMicroScu` (a decoy or
  noise round is 503 micro-SCU, 1,988 per SCU) and **[game-ordnance](datasets/game-ordnance.md)** missiles, bombs and
  mines `volumeMicroScu`. Additive: all four stay `@1`. Published in LIVE 5.0.205.51942 revision 2 (2026-12-23).

## 2026-12-20

- **New published file `first-seen.json`:** the first published build of every blueprint and contract id,
  at the root of the dumps repo (read it from `main`). Each id has `[firstSeen, firstLive, lastSeen?]` as
  indexes into a version-ordered `builds[]` with the short game version and channel. Every publish
  rebuilds it from all build tags. `sc-gamedata first-seen [file]` prints it from the local checkout. See
  [what a published tag contains](datasets/README.md#what-a-published-tag-contains). Published in LIVE 5.0.205.51942 revision 3 and PTU 5.0.205.26720 revision 2 (2026-12-28).

## 2026-12-19

- **[game-bodies](datasets/game-bodies.md): terrain lists, creatures and the surface map layout.** Each body
  now names the ecosystems (landform tiles) its planet file lists, and Nyx I its geology sets, soils (with
  `beach` / `stagnantWater`) and creature rows. New top-level `biomeTags` (what each `biomeMask` bit means,
  inferred from the rows) and `surfaceMaps` (row 0 north, column 0 longitude 0; measured on Nyx I against
  its surface locations). `terrainMaterial`, `heightScale` and `heightOffset` say where a body's global
  textures are and how its elevation map reads. Additive: `game-bodies@1` stays. Published in LIVE 5.0.205.51942 revision 3 and PTU 5.0.205.26720 revision 2 (2026-12-28).

## 2026-12-10

- **Publish no longer dispatches to snares.** snares moved into StarOrg Lab on 2026-12-06 and dropped its
  `data-sync.yml`, so every publish logged a failed dispatch. The default tool list and the dumps
  `fanout.yml` template now name `voidput/starorg-lab` and `voidput/scsticks` only.
- **[game-ships](datasets/game-ships.md): a rack mounted empty now carries its own default ordnance.** A
  missile or bomb rack the vehicle mounts with no nested loadout is filled from its ports'
  `defaultItem`, as the game spawns it. The Aegis Eclipse gains its 3× Argos IX torpedoes (it had
  none), and the Anvil Gladiator its 4× Stalker V. Bombs show up only on the `_BMBRCK_*_TEST` records.

## 2026-12-06

- **New dataset [game-console](datasets/game-console.md):** the console variables and commands the game registers,
  read out of `Bin64/StarCitizen.exe` (7,015 variables and 441 commands on LIVE, 7,344 and 447 on
  PTU 5.0.203.55743): type, default, flags with the names the executable prints for them, and
  help text. With the 21 `CVarGroups` quality presets and the 31 `Engine/Config` files from the
  archive, and the options that drive each variable. The executable is read through
  `ArchiveFiles::beside`; a new dependency, `iced-x86`, decodes it. Not published yet.
- **[Console reference](datasets/console/README.md):** every variable and command by category (the name's prefix,
  carried in the dataset as `prefix`), 18 generated notes. `make docs-console` rewrites them.
- **New dataset [game-contracts](datasets/game-contracts.md):** every contract of the `ContractGenerator` records (3,001 on
  LIVE, 2,190 subcontracts) with the availability values in effect and the layer each came from
  (once only, personal and abandon cooldowns, re-accept flags), respawn and instance numbers,
  title and description keys, standing range and prerequisites, results (items, blueprint pools,
  reputation, completion tags, badges) and `subContracts[]` ids in record order, which is what
  Game.log's `<debugName>_<n>` and `contractDefinitionId` point at.
- Republished LIVE 4.10.201.48085 as revision 9 and PTU 5.0.203.55743 as revision 3 (39 files
  each): game-contracts, game-blueprints `missions[]`, the wider `contractAwards[]`, and the
  dumps repo README now lists every dataset.

## 2026-12-05

- **Publish:** `build.json` `dirty` now looks only at what the dumps are built from (`crates`,
  `Cargo.toml`, `Cargo.lock`, `scripts/dump-repo-template`), so a docs or Makefile edit no
  longer gets a tag refused. `make publish` and `make republish` stop on uncommitted extractor
  changes unless `ALLOW_DIRTY=1`.
- Republished PTU 5.0.203.55743 as revision 2 from a clean extractor (same data).
- **[game-blueprints](datasets/game-blueprints.md):** `missions[]`, the mission → reward pools index (794 contracts on
  LIVE), and `summary.missions`. Published 2026-12-06.
- **Fanout:** a publish now tells `voidput/starorg-lab` instead of `voidput/MCsim` (both the
  dumps repo's `fanout.yml` and the local `gh workflow run`): the fire, TTK and ordnance pages
  and their `data-sync.yml` moved there, MCsim keeps the turret sim. The consumer notes still
  say MCsim.

## 2026-12-04

- **[game-item-sources](datasets/game-item-sources.md):** `contractAwards[]` reads plain `ContractResult_Item` results and
  `introContracts` (113 → 414 rows on LIVE: merc and Council scrip, the ASD hard drive, Battaglia
  gear), success results only, with `title`, `titleKey`, `descriptionKey`, `intro` and
  `notForRelease`.
- **[game-item-obtain](datasets/game-item-obtain.md):** award rows carry `title` and `intro`; rows of `notForRelease`
  contracts are left out (17 items lose their only award row).
- Published PTU 5.0.203.55743 with both changes, from uncommitted extractor changes, so its
  `build.json` said `dirty` and readers refused it (republished clean the next day). LIVE r8
  still has the 113-row awards until its next publish.
- `scripts/docs_published_sizes.py` (`make docs-sizes`) writes the published bytes in the
  [dataset index](datasets/README.md#dataset-notes) from the newest LIVE tag's `build.json`;
  `make publish` and `make republish` run it for LIVE.

## 2026-11-30

- **[game-ships](datasets/game-ships.md):** [hull health from the vehicle XML](datacore/damage-health.md#hull-and-vehicle-level-settings) `<Part damageMax>` (`hull.health`,
  `vitalHealthMin`, top-level `hullDefinitions`); gun stations per weapon and `loadout.seats[]`
  (`f453fcefc`).
- **[game-bodies](datasets/game-bodies.md), [game-mining-spawns](datasets/game-mining-spawns.md):** a body with no harvestable provider gets its resources
  from its planet file; PTU 5.0 adds Nyx I (`source: "planetFile"`, 19 entries).
- **[game-wikelo-trades](datasets/game-wikelo-trades.md):** [collector contracts with their own hand-ins become trades](plans/specs/dump-enhancements.md#progress-2026-11-30-10-and-5-extended-f453fcefc-published-live-r8-ptu-r4)
  (`summary.fromContracts`); title, description, `maxPerPlayer`, `blueprintRewards[]`,
  `notForRelease`; resource hand-ins.
- [Published](datasets/README.md#what-a-published-tag-contains) LIVE 4.10.201.48085-r8 and PTU 5.0.202.46035-r4.

## 2026-11-29

- **[game-bodies](datasets/game-bodies.md)** (new): planets and moons with radius, gravity, atmosphere and gas mix, and a
  derived pressure and density curve (`d66e86f4f`).
- **[game-mining-spawns](datasets/game-mining-spawns.md):** `bodySize` and patch sizes. **[game-ships](datasets/game-ships.md):** raw [atmospheric flight values](datacore/quantum-flight.md#flight-controller-ifcsparams).
- [Star map](datasets/game-starmap.md) `size` documented as the body radius.

## 2026-11-27

DataCore pass, one note per system under [datacore](datacore/README.md):

- **[game-ordnance](datasets/game-ordnance.md)** (new): missiles, bombs, mines, countermeasures, racks and controllers; named
  [radar signature slots](datacore/ordnance-sensors.md#the-eight-signature-slots).
- **[game-atmosphere](datasets/game-atmosphere.md)** (new): the [room-system](datacore/rooms-atmosphere.md) reference.
- [Damage model](datacore/damage-health.md), shield faces, [flight and boost](datacore/quantum-flight.md#ship-flight), explosions, fuel intakes.
- [Misfire chain](datacore/item-resource-network.md#misfires-entitycomponentmisfireparams), heat by state, resource-network constants, component power states.
- [Interdiction](datacore/quantum-flight.md#interdiction-devices), quantum drive and jump tunnel stats; jump rules, solar systems, PTU route flags.
- `scripts/dataset_diff.py` [proves a reparse only added fields](datacore/README.md#how-these-notes-are-made).

## 2026-11-25

- **[Rust switch-over](plans/specs/rust-pipeline.md#steps):** the Rust crate is the only producer (diff, changes, notes, CLI, publish).
- **[Cross-dataset derivations D1–D8](plans/specs/cross-dataset-derivations.md):** reverse links (`stockOn`, `mountedOn`, `firedBy`), missions
  joined to reputation, starmap and law, [game-tag-index](datasets/game-tag-index.md), the resource chain on
  [game-commodities](datasets/game-commodities.md), ship totals per power state, quantum start estimates, manufacturer
  resolution, search index entry kinds.
- **New datasets:** [game-paints](datasets/game-paints.md), [game-npc-loadouts](datasets/game-npc-loadouts.md), [game-item-obtain](datasets/game-item-obtain.md), [game-keybinds](datasets/game-keybinds.md),
  [game-attributes](datasets/game-attributes.md).
- [`_schema` on every dataset](plans/specs/dump-reuse.md#b-_schema-per-dataset); [`build.json` with file hashes](plans/specs/dump-reuse.md#a-buildjson-as-the-per-tag-manifest) and a `<build>-r<n>` [tag per publish](plans/specs/dump-reuse.md#f-revisions-instead-of-silent-tag-moves-2026-11-25).
- Per-channel release, [launcher post-exit hook](plans/specs/tool-data-sync.md#build-trigger-launcher-post-exit-hook), [dumps fan-out](datasets/README.md#fan-out); publish dispatches data-sync to
  the tool repos only when something was published.
- [A reference note for every dataset](datasets/README.md#dataset-notes).

## 2026-11-24

- [Starmap](datasets/game-starmap.md) follows [plain object containers at system level](plans/specs/rust-pipeline.md#state-2026-11-23).

## 2026-11-14

- [Starmap](datasets/game-starmap.md) positions, zones, jammers, rotation period and local offsets from object containers.

## 2026-11-12

- Patch override for release titles.

## 2026-11-01

- [Weapons](datasets/game-weapons.md) baseline, build diffing, buff and nerf changes, deflection and engagement.
- Makefile and channel-aware releases; economy, [armour](datasets/game-armor.md), [loot](datasets/game-loot.md), [law](datasets/game-law.md) and [consumables](datasets/game-consumables.md) datasets;
  republishing a build.
- Rock scan signatures, [quality bands](datasets/game-commodities.md), location hierarchy, [blueprint rewards](datasets/game-blueprints.md); material
  descriptions.

## 2026-09-05

- First extractor: Star Citizen game data into structured JSON.

## Related

- [data pack](datasets/README.md): what a published tag contains, and a note per dataset
- [DataCore record map](datacore/README.md): the per-system notes from the 2026-11-27 pass
- [dump-enhancements](plans/specs/dump-enhancements.md): the 2026-11-30 Wikelo contract trades and planet-file ores
- [cross-dataset-derivations](plans/specs/cross-dataset-derivations.md): D1–D8, 2026-11-25
- [rust-pipeline](plans/specs/rust-pipeline.md): the 2026-11-25 Rust switch-over
- [dump-reuse](plans/specs/dump-reuse.md): `_schema`, `build.json` hashes and revision tags, 2026-11-25
- [tool-data-sync](plans/specs/tool-data-sync.md): per-channel release, post-exit hook and fan-out, 2026-11-25
- [consumer-datasets](plans/specs/consumer-datasets.md): game-fire tanks and hit detonation, ship capabilities, and game-ordnance (2026-11-27)
- [now](plans/now/todo.md): what is in progress after these entries
