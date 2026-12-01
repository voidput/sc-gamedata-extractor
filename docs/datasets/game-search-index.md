---
title: game-search-index (game-search-index.json)
tags: [docs, datasets]
updated: 2026-11-30
---

# game-search-index (game-search-index.json)

The fuzzy-find entries, precomputed: one compact row per item, ship, commodity and place (`[key, name, maker, type, family, noise, nameKey]`), with makers and types interned into lists. It is derived from other datasets, not from game files, and lets a client search without loading the full item and ship datasets. On LIVE 4.10.201.48085 it holds 13,123 item rows, 1,104 ship rows, 204 commodity rows and 871 place rows, with 163 makers and 162 types. The file is 1,422,469 bytes as published (written one row per line).

## Source

- Derived from [game-item-tags](game-item-tags.md) (`items[]`) and [game-ships](game-ships.md) (`vehicles[]`), both required, plus [game-manufacturers](game-manufacturers.md) (`byCode`), [game-commodities](game-commodities.md) (`resources`) and [game-starmap](game-starmap.md) (`locations`) when they are beside them. No game records are read.
- Code: `crates/sc-gamedata/src/search_index.rs`: `build_entries` (:157), `build_search_index_with` (:338), `serialize` (:551), `write_search_index` (:626). The CLI calls `write_search_index` after a parse (`crates/sc-gamedata/src/bin/sc-gamedata.rs:2073`). It is rebuilt whenever both required inputs are on disk and removed when either is missing, so a stale index never sits beside new data (search_index.rs:7).
- `diff.rs` lists it in `DERIVED_FILES`: never snapshotted or diffed unless named.

## Shape

Top-level keys, in order: `_source`, `_extracted`, `_build`, `_schema`, `_assumptions`, `format`, `columns`, `makers`, `makerNames`, `makerNamesEstimate`, `types`, `items`, `ships`, `commodities`, `places`. `_build` is taken from the inputs and left out when neither has one; `_assumptions` and `makerNamesEstimate` only when an estimate was made, `makerNames`, `commodities` and `places` only when their input is there. `_schema: "game-search-index@1"` follows `_build` (since tags 4.10.201.48085 / 5.0.202.35026).

| Field | Type | Meaning | LIVE |
|---|---|---|---|
| `_source` | string | `"Derived from game-item-tags.json, game-ships.json, game-manufacturers.json, game-commodities.json and game-starmap.json (see crates/sc-gamedata/src/search_index.rs)"` | |
| `_assumptions` | string[] | One entry, for `makerNamesEstimate` | 1 |
| `format` | number | Row format; readers refuse any other value (`load_search_index_entries`, search_index.rs:498) | 1 |
| `columns` | string[] | `["key","name","maker","type","family","noise","nameKey"]`; columns are only ever appended | |
| `makers` | (string\|null)[] | Interned maker values; rows use 1-based indices, 0 = none | 163 |
| `makerNames` | (string\|null)[] | One per `makers` entry: the [game-manufacturers](game-manufacturers.md) `byCode` name when the maker is a code, else `null` | 102 named |
| `makerNamesEstimate` | object | **Estimate:** maker that is no `byCode` code → the one manufacturer whose name equals it ignoring case, spaces and punctuation (`MICROTECH` → `microTech`) | 36 |
| `types` | (string\|null)[] | Interned item types, ship roles, commodity groups and place types; 1-based, 0 = none | 162 |
| `items` | row[] | One per [game-item-tags](game-item-tags.md) item | 13,123 |
| `ships` | row[] | One per [game-ships](game-ships.md) vehicle | 1,104 |
| `commodities` | row[] | Named commodity resources (real `displayName`) | 204 |
| `places` | row[] | Starmap locations not `hiddenInStarmap` with a real `displayName` | 871 |

Row columns (trailing zeros trimmed, so rows can be shorter than seven):

| # | Column | Items | Ships |
|---|---|---|---|
| 0 | `key` | `className` | `recordName` without `EntityClassDefinition.` |
| 1 | `name` | `name`; 0 when equal to `key`; for a template item with a weapon family, `"<family> (unnamed: <className>)"` (38 rows) | `name` |
| 2 | `maker` | Index into `makers`: the `Manufacturer/<X>` tag if present, else `manufacturer`; 0 on 5,929 items | Index of the upper-cased `manufacturer` |
| 3 | `type` | Index into `types`: the item `type` | Index of `role`, else `career` |
| 4 | `family` | Leaf of the deepest `Weapon/FPS/{Stocked,Pistol,Shouldered,Melee}/…` tag (`Verdict`, `Scourge`); 0 when none. 522 items, 74 families | always 0 |
| 5 | `noise` | 1 when the default list drops the entry: an item with no `type` or a type in `NOISE_TYPES` (`Cargo`, `Door`, `Seat`, `Usable`, `UNDEFINED`, `Light`, `Room`, `Display`, `Elevator`); 4,616 items | 1 for template ships; 5 ships |
| 6 | `nameKey` | String-table key of a real name (no `nameStatus`), else 0; 10,505 items | same; 1,099 ships |

Commodity rows: `key` the resource `name`, `type` its `groupLabel` (else `group`), `noise` 1 when `tradable` is false (4 rows). Place rows: `key` the record name without `StarMapObject.`, `type` the location `type`. Both use `nameKey` and leave `maker` and `family` 0.

Example (real rows; `makers` is cut to its first 5 of 163 and `types` is left out, so the indices 13, 20 and 80 point past what is shown: `makers[12]` is `ApocalypseArms`, `types[19]` is `WeaponPersonal`, `types[79]` is `Interceptor`):

```json
{"format":1,"columns":["key","name","maker","type","family","noise","nameKey"],
 "makers":["987","AEGS","FFSY","MISC","AlejoBrothers"],
 "items":[
   ["3_seat_bench_constellation","Seat",0,1,0,1,"item_displayType_seat_generic"],
   ["987_hat_01_01_01","Bantam Hat Orange",1,2,0,0,"item_Name_987_hat_01_01_01"],
   ["apar_melee_01","Demon Fang Combat Knife",13,20,"DemonFang",0,"item_Nameapar_melee_01"] ],
 "ships":[
   ["AEGS_Avenger_Stalker","Aegis Avenger Stalker",2,80,0,0,"vehicle_NameAEGS_Avenger_Stalker"] ]}
```

## Derived, estimated and curated values

The whole file is derived. The curated parts are code rules:

- `NOISE_TYPES` (search_index.rs:50), a fixed list of world-furniture item types.
- The weapon-family rule (`weapon_family`, search_index.rs:135: depth 5 under `Stocked`, depth 4 otherwise).
- The `(unnamed: …)` names for template items.

`makerNamesEstimate` is [an estimate](README.md#conventions) (`maker_names`, search_index.rs:292): no record links a tag-derived maker name to a manufacturer, and an item's own manufacturer can differ from its tag; the `_assumptions` entry says so.

## Redaction

Nothing (no `PROSE_FIELDS` entry). Publish takes every `game-*.json` in `data/` (`readDumps`, `crates/sc-gamedata/src/publish.rs:182`), so the index is published as is.

## Consumers

- **[SCMCP](../consumers/scmcp.md)** `src/itemfinder.ts:37` / `:75`: `sc_find` loads the index through the vendored `loadSearchIndexEntries` (`src/vendor/sc-gamedata/search-index.ts:114`, which throws on a `format` other than 1) when the data source has it, and otherwise builds entries from the datasets. It reads the first six columns and `items` / `ships` only.
- **sc-gamedata**: `crates/sc-gamedata/src/mcp.rs:106` builds the index in memory with the same code when the file is absent (and reads the file at `:126` when present); `finder.rs` reuses `ship_key`.
- **[starorg-codex](../consumers/starorg-codex.md)** (`dev`): never takes it from a dump (`crates/starorg-mcp/src/prebuilt.rs:201` lists "the derived search index" among what "is always extracted locally").
- Contracts: `format` stays 1 unless readers are updated (SCMCP refuses other formats); columns and top-level lists are only appended; `_build` equals the tag. Note that the `_schema` check (stem before `@` equals the file stem) applies here too.

## Derivable data

Everything here comes from other datasets, so "more" means more columns or rows from datasets the build already has. Maker names (`makerNames`, `makerNamesEstimate`), the `nameKey` column and [the commodity and place rows](../plans/specs/cross-dataset-derivations.md#d8-more-search-index-entry-kinds) are built.

- **Component class/size/grade** from [game-ship-components](game-ship-components.md) as extra columns for ship parts. Consumer: SCMCP.

Parse gaps:

- 5,929 item rows have no maker (0): [game-item-tags](game-item-tags.md) has no `manufacturer` and no `Manufacturer/` tag for them.
- `makers` mixes two vocabularies (codes and tag names) for the same companies: 102 of the 163 are `byCode` codes (`AEGS`), 61 are not (`AlejoBrothers`, `MICROTECH`, `Shubin`); `makerNamesEstimate` names 36 of those 61 (not `Shubin`).

Related specs: [rust-pipeline](../plans/specs/rust-pipeline.md), [dump-reuse](../plans/specs/dump-reuse.md), [dump-enhancements](../plans/specs/dump-enhancements.md).

## Related

- [game-item-tags](game-item-tags.md): source of the item rows
- [game-ships](game-ships.md): source of the ship rows
- [game-manufacturers](game-manufacturers.md): `makerNames` from `byCode`
- [game-commodities](game-commodities.md): source of the commodity rows
- [game-starmap](game-starmap.md): source of the place rows
- [game-ship-components](game-ship-components.md): planned class/size/grade columns
- [cross-dataset-derivations D7](../plans/specs/cross-dataset-derivations.md#d7-manufacturer-resolution-everywhere): maker names
- [cross-dataset-derivations D8](../plans/specs/cross-dataset-derivations.md#d8-more-search-index-entry-kinds): commodity and place rows
- [datasets README](README.md#how-the-datasets-relate): derived datasets and their inputs
