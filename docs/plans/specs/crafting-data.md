---
title: Crafting data
tags: [docs, plans, specs]
updated: 2026-12-13
status: draft
---

# Crafting data

What the crafting records hold beyond the bill of materials, and how to publish it: the
quality-to-stat modifiers on every recipe slot, the property table, fabricators, the starter
blueprints, the item-to-resource link on item costs, and one blueprint source the extractor does
not read. Raised by the crafting page spec in StarOrg Lab
(`sc-lab/starorg-lab/docs/plans/specs/crafting-bom.md`, gaps G1 to G7, model choices M1 to M10) on
2026-12-13. Draft: nothing here is built.

Rules, as in [dump-enhancements](dump-enhancements.md#rules-for-every-item): values come from
records, anything resting on an assumption is marked, no prose, size growth measured with
`publish-dry`.

## Problem and consumers

[game-blueprints](../../datasets/game-blueprints.md) publishes the cost tree, craft time and
mission rewards. `parse_cost` (`crates/sc-gamedata/src/domains/blueprints.rs:221`) reads
`resource` / `quantity` / `minQuality` / `count` / `nameInfo` / `options` and drops every node's
`context[]`; `parse_blueprint` (blueprints.rs:348) drops `tiers[].research` and `recipe.results`
and skips the dismantle record (no tiers, blueprints.rs:374). Nothing reads
`crafting/craftedproperties/`, `defaultBlueprintSelection`, or any `CrafterComponentParams`.
[game-refining](../../datasets/game-refining.md) copies three scalars from
`crafting/globalparams` (`parse`, `refining.rs:218`).

So a consumer that wants "what does quality 900 Corundum do to this shield" has to read raw
DataCore records, which are not in CI and not build-matched to the published datasets.

| Consumer | Needs |
|---|---|
| StarOrg Lab crafting page (draft spec, phase 2 blocked on this) | modifiers per slot, property names and units, fabricators and time multipliers, starter set, item cost to resource |
| StarOrg Lab loadout workbench (draft) | crafted stat ranges per component |
| [SCMCP](../../consumers/scmcp.md), [starorg-codex](../../consumers/starorg-codex.md) | "how do I get this blueprint" answers; they read `rewardedBy` today |
| [game-item-obtain](../../datasets/game-item-obtain.md) (this crate) | blueprint and material provenance (see [Item provenance](#item-provenance-owned-here)) |

## What the records contain

Dumps read, all on 2026-12-13:

| Dump | Build | Matches published |
|---|---|---|
| `sc-lab/starorg-lab/.tmp/records/live` (63,441 records) and `.tmp/dcb-live` | LIVE 4.10.201.48085 | yes, `data/` |
| `sc-lab/starorg-lab/.tmp/records/ptu` (66,644 records) | PTU 5.0.204.35660 | no: `data-ptu/` is 5.0.203.55743 |
| `.tmp/dcb-ptu` (no stamp; 5.0.202.46035 per [flight-model-blocks](flight-model-blocks.md)) | PTU 5.0.202.46035 | no |
| `extracted-data/`, `extracted-data-ptu/` | stamped 4.10.201.48085 / 5.0.203.55743 | partial trees: LIVE has blueprints but no fabricator entity; PTU has 4 crafting files and no blueprint |

No DataCore dump of the published PTU build is on disk. PTU counts below are 5.0.204 unless
marked; the published 1,704 blueprints sit between 5.0.202 (1,692) and 5.0.204 (1,712).

Crafting exists on LIVE as data: the same record types, the same modifier structures and both
station fabricators are in 4.10.201.48085. What LIVE lacks is listed under
[LIVE vs PTU](#live-vs-ptu). Whether players can craft on LIVE is not a records question.

### Slots and modifiers

`crafting/blueprints/crafting/**` (`CraftingBlueprintRecord`). Every craft record has exactly one
tier, `processSpecificData` `CraftingProcess_Creation`, a root `CraftingCost_Select` (the
"ASPECTS" node), slot `CraftingCost_Select` nodes at depth 1 and `CraftingCost_Resource` /
`CraftingCost_Item` leaves at depth 2. `optionalCosts` is empty on every record.

`context[]` on a cost node holds three types:

| Type | Fields | Where | LIVE | PTU |
|---|---|---|---|---|
| `CraftingCostContext_ResultGameplayPropertyModifiers` | `gameplayPropertyModifiers.gameplayPropertyModifiers[]` of `CraftingGameplayPropertyModifierCommon` `{gameplayPropertyRecord, valueRanges[]}` | slot node (depth 1); 10 on a leaf | 4,237 (4,227 + 10) | 4,325 (4,315 + 10) |
| `CraftingCostContext_ResultCompositionInclusion` | `option` `Include` / `Exclude` | root node only | 1,624 (37 `Exclude`) | 1,695 (68) |
| `CraftingCostContext_QuantityMultiplier` | `multiplier` 1.15 | 3 resource leaves (`BP_CRAFT_slaver_armor_medium_arms_01_01_01`, `_13`, `_15`) | 3 | 3 |

The 10 leaf-level modifier contexts are 6 `qrt_combat_medium_backpack` recipes and 4
`volt_rifle_energy_01` recipes, the same on both channels. 37 `context` arrays hold a single
`null` (5 slot nodes, 32 resource leaves, all `FPSArmours`).

`valueRanges[]` entries, two types:

- `CraftingGameplayPropertyModifierValueRange_Linear`: `startQuality`, `endQuality`,
  `modifierAtStart`, `modifierAtEnd`. A factor. LIVE 6,000, PTU 6,157.
- `CraftingGameplayPropertyModifierValueRange_LinearIntegerAdditive`: `startQuality`,
  `endQuality`, `additiveModifierAtStart`, `additiveModifierAtEnd`. 598 on both channels, all on
  `gpp_itemresource_powergeneration` ("Power Pips" in the string table). **Every one has
  `additiveModifierAtStart` equal to `additiveModifierAtEnd`**: they are step bands, not slopes.

Range layouts per modifier (LIVE / PTU):

| Layout | Type | Count |
|---|---|---|
| 0-1000 | Linear | 4,033 / 4,180 |
| 0-500, 501-1000 | Linear | 845 / 845 |
| one `null` entry, no range | none | 490 / 490 |
| 500-1000 only | Linear | 253 / 255 |
| 0-499, 500-1000 | Linear | 12 / 16 |
| 0-399, 400-899, 900-1000 (-1 / 0 / +1) | additive | 80 / 80 |
| 0-249, 250-499, 500-699, 700-899, 900-1000 (-2 / -1 / 0 / +1 / +2) | additive | 66 / 66 |
| seven bands, -3 to +3 | additive | 4 / 4 |

No modifier mixes the two types. Factor bounds per property: 0.8 to 1.2 for most; 0.6 to 1.4 for
the three recoil properties; 0.88 to 1.12 fire rate; 0.85 to 1.15 coolant; 0.9 to 1.1 shield
health, tractor distances, hull-scraping radius and speed. Three records
(`bp_craft_thp_light_legs_01_01_01`, `_03`, `_12`) have `gpp_armor_damagemitigation`
`modifierAtStart` 9.0 with `modifierAtEnd` 1.1: recorded as is, probably 0.9 mistyped.

The 490 modifiers without a range hold `valueRanges: [null]`, not an empty array: 484 on
`gpp_armor_damagemitigation`, 4 on `gpp_weapon_damage`, 1 each on the two temperature properties.
Whether that is a null pointer in the game data or a range type the dump tools cannot print is
not established; both `scripts/records.py` (Lab) and `dcb extract` print the same.

**Combination.** 953 LIVE (959 PTU) blueprints put the same property on more than one slot. No
field on the modifier, the list (`CraftingGameplayPropertyModifiers_List` is the only list type)
or the context says how several slots combine, and none says what happens outside every range
(the 500 / 501 gap, ranges starting at 500). Not in the records.

### Properties

`crafting/craftedproperties/*.json`, 29 `CraftingGameplayPropertyDef` on both channels:
`propertyName` (a string key: `@StatName_GPP_Shield_MaxHealth` = "Max. Shield Strength"),
`unitFormat` (a format-string key: `@StatUnits_Percent` = `%+.2f %%`; `@LOC_EMPTY` on 13),
`displayTransformation` (null on 21; `CraftingDisplayTransformation_Scale` `{scale}` on coolant
1e-6, quantum speed 1e-6, fuel 1000, tractor volume 1e-4; `ConvertFactorToPercentChange` /
`ConvertFactorToNegatedPercentChange` on recoil; a `_Sequence` on weapon damage) and
`nameOverrides[]` (one: weapon damage reads "Laser Power" for item type `WeaponMining`).

24 of the 29 are used by a recipe. Unused: `gpp_armor_radiationcapacity`,
`gpp_weapon_reloadspeed`, `gpp_weapon_spread`, `gpp_crafter_dismantleefficiency` and
`gpp_crafter_craftspeed` (LIVE file name; `gpp_crafter_crafttime` on PTU, same `propertyName`).

**Property to stat field (G6): not in the records.** No record outside `crafting/blueprints/`
references a `craftedproperties` file, on either channel (grep over the full dumps). The record
name and the display transformation are the only hints.

### Fabricators

`entities/basebuilding/interactables/basebuilding_interactables_itemfabricator_*.json`,
component `CrafterComponentParams`: `queues[]` of `CraftingQueueCoreParams` `{debugName,
blueprintCategoryAvailability{categories[]}, processTypeAvailability[6], maxJobsInProgress,
maxJobsWaiting}`, `maxJobsInHistory` 10. `AttachDef` type `Crafter`, size 1.

| Fabricator | Name | LIVE | PTU 5.0.202 | PTU 5.0.204 | Time modifier |
|---|---|---|---|---|---|
| `…_standard` | RediMake Item Fabricator | yes | yes | yes | none |
| `…_allianceaid` | RediMake Item Fabricator AA Support | yes | yes | yes | none |
| `…_vehicle_anvl_carrack` | RediMake "Anvil" Item Fabricator | no | yes | yes | 0.7 on `FPSArmours` |
| `…_vehicle_drak_kit_01` | RediMake "Drake" Item Fabricator | no | yes | yes | 0.7 on `FPSArmours` |
| `…_vehicle_anvl_auxilia` | key `crafting_machine_ItemFabricator_Vehicle_ANVL_Auxilia` | no | no | yes | 0.7 on `FPSArmours` |
| `…_vehicle_grin_mfc` | key `crafting_machine_ItemFabricator_Vehicle_Grin_MFC` | no | no | yes | 0.7 on `FPSWeapons` |

- Two queues each: "Create/Repair/Upgrade/Refine" (2 in progress, 4 waiting) and "Dismantle"
  (4 and 4), with separate category whitelists. The create whitelist has 17 distinct categories on
  every fabricator; on the two station machines they are the 15 a blueprint uses plus
  `FuseBattery` and `Medical`, which no blueprint uses (the four vehicle lists were counted,
  not compared name by name). The Alliance Aid lists five categories twice.
- PTU only: `baseCraftingTime` (1.0 everywhere) and `modifiers[]` of `CraftingModifierParams`
  `{modifierType: CraftingModifierType_Time{timeMultiplier}, modifierCondition:
  CraftingModifierCondition_BlueprintCategory{categories[]}}`.
- `basebuilding_interactables_fpscraftingbench_template` also has the component, with example
  categories only. Not a fabricator.
- **Carriers are in the records.** A vehicle's default loadout
  (`SItemPortLoadoutEntryParams`, `itemPortName: "hardpoint_fabricator"`) references the
  fabricator entity. PTU 5.0.204: `anvl_auxilia` (Auxilia), `anvl_carrack` and its variants
  (Carrack), `drak_clipper`, `drak_ironclad_assault` and their variants (Kit 01), `grin_mfc`
  (MFC). No LIVE vehicle references one.
- Not found: where the standard and Alliance Aid fabricators stand (no record references them;
  placement is in object containers), any size or output limit per machine, and how
  `craftTime`, `baseCraftingTime` and `timeMultiplier` combine.

### Global parameters and dismantling

`crafting/globalparams/craftingglobalparams.json` (`CraftingGlobalParams`), same on both
channels: `refiningQualityUnitMultiplier` 2.0, `defaultCompositionQuality` 500,
`dismantleBlacklistResources` (6), `dismantleBlacklistEntityClasses`
(`harvestable_mineral_1h_janalite`, `harvestable_ore_1h_saldyniumore`), and
`defaultBlueprintSelection` (`DefaultBlueprintSelection_Whitelist`) `blueprintRecords[]`: the
dismantle record plus 8 craft blueprints (`bp_craft_behr_pistol_ballistic_01`,
`bp_craft_behr_rifle_ballistic_01`, their two magazines, and the four
`bp_craft_cds_armor_light_*_01_01_01` pieces).

`crafting/blueprints/dismantle/globalgenericdismantle.json`: `GenericCraftingProcess_Dismantle`
`efficiency` 0.5, `dismantleTime` 15 s.

`tiers[].research` is non-null on 942 PTU tiers and every one is `CraftingResearch
{unlockRequirements: null, researchCosts: null}`. `recipe.results` is non-null on 71 and every
one is `{results: []}`. **Neither carries anything (G7).**

### Resource quality and item costs

- Quality sits on `ResourceType.properties[]` as `ResourceTypeCraftingData` (`qualityDistribution`,
  `qualityLocationOverride`, `qualityQuantization`, three record refs), read by `parse_quality`
  (`crates/sc-gamedata/src/domains/commodities.rs:401`). The downstream finding holds at record
  level: on LIVE `ResourceType.Iron` has `properties: []` and `ResourceType.Ore_Iron` has the
  data; on PTU both have it, pointing at the same three records. Published: 0 of 26 LIVE
  blueprint resources carry `quality`, 24 of 29 on PTU (not `Ouratite`, `Silicon`, `RMC`,
  `Widow`, `Elespo`); all 26 `refinedBy[].raw` records carry it on both.
- **Item cost to resource (G5) is in the records.** Every item a recipe asks for (11 LIVE, 15
  PTU) has a `ResourceContainer` component: `defaultComposition[].entry` (`ResourceType.Glacosite`
  for `harvestable_mineral_1h_glacosite`, `ResourceType.Ore_Saldynium` for
  `harvestable_ore_1h_saldyniumore`, `ResourceType.Carinite` for both carinite items),
  `capacity` (1,000 microSCU; 600 for `harvestable_degnous`; 1 SCU for the Valakkar fang) and
  `generateRandomQuality` (true except the fang).
- Refining yield and time: not in the files ([game-refining](../../datasets/game-refining.md),
  server-side). `refiningQualityUnitMultiplier` 2.0 is the only refining-quality number.
- Durability and wear: `SDegradationParams` / `SWearAccumulatorParams` on a crafted product hold
  no quality field, and no record ties quality to wear. `gpp_health_maxhealth` is the only link
  from quality to an item's health.

### Blueprint sources

| Source | Record path | Read today | LIVE | PTU 5.0.203 |
|---|---|---|---|---|
| Mission reward | `BlueprintRewards{blueprintPool, chance}` in `contracts/contractgenerator/**` (includes Wikelo's `thecollector`) | yes (`rewardedBy`) | 703 blueprints, 127 pools | 788, 167 |
| Scenario progress | `contracts/contractscenarios/rox_scenarioprogress.json`: `factionRewardTiers[].tierProgressions[].tierRewards[]{minPoints, blueprintPool[]}` | **no**: a plain path list under `STierReward`, not a `BlueprintRewards` object | 25 pools, 25 blueprints, none with another source | 25, 25 |
| Starter | `defaultBlueprintSelection.blueprintRecords[]` | no | 8 | 8 (1 also a mission reward) |
| Temporary | `MissionModifier_TemporaryBlueprint{blueprintPool}` (2, both in `thebackpocket`, names `tempBP` / `testIlya`) | no | 1 pool | 1 pool |
| Pool nothing references | `crafting/blueprintrewards/**` | pools listed | 24 pools, 26 blueprints | 29, 30 |
| No source in any record | | | 872 | 854 |

No loot table, shop or reputation record references a blueprint or a pool on either channel: the
only referrers outside `crafting/` are 49 (61 PTU) contract generator files and the one scenario
file. The 872 without a source are 595 `FPSArmours`, 87 `FPSWeapons` and 190 vehicle components
and guns.

## Dataset design

Extend `game-blueprints`. The modifiers hang on cost nodes, so a second dataset would need an
address for every node; fabricators, properties and rules are a few kilobytes and are useless
without the blueprints. One new filter: `**/entities/basebuilding/interactables/**`.

```json
{
  "_schema": "game-blueprints@1",
  "rules": {
    "defaultCompositionQuality": 500, "refiningQualityUnitMultiplier": 2,
    "dismantle": {"efficiency": 0.5, "timeSeconds": 15,
                  "blacklistResources": ["Quantanium", "Stileron"],
                  "blacklistItems": ["harvestable_mineral_1h_janalite", "harvestable_ore_1h_saldyniumore"]},
    "starterBlueprints": ["BP_CRAFT_behr_pistol_ballistic_01"]
  },
  "properties": [
    {"property": "gpp_shield_maxhealth", "recordName": "CraftingGameplayPropertyDef.GPP_Shield_MaxHealth",
     "name": "Max. Shield Strength", "nameKey": "StatName_GPP_Shield_MaxHealth", "used": 124},
    {"property": "gpp_quantum_speed", "name": "…", "nameKey": "StatName_GPP_Quantum_Speed",
     "unitKey": "StatUnit_MmPerSec", "unitFormat": "%.2f Mm/s",
     "display": [{"type": "Scale", "scale": 0.000001}], "used": 57}
  ],
  "fabricators": [
    {"class": "basebuilding_interactables_itemfabricator_vehicle_anvl_carrack",
     "name": "RediMake \"Anvil\" Item Fabricator", "nameKey": "crafting_machine_ItemFabricator_Vehicle_ANVL_Carrack",
     "baseCraftingTime": 1,
     "timeModifiers": [{"multiplier": 0.7, "categories": ["FPSArmours"]}],
     "queues": [{"name": "Create/Repair/Upgrade/Refine", "processTypes": [true, true, true, true, false, false],
                 "maxJobsInProgress": 2, "maxJobsWaiting": 4, "categories": ["FPSArmours", "FPSWeapons"]}],
     "carriedBy": ["anvl_carrack"]}
  ],
  "blueprints": [{
    "name": "5CA 'Akura'", "recordName": "CraftingBlueprintRecord.BP_CRAFT_SHLD_BEHR_S03_5CA_SCItem",
    "category": "VehicleComponentS3", "produces": "shld_behr_s03_5ca_scitem",
    "tiers": [{"craftTimeSeconds": 780, "costs": [{"kind": "choice", "count": 3, "label": "ASPECTS", "options": [
      {"kind": "choice", "count": 1, "label": "Shell", "slot": "SHELL", "labelKey": "crafting_ui_slotname_shell",
       "modifiers": [{"property": "gpp_health_maxhealth", "kind": "factor",
                      "ranges": [{"startQuality": 0, "endQuality": 500, "atStart": 0.8, "atEnd": 1},
                                 {"startQuality": 501, "endQuality": 1000, "atStart": 1, "atEnd": 1.2}]}],
       "options": [{"kind": "resource", "resource": "Iron", "scu": 1.2, "minQuality": 1}]},
      {"kind": "choice", "count": 1, "label": "Frequency Controller", "slot": "FREQUENCY CONTROLLER",
       "modifiers": [{"property": "gpp_shield_maxhealth", "kind": "factor",
                      "ranges": [{"startQuality": 0, "endQuality": 500, "atStart": 0.9, "atEnd": 1},
                                 {"startQuality": 501, "endQuality": 1000, "atStart": 1, "atEnd": 1.1}]}],
       "options": [{"kind": "item", "item": "harvestable_mineral_1h_glacosite", "quantity": 170, "minQuality": 1,
                    "resource": "Glacosite", "containerMicroScu": 1000, "randomQuality": true}]}]}]}]
  }]
}
```

- **`modifiers[]`** on any cost node that has the context (slot or leaf), in record order.
  `property` is the property record's file stem, the key of `properties[]`. `kind` is `factor`
  (`_Linear`) or `additive` (`_LinearIntegerAdditive`); `atStart` / `atEnd` are the record's two
  numbers under one name. A modifier whose only entry is `null` is written with `ranges: []` and
  `rangesNull: true`. Numbers are copied, the 9.0 included.
- **String-table keys** (`labelKey`, `nameKey`, `unitKey`) are published as the string table spells them, including a `,P` suffix (`crafting_ui_slotname_shell,P`), the crate-wide convention of `loc_key`; the examples above show them without the suffix for brevity. Consumers join on the published spelling.
- **`slot`** (`nameInfo.debugName`) and **`labelKey`** on choice nodes: the label is localized
  text, and the Lab URL state needs a key that does not change with the string table.
- **`composition: "Exclude"`** on a blueprint whose root context says so (omitted for `Include`),
  **`quantityMultiplier`** on the 3 leaves that have one. Meanings not established; published
  because they are per-blueprint facts a reader cannot get elsewhere.
- **`starter: true`** on the 8 blueprints, and the list in `rules.starterBlueprints`.
- **`resource`**, `containerMicroScu`, `randomQuality` on `item` nodes, from the item's
  `ResourceContainer`. Needs `prune` (blueprints.rs:479) to keep that component beside
  `AttachDef`, and the item resolved by file reference (not every cost item is under
  `carryables/`).
- **`properties[]`**: all 29, sorted by `property`. `display[]` is the transformation chain as
  type names with their scalar fields, `nameOverrides[]` as `{name, nameKey, itemTypes[]}`,
  `used` the number of modifiers naming it. No `stat` field: see below.
- **`fabricators[]`**: entities named `…itemfabricator_*` with a `CrafterComponentParams`.
  `categories` de-duplicated, record order kept. `carriedBy[]` lists vehicles whose default
  loadout holds the entity. Published [game-ships](../../datasets/game-ships.md) (PTU
  5.0.203.55743) does not mention a fabricator anywhere, so either the ships domain publishes
  the `hardpoint_fabricator` port and a post-pass joins it (as `item_obtain.rs` does for its
  joins), or this domain loads vehicle records pruned to their default loadout.
- **`rules`** repeats the three `game-refining` `settings` values and adds the dismantle record.
  `game-refining.settings` stays as it is.
- `summary` gains `withModifiers`, `modifiers`, `modifiersWithoutRanges`, `propertiesUsed`,
  `fabricators`, `starter`.

### Schema and back-compat

Every change is an added optional field or top-level key, so by the
[bump rule](dump-reuse.md#b-_schema-per-dataset) `game-blueprints` stays `@1`. Readers, from a
read-only grep of the sibling checkouts on 2026-12-13:

| Consumer | Reads | Effect |
|---|---|---|
| [SCMCP](../../consumers/scmcp.md) | `src/itemfinder.ts:68`, `src/vendor/sc-gamedata/obtain.ts` (`name`, `displayName`, `produces`, `rewardedBy[]`); `src/versions.ts:38` diffs `blueprints` | none on values; the first diff after publish reports a change on about 1,560 blueprints |
| [starorg-codex](../../consumers/starorg-codex.md) | `crates/starorg-mcp/src/prebuilt.rs:206`: `schemas: &[1]`, needs `blueprints`, `rewardPools`, `resourceUse`, `summary`; `BlueprintLike` (`query/obtain.rs:56`) has no `deny_unknown_fields` | none while `@1` |
| StarOrg Lab | `scripts/build_ttk.py:101` (which records a blueprint names); the crafting baker (draft) | none |
| this crate | `item_obtain.rs`, `item_tags.rs:291`, `resource_chain.rs`, `query/obtain.rs` | none; `resource_chain.rs` walks cost nodes by `kind` |
| MCsim, Bindscape, sc-telemetry, snares, hullprint | no reader | none |

Size: 5,783 modifiers on LIVE at roughly 150 bytes each is about 0.9 MB on a 3.27 MB file.
Measure with `publish-dry`. If the owner wants the file smaller, the fallback is a top-level
`modifierSets[]` with nodes pointing at an index (the 5,783 modifiers have few distinct range
sets); that is a retyping of nothing published, so still no bump.

## Game data and model choices

The extractor publishes what the records say and stops there.

| Downstream choice | Extractor |
|---|---|
| M1 interpolation inside a range | publishes the two ends; the type name says linear. Additive bands are constant on every record today, so no rounding rule is needed; a guard fails if a sloped one appears |
| M2 quality outside every range, `rangesNull` | publishes the gap as it is. Consumer choice; needs a craft test |
| M3 same property on several slots | publishes each slot's modifier. No combined value, no `combine` field. Needs a craft test |
| M4 which material's quality drives a slot | publishes where the context sits (slot or leaf). Mixed-quality stacks: craft test |
| M5 / G6 property to stat field | not in the records. Stays a consumer table; `display[]` and the unit are the only data hints |
| M6 stock item quality | publishes `defaultCompositionQuality` 500, no claim about shop items |
| M7 time on a fabricator | publishes `craftTimeSeconds`, `baseCraftingTime`, `timeModifiers`; no product |
| M8 chance per completion | unchanged (`chance`, `weight`, `poolWeight`) |
| M9, M10 quality shares, refined = raw | unchanged; [game-commodities](../../datasets/game-commodities.md) |

In-game craft tests that would settle them: (1) one two-slot shield with known qualities on
each slot, read the stat (M3); (2) a slot fed at quality 500 and 501, and below a range that
starts at 500 (M2); (3) one power plant per band edge (249 / 250) for the pip steps; (4) a craft
at 500 against the shop item (M6); (5) one job on a Carrack fabricator against the station one
(M7). Results go in the Lab spec and, if they hold, in `_assumptions` here as cited tests, never
as new fields.

## Item provenance (owned here)

Both this spec and [wikelo-trades-data](wikelo-trades-data.md) need "where does this item come
from". This spec owns the change; the Wikelo spec lists its needs and points here.

What [game-item-obtain](../../datasets/game-item-obtain.md) links today (LIVE, 6,197 items):

| Link | Rows | Gap |
|---|---|---|
| Loot areas and tables (`loot`, `otherTables`) | 3,904 / 1,724 items | estimates; spawn-with rules and event archetypes unread (dataset note) |
| NPC worn gear (`wornBy`) | 2,407 | 40 gear classes have no item row |
| Contract item awards (`contractAwards`) | 88 | vehicle awards dropped (41) |
| Wikelo (`wikelo`) | 112 | 42 of 153 reward classes (47 of 158 PTU) not listed: ships, ATLS suits |
| Blueprints (`blueprints`) | 1,630 | recipe only; no blueprint source row beyond `rewardContracts` |
| Mined or harvested | none | `harvestable_mineral_1h_carinite` has `eligibility` and nothing else |
| Shops | none | inventories are server-side ([game-shops](../../datasets/game-shops.md) is the rulebook only) |
| Creature drops | none | not read anywhere |

Planned, in `item_obtain.rs` (derived, no new record read beyond the `ResourceContainer` above):

1. `mined` rows: item → `resource` (from the cost-item link, widened to every item with a
   one-entry `defaultComposition`) → [game-commodities](../../datasets/game-commodities.md)
   `minedAs` / `minedAt` and [game-mining-spawns](../../datasets/game-mining-spawns.md) `ores`.
2. Vehicle classes as rows (key and name from [game-ships](../../datasets/game-ships.md)), so
   Wikelo and contract ship rewards stop being dropped.
3. `blueprints[].sources`: `mission`, `scenario`, `starter`, `wikelo`, or none, from the fields
   this spec adds.

Shops and creature drops stay out: the first is not in the files, the second needs a record
survey nobody has done.

## LIVE vs PTU

- LIVE 4.10.201.48085 has everything above except: `baseCraftingTime` and `modifiers` on the
  crafter component, the four vehicle fabricators and their carriers, quality on refined
  resources, the `Utility` category (7 blueprints) and `harvestable_degnous` / `pouchweed` /
  Valakkar-fang item costs. Fields absent in a channel are omitted, never zero-filled.
- Coverage:

| | LIVE 4.10.201.48085 | PTU 5.0.202.46035 | PTU 5.0.204.35660 |
|---|---|---|---|
| Craft blueprints | 1,634 | 1,692 | 1,712 |
| With a modifier context / with at least one real range | 1,569 / 1,563 | 1,591 / 1,585 | 1,601 / 1,595 |
| Modifiers | 5,783 | 5,882 | 5,936 |
| Categories with modifiers / all | 13 / 14 | 13 / 14 | 14 / 15 |
| Distinct properties used / defined | 24 / 29 | | 24 / 29 |
| Same property on more than one slot | 953 | 957 | 959 |
| Fabricators | 2 | 4 | 6 |

  Without a real range: all `MissionItem` blueprints, 10 `VehicleComponentS0`, 20 `FPSArmours`,
  37 (LIVE) or 71 (PTU) `FPSWeapons` and, on PTU, 6 of the 7 `Utility` records.
- The published PTU build (5.0.203.55743) has no dump on disk. Phase 1's first run gives its
  counts; the guards below are set from that run, not from 5.0.204.
- The domain reads both channels with one code path. PTU-only fields get a row in
  [live-vs-ptu](../../datacore/live-vs-ptu.md), which already lists `baseCraftingTime` and
  `modifiers`.

## Tests

In `crates/sc-gamedata/src/domains/blueprints.rs` (`mod tests`), unless noted:

1. **Shield fixture** (trimmed real `BP_CRAFT_SHLD_BEHR_S03_5CA_SCItem`): three slots; `SHELL`
   has `gpp_health_maxhealth` factor 0-500 0.8 → 1.0 and 501-1000 1.0 → 1.2; `FIELD ARRAY` and
   `FREQUENCY CONTROLLER` each `gpp_shield_maxhealth` 0.9 → 1.0 → 1.1; the Glacosite item node
   carries `resource: "Glacosite"`. Existing fields unchanged (780 s, 1.2 SCU Iron, 170 items).
2. **Power plant fixture** (`BP_CRAFT_POWR_ACOM_S01_LumaCore_SCItem`): `kind: "additive"`, five
   bands -2 / -1 / 0 / +1 / +2 at 0-249 … 900-1000.
3. **Null range**: `valueRanges: [null]` gives `ranges: []`, `rangesNull: true`; a `null` in
   `context[]` is skipped without dropping the node.
4. **Leaf context** (`bp_craft_volt_rifle_energy_01`): the modifier is written on the leaf.
5. **Starter**: `BP_CRAFT_behr_rifle_ballistic_01` has `starter: true`; the dismantle record in
   the same list produces no blueprint and fills `rules.dismantle`.
6. **Fabricator fixture** (Carrack): two queues, 0.7 on `FPSArmours`; a LIVE-shaped component
   without `baseCraftingTime` writes neither key.
7. **Guards, real archives** (`tests/live.rs`, per installed channel): modifier count and
   blueprints-with-modifiers within 2 % of the table above; every `modifiers[].property` is in
   `properties[]`; every additive range has `atStart == atEnd`; `research` and `recipe.results`
   carry nothing (a non-null `unlockRequirements`, `researchCosts` or a non-empty `results` fails
   with the blueprint's name, so G7 is re-opened by the data, not by memory); no cost-node context
   type other than the three known; at least 2 fabricators.
8. `pipeline::tests::every_domain_stamps_its_schema_after_build` unchanged (`@1`).

## Phases

| Phase | Work | Closes |
|---|---|---|
| 1 | `modifiers[]`, `slot`, `labelKey`, `composition`, `quantityMultiplier` in `parse_cost`; `properties[]`; `summary`; tests 1-4, 7, 8 | G1, G2 |
| 2 | `rules` (global params, dismantle), `starter`; item-node `resource`; scenario-progress pools as a `rewardedBy`-like `scenarioRewards[]` (`scenario`, `minPoints`, `pool`); tests 5, 7 | G4, G5 |
| 3 | `fabricators[]` with the new filter, `carriedBy` by whichever route is chosen; test 6 | G3 |
| 4 | [Item provenance](#item-provenance-owned-here) in `item_obtain.rs` | the provenance needs of both specs |
| 5 | Truth notes from the diff ([game-blueprints](../../datasets/game-blueprints.md): its line references are stale, `parse_blueprint` is at 348; [live-vs-ptu](../../datacore/live-vs-ptu.md); changelog), `publish-dry`, publish LIVE and PTU as new revisions | Lab phase 2 unblocked, bake moves to CI |

Not closable by the extractor: **G6** (no record links a property to a stat field) and the
combination, gap and rounding questions (M1 to M4, M6, M7). **G7** is closed as empty: nothing
to decode, guarded by test 7.

## Open questions

- Inline `modifiers[]` (about +0.9 MB) or `modifierSets[]` by index? Decide from `publish-dry`.
- Are the 490 `[null]` ranges real nulls? A look at the DataCore pointer table for one record
  (`bp_craft_vgl_utility_light_legs_01_04_01`) would say.
- Publish the 9.0 as recorded (as specced) or flag it in `_assumptions`?
- `carriedBy`: publish the `hardpoint_fabricator` port in `game-ships` and join, or load pruned
  vehicle records in this domain?
- `fabricators[]` here, or `carriedBy` only and the machines in
  [game-ship-components](../../datasets/game-ship-components.md)? They are not ship components by
  `AttachDef` type (`Crafter`).
- Where do the 872 blueprints without a source come from? Candidates nobody has checked: armour
  colour variants unlocked with their base piece, entitlements, server-side grants.
- Scenario-progress rewards: fold into `rewardedBy` with a `scenario` field, or keep
  `scenarioRewards[]` apart (as specced) since they are point thresholds, not completions?
- Should `rules` move the three `game-refining.settings` values here and leave a pointer, or
  duplicate (as specced)?
- Which PTU build do the guards pin, given PTU moves every few days?

## Related asks, not in this spec

- `crafting/legacy/` (34 recipes, 5 lists, the salvage filler station): unread, meaning not
  established.
- Dismantle returns per blueprint: `efficiency` 0.5 is published by phase 2; how it applies per
  node and what `composition: "Exclude"` does to it are not in the records.
- Refining yield, cost and time per method: server-side.
- The 4 blueprints without a `displayName` and the 22 `rewardedBy` rows with an empty
  `generator` ([game-blueprints](../../datasets/game-blueprints.md) parse gaps).
- `blueprintPoolDisplayName` / `useFirstElementAsDisplayName` on PTU pools
  ([live-vs-ptu](../../datacore/live-vs-ptu.md)): unread.

## Related

- [game-blueprints](../../datasets/game-blueprints.md): the dataset this extends
- [game-commodities](../../datasets/game-commodities.md): resource quality
- [game-refining](../../datasets/game-refining.md): the three settings repeated in `rules`
- [game-item-obtain](../../datasets/game-item-obtain.md): where the provenance rows land
- [wikelo-trades-data](wikelo-trades-data.md): the sibling spec that reuses the provenance section
- [dump-reuse](dump-reuse.md): `_schema` bump rule and revisions
- [live-vs-ptu](../../datacore/live-vs-ptu.md): PTU-only crafting fields
- [backlog](../next/backlog.md): where this is queued
