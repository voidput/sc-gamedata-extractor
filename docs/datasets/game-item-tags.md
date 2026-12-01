---
title: game-item-tags (game-item-tags.json)
tags: [docs, datasets]
updated: 2026-11-30
---

# game-item-tags (game-item-tags.json)

Every item record that carries record-level tags, with those tags resolved from GUIDs to paths (`Weapon/FPS/Stocked/Rifle`), plus identity rows for blueprint products and NPC gear that carry none. Loot archetypes select items by tag rather than by name, so this file is the join between items and tag-driven loot ([game-loot](game-loot.md), [game-item-sources](game-item-sources.md), [game-item-obtain](game-item-obtain.md)). Weapons also list the magazines or canisters they load (`ammoItems`). On LIVE 4.10.201.48085 it holds 13,123 items (12,894 tagged, 229 identity rows; 448 with `ammoItems`) and is 6,041,190 bytes minified. PTU 5.0.202.46035: 13,877 items, 458 with ammo, 6,190,189 bytes.

## Source

- DataCore records matched by the filters at `crates/sc-gamedata/src/domains/item_tags.rs:399`: `**/entities/scitem/**` (`EntityClassDefinition`), `**/tagdatabase/**` (the `TagDatabase` record) and `**/scitemmanufacturer/**` (for the manufacturer names).
- Tag paths: `build_tag_index` (`crates/sc-gamedata/src/helpers_items.rs:477`) walks the `TagDatabase` tree; each `Tag.<guid>` record name maps to its path below the root `Global`.
- Per item (`parse_item_tags`, item_tags.rs:200): the record's own `tags[]` list (`item_tag_paths`, item_tags.rs:77), plus `SAttachableComponentParams.AttachDef` for `Type`, `SubType`, `Manufacturer` and `Localization.Name` / `Localization.Description`. `manufacturerCode` / `manufacturerName` are joined from the manufacturer records (`add_manufacturer_names`, `crates/sc-gamedata/src/domains/manufacturers.rs:116`).
- `ammoItems` (`ammo_links`, item_tags.rs:146): `SCItemWeaponComponentParams.ammoContainerRecord` (skipped when `ShouldIgnorePrimaryAmmoContainer` is true) and `secondaryAmmoContainers[].ammoContainerRecord`, each widened to every other item whose `AttachDef.SubType` is `Magazine` and whose sorted `AttachDef.Tags` string is the same.
- Identity rows (`add_identity_rows`, item_tags.rs:291, called from `crates/sc-gamedata/src/bin/sc-gamedata.rs:1988`): after the parse, every class [game-blueprints](game-blueprints.md) produces or a [game-npc-loadouts](game-npc-loadouts.md) actor wears that has no row gets one from its item record, with empty `tags`, `size` / `grade` from `AttachDef` and `source` ([cross-dataset-derivations](../plans/specs/cross-dataset-derivations.md) D3).
- Domain: `Domain for ItemTagsDomain` at item_tags.rs:387, `parse` at item_tags.rs:433. Needs the localization table.
- The domain derives from no other dataset; the identity rows read `game-blueprints` and `game-npc-loadouts`. Read by [game-item-obtain](game-item-obtain.md), [game-search-index](game-search-index.md) (`crates/sc-gamedata/src/search_index.rs`), [game-tag-index](game-tag-index.md) (`crates/sc-gamedata/src/tag_index.rs`) and the obtain query.

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_schema`, `items[]`, `summary{}`. `_schema: "game-item-tags@1"` sits after `_build` (since tags 4.10.201.48085 / 5.0.202.35026, commit `b9e3700d0`) and is counted in the byte sizes above. `build.json` has an `extractor` and a `files[]` entry with the file's hash (since tags 4.10.201.48085 / 5.0.202.35026).

### `items[]`

Sorted by `className` (`compare_names`). Records with at least one resolvable record-level tag are listed, plus the identity rows (`source` set).

| Field | Type | Meaning | Units/range (LIVE) | Source |
|---|---|---|---|---|
| `name` | string | Localized display name; the class name when the name is a placeholder, empty or unresolved | always present | `AttachDef.Localization.Name` via the string table |
| `className` | string | Record short name | 13,123 unique | record name |
| `id` | string | Record GUID | | `_RecordId_` |
| `type` | string? | Item type | 12,392 present, 731 absent; 79 values, e.g. `Cargo` 1,549, `Misc` 1,013, `Usable` 947, `Char_Armor_Helmet` 705, `WeaponPersonal` 509, `UNDEFINED` 468 | `AttachDef.Type` |
| `subType` | string? | Item subtype; `UNDEFINED` is dropped | 6,056 present | `AttachDef.SubType` |
| `size`, `grade` | number? | `AttachDef.Size` / `Grade`; identity rows only | 229 rows | `add_identity_rows` |
| `manufacturer` | string? | Referenced manufacturer record's name, upper case (`BEHR`) | 7,139 present | `AttachDef.Manufacturer` (`manufacturer_of`, helpers_items.rs:97) |
| `manufacturerCode` | string? | The [game-manufacturers](game-manufacturers.md) `byCode` key the manufacturer resolves to (case-insensitive), right after `manufacturer`; not on identity rows | 6,738 rows | `add_manufacturer_names` |
| `manufacturerName` | string? | That manufacturer's display name (`Behring`) | 6,738 rows | `add_manufacturer_names` |
| `isTemplate` | `true`? | Set when the display name is not a real one, so `name` fell back to the class name | 2,618 rows | `display_name` (helpers_items.rs:109) |
| `nameKey` | string? | String-table key of the name | 12,346 present | `Localization.Name` (`loc_refs`, localization.rs) |
| `descriptionKey` | string? | String-table key of the description | 7,153 present | `Localization.Description` |
| `nameStatus` | string? | `placeholder`, `unresolved` or `empty`; absent when the name is real. On LIVE it is set on the same 2,618 rows as `isTemplate` | placeholder 1,780, empty 777, unresolved 61, absent 10,505 | `name_status_of` (localization.rs:300) |
| `tags` | string[] | Record-level tag paths, deduplicated, sorted by UTF-16 code units | 1 to 17 per tagged item, empty on the 229 identity rows; 1,404 distinct paths across all items | `tags[]` resolved through the tag index |
| `ammoItems` | string[]? | Class names of the magazines or canisters the weapon loads, the named container first, then same-attach-tag magazines by name | 448 rows | see Source |
| `source` | string? | Why an untagged row is listed: `blueprint` (a blueprint produces it) or `npcGear` (an NPC wears it); absent on tagged rows | blueprint 214, npcGear 15 | `add_identity_rows` |

Top-level tag roots by occurrence: `Item` 15,249, `LootGeneration` 11,327, `Armor` 10,190, `Clothing` 8,083, `Missions` 6,485, `Manufacturer` 5,020, `Weapon` 3,752, `EntityArea` 3,607, `AI` 3,176, `Race` 2,538.

### `summary`

| Field | Type | Meaning | LIVE |
|---|---|---|---|
| `items` | number | Rows in `items`, identity rows included | 13,123 |
| `withAmmo` | number | Rows with `ammoItems` | 448 |
| `canGenerateAsLoot` | number | Rows tagged exactly `LootGeneration/CanGenerateAsLoot` | 3,779 |
| `cannotGenerateAsLoot` | number | Rows with a tag starting `LootGeneration/CannotGenerateAsLoot` | 1,100 |
| `tags` | number | Entries in the tag index (tag records with a path), not tags used by items | 18,960 |
| `identityRows` | object? | `{blueprint, npcGear}`: identity rows added per `source`; absent when none | `{214, 15}` |

### Example (LIVE; `tags` trimmed to 6 of the row's 12)

```json
{
  "name": "P4-AR Rifle",
  "className": "behr_rifle_ballistic_01",
  "id": "02d4cd2e-fa98-4086-aee1-6b2dfce8ea27",
  "type": "WeaponPersonal",
  "subType": "Medium",
  "manufacturer": "BEHR",
  "manufacturerCode": "BEHR",
  "manufacturerName": "Behring",
  "nameKey": "item_Namebehr_rifle_ballistic_01",
  "descriptionKey": "item_Descbehr_rifle_ballistic_01",
  "tags": ["Item/Small/Weapon", "LootGeneration/CanGenerateAsLoot", "LootGeneration/LootRarity/Common",
           "Manufacturer/Behring", "Weapon/FPS/Stocked/Rifle", "Weapon/WeaponSize/S2"],
  "ammoItems": ["behr_rifle_ballistic_01_mag", "behr_rifle_ballistic_03_mag"]
}
```

## Derived, estimated and curated values

- `ammoItems` is derived: the record names one container (or a few), and the widening to every magazine with the same `AttachDef.Tags` string is this domain's rule (item_tags.rs:9), not a list the game stores.
- `isTemplate` and `nameStatus` are [classifications of the name reference](README.md#conventions) by this code (`is_placeholder_name`, localization.rs:232), not game fields.
- No estimates, no curated values.

## Redaction

Nothing. `game-item-tags.json` is not in `PROSE_FIELDS` (`crates/sc-gamedata/src/localization.rs`, redaction module), and the file holds no prose: names plus `nameKey` / `descriptionKey`.

## Consumers

- **[SCMCP](../consumers/scmcp.md)** (`/home/zedwil/git/SCMCP/src`):
  - `versions.ts:46`: generic dataset access, collection `items`.
  - `itemfinder.ts:65`, `:131`: loads `items` for `sc_obtain_item`; `className` / `name` lookups at `:243`, `manufacturer` at `:262`, `ammoItems` at `:337`.
  - `vendor/sc-gamedata/types.ts:9`: the `ItemTags` shape read (every field above except `size`, `grade`, `manufacturerCode`, `manufacturerName` and `source`).
  - `vendor/sc-gamedata/obtain.ts:282`: `tags` decide loot eligibility and archetype matches.
  - `vendor/sc-gamedata/search-index.ts:8`: search entries are built from it when no published index fits.
- **[starorg-codex](../consumers/starorg-codex.md) app** (`~/git/starorg-codex`, branch `dev`): `crates/starorg-mcp/src/prebuilt.rs:215` takes the dump when it has `items`, `summary.withAmmo` and `summary.tags` and `items` reads as `query::types::ItemTags`. Not yet verified against a tag there (`verified: &[]`).
- **In this crate:** [game-item-obtain](game-item-obtain.md) (`crates/sc-gamedata/src/item_obtain.rs:592`), [game-search-index](game-search-index.md) (`search_index.rs`) and [game-tag-index](game-tag-index.md) (`tag_index.rs`).
- Not read by [snares](../consumers/snares.md), [MCsim](../consumers/mcsim.md), [Bindscape](../consumers/bindscape.md) or sc-telemetry.
- Contracts that must not break:
  - [consumer-datasets](../plans/specs/consumer-datasets.md), [sc-telemetry](../consumers/sc-telemetry.md) rules for every dataset: `_build` equals the tag; the `_schema` stem equals the file stem.
  - [dump-reuse](../plans/specs/dump-reuse.md) E.1: the app refuses an item-tags file without `ammoItems` / `summary.withAmmo` (as on tag 4.10.200.58746), so both stay.

## Derivable data

Fields the records carry that this dataset does not read (raw values from `sc-gamedata/extracted-data`, LIVE 4.10.201.48085 per its `_build.json`, mixed with stale records):

- `AttachDef.Size` and `AttachDef.Grade` on tagged rows (only identity rows carry them): `behr_rifle_ballistic_01` has `Size: 2`, `Grade: 1`. `item_identity` (helpers_items.rs:117) already reads both for other domains.
- `AttachDef.inventoryOccupancyVolume.microSCU` and `inventoryOccupancyDimensions`: the rifle is `13000` µSCU and 0.0811 × 0.8528 × 0.2487 (the record does not state the unit of the dimensions). With [game-containers](game-containers.md) this answers what fits where (see that note; the fit count would be an estimate, the game's packing rule is not in the records).
- `AttachDef.Tags` / `RequiredTags`, the attach tag strings (the rifle's `Tags` is `"stocked behr_rifle_ballistic_01 rifle"`, its `RequiredTags` is empty): `Tags` is used internally for the ammo widening but not published. Publishing both would let a consumer try joining items to item ports; how the game matches them is not established here, so such a join would be an estimate.

Values computable by joining:

- The reverse tag index (tag path → items, archetypes, secondary choices) is published as [game-tag-index](game-tag-index.md); the obtain query still rebuilds it per call (SCMCP `obtain.ts`, the app).
- Per item, the NPC actors that spawn wearing it are published as [game-item-obtain](game-item-obtain.md) `wornBy`.

Parse gaps:

- Items with no record-level tags are not listed, except the identity rows for blueprint products and NPC gear. The mixed extract holds 24,914 `entities/scitem` record files against 12,894 tagged rows (that count includes stale files, so the gap is approximate). 40 of the 2,447 item classes [game-npc-loadouts](game-npc-loadouts.md) lists still have no row here (for example `basl_undersuit_01_01_01`, `brunt_outfit_02`), so those items cannot be joined to loot or names through this file.
- 731 rows have no `type` (no `AttachDef.Type`), and 2,618 rows have a non-real name. The strict generated-name fallback is planned as item 8 of [dump-enhancements](../plans/specs/dump-enhancements.md) (`nameGenerated`, `nameRule`).
- `summary.tags` counts the tag index (18,960), not the 1,404 paths items use; a reader expecting the latter gets a number 13 times larger.

## Related

- [game-loot](game-loot.md): archetypes select items by these tags
- [game-tag-index](game-tag-index.md): tag path → items index built from this file
- [game-item-obtain](game-item-obtain.md): loot eligibility and item keys from these rows
- [game-item-sources](game-item-sources.md): spawn slots whose loot this file expands
- [game-search-index](game-search-index.md): one item row per entry here
- [game-manufacturers](game-manufacturers.md): `manufacturerCode` / `manufacturerName`
- [game-npc-loadouts](game-npc-loadouts.md): NPC gear behind the `npcGear` identity rows
- [cross-dataset-derivations D7](../plans/specs/cross-dataset-derivations.md#d7-manufacturer-resolution-everywhere): manufacturer resolution on item rows
- [cross-dataset-derivations D3](../plans/specs/cross-dataset-derivations.md#d3-a-tag--items-index-published-once): the published tag index
- [dump-enhancements item 8](../plans/specs/dump-enhancements.md#8-generated-name-fallback): planned generated-name fallback
