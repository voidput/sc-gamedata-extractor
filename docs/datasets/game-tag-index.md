---
title: game-tag-index (game-tag-index.json)
tags: [docs, datasets]
updated: 2026-11-30
---

# game-tag-index (game-tag-index.json)

Tag path → the items carrying it and the loot records selecting it, worked out once per build. It is derived from two other datasets, not from game files, so a client can answer "what can this loot selector drop" or "which archetypes pick this tag" without rebuilding the join on every query. On LIVE 4.10.201.48085 it holds 1,680 tags over 12,894 item classes; 1,052,502 bytes minified (the on-disk file is pretty-printed, 1,894,259 bytes).

## Source

- Derived from [game-item-tags](game-item-tags.md) (`items[]`) and [game-loot](game-loot.md) (archetypes, V3 tables, secondary choices). No game records are read.
- Code: `crates/sc-gamedata/src/tag_index.rs`: `build_body` (:89), `build_document` (:202), `write_tag_index` (:223). The CLI calls `write_tag_index` after a parse (`crates/sc-gamedata/src/bin/sc-gamedata.rs:2040`) and adds the file to the snapshot list. It is rebuilt whenever both inputs are on disk and removed when either is missing.
- Spec: [cross-dataset-derivations](../plans/specs/cross-dataset-derivations.md) D3.

## Shape

Top-level keys, in order: `_source` (`"Derived from game-item-tags and game-loot"`), `_extracted`, `_build`, `_schema` (`game-tag-index@1`), `classes`, `tags`, `summary`.

| Field | Type | Meaning | LIVE |
|---|---|---|---|
| `classes` | string[] | Every tagged item class, in [game-item-tags](game-item-tags.md) order (rows with empty `tags`, the 229 identity rows, are skipped; `build_body` :92); rows point at it by index | 12,894 |
| `tags` | object | Keyed by tag path (`AI/Faction/ContestedZone`) | 1,680 |
| `tags.<path>.items` | number[]? | Indices into `classes` of the items carrying this exact path | on 1,404 |
| `tags.<path>.matchCount` | number | Items carrying the path or a path below it: what a loot selector on this path matches (`AI` → 2,777) | all |
| `tags.<path>.archetypes` | string[]? | [game-loot](game-loot.md) archetypes whose primary entries or secondary groups (weight above 0) name the path as a positive tag; inline V3 table archetypes as `<table>:<entry>` | |
| `tags.<path>.secondaryChoices` | string[]? | Single-layer secondary choice records whose choices name the path (`LootGeneration/LootFaction` → `V3SecondaryChoices_Faction`) | |
| `summary` | object | `tags`, `classes`, `withItems`, `selected`, `archetypes`, `secondaryChoices` | 1,680 / 12,894 / 1,404 / 168 / 394 / 10 |

Empty lists are left out. `selected` counts tags named by at least one archetype or choice.

## Derived, estimated and curated values

The whole file is derived and exact: every list is a match over the published datasets.

- A selector picks an item when the item carries the selected path or a path below it (`query::obtain::has_tag`); that is why `items` (exact) and `matchCount` (subtree) differ.
- Tags named only in an excluded or negative list are not "selected".
- The 15 multi-layer secondary choice records only name single-layer ones, so only the single-layer records appear.

No `Estimate` fields and no `_assumptions`.

## Redaction

Nothing (no `PROSE_FIELDS` entry); published as is.

## Consumers

- **[starorg-codex](../consumers/starorg-codex.md)**: does not read it (`crates/starorg-mcp/src/prebuilt.rs:1042`: "not read by this app: never taken").
- **[SCMCP](../consumers/scmcp.md)**, the codex obtain query and `item_obtain.rs` each rebuild the same join per call; this file is meant to replace that ([D3](../plans/specs/cross-dataset-derivations.md#d3-a-tag--items-index-published-once)), but none of them read it yet.
- Contracts: `_build` equals the tag; `_schema` stem equals the file stem.

## Derivable data

- V3 `optionalData` (`choiceLimit`, `chanceToExist`, `stackSize`), spawn-with rules (111 `tagsToMatch` groups) and `specialEvents` probabilities could weight the selections; each rests on an assumption about how the game applies it, so they would be estimates ([D3 notes](../plans/specs/cross-dataset-derivations.md#d3-a-tag--items-index-published-once)).

## Related

- [game-item-tags](game-item-tags.md): input, item classes and tag paths
- [game-loot](game-loot.md): input, archetypes and secondary choices
- [game-item-obtain](game-item-obtain.md): rebuilds the same tag join per item
- [cross-dataset-derivations D3](../plans/specs/cross-dataset-derivations.md#d3-a-tag--items-index-published-once): spec item that built it
- [datasets README](README.md#how-the-datasets-relate): derived datasets and their inputs
- [changelog 2026-11-25](../changelog.md#2026-11-25): added with D1–D8
