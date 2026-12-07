---
title: game-contracts (game-contracts.json)
tags: [docs, datasets]
updated: 2026-12-06
---

# game-contracts (game-contracts.json)

Every contract in the game's `ContractGenerator` records: what the mobiGlas offers now. One row per contract with its cooldown and respawn timers, what it needs, what it gives and the ids of its subcontracts. [game-missions](game-missions.md) covers the older `MissionBrokerEntry` records only; this is the other half. LIVE 4.10.201.48085: 3,001 contracts under 287 handlers in 112 generator records, 2,190 subcontracts. [Published](../changelog.md#2026-12-06) since LIVE revision 9; PTU 5.0.203.55743 (revision 3): 3,394 contracts under 339 handlers in 130 generator records, 2,242 subcontracts.

No payout: `ContractResult_CalculatedReward` carries no amount (the server works it out). No description prose: keys only, text is in [game-strings-english](game-strings-english.md).

## Source

- DataCore, filters in `crates/sc-gamedata/src/domains/contracts.rs` (`Domain::filters`): `**/contracts/contractgenerator/**` for the rows; the rest only for names and values a row points at: `**/contracts/contracttemplates/**`, `**/reputation/**`, `**/factions/factionreputation/**`, `**/missiondata/pu_missionlocality/**`, `**/starmap/**`, `**/starmapobject/**`, `**/crafting/blueprintrewards/**`, `**/missionbroker/**`.
- A generator record holds handlers (`generators[]`). A handler holds shared defaults (`defaultAvailability`, `contractParams`) and its contracts under four keys: `contracts`, `introContracts`, and on a few handlers `PVPBountyContract` and `legacyContracts`.
- A contract names a `ContractTemplate`, overrides params (`paramOverrides.{string,bool,int}ParamOverrides`), and carries `generationParams`, `contractLifeTime`, `additionalPrerequisites`, `contractResults` and `subContracts[]`.
- Mission variables (`propertyOverrides` and friends, 83 MB of the LIVE records) are not read.
- Localization (`global.ini`): titles and contractor names.
- Code: `Reader::contract`, `Reader::requires`, `Reader::results` in contracts.rs. Reads no other dataset file.

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_schema` (`"game-contracts@1"`), `_assumptions[]` (7), `contracts[]`, `localities{}`, `summary{}`.

### `contracts[]`

Sorted by `generator`; inside a generator, record order. Absent means unset, `false` or empty unless said otherwise.

| Field | Type | Meaning | LIVE (of 3,001) | Source |
|---|---|---|---|---|
| `generator` | string | Generator record short name | 3,001 | record |
| `handler` | string | Handler `debugName` | 3,001 | `generators[].debugName` |
| `handlerType` | string | Handler type without `ContractGeneratorHandler_` | Career 2,187, Legacy 419, List 370, TutorialSeriesDef 15, LinearSeries 6, PVPBountyDef 4 | `_Type_` |
| `debugName` | string | Contract codename. Not unique: 16 names sit on more than one contract | 3,001 | `debugName` |
| `id` | string | Contract GUID, unique | 3,001 | `id` |
| `list` | string | Handler key it sits under | `contracts` 2,559, `legacyContracts` 419, `introContracts` 19, `PVPBountyContract` 4 | |
| `template` | string? | Template record short name | 2,580 | `template` |
| `missionType` | string? | Mission type file stem: the contract's override, else the template's | 2,578 | `paramOverrides.missionTypeOverride`, template `contractDisplayInfo.type` |
| `missionBrokerEntry` | string? | Legacy rows: the broker entry, as [game-missions](game-missions.md) `missions[].name` | 419 | `missionBrokerEntry` |
| `title` | string? | Localised title when it is a real name (absent for a placeholder or a title that is only a run-time `~mission(...)` token) | 2,123 | string param `Title` |
| `titleKey`, `descriptionKey` | string? | String-table keys | 2,578 / 2,576 | string params `Title`, `Description` |
| `titleFrom`, `descriptionFrom` | string? | `handler` or `template` when the key is not the contract's own | 57 / 54 | see `_assumptions` |
| `contractor`, `contractorKey` | string? | Who offers it, and its key | 2,545 / 2,561 | string param `Contractor` (contract, else handler) |
| `notForRelease`, `workInProgress` | bool? | Set on the contract or its handler | 727 / 32 | |
| `illegal`, `canBeShared` | bool? | Param override, else the template's value | 2,578 / 2,575 | params `Illegal`, `CanBeShared`; template `contractDisplayInfo.illegal`, `contractClass.additionalParams.canBeShared` |
| `availability` | object | The handler's `defaultAvailability` fields with the values in effect, see below | 3,001 | |
| `overridden` | object? | Field → `contract` or `handler` for each value an override set; `template` for a template default of `illegal` / `canBeShared` | 2,579 | |
| `otherParams` | object? | Other bool and int params set on the contract or handler (`AcceptMissionSpawnedCargo`, `FailIfBecameCriminal`, ...) | 229 | |
| `respawnTime`, `respawnTimeVariation` | number | As the record states them | 3,001 | `generationParams` |
| `maxInstances`, `maxInstancesPerPlayer` | number | `-1` is the record's own value | 3,001 | `generationParams` |
| `lifeTime`, `lifeTimeVariation` | number? | | 1,001 | `contractLifeTime.instanceLifeTime*` |
| `buyIn` | number? | When not zero | 71 | `contractResults.contractBuyInAmount` |
| `timeToComplete` | number? | When not zero | 2,458 | `contractResults.timeToComplete` |
| `difficulty` | object? | `{profile, mechanicalSkill, mentalLoad, riskOfLoss, gameKnowledge}`, enum names as stored | 2,404 | `contractResults.difficulty` |
| `standing` | object? | Career handlers: `{faction, scope, minStanding, maxStanding}`, the handler's faction and scope with the contract's standing range | 2,168 | handler `factionReputation`, `reputationScope`; contract `minStanding`, `maxStanding` |
| `requires` | object? | Prerequisites, see below | 2,562 | |
| `results` | object? | What it gives, see below | 2,515 | `contractResults.contractResults[]` |
| `subContracts` | object[]? | In record order, see below | 708 | `subContracts[]` |

Factions are `FactionReputation` short names, scopes the scope record's `scopeName`, standings full record names as [game-reputation](game-reputation.md) `standings[].recordName`: the same spellings [game-missions](game-missions.md) uses.

### `availability`

`onceOnly`, `hasPersonalCooldown`, `personalCooldownTime`, `personalCooldownTimeVariation`, `abandonedCooldownTime`, `abandonedCooldownTimeVariation`, `canReacceptAfterAbandoning`, `canReacceptAfterFailing`, `maxPlayersPerInstance`, `hideInMobiGlas`, `notifyOnAvailable`, `availableInPrison`: the record's field names and numbers, `false` included.

Each value is the contract's param override if it has one, else the handler's `contractParams` override, else the handler's `defaultAvailability`. The records do not state that order. `overridden` names the layer of every value that did not come from `defaultAvailability`, so a reader can tell an override from a default.

LIVE: 1,242 rows have `hasPersonalCooldown` on, 85 are `onceOnly`. `personalCooldownTime` is overridden on 136 rows (117 on the contract, 19 on the handler); 76 of those have the flag off (`summary.cooldownTimeWithoutFlag`), and the time is listed anyway.

The records do not state a unit for the times. Values such as 2880 and 10080 fit minutes.

### `requires`

The handler's `defaultAvailability.prerequisites`, then the contract's `additionalPrerequisites`.

| Field | Type | Meaning | LIVE rows |
|---|---|---|---|
| `reputation` | object[] | `{faction, scope, minStanding, maxStanding, exclude?}` per `ContractPrerequisite_Reputation` | 327 |
| `crimeStat` | `{min, max}` | `ContractPrerequisite_CrimeStat` | 1,044 |
| `localities` | string[] | `MissionLocality` short names, keys of `localities{}` | 1,938 |
| `locations` | string[] | Starmap record names | 665 |
| `completedTags` | object[] | `{required[], requiredCount, excluded[], excludedCount}` per `ContractPrerequisite_CompletedContractTags`; tags are tag GUIDs, a count is listed only with its tags | 1,011 |

`ContractPrerequisite_LocationProperty` (177) is counted in `summary.prerequisiteTypes` and not read.

A required tag that another contract lists in `results.completionTags` is how one contract unlocks the next.

### `results`

| Field | Type | Meaning | LIVE rows |
|---|---|---|---|
| `calculatedReward` | `true` | A `ContractResult_CalculatedReward` on success. No amount in the records | 2,393 |
| `fixedReward` | object | `{reward, max, plusBonuses, currencyType}` of a `ContractResult_Reward` | 8 |
| `items` | object[] | `{item, amount, weighting?, choice?}`. `item` is the entity's file stem, as [game-item-sources](game-item-sources.md) `contractAwards[].item`. `weighting` and `choice` are set for `ContractResult_ItemsWeighting`: items sharing a `choice` index are given together | 333 |
| `blueprintPools` | object[] | `{pool, chance}`; `pool` as [game-blueprints](game-blueprints.md) `rewardPools[].name` | 794 |
| `reputation` | object[] | `{faction, scope, amount}` per `ContractResult_LegacyReputation` | 2,240 |
| `calculatedReputation` | object[] | `{faction, scope}`, no amount | 4 |
| `completionTags` | object[] | `{tag, count}` | 499 |
| `badges` | string[] | `badgeToAward` | 50 |
| `scenarioProgress` | object[] | `{points, scenario}` | 106 |

`outcomes`: a result's `missionResults` has five unnamed slots. A result with only the first slot on is treated as given on success and has no `outcomes` field. Any other carries the indexes of its on slots (`[2]`; `[]` when none is on). LIVE: 44 rows have such a reputation entry, 4 a completion tag, 3 an item, 3 a blueprint pool. `calculatedReward`, `fixedReward`, `badges` and `scenarioProgress` list first-slot results only.

Not read, counted in `summary.resultTypes`: `ContractResult_JournalEntry` (106), `ContractResult_RefundBuyIn` (6), `ContractResult_CompletionBounty` (3), `ContractResult_VehicleRental` (1).

### `subContracts[]`

`{id, title?, titleKey?, descriptionKey?, params?, requires?}`, in record order. The index matters: Game.log names a running contract `<debugName>_<n>`, where `<n>` is the index into this list, and the log's `contractDefinitionId` is that row's `id`. Seen in the log for `GillysPilotSchool_Mission06_0` and `GillysPilotSchool_Mission07_0`; the records themselves do not state it.

`params` holds the subcontract's own bool and int overrides by param name (`OnceOnly`, `PersonalCooldownTime`; 33 subcontracts). `requires` is its own `additionalPrerequisites` (2,062, mostly a locality). How these combine with the contract's values is not stated in the records.

### `localities`

`MissionLocality` short name → the starmap record names it lists (`availableLocations`). 19 on LIVE (`Stanton1`, `Pyro`, `RegionA`, `StantonAndPyro`, ...).

### `summary` (LIVE)

`generators` 112, `handlers` 287, `contracts` 3001, `subContracts` 2190, `byList{}`, `byHandlerType{}`, `onceOnly` 85, `withPersonalCooldown` 1242, `cooldownTimeWithoutFlag` 76, `withTitle` 2123, `titlesFromTemplate` 27, `sharedDebugNames` 16, `resultTypes{}`, `prerequisiteTypes{}`, `unresolved` `{template: 2}`.

### Example (LIVE, shortened)

```json
{
  "generator": "Unaffiliated_Generator",
  "handler": "Unaffiliated_GillysTrainingSchool_List",
  "handlerType": "List",
  "debugName": "GillysPilotSchool_Mission07",
  "id": "1d8e6993-9089-48e9-9ec6-14996f149861",
  "list": "contracts",
  "template": "ShipWaveAttack",
  "missionType": "mercenary",
  "title": "Combat Gauntlet - Scenario #7",
  "titleKey": "GFS_ShipWaveAttack_Mission07_Title",
  "contractor": "Gilly's Flight School",
  "availability": {
    "onceOnly": false,
    "hasPersonalCooldown": true,
    "personalCooldownTime": 60,
    "personalCooldownTimeVariation": 5,
    "abandonedCooldownTime": 1,
    "canReacceptAfterAbandoning": true
  },
  "overridden": { "canBeShared": "template", "illegal": "template", "personalCooldownTime": "contract" },
  "respawnTime": 5,
  "respawnTimeVariation": 2,
  "maxInstances": -1,
  "maxInstancesPerPlayer": 1,
  "requires": { "crimeStat": { "min": 0, "max": 2 }, "localities": ["Stanton1"] },
  "results": {
    "calculatedReward": true,
    "items": [{ "item": "carryable_1h_cy_physical_currency_scrip_merc_1", "amount": 16 }]
  },
  "subContracts": [
    { "id": "15755d12-4b7a-4bee-ac08-0603b539a556", "requires": { "localities": ["Stanton2"] } }
  ]
}
```

## Joins

| To | On |
|---|---|
| [game-missions](game-missions.md) | `missionBrokerEntry` = `missions[].name` (legacy rows) |
| [game-blueprints](game-blueprints.md) | `results.blueprintPools[].pool` = `rewardPools[].name`; `debugName` + `handler` = `missions[].contract` + `generator` |
| [game-item-sources](game-item-sources.md) | `results.items[].item` = `contractAwards[].item` |
| [game-reputation](game-reputation.md) | standing record names |
| Game.log | `contract [<debugName>_<n>]` → row by `debugName`, `subContracts[n].id` = `contractDefinitionId` |

## Limits

- Precedence of the three availability layers, the time unit, how a variation is applied, whether a cooldown time counts with its flag off, and what the outcome slots mean are not in the records. Each is spelled out in `_assumptions`; the raw values and their layer are kept so a reader can decide differently.
- No aUEC amounts for calculated rewards. See [game-missions](game-missions.md) for what broker entries state.
- Tags are GUIDs: the tag database gives these no names.
- Two contracts name a template that is not in the records (`summary.unresolved`); they keep the file stem.
