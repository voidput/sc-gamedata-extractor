---
title: The data pack
tags: [docs, datasets]
updated: 2026-12-28
---

# The data pack

The data pack is what one published game build looks like: the parsed `game-*.json` datasets, patch notes against the previous build, and a `build.json` manifest, committed and tagged with the build string in the public dumps repo (`voidput/sc-gamedata-dumps`). The game data is CIG's. The pack adds nothing to it. Every value is read from the [extracted records](../datacore/README.md) or computed from them, and computed values say so (see [Conventions](#conventions)). The Rust crate `crates/sc-gamedata` is the only producer. Each dataset has its own note in this folder, linked [at the end](#dataset-notes).

Figures below are for tag `4.10.201.48085` (LIVE) unless a line says otherwise. Published tags so far: `1.0.191.28374`, `4.10.197.2878`, `4.10.200.58746`, `4.10.201.48085`, `5.0.202.35026` (PTU) and `5.0.202.46035` (PTU). A republish adds a `<build>-r<n>` tag [per revision](../plans/specs/dump-reuse.md#f-revisions-instead-of-silent-tag-moves-2026-11-25) (`revision_tag`, publish.rs:381); `4.10.201.48085` is at revision 8 and `5.0.202.46035` at revision 4.

## What a published tag contains

Written by `publish::stage` (`crates/sc-gamedata/src/publish.rs:775`):

- **`data/game-*.json`**: 38 datasets, redacted ([Redaction](#redaction)), written compact, one file per dataset. Together they come to 47,202,312 bytes at `4.10.201.48085` revision 8 (50,740,492 at `5.0.202.46035` revision 4).
- **`notes/<build>.md` and `notes/<build>.json`**: patch notes against the previous published build on the same release line (same first version number; `notes_for`, publish.rs:551). The `.md` lists new and removed ships, weapons, armour and so on by display name. The `.json` has the same sections with record names. When there is no earlier build on that line, no notes are written.
- **`build.json`** (`build_manifest`, publish.rs:338): `build`, `channel` (from the extract's `_build.json` marker, or `--channel`, else `LIVE` with a warning), `patch`, `branch` and `revision` (1 on the first publish of a build, one more on each republish). For `4.10.201.48085`: `LIVE`, `4.10.0`, `sc-alpha-4.10.0`, revision 8.
- **`first-seen.json`** (`first_seen::build_index`, written by `stage` in publish.rs): at the repo root, the first published build of every blueprint and contract `id`. It describes the tag history, not one build, so it is not in `build.json` `files[]` and a reader takes it from `main` (`https://raw.githubusercontent.com/voidput/sc-gamedata-dumps/main/first-seen.json`), not from a build tag. Every publish rebuilds it whole from the build tags plus the build being published, so publish order does not matter. `builds[]` is in version order with `build`, `version` (first two numbers of `patch`, else of the build), `channel` and `patch` (both `null` for tags from before `build.json`). `kinds.<kind>` (`blueprints`, `contracts`) has `dataset`, `builds` (the builds that dataset was published for), `baseline` (the oldest of them) and `entries`: `id` to `[firstSeen, firstLive, lastSeen?]`, all indexes into `builds[]`. `firstLive` is `null` when no `LIVE` build holds the id. `lastSeen` is there only for an id the newest build lacks. An entry whose `firstSeen` equals `baseline` was already in the oldest published build: only "at or before" is known. Limits: a first sighting is the first *published* one (contracts were not published between `4.10.201.48085` and `5.0.203.55743`), a re-keyed record shows as a new id, and records the extractor started to read later look new in that build. `sc-gamedata first-seen [file]` prints it from the local checkout.
  - `extractor.commit`, plus `files[]` with `name`, `sha256`, `bytes` and `schema` for every dataset ([since tags 4.10.201.48085 / 5.0.202.35026](../plans/specs/dump-reuse.md#a-buildjson-as-the-per-tag-manifest); sc-gamedata main commit `b9e3700d0`).
- **Template files** from `scripts/dump-repo-template/`: `.github/workflows/fanout.yml` is rewritten on every publish. `README.md` and `NOTICE` are copied only when they are missing.

### Fan-out

`fanout.yml` runs when a GitHub release is published or edited, or when it is started by hand with a tag. It reads `channel` from `build.json`. Older tags have no `build.json`, so for them it falls back to the release title, then to the prerelease flag. Only `LIVE` and `PTU` builds are dispatched. For those it sends a `repository_dispatch` `gamedata-published` with `{tag, build, channel}` to `voidput/starorg-lab` and `voidput/scsticks` (`voidput/snares` until 2026-12-06, when it moved into StarOrg Lab), and each tool's `data-sync.yml` bakes the datasets at that tag. The GitHub release step itself (`release_title`, `release_flags`, `release_notes`, publish.rs:324, :407, :418) marks `PTU`, `EPTU` and `TECH-PREVIEW` as prereleases and only `LIVE` as latest. The [launcher post-exit hook](../plans/specs/tool-data-sync.md#build-trigger-launcher-post-exit-hook) (`scripts/release-on-exit.sh`) publishes any installed build the dumps repo has no tag for. See [tool-data-sync](../plans/specs/tool-data-sync.md).

## Common header fields

Every dataset is a JSON object. A few underscore keys come first, followed by its named collections. Collections are arrays of records, and `by*` keys are indexes over those same records, so they do not add records. Most files also have a `summary` object of counts.

| Key | Type | In | Meaning |
|---|---|---|---|
| `_source` | string | all 38 | Where the data came from. Game-file datasets say `"Star Citizen game files via StarBreaker"` ([game-strings-english](game-strings-english.md) adds the `global.ini` path). The three derived datasets name their inputs instead. |
| `_extracted` | ISO-8601 string | all 38 | When the parse wrote the file. |
| `_build` | string | all 38 | The game build. It equals the tag; [sc-telemetry](../consumers/sc-telemetry.md) and [snares](../consumers/snares.md) check this. |
| `_schema` | string `"<dataset>@1"` | all 38 | Comes right after `_build` ([since tags 4.10.201.48085 / 5.0.202.35026](../plans/specs/dump-reuse.md#b-_schema-per-dataset)). The part before `@` is the file stem, and the number is bumped only on a breaking change ([consumer-datasets](../plans/specs/consumer-datasets.md)). |
| `_redacted` | string[] or string | published files that strip something | The prose fields publish removed, or for game-strings-english a note that the table keeps name keys only. Not present in the parse output. |
| `_assumptions` | string[] | [game-atmosphere](game-atmosphere.md) (4), [game-bodies](game-bodies.md) (12), [game-commodities](game-commodities.md) (4), [game-console](game-console.md) (8), [game-contracts](game-contracts.md) (7), [game-item-obtain](game-item-obtain.md) (6), [game-mining-spawns](game-mining-spawns.md) (6), [game-missions](game-missions.md) (2), [game-npc-loadouts](game-npc-loadouts.md) (1), [game-ordnance](game-ordnance.md) (3), [game-paints](game-paints.md) (4), [game-search-index](game-search-index.md) (1), [game-ship-components](game-ship-components.md) (2), [game-ships](game-ships.md) (5), [game-starmap](game-starmap.md) (1), [game-wikelo-trades](game-wikelo-trades.md) (2) | Plain-language statements of what the derived numbers in that file assume, because the records do not state it. |

## Redaction

Publish runs `redact_dump` (`localization::redaction`, `crates/sc-gamedata/src/localization.rs:372`):

- `PROSE_FIELDS` are [removed wherever they appear in a file](../plans/specs/dump-enhancements.md#2-strip-prose-at-publish). These are `description` in [game-commodities](game-commodities.md), [game-manufacturers](game-manufacturers.md), [game-missions](game-missions.md), [game-ships](game-ships.md) and [game-starmap](game-starmap.md), and `description`, `rawDescription` and `refinedDescription` in game-refining. Each record keeps its `descriptionKey`, so the text stays [one string-table lookup away](../plans/specs/dump-reuse.md#e-reader-feedback-from-starorg-codex-2026-11-25).
- game-missions: a `title` longer than 120 UTF-16 units counts as briefing text and goes. A `name` that copied it becomes the record's short name, and `"title over 120 characters"` is added to `_redacted`. That did not happen on `4.10.201.48085`, where `_redacted` is `["description"]`. [starorg-codex](../consumers/starorg-codex.md) refuses a file where it did.
- [game-strings-english](game-strings-english.md): kept only when the key is name-shaped (`Name`, `Title`, `DisplayName`, `ShortName`, `Nickname` as a word), the key is not prose-shaped (`desc`, `tooltip`, `hint`, `subtitle`, `Dlg_`, `PU_`, `DXS`/`DXM`), and the value is non-empty and at most 120 UTF-16 units long. 15,227 of 91,358 strings stay (LIVE revision 8).
- Never redacted, per the [Bindscape contract](../plans/specs/consumer-datasets.md#contracts-to-keep-no-change-never-break): `label`, `labelKey`, `optionTrees`, `optionGroup`, `platform`, `confirmation`, `version` in [game-keybinds](game-keybinds.md) and game-attributes.

## How the datasets relate

Three datasets are **built from other datasets' output files**, not from game records:

| Dataset | Reads |
|---|---|
| [game-item-obtain](game-item-obtain.md) | [game-item-tags](game-item-tags.md), [game-loot](game-loot.md), [game-item-sources](game-item-sources.md) (required); [game-blueprints](game-blueprints.md), [game-wikelo-trades](game-wikelo-trades.md), [game-npc-loadouts](game-npc-loadouts.md) (optional) (`read_inputs`, `item_obtain.rs:603`) |
| [game-search-index](game-search-index.md) | game-item-tags `items[]`, [game-ships](game-ships.md) `vehicles[]`, [game-manufacturers](game-manufacturers.md), [game-commodities](game-commodities.md), [game-starmap](game-starmap.md) (`search_index.rs`, as its `_source` lists) |
| [game-tag-index](game-tag-index.md) | game-item-tags `items[]`, game-loot archetypes and secondary choices (`tag_index.rs`) |

The others read [game records](../datacore/README.md#folders-a-dataset-reads), and some of them **share parse code or records** with another domain within the same extract:

| Dataset | Shares with | What |
|---|---|---|
| game-ships | [game-ship-components](game-ship-components.md), [game-weapons](game-weapons.md), [game-ammo](game-ammo.md), [game-containers](game-containers.md) | Loadout items go through `parse_component`, gun DPS through the weapon helpers and `ammoparams`, cargo grids through `inventorycontainers` |
| game-weapons | game-ammo | `parse_ammo`. Damage always comes from the ammo. |
| game-ship-components | game-containers | Cargo grids through `parse_container` |
| [game-mining-spawns](game-mining-spawns.md) | game-starmap, game-item-sources | `build_locations` and `loot_areas` |
| [game-bodies](game-bodies.md) | game-starmap | `build_locations` (name, system, type, `size`) |
| game-commodities | game-mining-spawns | `minedAs` from `mined_elements` |
| [game-refining](game-refining.md) | game-commodities | The same resource database; `refinables` is the subset with `refinesTo` |
| game-starmap | [game-law](game-law.md) | Both load the `Jurisdiction` records, so the names match |
| [game-ordnance](game-ordnance.md) | game-ships | Vehicles through `is_vehicle_path`, loadout trees through `loadout_entries` (`ordnance.rs`) |
| [game-contracts](game-contracts.md) | game-missions | Factions, scopes and reputation amounts through `faction_of`, `scope_of`, `rep_amount`, so the names match |
| [game-paints](game-paints.md) | game-ships, game-manufacturers | Vehicles and their names through `is_vehicle_path` / `parse_vehicle`; manufacturer codes through `names_by_code` |
| game-ships, game-item-tags | game-manufacturers | `manufacturerCode` / `manufacturerName` through `names_by_code` and `add_manufacturer_names` |
| [game-salvage](game-salvage.md) | game-ships | `vehicles` through `is_vehicle_path` and `carries_salvage_head`, the rule behind `loadout.salvageHeads` |
| [game-cargo](game-cargo.md) | [game-shops](game-shops.md) | `box_sizes` |
| [game-attributes](game-attributes.md) | [game-keybinds](game-keybinds.md) | `read_profile_file` (both are profile XML, not DataCore) |
| every localised domain | [game-strings-english](game-strings-english.md) | The same `global.ini` table, read from the archive rather than from the published file |

## Conventions

- **Key casing.** Output keys are camelCase (`recordName`, `densityGramsPerCc`). Game identifiers inside values keep the game's spelling (`AEGS_Gladius`, `Char_Armor_Torso`, `EntityClassDefinition.AEGS_Gladius`). One exception: `game-ships.vehicles[].capabilities` uses sc-telemetry's `derive_caps` key names, so `cargo_scu` sits next to `cargoKnown`. Both stay as they are by contract.
- **Loc keys and names.** Where a record names something through the string table, the dataset carries `name`/`displayName` (the resolved English text), plus [`nameKey` and `descriptionKey`](../plans/specs/dump-enhancements.md#1-localisation-key-refs-on-every-named-record). These are the table keys without the `@`, spelled as the table spells them (`loc_key`, `localization.rs`). Keys let a reader show the player's own language from their own `global.ini` and refill redacted prose ([dump-reuse](../plans/specs/dump-reuse.md#e-reader-feedback-from-starorg-codex-2026-11-25) decision 2). [game-keybinds](game-keybinds.md) and [game-attributes](game-attributes.md) use `label`/`labelKey` instead.
- **`nameStatus`** is present only when the name is not real (`NameStatus`, `localization.rs:260`). It is `placeholder` when the reference resolves but to a placeholder marker, `unresolved` when it is an `@` key the table lacks, and `empty` when it is unset, `@LOC_EMPTY`, `@LOC_UNINITIALIZED` or blank. This is the crate's own classification, not a game field. Where a domain drops placeholder rows instead ([game-manufacturers](game-manufacturers.md)), it is never set.
- **`Estimate` suffix.** A field whose value rests on an assumption the records do not state ends in `Estimate`: `shareEstimate` ([game-commodities](game-commodities.md) [quality steps](../plans/specs/dump-enhancements.md#6-quality-steps-and-share-estimates)), and `scoreEstimate` and `perRollEstimate` ([game-item-obtain](game-item-obtain.md)). The assumption is spelled out in `_assumptions`. [game-npc-loadouts](game-npc-loadouts.md) `items[].chance` is also an estimate but keeps the name `chance` by contract ([dump-reuse](../plans/specs/dump-reuse.md#e-reader-feedback-from-starorg-codex-2026-11-25) E.4), and its `_assumptions` says so.
- **`placeSource`** tells where a [human place name](../plans/specs/dump-enhancements.md#4a-area-place-classification) came from. `data` means a record says it, `heuristic` means it was built from a record or preset name, and `curated` means it comes from a hand-written rule in the crate. It is used in [game-mining-spawns](game-mining-spawns.md) (`belts[]`, `spots[]`) and [game-item-sources](game-item-sources.md) (`areas[]`). Treat anything but `data` as a guess.
- **Computed, not copied.** Totals, DPS, SCU from dimensions and similar values are computed from record fields. Each note lists them under "Derived, estimated and curated values".
- **Templates.** Records the game marks as templates are either kept with `isTemplate: true` ([game-ships](game-ships.md), [game-ship-components](game-ship-components.md), [game-fire](game-fire.md), [game-fps-weapons](game-fps-weapons.md)) or dropped ([game-armor](game-armor.md)). Each note says which.

## Consumers

Who reads which file, from the consumer repos (read-only grep, file:line evidence in each note). `●` marks a named reader of the file's fields or top-level keys, `g` marks generic access only ([MCsim](../consumers/mcsim.md) `scripts/build_ttk.py:98-125` searches the whole text of five files for gun ids), and `in-crate` marks a reader inside sc-gamedata. [SCMCP](../consumers/scmcp.md)'s `src/localdata.ts` lists and searches every `game-*.json` in its data dir, so every file is generically reachable there. `g` is shown only where a note calls it out. starorg-codex is the app in `~/git/starorg-codex`; its [dump reader](../plans/specs/dump-reuse.md) was built on `feat/dataset-reuse`, is merged into `dev` and shipped in v1.7.0 (`e7252b5` is in v1.7.0 and v1.8.0, checked 2026-11-30). One note per consumer repo: [consumers](../consumers/README.md). That reader (`crates/starorg-mcp/src/prebuilt.rs`) takes a file only when its required top-level keys are present.

| Dataset | snares | MCsim | [Bindscape](../consumers/bindscape.md) | sc-telemetry | SCMCP | starorg-codex | in-crate |
|---|---|---|---|---|---|---|---|
| [game-ammo](game-ammo.md) | | | | | ● | ● | |
| [game-armor](game-armor.md) | | | | | | ● | |
| [game-atmosphere](game-atmosphere.md) | | | | | | | |
| [game-attributes](game-attributes.md) | | | ● | | | | |
| [game-blueprints](game-blueprints.md) | | g | | | ● | ● | item-obtain |
| [game-bodies](game-bodies.md) | | | | | | | |
| [game-cargo](game-cargo.md) | | | | | g | ● | |
| [game-commodities](game-commodities.md) | | | | | g | ● | query, search-index |
| [game-console](game-console.md) | | | | | | | |
| [game-consumables](game-consumables.md) | | | | | | ● | |
| [game-containers](game-containers.md) | | | | | ● | ● | |
| [game-contracts](game-contracts.md) | | | | | | | |
| [game-fire](game-fire.md) | | ● | | | | | |
| [game-fps-weapons](game-fps-weapons.md) | | | | | ● | ● | |
| [game-item-obtain](game-item-obtain.md) | | | | | | | |
| [game-item-sources](game-item-sources.md) | | g | | | ● | ● | item-obtain |
| [game-item-tags](game-item-tags.md) | | | | | ● | ● | item-obtain, search-index, tag-index |
| [game-keybinds](game-keybinds.md) | | | ● | ● | | | |
| [game-law](game-law.md) | | | | | | ● | |
| [game-loot](game-loot.md) | | g | | | ● | ● | item-obtain, tag-index |
| [game-manufacturers](game-manufacturers.md) | | | | | ● | ● | search-index |
| [game-mining](game-mining.md) | | | | | ● | ● | |
| [game-mining-spawns](game-mining-spawns.md) | | | | | ● | ● | query |
| [game-missions](game-missions.md) | | g | | | ● | ● | |
| [game-npc-loadouts](game-npc-loadouts.md) | | | | | | ● | item-obtain |
| [game-ordnance](game-ordnance.md) | | | | | | | |
| [game-paints](game-paints.md) | | | | | | | |
| [game-quantum](game-quantum.md) | ● | | | | | ● | |
| [game-refining](game-refining.md) | | | | | g | ● | |
| [game-reputation](game-reputation.md) | | | | | ● | ● | |
| [game-salvage](game-salvage.md) | | | | ● (`vehicles`) | | ● | |
| [game-search-index](game-search-index.md) | | | | | ● | never from a dump | mcp |
| [game-ship-components](game-ship-components.md) | ● | ● | | | ● | ● | ships (code) |
| [game-ships](game-ships.md) | ● | ● | | ● | ● | ● | search-index |
| [game-shops](game-shops.md) | | | | | g | ● | |
| [game-starmap](game-starmap.md) | ● | | | | ● | ● | search-index |
| [game-strings-english](game-strings-english.md) | | | | | ● | never from a dump | diff |
| [game-tag-index](game-tag-index.md) | | | | | | never taken | |
| [game-weapons](game-weapons.md) | | ● | | | | ● | |
| [game-wikelo-trades](game-wikelo-trades.md) | | g | | | ● | ● | item-obtain |

Contracts that hold for every file ([consumer-datasets](../plans/specs/consumer-datasets.md), sc-telemetry's hub reader): `_build` equals the tag, and the tag matches `^\d+(\.\d+){2,3}$`. The `_schema` stem equals the file stem, and `build.json` `files[]` sizes and hashes match the published bytes. Per-file contracts are in each note's Consumers section.

## Dataset notes

Sizes are published bytes at `5.0.205.51942` revision 4 (published 2026-12-28), from that revision's `build.json` (which includes the `_schema` key); written by `scripts/docs_published_sizes.py`, not by hand.

| Note | Bytes | Hook |
|---|---:|---|
| [game-ammo](game-ammo.md) | 154,337 | 249 `AmmoParams` projectiles: where weapon damage actually lives |
| [game-armor](game-armor.md) | 2,324,583 | 2,497 armour and 1,874 clothing pieces, with resistance multipliers and storage |
| [game-atmosphere](game-atmosphere.md) | 95,417 | 13 gas rules, 16 gases, 30 compositions, 67 atmosphere states, 45 room classes, 139 connector sets, player environment thresholds |
| [game-attributes](game-attributes.md) | 72,133 | 345 default Options-screen values and the cvars they drive |
| [game-blueprints](game-blueprints.md) | 4,823,115 | 1,634 crafting blueprints, recipe cost trees and the missions that award them |
| [game-bodies](game-bodies.md) | 101,518 | 32 planets and moons: radius, gravity, atmosphere state and gas mix, derived pressure and density curve |
| [game-cargo](game-cargo.md) | 52,442 | 82 NPC and mission cargo manifests, plus freight elevator timings |
| [game-commodities](game-commodities.md) | 551,733 | 207 resource types, 135 cargo items and the quality-roll curves |
| [game-console](game-console.md) | 2,021,505 | 7,015 console variables and 441 commands from the game executable, 21 quality-preset groups (not published yet) |
| [game-consumables](game-consumables.md) | 118,104 | 231 medpens, pills, food and drink, with effects scaled to volume |
| [game-containers](game-containers.md) | 215,733 | 596 inventory containers with interior dimensions and computed SCU |
| [game-contracts](game-contracts.md) | 6,253,672 | 3,001 contract generator contracts: cooldown and respawn timers, prerequisites, rewards, subcontract ids |
| [game-fire](game-fire.md) | 720,320 | Global fire rules and 526 ship items that can ignite, explode or overheat |
| [game-fps-weapons](game-fps-weapons.md) | 115,333 | Thin catalogue of 520 personal weapons (492 ranged, 28 melee) |
| [game-item-obtain](game-item-obtain.md) | 2,753,192 | Derived: where each of 6,196 items comes from, with estimated odds |
| [game-item-sources](game-item-sources.md) | 3,039,370 | 167 loot-area presets: what spawns where, by weight, plus contract awards |
| [game-item-tags](game-item-tags.md) | 6,198,915 | 13,123 items with resolved tags: the join between items and tag-driven loot |
| [game-keybinds](game-keybinds.md) | 391,101 | 50 action maps, 1,104 actions and their default inputs per device |
| [game-law](game-law.md) | 23,933 | 43 crimes and 13 jurisdictions with fines and prohibited goods |
| [game-loot](game-loot.md) | 404,367 | 220 loot tables and 267 archetypes (v1 and v3), in the game's own shape |
| [game-manufacturers](game-manufacturers.md) | 32,823 | 131 in-fiction companies and a code → name map |
| [game-mining](game-mining.md) | 23,846 | Rock-breaking physics for 46 elements and 27 mining-module modifiers |
| [game-mining-spawns](game-mining-spawns.md) | 1,088,294 | Where ores spawn, walked from provider presets down to rock compositions |
| [game-missions](game-missions.md) | 2,043,834 | 2,584 contract-manager entries: giver, type, payout, buy-in |
| [game-npc-loadouts](game-npc-loadouts.md) | 3,435,723 | What 2,312 NPC types wear and wield, with estimated chances |
| [game-ordnance](game-ordnance.md) | 643,920 | 64 missiles, 3 bombs, 2 mines, 173 racks, 18 controllers, countermeasures, and the racks each vehicle fits |
| [game-paints](game-paints.md) | 2,020,760 | 1,042 ship paints and the vehicles each fits, by the paint port's tag rule |
| [game-quantum](game-quantum.md) | 837 | Global quantum-travel rules (start altitude, party range, spline constants) |
| [game-refining](game-refining.md) | 13,837 | 9 refining methods and 30 raw-to-refined pairs; yields are server-side |
| [game-reputation](game-reputation.md) | 196,977 | 380 reputation ranks in 239 groups, with thresholds and drift |
| [game-salvage](game-salvage.md) | 7,575 | Global structural salvage and repair-beam constants, and the 34 vehicles with a stock salvage head |
| [game-search-index](game-search-index.md) | 1,490,111 | Derived: compact fuzzy-find rows for 13,123 items and 1,104 ships |
| [game-ship-components](game-ship-components.md) | 4,488,476 | 3,623 ship components in 22 categories with shared headline stats |
| [game-ships](game-ships.md) | 11,940,310 | 1,104 vehicles: identity, hull, flight, stock loadout, totals and capabilities |
| [game-shops](game-shops.md) | 3,973 | Global shop rules: sell-back percents, kiosk thresholds, box fees; prices are server-side |
| [game-starmap](game-starmap.md) | 1,221,067 | 2,132 star-map objects with parents, jurisdiction, amenities and positions |
| [game-strings-english](game-strings-english.md) | 900,811 | The English string table, cut to name keys on publish |
| [game-tag-index](game-tag-index.md) | 1,035,486 | Derived: 1,680 tag paths → the items carrying them and the loot archetypes selecting them (r8) |
| [game-weapons](game-weapons.md) | 1,169,281 | Ship and FPS weapons joined to their ammo: DPS, alpha, range, sustain |
| [game-wikelo-trades](game-wikelo-trades.md) | 98,317 | 90 Wikelo barter trades on LIVE (95 PTU), template and contract, with what they pay |

Related specs: [consumer-datasets](../plans/specs/consumer-datasets.md) (per-tool contracts and requested changes), [dump-enhancements](../plans/specs/dump-enhancements.md) (planned additions), [dump-reuse](../plans/specs/dump-reuse.md) (the starorg-codex dump reader), [tool-data-sync](../plans/specs/tool-data-sync.md) (fan-out and baking), [rust-pipeline](../plans/specs/rust-pipeline.md) (the Rust producer).
