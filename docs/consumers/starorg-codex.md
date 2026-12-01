---
title: starorg-codex (voidput/starorg-codex)
tags: [docs, consumers]
updated: 2026-11-30
---

# starorg-codex (voidput/starorg-codex)

starorg-codex is a desktop app (Tauri) with a CLI and an MCP server that extracts game data from the player's own `Data.p4k` and uses it for an item and mining explorer, loot and obtain lookups, and text enhancements written into the player's `global.ini` (patches). It reads the dumps through its **dump reader** (`crates/starorg-mcp/src/prebuilt.rs`), an augment, not a replacement: while Settings -> Game data -> "Download prebuilt game data" is on, for build `B` of channel `C` it takes the release tagged exactly `B` (never a `B-r<n>` revision tag, never another build), checks `build.json` (`build` = `B`, `channel` = `C`, `extractor.dirty` refuses the whole tag, `files[]` sha256 and size), downloads only the datasets listed in `DUMP_USE`, checks each one's keys, redaction and typed shape, refills stripped prose from the local string table, and stamps it `dump:<B>@<revision>`. Anything missing or refused is extracted locally as before. LIVE and PTU are handled per channel. The CLI never downloads. Pinned commit: `e7252b5` (on `dev`, identical to `dev` head `a7aecca` for the reader and query files; contained in releases v1.7.0 and v1.8.0).

## Reads

`needs` are the top-level keys (or paths) a dump must carry; every row is schema 1 (`prebuilt.rs:203-237`). "may strip" is what `_redacted` may name; any other redaction means a local extraction.

| Dataset | Fields / keys it uses | Where |
|---|---|---|
| [game-ammo](../datasets/game-ammo.md) | needs `ammo`, `summary`; the item model takes its field names from this file | `crates/starorg-mcp/src/prebuilt.rs:204`; `crates/starorg-core/src/model/items.rs:3` |
| [game-armor](../datasets/game-armor.md) | needs `armor`, `clothing`, `bySlot`, `summary`; `Char_Armor*` / `Char_Clothing*` items matched by `id` or `recordName` tail | `prebuilt.rs:205`; `crates/starorg-mcp/src/tools.rs:830` |
| [game-blueprints](../datasets/game-blueprints.md) | needs `blueprints`, `rewardPools`, `resourceUse`, `summary`; `blueprints` must read as `BlueprintLike`; `Blueprint` and `BlueprintPool` shapes | `prebuilt.rs:180-182`, `:206`; `crates/starorg-core/src/model/missions.rs:222`, `:260` |
| [game-cargo](../datasets/game-cargo.md) | needs `manifests`, `loading`, `summary` | `prebuilt.rs:207` |
| [game-commodities](../datasets/game-commodities.md) | needs `resources`, `items`, `damage`, `byGroup`, `summary`, may strip `description`, must read as `Commodities`; `resources[]` (`name`, `recordName`, `displayName`, `group`, `densityGramsPerCc`, `refinesTo`, `volatility`, `quality` bands and distributions), `items[]`, `damage[]` | `prebuilt.rs:189-191`, `:208`; `crates/starorg-gamedata/src/query/commodities.rs:30-80`, `query/quality.rs:14-74`; `tools.rs:561` |
| [game-consumables](../datasets/game-consumables.md) | needs `consumables`, `subtypes`, `summary`; `FPS_Consumable`, `Food`, `Drink`, `Bottle` items | `prebuilt.rs:209`; `tools.rs:861` |
| [game-containers](../datasets/game-containers.md) | needs `containers`, `summary` | `prebuilt.rs:210` |
| [game-fps-weapons](../datasets/game-fps-weapons.md) | needs `weapons`, `summary`; `WeaponPersonal` items look here first; refused for tag 4.10.200.58746 | `prebuilt.rs:211`, `:241-260`; `tools.rs:828` |
| [game-item-sources](../datasets/game-item-sources.md) | needs `areas`, `contractAwards`, `summary`; both must read as `LootArea` / `ContractAward` | `prebuilt.rs:172-176`, `:212` |
| [game-item-tags](../datasets/game-item-tags.md) | needs `items`, `summary.withAmmo`, `summary.tags`; `items` must read as `ItemTags` (`ammoItems` on weapon rows) | `prebuilt.rs:177-179`, `:213-215` |
| [game-law](../datasets/game-law.md) | needs `crimes`, `jurisdictions`, `summary` | `prebuilt.rs:216` |
| [game-loot](../datasets/game-loot.md) | needs `tables`, `archetypes`, `secondaryChoices`, `filters`, `specialEvents`, `summary`; must read as `LootData` | `prebuilt.rs:169-171`, `:217` |
| [game-manufacturers](../datasets/game-manufacturers.md) | needs `manufacturers`, `byCode`, `summary`, may strip `description` | `prebuilt.rs:218` |
| [game-mining](../datasets/game-mining.md) | needs `mineableElements`, `miningModules`, `elementSignatures`, `summary`; `ElementIn`: `name`, `recordName` (short name = the spawn data's ore key), `instability`, `resistance`, `optimalWindowMidpoint` / `Randomness` / `Thinness`, `explosionMultiplier`, `clusterFactor` | `prebuilt.rs:219`; `crates/starorg-gamedata/src/query/mining.rs:36-50`; `tools.rs:2116` |
| [game-mining-spawns](../datasets/game-mining-spawns.md) | needs `locations`, `rocks`, `oreSpawns`, `oreLocations`, `summary`; must read as `MiningSpawns`: `rocks[]` and `oreSpawns[]` rows | `prebuilt.rs:186-188`, `:220`; `crates/starorg-gamedata/src/query/mined.rs:15-62`; `tools.rs:554` |
| [game-missions](../datasets/game-missions.md) | needs `missions`, `byGiver`, `summary`, may strip `description`, refused when a long title was stripped; the `mission` tool searches and filters them | `prebuilt.rs:221-222`; `tools.rs:1294` |
| [game-npc-loadouts](../datasets/game-npc-loadouts.md) | needs `actors`, `byLootTable`, `summary`; must read as `NpcLoadouts`; the Loot screen keeps `lootable` actors and merges `wear` | `prebuilt.rs:192-194`, `:223-224`; `crates/starorg-mcp/src/loot.rs:306-352`, `:557` |
| [game-quantum](../datasets/game-quantum.md) | needs `rules`, `summary` | `prebuilt.rs:225` |
| [game-refining](../datasets/game-refining.md) | needs `processes`, `refinables`, `workloadTiers`, `settings`, `summary`, may strip `description`, `rawDescription`, `refinedDescription` | `prebuilt.rs:226`, `:405-416` |
| [game-reputation](../datasets/game-reputation.md) | needs `standings`, `byOrganisation`, `summary` | `prebuilt.rs:227` |
| [game-salvage](../datasets/game-salvage.md) | needs `structural`, `repairBeam`, `summary` | `prebuilt.rs:228` |
| [game-ship-components](../datasets/game-ship-components.md) | needs `armor`, `missiles`, `mounts`, `quantumDrives`, `shields`, `weapons`, `summary`; `Component` model; description lines from `shields` stats (`MaxShieldHealth`, `MaxShieldRegen`, ...) and `quantumDrives` stats (`driveSpeed`, `quantumFuelRequirement`, ...) | `prebuilt.rs:229`; `crates/starorg-core/src/model/items.rs:214`; `crates/starorg-core/src/enhance/items.rs:132-191` |
| [game-ships](../datasets/game-ships.md) | needs `vehicles`, `byManufacturer`, `byRole`, `summary`, may strip `description`; `Ship` model | `prebuilt.rs:230`; `crates/starorg-core/src/model/ships.rs:33` |
| [game-shops](../datasets/game-shops.md) | needs `selling`, `commodities`, `buying`, `summary` | `prebuilt.rs:231` |
| [game-starmap](../datasets/game-starmap.md) | needs `locations`, `byType`, `summary`, may strip `description`; only dumps from 2026-11-26 on | `prebuilt.rs:232-234` |
| [game-weapons](../datasets/game-weapons.md) | needs `shipWeapons`, `fpsWeapons`, `missiles`, `summary`; `WeaponGun`, `Missile`, `MissileLauncher`, `WeaponMining`, `Bomb` items; S1/S2 `WeaponMining` rows `name`, `recordName`, `type`, `size`, `modes[].kind` / `dps` | `prebuilt.rs:235`; `tools.rs:826-863`; `query/mining.rs:59-110` |
| [game-wikelo-trades](../datasets/game-wikelo-trades.md) | needs `trades`, `totalDemand`, `summary`; `trades` must read as `WikeloTradeLike` | `prebuilt.rs:183-185`, `:236`; `tools.rs:532` |

Never taken from a dump: [game-strings-english](../datasets/game-strings-english.md) (published with name keys only) and the derived search index (`prebuilt.rs:200-201`), and [game-tag-index](../datasets/game-tag-index.md) (`prebuilt.rs:1042`).

## Contracts

From [dump-reuse](../plans/specs/dump-reuse.md#e-reader-feedback-from-starorg-codex-2026-11-25) E.3 and the reader itself:

- `build.json` `build` and `channel` match the tag and channel; a PTU build is never reused on LIVE.
- `files[]` `sha256` and `bytes` match the published bytes; `extractor.dirty: true` refuses the whole tag (`prebuilt.rs:15-21`).
- `_schema` stays at major 1 for every `DUMP_USE` row; `_build` equals the tag; unknown fields are ignored.
- `revision` in `build.json` and the immutable `<build>-r<n>` tag per publish: the reader stamps them and re-takes a dataset when the revision changes (`prebuilt.rs:22-39`, [dump-reuse F](../plans/specs/dump-reuse.md#f-revisions-instead-of-silent-tag-moves-2026-11-25)).
- Every `needs` key above stays, and `_redacted` names only the fields in "may strip" (`prebuilt.rs:148-156`).
- Stripped prose keeps its key: `description` stays stripped and `descriptionKey` stays on every record that had a description (decision 2, option b). The app refills it with the same rules a local extraction writes (`prebuilt.rs:405-463`), so the stub rule in `domains::commodities` must stay the same on both sides ([game-commodities](../datasets/game-commodities.md)).
- `game-item-tags` keeps `ammoItems` and `summary.withAmmo`; `game-npc-loadouts` keeps `actors`, `byLootTable`, `summary` and the codex field names, with `chance` as `chance` ([dump-reuse](../plans/specs/dump-reuse.md#c-game-npc-loadouts) C and E.4).
- `game-mining` `recordName` keeps the `MineableElement.<file stem>` form; `game-mining-spawns` `oreLocations` stays a list of names ([game-mining](../datasets/game-mining.md), [game-mining-spawns](../datasets/game-mining-spawns.md)).
- `KNOWN_BAD` refuses `game-ships`, `game-fps-weapons` and `game-item-tags` from tag 4.10.200.58746 for good (`prebuilt.rs:239-260`).

## Its own models and hypotheses

These are the codex's own readings and additions, not record facts.

- **Obtain odds.** A container rolls table, archetype, primary entry and secondary layers by weight; `perRoll` divides by the pool's size, "which assumes an even pick inside the pool (an estimate the data does not state)" ([crates/starorg-gamedata/src/query/obtain.rs:1-16](https://github.com/voidput/starorg-codex/blob/e7252b5/crates/starorg-gamedata/src/query/obtain.rs)).
- **Obtain hints.** A WHERE TO GET block appended to item and commodity descriptions in `global.ini`, cut down from the Sources card: short place names, loot rows per container kind, shop and sell lines (sell prices rounded and dated) ([crates/starorg-mcp/src/hints.rs](https://github.com/voidput/starorg-codex/blob/e7252b5/crates/starorg-mcp/src/hints.rs), [obtain-hints spec](https://github.com/voidput/starorg-codex/blob/e7252b5/docs/plans/specs/obtain-hints.md)).
- **`system_name` and `belt_place`.** A mining location's system is guessed from its key prefix (`Stanton`, `Pyro`, `Nyx`; `Aaronhalo` as Stanton), and belt names are built from keys (`Lagrange_B` to "Lagrange points", `Stanton2c_Belt` to "Yela Belt") ([hints.rs:397-457](https://github.com/voidput/starorg-codex/blob/e7252b5/crates/starorg-mcp/src/hints.rs)). [dump-enhancements](../plans/specs/dump-enhancements.md) plans to replace them with the dump's `system` and `place`.
- **Missing names patch.** Curated real names for item keys the stock `global.ini` lacks, each from a public source (wiki, RSI, UEX) noted per entry; where none is found the app builds a readable name from the key ([crates/starorg-core/patches/missing-names.patch.toml](https://github.com/voidput/starorg-codex/blob/e7252b5/crates/starorg-core/patches/missing-names.patch.toml), [missing-names spec](https://github.com/voidput/starorg-codex/blob/e7252b5/docs/plans/specs/missing-names.md)).
- **Mining laser power.** The first `beam` mode's `dps` of an S1 or S2 `WeaponMining` row is taken as its power (the second beam is read as the extraction beam) ([query/mining.rs:71-81](https://github.com/voidput/starorg-codex/blob/e7252b5/crates/starorg-gamedata/src/query/mining.rs)).
- **Quantum drive units.** Description lines label `driveSpeed` ÷ 1e6 as Mm/s and `quantumFuelRequirement` as "per Gm"; the records state neither unit ([enhance/items.rs:173-180](https://github.com/voidput/starorg-codex/blob/e7252b5/crates/starorg-core/src/enhance/items.rs)).

## Its docs

- [docs/user-guide.md, "Reading game data"](https://github.com/voidput/starorg-codex/blob/e7252b5/docs/user-guide.md#reading-game-data): the prebuilt download setting, the exact-build rule and the republish check.
- [docs/mcp.md, "Data, cache and memory"](https://github.com/voidput/starorg-codex/blob/e7252b5/docs/mcp.md#data-cache-and-memory): the `dump:<tag>@<revision>` stamp and cache keys.
- [docs/plans/specs/starorg-codex-v1-addendum.md](https://github.com/voidput/starorg-codex/blob/e7252b5/docs/plans/specs/starorg-codex-v1-addendum.md#1-data-source-published-dumps-first-local-extraction-as-fallback): section 1, dumps first and local extraction as fallback.
- [crates/starorg-gamedata/README.md](https://github.com/voidput/starorg-codex/blob/e7252b5/crates/starorg-gamedata/README.md): status and known limits of its extractor, and the query layer the readers above live in.
- [obtain-hints](https://github.com/voidput/starorg-codex/blob/e7252b5/docs/plans/specs/obtain-hints.md) and [missing-names](https://github.com/voidput/starorg-codex/blob/e7252b5/docs/plans/specs/missing-names.md) specs.

## Related

- [dump-reuse](../plans/specs/dump-reuse.md): the reader rules, redaction decision and revisions it asked for
- [dump-enhancements](../plans/specs/dump-enhancements.md): its follow-up asks, such as `system` / `place` for mining spawns
- [datasets README, redaction](../datasets/README.md#redaction): what is stripped and why it refills prose locally
- [game-item-obtain](../datasets/game-item-obtain.md): the same obtain odds, precomputed in the dumps
- [game-npc-loadouts](../datasets/game-npc-loadouts.md): its own domain, ported to sc-gamedata
- [game-strings-english](../datasets/game-strings-english.md): never taken; it reads the player's `global.ini`
- [game-commodities](../datasets/game-commodities.md) and [game-mining-spawns](../datasets/game-mining-spawns.md): its typed mining and quality readers
