---
title: game-wikelo-trades (game-wikelo-trades.json)
tags: [docs, datasets]
updated: 2026-11-30
---

# game-wikelo-trades (game-wikelo-trades.json)

Wikelo Emporium barter trades. Internally Wikelo is "TheCollector": a trade is a `ContractTemplate` whose objective handler lists `HaulingOrder_EntityClass` hand-ins, joined to the collector's contract generator for what it pays out. On LIVE 4.10.201.48085 it holds 90 trades (53 template trades, 37 contract trades) asking for 120 distinct items in total; PTU 5.0.202.46035 holds 95 asking for 122. The file is 92,614 bytes minified (`jq -c . | wc -c`, `_schema` included).

## Source

- DataCore, filters at `crates/sc-gamedata/src/domains/wikelo.rs:621`:
  - `ContractTemplate` records under `**/contracts/contracttemplates/**` whose record name or path contains `thecollector` (wikelo.rs:653).
  - The generator `contracts/contractgenerator/thecollector.json`: every nested `Contract` (`debugName`, `template`, `contractResults`), read by `collector_contracts` (wikelo.rs:390).
- Code: `collect_hauling_orders` (wikelo.rs:529), `split_record_name` (wikelo.rs:565), `parse_wikelo_trade` (wikelo.rs:580), `contract_rewards` (wikelo.rs:251), `with_rewards` (wikelo.rs:433), `reward_mismatch` (wikelo.rs:496), `Domain::parse` (wikelo.rs:637).
- Derives from no other dataset. [game-item-obtain](game-item-obtain.md) reads it (`crates/sc-gamedata/src/item_obtain.rs:596`).

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_schema`, `_assumptions[2]`, `trades[]`, `totalDemand{}`, `totalResourceDemand{}`, `summary{}`.

**Two kinds of trade** ([since 2026-11-30](../plans/specs/dump-enhancements.md#progress-2026-11-30-10-and-5-extended-f453fcefc-published-live-r8-ptu-r4)). A *template trade* is a `ContractTemplate` with its own hauling orders (53 on both channels). A *contract trade* (`source: "contract"`) is a generator `Contract` that runs the shared template `itemresourcegathering_thecollector` (or one of the three `thecollector_forfavours_*` templates) and sets its own hand-ins in `paramOverrides.propertyOverrides[]` (`missionVariableName: "HaulingOverride"`, `MissionPropertyValue_HaulingOrders`): 37 on LIVE 4.10.201.48085, 42 on PTU 5.0.202.46035 (adds Ironclad Assault and Base, Pitbull, Starlite, Tiburon). Most vehicle trades are contract trades. Before this they were missing and listed only in `summary.contractsWithoutTemplateTrade`.

`name` is not unique: `TheCollector_FoodOrder` is both a template trade and a contract trade, with different hand-ins. **Key rows by `id`** (template record GUID or contract `id`), which is unique. `_schema: "game-wikelo-trades@1"` follows `_build` ([since tags 4.10.201.48085 / 5.0.202.35026](../plans/specs/dump-reuse.md#b-_schema-per-dataset)).

`totalDemand`: `{ <item entity class>: sum of hand-in amount over all trades }`, largest first. 120 keys on LIVE, 122 on PTU (`carryable_1h_cy_banu_favour_wikelo` 738, `carryable_1h_cy_physical_currency_scrip_merc_1` 310, `harvestable_mineral_1h_carinite` 295 …).

`totalResourceDemand`: `{ <resource type>: sum of SCU }` over resource hand-ins (`Savrilium` 48 from Apollo Triage, `Quantanium` 24 from Polaris Parts). Kept apart from `totalDemand`, which counts units.

`summary` (LIVE 4.10.201.48085, after 2026-11-30; PTU 5.0.202.46035 in brackets where it differs):

| Key | Value | Meaning |
|---|---|---|
| `trades` | 90 (95) | Template trades (53) plus contract trades |
| `collectorRecordsWithoutHandIns` | 16 | Collector templates without hauling orders ("flow or intro scaffolding") |
| `distinctItemsRequested` | 120 (122) | Keys of `totalDemand` (76 before contract trades) |
| `withAwardedReward` | 87 (92) | Trades with a reward read from a contract |
| `withInferredRewardOnly` | 3 | Trades whose only reward is the record-name guess (`TheCollector_FoodOrder` contract is the third) |
| `withRepRewards` | 61 | Trades with a reputation result |
| `fromContracts` | 37 (42) | Contract trades. Its presence says the extractor writes them |
| `rewardMismatch[]` | 1 | `{trade, inferred, awarded[]}`: `TheCollector_Vehicles_Sprirt_C1` (the record name misspells "Spirit"), awarded `crus_spirit_c1_civilian`. Template trades only |
| `contractsWithoutTemplateTrade[]` | 37 (42) names | Generator contracts whose template is no trade. Unchanged meaning: every name here that lists hand-ins is now a contract trade |

### `trades[]`

| Field | Type | Meaning | Units/range | Source |
|---|---|---|---|---|
| `name` | string | Template short name, or the contract's `debugName` | | record / `debugName` |
| `recordName` | string | `ContractTemplate.<short>`, or `ContractGenerator.TheCollector` for a contract trade | | record |
| `id` | string | Template record GUID, or the contract's `id`. Unique | | `_RecordId_` / `id` |
| `category` | string? | Second `_`-part of a `TheCollector_…` name (`Vehicles` 25, `Vehicle` 17, `GG` 6, `Recipie` 6 …); absent on 19 | | record name |
| `rewardInferred` | string? | Rest of the record name (`Polaris`), the fallback reward | on 85 | record name (heuristic) |
| `handIns[]` | `{amount?, maxAmount?, item, kind?}` | What to deliver | 387 hand-ins LIVE, 398 PTU | `HaulingOrder_EntityClass` (template), `HaulingOrderContent_EntityClass` / `_Resource` (contract) |
| `handIns[].item` | string | Entity class file stem, or for `kind: "resource"` the resource type (`Savrilium`) | | `entityClass` / `resource` |
| `handIns[].amount` | number? | `minAmount` (`minSCU`) when > 0, else `maxAmount` (`maxSCU`) | count, or SCU for a resource | |
| `handIns[].maxAmount` | number? | Upper bound when non-zero and different from the lower | on none on LIVE or PTU (contracts write `maxAmount: 0` on 76 rows, read as unset) | |
| `handIns[].kind` | string? | `"resource"`: `item` is a resource type, amounts are SCU. Absent for an entity | 2 rows | `HaulingOrderContent_Resource` |
| `contracts` | string[]? | `debugName`s of generator contracts running this template | on 89 | generator `Contract.template` |
| `rewards[]` | `{item, amount?, weighting?, source}` | What the trade pays | | see below |
| `rewards[].item` | string | Entity class file stem | | `entityClass` |
| `rewards[].amount` | number? | `amount` / `amountToAward` | count; on 164 of 167 rows | `ContractResult_Item` / `ItemAwardEntityClass` |
| `rewards[].weighting` | number? | Weight of an `ItemAwardWeightings` choice | on 113 of 167 rows | `weighting` |
| `rewards[].source` | string | `award` from the contract, `inferred` from the record name | | domain |
| `repRewards[]` | object[]? | [Reputation results of the contracts](../plans/specs/cross-dataset-derivations.md#d2-missions-joined-to-reputation-starmap-and-law) (see `_assumptions[0]`) | on 61 | `ContractResult_LegacyReputation` |
| `source` | string? | `"contract"` on contract trades; absent on template trades | | domain |
| `template` | string? | Contract trades: the template file the contract runs (`itemresourcegathering_thecollector`) | | `Contract.template` |
| `titleKey`, `title` | string? | The contract's `Title` override and its English text ("Tiburon? You want?"). Template trades take it from the first contract that runs them | on 89 (94) | `stringParamOverrides` |
| `descriptionKey` | string? | The contract's `Description` override. The text is in [game-strings-english](game-strings-english.md), not copied here (prose) | | `stringParamOverrides` |
| `maxPerPlayer` | number? | `generationParams.maxInstancesPerPlayer`: 1 on all but one contract (-1) | | `generationParams` |
| `blueprintRewards[]` | `{pool, chance?, missionResults?}`? | `BlueprintRewards` results: `pool` is the `BlueprintPoolRecord` short name, which [game-blueprints](game-blueprints.md) `rewardPools[].name` expands to blueprints | on 8 (13) | `contractResults` |
| `notForRelease` | bool? | The contract's `notForRelease`, only when true | on 3: `CollectorBlueprintFlowTest`, `TheCollector_F55(DO_NOT_USE_NOW_LOOT)`, `TheCollector_ICanSee(DO_NOT_USE_NOW_LOOT)` | `Contract.notForRelease` |

Example, a contract trade (PTU 5.0.202.46035, `blueprintRewards` trimmed to one):

```json
{"name":"TheCollector_Vehicle_Tiburon","recordName":"ContractGenerator.TheCollector","id":"1dcfe63d-c3bd-4d07-8f3f-8f37e5e13934",
 "category":"Vehicle","rewardInferred":"Tiburon",
 "handIns":[{"amount":11,"item":"carryable_2h_cy_collectormaterial_003"},{"amount":11,"item":"carryable_2h_cy_collectormaterial_006"}],
 "contracts":["TheCollector_Vehicle_Tiburon"],
 "rewards":[{"item":"aegs_tiburon_collector_military","amount":1,"source":"award"}],
 "repRewards":[...],
 "source":"contract","template":"itemresourcegathering_thecollector",
 "titleKey":"@TheCollector_Recipes_Title_Tiburon","title":"Tiburon? You want?","descriptionKey":"@TheCollector_Recipes_Desc_Tiburon",
 "maxPerPlayer":1,
 "blueprintRewards":[{"pool":"BP_REWARD_CollectorMaterial_003","chance":1,"missionResults":[false,true,false,false,false]}]}
```

The reward is the ship itself; no Tiburon blueprint exists. The two hand-ins are crafted ([game-blueprints](game-blueprints.md) `BP_CRAFT_Carryable_2H_CY_CollectorMaterial_003` and `_006`), and the trade grants those two blueprints.

Example, a template trade (real):

```json
{"name":"ItemResourceGathering_Recipe_TheCollector_Lightnin_KopSkull",
 "recordName":"ContractTemplate.ItemResourceGathering_Recipe_TheCollector_Lightnin_KopSkull",
 "id":"f6e9c747-40a9-4e78-814d-8bf4b7dc48dc",
 "handIns":[{"amount":10,"item":"harvestable_mineral_1h_carinite"},{"amount":20,"item":"harvestable_ore_1h_jacliumore"},
            {"amount":15,"item":"harvestable_ore_1h_saldyniumore"},{"amount":20,"item":"harvestable_trophy_1h_kopionhorn_tundra"},
            {"amount":1,"item":"volt_rifle_energy_01"}],
 "contracts":["TheCollector_OrbVolt_KopSkull"],
 "rewards":[{"item":"volt_rifle_energy_01_collector02","amount":1,"source":"award"},
            {"item":"volt_rifle_energy_01_mag","amount":20,"source":"award"}]}
```

## Derived, estimated and curated values

- `category` and `rewardInferred` are parsed from the record name (`split_record_name`), not read from a field. `rewards[]` with `source: "inferred"` comes from that name and names no entity class. Only 3 trades rely on it (`summary.withInferredRewardOnly`).
- `rewardMismatch` is a check by word overlap between the name and the awarded class (wikelo.rs:496).
- Only success results count: a result whose `missionResults[0]` is not `true` is skipped (wikelo.rs:260).
- `totalDemand` adds `amount` and ignores `maxAmount`; resource hand-ins go to `totalResourceDemand` instead.
- `_assumptions[1]`: that a `HaulingOverride` replaces the template's orders is inferred (the shared template carries none). `blueprintRewards[].missionResults` has the second flag set on every collector contract and never the first, so when in a trade a blueprint is granted (on accepting, or on an outcome other than success) is **not stated**. Item rewards keep the success-only rule.
- A contract trade's `rewardInferred` drops the leading category word (`Vehicle Tiburon` → `Tiburon`); template trades keep theirs unchanged (`TheCollector_Vehicle_ATLS_IKTI` → `Vehicle ATLS IKTI`).

## Redaction

Nothing (no `PROSE_FIELDS` entry).

## Consumers

- **[starorg-codex](../consumers/starorg-codex.md)** (`dev`): `crates/starorg-mcp/src/prebuilt.rs:236` needs `trades`, `totalDemand`, `summary` and type-checks `trades` as `WikeloTradeLike` (`prebuilt.rs:184`); `crates/starorg-mcp/src/tools.rs:532` loads `trades` for reward lookups.
- **[SCMCP](../consumers/scmcp.md)**: `src/itemfinder.ts:69`/`:150` loads `trades`; `src/vendor/sc-gamedata/obtain.ts:53` reads `name` and `rewardInferred` (`:552` matches the squashed `rewardInferred` to an item name); `src/versions.ts:44` diffs `trades`.
- **sc-gamedata** `crates/sc-gamedata/src/item_obtain.rs:255` (`wikelo_rows`): `rewards[].item`, `amount`, `source` and the trade `name` for [game-item-obtain](game-item-obtain.md) `wikelo[]` rows.
- Contracts: `_build` equals the tag; `_schema` stem `game-wikelo-trades`, present since tags 4.10.201.48085 / 5.0.202.35026 ([consumer-datasets](../plans/specs/consumer-datasets.md)).

## Derivable data

What the collector generator (`~/git/sc-gamedata/extracted-data/libs/foundry/records/contracts/contractgenerator/thecollector.json`, 89 `Contract`s; that file is dated 2026-11-14, so re-check it against a fresh extract) carries beyond what the domain reads:

- **Hand-ins set by override** (read since 2026-11-30: contract trades): 36 contracts (33 run the shared template `itemresourcegathering_thecollector`, 3 run `thecollector_forfavours_caranite`/`_scripcouncil`/`_scripmerc`) set their hand-ins in `paramOverrides.propertyOverrides[].value.haulingOrderContent[]` as `HaulingOrderContent_EntityClass` (a different `_Type_` from the `HaulingOrder_EntityClass` the domain looks for): 150 hand-ins over 73 distinct items. Example: `TheCollector_Vehicle_Super_Idris` asks 50 × `carryable_1h_cy_banu_favour_wikelo`, 50 × `harvestable_mineral_1h_carinite`, 30 × `carryable_2h_fl_vlk_pearl_irradiated_super_01` … and awards `aegs_idris_p_collector_military`. They are 36 of the 37 `contractsWithoutTemplateTrade`; the 37th, `TheCollector_Favours_PolarisParts`, carries no hand-in override. Reading them would add most vehicle trades with their real costs, and fix `totalDemand`.
- **Reputation per trade**: 61 `ContractResult_LegacyReputation` results with `SReputationAmountParams` (scope `reputationscope_wikelo`, reward e.g. `wikelo_25` = 25). Read as `repRewards[]` `{faction, scope, amount, missionResults}`, with `amount` resolved from the reward record (e.g. `FactionReputation_Wikelo`, `Wikelo`, 10); [game-reputation](game-reputation.md) itself does not list those reward records.
- **Blueprint rewards** (read since 2026-11-30: `blueprintRewards`): 15 `BlueprintRewards` results (`chance`, `blueprintPool`, e.g. `crafting/blueprintrewards/collectorwikelo/bp_reward_vgl_flightsuit_helmet_01_02_01.json`). [game-blueprints](game-blueprints.md) may already cover them; not checked here.
- **Prerequisites**: `additionalPrerequisites[]` with `ContractPrerequisite_CompletedContractTags` (6) and `ContractPrerequisite_Reputation` (2): which trades unlock after others or at a Wikelo rank.
- **Availability**: `notForRelease`/`workInProgress` (18 contracts flagged; names like `TheCollector_F55(DO_NOT_USE_NOW_LOOT)`), `contractLifeTime{instanceLifeTime, instanceLifeTimeVariation}` (10 and 5 in the first contract; unit not stated), `required_active_scenarios`, `generationParams`.

Values computable by combining datasets:

- Display names for every `item` and reward by joining entity classes with [game-item-tags](game-item-tags.md) / [game-ships](game-ships.md). Consumer: SCMCP, starorg-codex.
- Where each requested item comes from (loot, shops, mining) by joining `handIns[].item` with [game-item-obtain](game-item-obtain.md), giving a cost-to-complete per trade. Estimate if prices or drop odds are combined.
- Reverse link item → trades that ask for it (the per-trade part of `totalDemand`).

Parse gaps:

- Prerequisites (`additionalPrerequisites[]`, 8 contracts: completed-contract tags and Wikelo rank) are not read; their tags are bare GUIDs.
- `notForRelease` is read for contract trades only; a template trade whose contracts are flagged does not carry it. `workInProgress` is not read.
- `category` mixes spellings and codenames (`Vehicles`/`Vehicle`, `Recipie`, `AD`/`AD2`), since it is taken from record names.

Related specs: [dump-enhancements](../plans/specs/dump-enhancements.md) (item 10, built), [dump-reuse](../plans/specs/dump-reuse.md).

## Related

- [game-item-obtain](game-item-obtain.md): reads `trades[].rewards[]` for its `wikelo[]` rows
- [game-blueprints](game-blueprints.md): expands `blueprintRewards[].pool` and crafts the collector-material hand-ins
- [game-reputation](game-reputation.md): reputation ranks; notes the Wikelo scope ladder and the reward amounts behind `repRewards[]`, which it does not read
- [game-strings-english](game-strings-english.md): the string table behind `titleKey` and `descriptionKey`
- [datacore README](../datacore/README.md#folders-a-dataset-reads): the `contracts`, `crafting`, `reputation` and `factions` folders this dataset reads
- [live-vs-ptu](../datacore/live-vs-ptu.md#headlines): PTU contract changes (scoped contracts, `LocalContractGeneratorParams`)
- [dump-enhancements item 10](../plans/specs/dump-enhancements.md#10-wikelo-reward-resolved-at-parse-time): rewards resolved at parse time
- [cross-dataset-derivations D2](../plans/specs/cross-dataset-derivations.md#d2-missions-joined-to-reputation-starmap-and-law): built `repRewards[]`
- [backlog](../plans/next/backlog.md): Wikelo leftovers (prerequisites, blueprint grant timing, cost-to-complete)
- [changelog](../changelog.md#2026-11-30): contract trades added
