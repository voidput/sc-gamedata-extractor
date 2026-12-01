---
title: game-missions (game-missions.json)
tags: [docs, datasets]
updated: 2026-11-30
---

# game-missions (game-missions.json)

Every `MissionBrokerEntry` record, the contracts the mobiGlas contract manager offers: title, giver, type, difficulty, payout, buy-in and the lawful flag, with string-table keys. Developer and test entries are kept and flagged `notForRelease`. Since the [D2 joins](../plans/specs/cross-dataset-derivations.md#d2-missions-joined-to-reputation-starmap-and-law) it also carries, per mission, the reputation needed and gained, the crime-stat range, where it is offered, the giver record, chains, partial payouts, the subsumption module and the items it spawns or hauls. On LIVE 4.10.201.48085 it holds 2584 missions (1978 live, 606 `notForRelease`). The file in `data/` is 3,040,020 bytes minified (`jq -c . | wc -c`, `_schema` included); with `description` stripped [as publish does](README.md#redaction), `build.json` of LIVE r8 lists 2,043,667 bytes.

## Source

- DataCore: `MissionBrokerEntry` records under `**/missionbroker/**` (filter, `crates/sc-gamedata/src/domains/missions.rs:760`).
- String table for `title`, `missionGiver` and `description`.
- Code: `parse_mission` (missions.rs:239), `Domain::parse` (missions.rs:780).
- Derives from no other dataset file. The joins resolve records of the same extract (reputation scopes and reward amounts, `MissionGiver`, `FactionReputation`, starmap and jurisdiction records), naming places as [game-starmap](game-starmap.md) and [game-law](game-law.md) do and standings as [game-reputation](game-reputation.md) does (module doc, missions.rs:11-22).

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_schema`, `_assumptions[2]`, `missions[]`, `byGiver{}`, `summary{}`, `requiresSets[]`, `repRewardsSets[]`, `givers{}`, `factions{}`, `places{}`, `localities{}`, `partialPayouts[]`, `usedByMissions{}`. `_schema: "game-missions@1"` follows `_build` ([since tags 4.10.201.48085 / 5.0.202.35026](../plans/specs/dump-reuse.md#b-_schema-per-dataset)).

`summary` (LIVE): `missions` 2584, `live` 1978, `notForRelease` 606, `withPayout` 1858 (live with `reward` > 0), `medianReward` 17500, `maxReward` 500000 (both over live paying missions, all currencies mixed), and `links{}`: missions carrying each join (`requires` 1570, `repRewards` 1801, `wantedLevel` 2584, `offeredAt` 1836, `locality` 407, `giverRecord` 1459, `chain` 423, `partialPayout` 849, `module` 2574, `spawnsItems` 135, `haulingItems` 853, plus giver-name and giver-faction counts).

Lookup tables (values that repeat across missions are listed once and pointed at by index or name):

- `requiresSets[]` (169): lists of `{faction, scope, comparison, standing}`, the `reputationRequirements.expression` terms; `standing` is a [game-reputation](game-reputation.md) `recordName`.
- `repRewardsSets[]` (269): five lists each of `{faction, scope, amount}` (`amount` is the reward record's `reputationAmount`); see `_assumptions[0]`.
- `givers{}` (21): `MissionGiver` record name → `{name?, nameKey?, faction?}`. `factions{}` (24): `FactionReputation` short name → `{name, nameKey}`.
- `places{}` (98): `StarMapObject` record name → `{name, system?, jurisdiction?, jurisdictionEstimate?}`. `localities{}` (9): `MissionLocality` short name → place record names.
- `partialPayouts[]` (2): lists of `{minPercent, maxPercent, rewardMultiplier}` (76-99% → 0.76, 51-75% → 0.45 …).
- `usedByMissions{items{}, resources{}}` (11 items, 32 resources): `{missions[], total}`, at most 20 missions listed (`MAX_USED_BY`, missions.rs:209).

`byGiver`: live missions per resolved `giver` text, largest first; 70 keys (Covalex Independent Contractors 843, Ruto 92, `~mission(Contractor)` 77, Rough & Ready 74 …). 27 of the 70 keys are unresolved `~mission(...)` tokens.

### `missions[]`

| Field | Type | Meaning | Units/range | Source |
|---|---|---|---|---|
| `name` | string | Real title, else the record short name | 2584 | `title`, record name |
| `recordName` | string | `MissionBrokerEntry.<short>` | 2584 | record |
| `id` | string | Record GUID | 2584 | `_RecordId_` |
| `title` | string? | Localised title when real; can hold `~mission(...)` tokens | 2387; longest 75 chars | `title` |
| `description` | string? | Localised briefing (stripped on publish) | 2347 | `description` |
| `giver` | string? | Localised giver | 2381 | `missionGiver` |
| `titleKey`, `descriptionKey`, `giverKey` | string? | [String-table keys](../plans/specs/dump-enhancements.md#1-localisation-key-refs-on-every-named-record) | 2502 / 2500 / 2446 | same fields |
| `nameStatus` | string? | [Title status](README.md#conventions) when not real: `unresolved` 103, `empty` 82, `placeholder` 12 | 197 | `title` |
| `type` | string | File stem of the `type` reference (`mercenary` 759, `hauling_planetary` 477, `missiontype.delivery` 342, `bountyhunter` 286 …; 20 values) | 2584 | `type` |
| `difficulty` | number? | `missionDifficulty`, kept when ≥ 0 (-1 means unset, missions.rs:260-261) | 1, 2, 3, 5; on 855 | `missionDifficulty` |
| `reward` | number? | `missionReward.reward`, zero dropped | 1 to 711,750; on 2345 | same |
| `rewardMax` | number? | `missionReward.max`, zero dropped. Relation to `reward` not established | on 68 | same |
| `currency` | string | `missionReward.currencyType` | `UEC` 2581, `MER` 2, `INVALID` 1 | same |
| `buyIn` | number? | `missionBuyInAmount`, zero dropped | on 100 | same |
| `notForRelease` | true? | Developer/test content | 606 | `notForRelease` |
| `lawful` | bool | `lawfulMission` | false on 449 | same |
| `tags` | string[]? | Names of `missionTags` | never present (see Parse gaps) | `missionTags.tags` |
| `module` | string? | `missionModule` below `libs/subsumption/missions/`, `.xml` removed | on 2574 | `missionModule` |
| `wantedLevel` | object | `{min, max}` crime-stat range allowed | on 2584 | `reputationPrerequisites.wantedLevel` |
| `offeredAt` | string[]? | `StarMapObject` record names (see `places{}`) | on 1836 | `locationMissionAvailable` |
| `giverRecord` | string? | `MissionGiver` record name (see `givers{}`) | on 1459 | `missionGiverRecord` |
| `requiresSet` | number? | Index into `requiresSets[]` | on 1570 | `reputationRequirements` |
| `repRewardsSet` | number? | Index into `repRewardsSets[]` | on 1801 | `missionResultReputationRewards` |
| `chain` | object? | `{requires[]?, associated[]?}` mission record names | on 423 | `requiredMissions`, `associatedMissions` |
| `locality` | string? | `MissionLocality` short name (see `localities{}`) | on 407 | `localityAvailable` |
| `partialPayout` | number? | Index into `partialPayouts[]` | on 849 | `partialRewardPayout.percentageThresholds` |
| `spawnsItems` | object[]? | `{item, quantity?}`, entity class file stems | on 135 | `properties[]..autoSpawnSettings.inventoryItems` |
| `haulingItems` | object[]? | `{resource?, item?, minScu?, maxScu?}` | on 853 | objectives' `haulingOrders[]` |

Example (trimmed, real):

```json
{"name":"~mission(ReputationRank) Rank - ~mission(CargoGradeToken) Cargo Haul",
 "recordName":"MissionBrokerEntry.HaulCargo_Multi2ToSingle_Processed_AgriculturalSupplies_Stanton_SmallGrade",
 "id":"150bcfbe-8409-4f10-95ee-bac3a43ad128",
 "title":"~mission(ReputationRank) Rank - ~mission(CargoGradeToken) Cargo Haul",
 "giver":"Covalex Independent Contractors","titleKey":"Covalex_HaulCargo_MultiToSingle_title",
 "descriptionKey":"HaulCargo_MultiToSingle_desc","giverKey":"mission_contractor_0003",
 "type":"hauling_solar","difficulty":2,"reward":57000,"currency":"UEC","lawful":true,
 "module":"PU/Missions/EmptyMission","giverRecord":"MissionGiver.MissionGiver_CovalexIndependentContractors",
 "requiresSet":10,"repRewardsSet":7,"wantedLevel":{"min":0,"max":2},"offeredAt":["StarMapObject.StantonStar"],
 "partialPayout":0,"haulingItems":[{"resource":"AgriculturalSupplies","minScu":4,"maxScu":8}]}
```

## Derived, estimated and curated values

- `name` falls back to the record short name when the title is a placeholder.
- `summary.medianReward` takes the element at `len/2` of the sorted live rewards and mixes `UEC` with `MER`.
- **Estimate:** `places{}.jurisdictionEstimate` takes the jurisdiction of the nearest starmap ancestor that states one (`_assumptions[1]`); `jurisdiction` without the suffix is stated on the place itself. `repRewardsSets[]` keeps the five outcome lists in record order; which outcome each is for is not stated (`_assumptions[0]`).
- No curated sources. The payouts are the record values. Contract-system missions (`ContractGenerator` records under `contracts/contractgenerator`) are not in this dataset, and this domain reads no payout for them; how their pay is set is not established here.

## Redaction

`description` is [removed everywhere](../plans/specs/dump-enhancements.md#2-strip-prose-at-publish) and listed in `_redacted`. A `title` longer than 120 UTF-16 units is also removed, and `name` (when it copies the title) becomes the record short name, with `"title over 120 characters"` added to `_redacted` (`without_long_title`, localization.rs:483). On LIVE no title is over 120 characters, so `_redacted` is `["description"]`. In the [published string table](game-strings-english.md#redaction) only 190 of 2502 `titleKey`s and 97 of 2446 `giverKey`s survive (lower-case `_title`/`_from` keys do not match the name-key rule), so the dataset's own `title`/`giver` are the published text.

## Consumers

- **[starorg-codex](../consumers/starorg-codex.md)** (`dev`): `crates/starorg-mcp/src/prebuilt.rs:222` needs `missions`, `byGiver`, `summary`, accepts `description` stripped, and refuses a file where a long title was stripped (it changes `name`). `crates/starorg-mcp/src/tools.rs:1294` (`mission`) searches `name`, `title`, `giver`, `recordName`, `type` and filters on `type`.
- **[SCMCP](../consumers/scmcp.md)** `src/versions.ts:39`: diffs `missions` between builds, keyed by `recordName`.
- [snares](../consumers/snares.md), [MCsim](../consumers/mcsim.md), [Bindscape](../consumers/bindscape.md) and [sc-telemetry](../consumers/sc-telemetry.md) do not read it.
- Contracts: `_build` equals the tag; `_schema` stem `game-missions`, present since tags 4.10.201.48085 / 5.0.202.35026 ([consumer-datasets](../plans/specs/consumer-datasets.md)).

## Derivable data

Fields the 2584 records carry (counted in `~/git/sc-gamedata/extracted-data/libs/foundry/records/missionbroker`; those files are dated 2026-11-12, an earlier extraction than the release data, though the count matches LIVE). Most are now read by the D2 joins (see Shape); the entries say which.

- **Read** (`repRewardsSet`, amounts resolved): `missionResultReputationRewards[]`: five lists per mission (one per outcome; which index is which outcome is not stated in the record). 1801 missions have at least one `SReputationAmountParams`, each naming a `factionReputation`, a `reputationScope` and a `reward` record such as `reputationrewardamount_positive_xxxs`. The `reward` records sit under `reputation/rewards/missionrewards_reputation` (58 `SReputationRewardAmount` records: 35 plus 23 in `reputationawards_pyro`) and carry `reputationAmount` (e.g. `ReputationRewardAmount_Positive_S` = 1000). This gives reputation gained per mission and scope. Consumer: starorg-codex, joined with [game-reputation](game-reputation.md).
- **Read** (`requiresSet`, on 1570): `reputationRequirements` (an object on 1571): expressions like `{factionReputation: arccorp, reputationScope: security, comparison: "GreaterThanOrEqualTo", standing: reputationstanding_security_rank2}`, so the rank needed per mission, joinable to `game-reputation.standings[].recordName`.
- **Read** (`wantedLevel`): `reputationPrerequisites.wantedLevel` (max 2 on 2178, 5 on 393): the crime-stat range allowed.
- Not read: `missionDeadline.missionCompletionTime` (0 on 1454, 300 on 706, 90 on 188 …), `maxInstances`, `maxPlayersPerInstance`, `canBeShared` (false on 218), `onceOnly` (true on 125), `hasPersonalCooldown` + `personalCooldownTime`, `respawnTime`, `instanceLifeTime`. Units are not stated in the records.
- **Read** (`partialPayout`): `partialRewardPayout` (on 849): `percentageThresholds[]` such as 76-99% → `currencyRewardMultiplier` 0.76, 51-75% → 0.45.
- Not read: `missionReward.plusBonuses` (true on 228), and the bonus records under `reputation/rewards/missionrewards_bonusuec` (`bonusFraction` 0.05 to 0.2 per standing, per giver faction).
- **Read** (`offeredAt`, `locality`, `places{}`, `localities{}`): `locationMissionAvailable` (a starmap reference on 1836) and `localityAvailable` (407): where a mission is offered, joinable to [game-starmap](game-starmap.md) by record path.
- **Read** (`giverRecord`, `givers{}`): `missionGiverRecord` (on 1459, e.g. `missiongiver_covalexindependentcontractors` 900): the giver as a record ([dump-enhancements](../plans/specs/dump-enhancements.md#9-mission-and-quest-item-links) item 9). `byGiver` still keys on the localised giver text.
- **Read** (`chain`, on 423): `requiredMissions[]` (non-empty on 425) and `associatedMissions[]`: mission chains.
- **Read** (`module`): `missionModule` path (e.g. `PU_Missions/DeliveryMission` 340, `PU_Missions/SpaceBounty` 277): a finer mission kind than `type`.
- **Read** (`spawnsItems`, `haulingItems`, `usedByMissions{}`): `properties[]` (28,141 `MissionProperty` entries): hauling and item properties. `autoSpawnSettings.inventoryItems` (3070 occurrences) and `haulingOrders[]` (858, e.g. `HaulingOrder_Resource` with `resource` `ResourceType.ProcyonCanister_Time`) are in these records; they are the source of the item links in dump-enhancements item 9. The `haulingOrderContent` field that item names is not in `missionbroker` records; it occurs in `contracts/contracttemplates` records.

Values computable by combining datasets:

- Built: reputation needed and gained per mission (`requiresSets[]`, `repRewardsSets[]`, standings named as in [game-reputation](game-reputation.md)), and system and jurisdiction per offering place (`places{}`).
- Pay per giver and type (median and max per `type`, `UEC` only), which `summary` mixes today.

Parse gaps:

- `tags` is never emitted: `tag_names` (missions.rs:223) reads `missionTags.tags`, but in the records `missionTags` is a plain array of `Tag` references (368 missions carry one, e.g. `Tag.6804b0a9-…` on 308). Reading the array and resolving the tags through the tag database would fill it.
- `byGiver` counts unresolved `~mission(...)` tokens as givers (27 of 70 keys).
- `summary.medianReward`/`maxReward` mix currencies (`MER` rewards are 2000) and leave out `rewardMax`.
- `difficulty` is set on only 855 of 2584 missions.

Related specs: [dump-enhancements](../plans/specs/dump-enhancements.md) (items 1, 2, 9), [dump-reuse](../plans/specs/dump-reuse.md).

## Related

- [game-reputation](game-reputation.md): standings named in `requiresSets[]`
- [game-starmap](game-starmap.md): the place names and systems in `offeredAt[]` and `places{}`
- [game-law](game-law.md): the jurisdiction names in `places{}`
- [game-wikelo-trades](game-wikelo-trades.md): collector contracts, with reputation rewards resolved the same way
- [game-strings-english](game-strings-english.md): the title and giver keys, mostly dropped on publish
- [datacore README](../datacore/README.md#folders-a-dataset-reads): the `missionbroker`, `missiondata`, `missiongiver`, `reputation`, `factions` and `lawsystem` folders it reads
- [live-vs-ptu](../datacore/live-vs-ptu.md#headlines): PTU missions gain location matching, scoped contracts and mission boards
- [cross-dataset-derivations D2](../plans/specs/cross-dataset-derivations.md#d2-missions-joined-to-reputation-starmap-and-law): built the reputation, place, giver and chain joins
- [dump-enhancements item 9](../plans/specs/dump-enhancements.md#9-mission-and-quest-item-links): mission item links and giver resolution
- [data pack redaction](README.md#redaction): the `description` and long-title rule
