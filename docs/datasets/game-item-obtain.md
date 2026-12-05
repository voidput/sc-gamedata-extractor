---
title: game-item-obtain (game-item-obtain.json)
tags: [docs, datasets]
updated: 2026-12-04
---

# game-item-obtain (game-item-obtain.json)

Where each item comes from, worked out once per build: whether it may drop as random loot and why not, the best spawn point of its top 12 loot areas with estimated odds, loot tables no area rolls (corpses, events), contract awards, Wikelo trades, crafting blueprints and the NPC types that spawn wearing it. It is **derived from other datasets, not from game files**, and most of its numbers are [estimates](README.md#conventions) (`_assumptions`). On LIVE 4.10.201.48085: 6,197 items, 2,695 shared spawn points, 61 shared table names, 2,004 shared actor names, 9,492 loot rows; 2,242,108 bytes minified (2,207,025 as published in r8, before mission item rewards). PTU 5.0.203.55743: 6,632 items, 4,231 spawn points, 2,755,392 bytes.

## Source

- `crates/sc-gamedata/src/item_obtain.rs` (spec [dump-enhancements](../plans/specs/dump-enhancements.md) item 3; `wornBy` is [cross-dataset-derivations](../plans/specs/cross-dataset-derivations.md) D1). Inputs read from the output directory (`read_inputs`, item_obtain.rs:603): `game-item-tags.json`, `game-loot.json`, `game-item-sources.json` (required), `game-blueprints.json`, `game-wikelo-trades.json` and `game-npc-loadouts.json` (optional).
- Rebuilt by `write_item_obtain` (item_obtain.rs:656, called from `crates/sc-gamedata/src/bin/sc-gamedata.rs:2028`) after every extract that leaves the inputs on disk; removed when a required input is missing, so it never restates older inputs.
- The odds come from the shared obtain query, `BulkObtain` (`crates/sc-gamedata/src/query/obtain.rs`: `areas_all` :1233, `other_tables` :1256), the same numbers the [starorg-codex](../consumers/starorg-codex.md) app's WHERE TO GET hints show. Row building in `build_body` (item_obtain.rs:344).
- Only non-template items of [game-item-tags](game-item-tags.md) are considered, plus template items an NPC wears (44 on LIVE), and only items with something to say (a source or a loot flag) are listed. The `game-item-tags` identity rows (214 blueprint products, 15 NPC gear classes) are all listed.

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_schema`, `_assumptions[]` (6 strings), `lootColumns`, `otherTableColumns`, `wornByColumns`, `spawns[]`, `tables[]`, `actors[]`, `items{}`, `summary{}`. `_schema: "game-item-obtain@1"` sits after `_build` (since tags 4.10.201.48085 / 5.0.202.35026, commit `b9e3700d0`) and is counted in the byte sizes above. `build.json` has an `extractor` and a `files[]` entry with the file's hash (since tags 4.10.201.48085 / 5.0.202.35026).

`_extracted` and `_build` are copied from [game-item-sources](game-item-sources.md) (`_build` falls back to [game-item-tags](game-item-tags.md)).

### Column names

- `lootColumns`: `["spawns", "kind", "scoreEstimate", "perRollEstimate"]`.
- `otherTableColumns`: `["tables", "perRollEstimate"]`.
- `wornByColumns`: `["actors", "chanceEstimate"]`.

### `spawns[]` (2,695 on LIVE, in area order)

The best spawn point of an area, shared by every item row that points at it by index.

| Field | Type | Meaning | Units/range (LIVE) | Source |
|---|---|---|---|---|
| `area` | string | `game-item-sources` `areas[].name` | 2,695 | |
| `config` | string? | Spawn config name | 2,639 | `configs[].name` |
| `entity` | string | Spawned entity class | 2,695 | `slots[].entity` |
| `entityName` | string? | Its display name | 2,389 | `slots[].entityName` |
| `table` | string? | Loot table it rolls (random-loot spawns only) | 733 | `slots[].loot.table` |
| `slotShare` | number | The slot's weight over the config's total weight | 0.002983 to 1, 4 significant digits | computed |
| `fillChance` | number? | The config's `fillChance` | 232 | `configs[].fillChance` |
| `chance` | number? | The slot's `loot.chance` | 733 | `slots[].loot.chance` |
| `maxResults` | number? | The slot's `loot.maxResults` | 733 | `slots[].loot.maxResults` |
| `contents` | string? | Value after `LootGeneration/LootContents/` in the spawn tags | 2,254 | `configs[].spawnTags` |
| `size` | string? | Value after `LootGeneration/LootSize/` | 1,334 | `configs[].spawnTags` |
| `rarity` | string? | Value after `LootGeneration/LootRarity/`, else the last word of the config name when it is a rarity word | Common 769, Uncommon 459, Rare 577, Legendary 60, Reward 6, absent 824 | `spawn_of` (item_obtain.rs:116) |
| `raritySource` | `"name"`? | Set when `rarity` came from the config name | 362 | |

### `tables[]`

61 sorted table names (`DerelictTest`, `LootTable_Actor_AcePilot`, `V3LootTable_Actor_CQC_CouncilScrip`, `Weapons_AndRandomLoot`), each a loot table that no area slot rolls and that is among the kept `otherTables` rows of at least one item.

### `actors[]`

2,004 sorted [game-npc-loadouts](game-npc-loadouts.md) actor classes, each among the kept `wornBy` rows of at least one item.

### `items{<className>}` (6,197 on LIVE; keys are the `game-item-tags` `className` as written, mixed case on 1,207)

| Field | Type | Meaning | Units/range (LIVE) | Source |
|---|---|---|---|---|
| `eligibility` | object? | `{canLoot?, reason?, rarity?}` from the item's tags: `canLoot` false with `reason` (the text after `LootGeneration/CannotGenerateAsLoot/`), true when tagged `CanGenerateAsLoot`, absent when neither | 5,601 items: true 3,860, false 1,092, absent 649; reasons `PromotionalItem` 387, `InGameReward` 152, `InGameReward/Wikelo` 55, ... | `loot_eligibility` (query/obtain.rs:119) |
| `loot` | array? | Rows `[spawns[], kind, scoreEstimate, perRollEstimate?]`: indices into `spawns[]`, `loot` / `fixed` / `loose`, then the odds; rows that differ only in the index are merged | 3,904 items; rows: loot 9,040, loose 288, fixed 164 | `merge_rows` (item_obtain.rs:196) |
| `areasTotal` | number? | Areas the item can come from (all, not just the 12 kept) | 3,904 items; 1 to 133 | |
| `otherTables` | array? | Rows `[tables[], perRollEstimate]`, top 12 | 1,724 items; per-roll 0.0003065 to 0.9091 | `BulkObtain::other_tables` |
| `otherTablesTotal` | number? | Tables in all, when more than 12 | 45 items | |
| `contractAwards` | array? | `{generator, contract, title?, intro?, amount?, weighting?}` from `game-item-sources`, rows flagged `notForRelease` left out | 88 items, 319 rows (merc scrip 116, Council scrip 108) | `award_row` (item_obtain.rs:229) |
| `wikelo` | array? | `{trade, amount?, source}`: trades whose resolved rewards name the item (`amount` and `source` copied from the reward row, `award` on LIVE), else, only when the item has no contract award either, trades whose `rewardInferred` squashes to the item name (`source: "inferred"`, no `amount`) | 113 items, 124 rows: `award` 122, `inferred` 2 | `wikelo_rows` (item_obtain.rs:261) |
| `blueprints` | array? | `{recordName, rewardContracts?}`: blueprints that produce the item, and the number of that blueprint's `rewardedBy` rows | 1,630 items | [game-blueprints](game-blueprints.md) |
| `wornBy` | array? | Rows `[actors[], chanceEstimate]`: indices into `actors[]` of the lootable NPC types that spawn wearing or carrying the item, with the best `game-npc-loadouts` `items[].chance` for it; top 12, merged as for `loot` | 2,407 items, 4,720 rows; 0.008333 to 1 | `worn_by` (item_obtain.rs:300) |
| `wornByTotal` | number? | Actors in all, when more than 12 | 480 items; up to 189 | |

### `summary`

`items` 6,197, `withLoot` 3,904, `bestRandomLoot` 3,709, `bestFixed` 110, `bestLoose` 193, `withOtherTables` 1,724, `withContractAwards` 88, `withWikelo` 112, `withBlueprints` 1,630, `withWornBy` 2,407, `lootRows` 9,492 (after merging), `spawns` 2,695, `tables` 61, `actors` 2,004.

### Example (LIVE)

```json
"behr_rifle_ballistic_01": {
  "eligibility": {"canLoot": true, "rarity": "Common"},
  "loot": [
    [ [416, 528, 620, 722, 848], "fixed", 0.1429 ],
    [ [1692, 1839, 1941, 2028, 2218, 2416], "fixed", 0.1111 ],
    [ [293], "loot", 0.02609, 0.008772 ]
  ],
  "areasTotal": 98,
  "otherTables": [ [ [60], 0.01831 ], [ [0], 0.005495 ], [ [1], 0.001852 ] ],
  "blueprints": [{"recordName": "CraftingBlueprintRecord.BP_CRAFT_behr_rifle_ballistic_01"}],
  "wornBy": [ [ [12, 295, 296, 297, 298, 325, 326, 327, 328, 329, 330, 1328], 1 ] ],
  "wornByTotal": 128
}
```

## Derived, estimated and curated values

Everything in this file is derived. The six `_assumptions` (item_obtain.rs:73) state what the odds rest on:

- `perRollEstimate` assumes one roll picks evenly among the lootable items of the pool it reaches; the game files give weights only down to the tag selector.
- `scoreEstimate` = slotShare × fillChance × chance × (1 − (1 − perRollEstimate)^maxResults); fixed and loose spawns are slotShare × fillChance.
- Random loot is opt-in: only items tagged `LootGeneration/CanGenerateAsLoot` roll from tables; fixed and loose spawns ignore the flag.
- `rarity` is the spawn's `LootRarity` tag, else (`raritySource: "name"`) the last word of the config name.
- Merged rows rank by `scoreEstimate` (or `perRollEstimate`) descending, then by first index; `areasTotal` / `otherTablesTotal` count areas and tables, not rows.
- `wornBy` `chanceEstimate` is the [game-npc-loadouts](game-npc-loadouts.md) chance (even picks assumed there), the best of the actor's rows for the item; a row's `requires` condition is not carried, unlootable actors are left out, and items with no real name are listed only when an actor wears them.

Also derived: the `MAX_LOOT` / `MAX_OTHER_TABLES` / `MAX_WORN_BY` cap of 12 (item_obtain.rs:65), the 4-significant-digit rounding (`sig`, item_obtain.rs:93), and the inferred Wikelo match (`source: "inferred"`). No curated values.

## Redaction

Nothing. Not in `PROSE_FIELDS`; names, class and record names only, nothing UEX-derived (item_obtain.rs:43).

## Consumers

- No reader of `game-item-obtain.json` was found in [snares](../consumers/snares.md), [MCsim](../consumers/mcsim.md), [Bindscape](../consumers/bindscape.md), [sc-telemetry](../consumers/sc-telemetry.md), [SCMCP](../consumers/scmcp.md) or starorg-codex (`dev`). SCMCP (`src/vendor/sc-gamedata/obtain.ts`) and the app (`crates/starorg-gamedata/src/query/obtain.rs`) compute the same odds from the input datasets themselves; this file lets them skip that.
- Planned: patch notes summarise it (counts plus top movers by odds change, [dump-enhancements](../plans/specs/dump-enhancements.md) decision 3, not built).
- Contracts: the sc-telemetry rules for every dataset in [consumer-datasets](../plans/specs/consumer-datasets.md) (`_build` equals the tag; `_schema` stem equals the file stem). Because rows point into `spawns[]` by position, one new spawn point shifts every later index; a diff has to resolve indices before comparing.

## Derivable data

This file derives everything, so the additions are inputs it does not use yet and joins it does not make.

Parse gaps in the odds:

- V3 `entityClasses` selectors are read now: `entry_selector` (`crates/sc-gamedata/src/query/obtain.rs:179`) keeps the named classes and `selects_sel` (query/obtain.rs:215) matches only those. On LIVE `V3LootTable_Actor_CQC_CouncilScrip` is in the kept `otherTables` rows of 7 items (six shotgun magazines and the Council scrip, which gets 0.08333 for it), not of thousands.
- **V3 `optionalData` is ignored:** `choiceLimit` (202 objects in [game-loot](game-loot.md)), `chanceToExist` (12, for example 0.75 on that scrip archetype), `stackSize` (52, `{min: 1, max: 2}`), `amountToSpawn` (22), `dupeLimit` (19), `priorityCount` (34). By their names these bound how many items a roll gives and whether an archetype rolls at all; their exact rules are not established.
- **Spawn-with rules are ignored:** 111 `tagsToMatch` groups such as "Suitable Ammunition for that Weapon" (`mode: MostSimilar`, `min: 1`, `max: 3`), so magazines that spawn beside a weapon get no credit.
- **`specialEvents` are not an input:** 5 event archetypes with `probabilityPerContainer` (Luminalia 0.033, Vara 0.05, Darkwater 0.03, ...).
- `maxResults` 0 (232 slots) counts as one roll (query/obtain.rs:845, :1198); `_assumptions` does not say so.

Sources the records give that it does not join:

- **NPC worn gear** is joined (`wornBy`), but 40 of the 2,447 [game-npc-loadouts](game-npc-loadouts.md) gear classes have no [game-item-tags](game-item-tags.md) row (for example `basl_undersuit_01_01_01`) and so no row here.
- **Mission item rewards that are vehicles**: `ContractResult_Item` rows are joined (since 2026-12-04), but 41 of them award ships and ATLS suits, which have no [game-item-tags](game-item-tags.md) row and so no row here.
- **Wikelo rewards not in `game-item-tags`**: 44 reward classes (vehicles and ATLS suits such as `rsi_polaris_collector_military` and `argo_atls_ikti`, plus `foodorder` and `intro`) are dropped because only item-tags classes are listed. Blueprint products are no longer dropped: `game-item-tags` gives them identity rows (214 on LIVE).

## Related

- [game-item-tags](game-item-tags.md): item keys and the loot-eligibility tags
- [game-loot](game-loot.md): tables and archetypes the odds walk
- [game-item-sources](game-item-sources.md): spawn areas and contract awards (required input)
- [game-npc-loadouts](game-npc-loadouts.md): actor gear behind `wornBy`
- [game-blueprints](game-blueprints.md): blueprints that produce an item
- [game-wikelo-trades](game-wikelo-trades.md): Wikelo reward rows
- [dump-enhancements item 3](../plans/specs/dump-enhancements.md#3-game-item-obtain-loot-odds-per-item): spec item that built this file
- [cross-dataset-derivations D1](../plans/specs/cross-dataset-derivations.md#d1-reverse-links-where-it-is-used--where-it-comes-from): the `wornBy` reverse link
- [datasets README](README.md#how-the-datasets-relate): the three datasets built from other datasets
- [changelog 2026-11-25](../changelog.md#2026-11-25): added as a new dataset
