---
title: Wikelo trades data
tags: [docs, plans, specs]
updated: 2026-12-13
status: draft
---

# Wikelo trades data

Make [game-wikelo-trades](../../datasets/game-wikelo-trades.md) answer on its own what a trade
needs before it shows up, whether it repeats, and where it is handed in. Those values are in the
records and already published, but in [game-contracts](../../datasets/game-contracts.md), and
with bare tag GUIDs. Asked for alongside [crafting-data](crafting-data.md) on 2026-12-13, for a
StarOrg Lab Wikelo page whose spec (`sc-lab/starorg-lab/docs/plans/specs/wikelo-trades.md`) did
not exist yet when this was written. Draft: nothing here is built.

Rules, as in [dump-enhancements](dump-enhancements.md#rules-for-every-item): values come from
records, anything resting on an assumption is marked, no prose, size growth measured with
`publish-dry`.

## Problem and consumers

A Wikelo page needs, per trade: hand-ins and counts, the reward, prerequisites, where to go,
whether it can be done again, and where each hand-in comes from. Today that takes three
datasets and a tag lookup nobody publishes:

| Need | Published today | Where |
|---|---|---|
| Hand-ins with counts | yes | `game-wikelo-trades` `trades[].handIns[]` (387 LIVE, 398 PTU) |
| Reward items, weights | yes | `trades[].rewards[]`; 3 trades rely on the record-name guess |
| Reputation gained | yes | `trades[].repRewards[]` (61 trades) |
| Blueprints granted | yes, timing unknown | `trades[].blueprintRewards[]` (8 LIVE, 13 PTU trades) |
| Per-player limit | yes | `trades[].maxPerPlayer` |
| Prerequisites | only in `game-contracts` | `contracts[].requires{crimeStat, completedTags, reputation}`; tags are GUIDs |
| Repeatability, timers | only in `game-contracts` | `availability{onceOnly, hasPersonalCooldown, …}`, `respawnTime`, `lifeTime` |
| Release flags | partly | `notForRelease` on contract trades only; `workInProgress` only in `game-contracts` |
| Location | no | |
| What unlocks a trade | no | |
| Where a hand-in comes from | partly | [game-item-obtain](../../datasets/game-item-obtain.md), see [Item provenance](#item-provenance) |

Consumers: the Lab Wikelo page (draft), [SCMCP](../../consumers/scmcp.md) and
[starorg-codex](../../consumers/starorg-codex.md) (reward lookups today).

## What the records contain

Read on 2026-12-13 from `sc-lab/starorg-lab/.tmp/records/live` (LIVE 4.10.201.48085, the build
of `data/`) and `…/ptu` (PTU 5.0.204.35660; `data-ptu/` is 5.0.203.55743). Search terms used over
both dumps and the string table: wikelo, banu, barter, collector, exchange. The internal name is
**TheCollector**; "Wikelo" appears in strings (228 LIVE, 251 PTU lines of `global.ini`), in the reputation
records and in two mission type names. No shop, loot or reward record defines a trade.

- **Generator** `contracts/contractgenerator/thecollector.json` (`ContractGenerator`): three
  `ContractGeneratorHandler_List` handlers.

  | Handler | LIVE | PTU 5.0.204 | `defaultAvailability.prerequisites` | Mission type |
  |---|---|---|---|---|
  | `TheCollector_Small_Items` | 40 | 40 | completed tag `IntroDone` ×1, crime stat 0 to 2 | `missiontype/pu/wikelo_smallitems` |
  | `TheCollector_Standard` | 7 | 7 | crime stat 0 to 2 | `wikelo_smallitems` |
  | `TheCollector_Vehicles` | 42 | 47 | completed tag `IntroDone` ×1, crime stat 0 to 2 | `wikelo_ships` |

  89 contracts on LIVE, 94 on PTU. Published trades: 90 LIVE (53 template + 37 contract), 95 on
  PTU 5.0.203 (53 + 42).
- **Templates**: 69 `ContractTemplate` records with `thecollector` in the name on both channels;
  53 carry hauling orders, 16 are flow scaffolding.
- **Per contract**: `id`, `debugName`, `template`, `notForRelease` (18 true), `workInProgress`
  (1), `additionalPrerequisites[]` (8 contracts), `generationParams`
  (`ContractGenerationParams_Legacy`: `maxInstancesPerPlayer` 1 on every one but the test contract `CollectorBlueprintFlowTest` (-1), `maxInstances` -1,
  `respawnTime` 0 on 62 LIVE / 67 PTU, 5 on 25, 1 on 2), `contractLifeTime` (`instanceLifeTime`
  5, 10, 15, 20 or 60, variation 0, 2, 5 or 20; null on 22), `paramOverrides`, `contractResults`.
- **Handler availability** (all three; two contracts override `onceOnly` to true: the intro and Wolf Unique): `onceOnly` false, `hasPersonalCooldown` false,
  `canReacceptAfterAbandoning` true, `canReacceptAfterFailing` false, `maxPlayersPerInstance` 1.
- **Prerequisites** on contracts: 6 `ContractPrerequisite_CompletedContractTags` (the same
  `IntroDone` tag, on `TheCollector_FoodOrder` and the five `TheCollector_Favours_*`) and 2
  `ContractPrerequisite_Reputation` (`factionreputation_wikelo`, scope `reputationscope_wikelo`):
  `TheCollector_Vehicle_Small_Kruger_Wolf_Unique` standing `wikelo_001` to `wikelo_002`,
  `TheCollector_Vehicle_Super_Idris` `wikelo_002` to `wikelo_002`.
- **Tags**: `Tag.87e124b5-79d4-438d-9be4-64c6c9f755f9` is `IntroDone`, a child of `TheCollector`
  in `tagdatabase/tagdatabase.tagdatabase.json`. The only result that grants it is
  `ContractResult_CompletionTags` on `TheCollector_Intro` (handler `TheCollector_Standard`,
  success flag set). So the unlock chain is one step: intro, then everything else.
- **Location**: every handler sets `DropoffLocation_BP` to a `MissionPropertyValue_Locations`
  tag search for `Tag.4c3973cc-ba93-9870-b123-b6fa9afbfcba` (`TheCollectorsAsteriod`), min 3,
  max 3. Five location templates carry that tag on both channels:
  `missiondata/pu_locations/templates/system/asteroidbase/thecollectorsasteriod.json` and
  `_stanton`, `_stanton1`, `_stanton2`, `_stanton4`. The contractor is
  `missiondata/pu_organizations/thecollector.json`.
- **Results** (PTU): `ContractResult_LegacyReputation` 61, `ContractResult_Item` 56,
  `ContractResult_ItemsWeighting` 39, `BlueprintRewards` 26, `ContractResult_CompletionTags` 1.

Not found: prior-trade prerequisites other than the intro tag; a cooldown (the flag is off on
every handler); the unit of `respawnTime` and `instanceLifeTime`
([game-contracts](../../datasets/game-contracts.md) `_assumptions`: the values fit minutes);
which planet or orbit each of the five location templates is at (the templates were not read
past their names; [game-starmap](../../datasets/game-starmap.md) may hold them); what the
min-3 / max-3 location search means for a player when five templates match.

What the extractor reads: `wikelo.rs` (domain filters at
`crates/sc-gamedata/src/domains/wikelo.rs:621`, `collector_contracts` at 390) takes hand-ins,
rewards, reputation, blueprint pools, the title and `maxInstancesPerPlayer` (wikelo.rs:411), and
nothing else from the contract. `contracts.rs` reads the full availability, prerequisites and
timers for all 89 / 94 collector contracts (`requires` assembled from the handler defaults and
`additionalPrerequisites`), keyed by the same `id`.

The join works today: all 37 LIVE (42 PTU) contract trades match a `game-contracts` row by `id`,
and 52 of 53 template trades match through `contracts[]` (`TheCollector_FoodOrder`'s template
trade has no `contracts[]`).

## Dataset design

Extend `game-wikelo-trades` with optional fields; no new dataset. The contract parsers in
`contracts.rs` are reused inside the Wikelo domain (it already loads the generator), so the
dataset keeps deriving from no other dataset and cannot drift from `game-contracts` by build.

```json
{
  "_schema": "game-wikelo-trades@1",
  "tags": {"87e124b5-79d4-438d-9be4-64c6c9f755f9": {"name": "IntroDone", "parent": "TheCollector",
                                                     "grantedBy": ["TheCollector_Intro"]}},
  "locations": [{"record": "thecollectorsasteriod_stanton1", "tag": "TheCollectorsAsteriod"}],
  "trades": [{
    "name": "TheCollector_Vehicle_Super_Idris", "id": "…", "source": "contract",
    "handler": "TheCollector_Vehicles", "missionType": "wikelo_ships",
    "handIns": [{"amount": 50, "item": "carryable_1h_cy_banu_favour_wikelo"},
                {"amount": 50, "item": "harvestable_mineral_1h_carinite"}],
    "rewards": [{"item": "aegs_idris_p_collector_military", "amount": 1, "source": "award"}],
    "maxPerPlayer": 1,
    "requires": {"crimeStat": {"min": 0, "max": 2},
                 "completedTags": [{"required": ["87e124b5-79d4-438d-9be4-64c6c9f755f9"], "requiredCount": 1}],
                 "reputation": [{"faction": "FactionReputation_Wikelo", "scope": "Wikelo",
                                 "minStanding": "SReputationStandingParams.ReputationStanding_Wikelo_002",
                                 "maxStanding": "SReputationStandingParams.ReputationStanding_Wikelo_002"}]},
    "availability": {"onceOnly": false, "hasPersonalCooldown": false,
                     "canReacceptAfterAbandoning": true, "canReacceptAfterFailing": false},
    "respawnTime": 0, "lifeTime": 15, "lifeTimeVariation": 5
  }]
}
```

- **`requires`**, **`availability`**, `respawnTime`, `respawnTimeVariation`, `lifeTime`,
  `lifeTimeVariation`: the same shapes and values as the `game-contracts` row, so one reader
  type serves both. A template trade run by several contracts takes them from its first
  contract, as `title` does today, and lists the others in `contracts[]`.
- **`handler`**, **`missionType`**: the handler `debugName` and the mission type record's file
  stem. `category` (parsed from the record name, mixed spellings) stays for back-compat;
  `handler` is the field to group by.
- **`workInProgress`**, and `notForRelease` on template trades too (taken from the contracts
  that run them: true only when every one is flagged).
- **`tags{}`**: every tag GUID named in a `requires`, with its `tagName`, parent name and the
  collector contracts whose `ContractResult_CompletionTags` grant it.
- **`locations[]`**: the location templates carrying the drop-off tag, as record stems. Joined
  to [game-starmap](../../datasets/game-starmap.md) in a later phase if the templates name a
  body.
- `summary` gains `withRequires`, `withReputationGate`, `locations`.
- No "repeatable" boolean. `onceOnly`, `maxPerPlayer`, `respawnTime` and
  `canReacceptAfterFailing` are published; whether a finished trade can be taken again is a
  reading of them (`maxInstancesPerPlayer` 1 limits concurrent instances by its name, not
  lifetime completions) that needs one in-game check.

### Schema and back-compat

All additions are optional fields or new top-level keys, so `game-wikelo-trades` stays `@1`
([bump rule](dump-reuse.md#b-_schema-per-dataset)).

| Consumer | Reads | Effect |
|---|---|---|
| [starorg-codex](../../consumers/starorg-codex.md) | `crates/starorg-mcp/src/prebuilt.rs:236`: `schemas: &[1]`, needs `trades`, `totalDemand`, `summary`; `WikeloTradeLike` (`query/obtain.rs:72`: `name`, `rewardInferred`); `tools.rs` reward lookups | none |
| [SCMCP](../../consumers/scmcp.md) | `src/itemfinder.ts:69`, `src/vendor/sc-gamedata/obtain.ts` (`name`, `rewardInferred`), `src/versions.ts:44` diffs `trades` | none on values; one diff reporting every trade changed |
| StarOrg Lab | `scripts/build_ttk.py:101` (file listed as a "loot" source set) | none |
| this crate | `item_obtain.rs` (`wikelo_rows`: `rewards[].item`, `amount`, `source`, `name`) | none |
| MCsim, Bindscape, sc-telemetry, snares, hullprint | no reader | none |

## Game data and model choices

| Question | Extractor |
|---|---|
| Can a trade be repeated | publishes the four fields; no verdict. In-game: finish one cheap trade, see if it is offered again |
| When a blueprint is granted (`blueprintRewards[].missionResults` sets the second flag, never the first) | unchanged, stated in `_assumptions[1]`. In-game: accept a blueprint trade and check the fabricator before handing in |
| Which outcome each of the five `missionResults` slots is | unchanged, `_assumptions[0]` |
| Reputation standing thresholds for `wikelo_001` / `_002` | names only here; the ladder is [game-reputation](../../datasets/game-reputation.md) |
| Odds of a weighted reward | publishes `weighting`; share = weight / sum is a consumer step |
| Cost to complete a trade | not computed: it needs prices and drop odds |

## Item provenance

Owned by [crafting-data](crafting-data.md#item-provenance-owned-here); the table of what
[game-item-obtain](../../datasets/game-item-obtain.md) links today and the three planned
additions are there. What Wikelo needs from it:

- Hand-ins: 120 distinct items on LIVE (122 PTU); 104 (106) have a `game-item-obtain` row, each
  with at least one source (loot 84, blueprint 68, worn by NPCs 18, contract award 5). The 16
  without a row are a vehicle (`argo_atls`), mission carryables (`carryable_tbo_asdreward_*`,
  `carryable_1h_sq_pyro_serverblade_5`), creature parts (`carryable_2h_cy_yormandi_tongue`, the
  irradiated Valakkar pearls) and one prop. Mined hand-ins such as
  `harvestable_mineral_1h_carinite` have a row with no source: the `mined` rows planned there
  fix that.
- Rewards: 153 distinct awarded classes on LIVE (158 PTU); 111 have a `wikelo` row, 42 (47) do
  not because ships and ATLS suits have no item row. The vehicle rows planned there fix that.
- Creature drops and mission-only carryables stay unlinked until someone surveys those records.

Nothing in this spec adds a provenance field to `game-wikelo-trades`; a consumer joins
`handIns[].item` to `game-item-obtain.items`.

## LIVE vs PTU

One code path. PTU 5.0.204 adds five vehicle contracts over LIVE (Ironclad Assault and Base,
Pitbull, Starlite, Tiburon; all on the shared template with override hand-ins) and five
blueprint-granting trades; handlers, prerequisites, tags and the five location templates are
the same. PTU's `LocalContractGeneratorParams` (`localGeneratorParams`, null on all three
collector handlers) changes nothing here. The published PTU build is 5.0.203.55743; counts for it
come from the dataset (95 trades), not from a dump.

## Tests

In `crates/sc-gamedata/src/domains/wikelo.rs` (`mod tests`), unless noted:

1. **Idris fixture** (trimmed real `TheCollector_Vehicle_Super_Idris` under a
   `TheCollector_Vehicles` handler with its `defaultAvailability`): `requires.reputation` min and
   max `SReputationStandingParams.ReputationStanding_Wikelo_002`, `requires.completedTags` the `IntroDone` GUID,
   `crimeStat` 0 to 2, `handler`, `missionType: "wikelo_ships"`, `lifeTime` 15.
2. **Intro fixture**: `TheCollector_Intro` with `ContractResult_CompletionTags` fills
   `tags[…].grantedBy`; a tag named in `requires` that is missing from the tag database is kept
   as a GUID with no `name` and counted in `summary`.
3. **Template trade**: a template run by two contracts, one flagged `notForRelease`, is not
   flagged; run by flagged contracts only, it is.
4. **Parity with game-contracts** (`tests/live.rs`, per installed channel): for every trade that
   joins a `game-contracts` row by `id`, `requires`, `availability`, `respawnTime` and `lifeTime`
   are equal. This is the guard against the two parsers drifting.
5. **Guards, real archives**: 85 to 100 trades; three handlers; exactly one contract grants
   `IntroDone`; at least one location template; every `requires.completedTags` GUID resolves in
   `tags`.
6. `pipeline::tests::every_domain_stamps_its_schema_after_build` unchanged (`@1`).

## Phases

1. **Join.** `requires`, `availability`, timers, `handler`, `missionType`, `workInProgress`,
   `notForRelease` on template trades. Tests 1, 3, 4, 6.
2. **Tags and locations.** `tags{}` with `grantedBy`, `locations[]` (adds
   `**/tagdatabase/**` and the five `missiondata/pu_locations` templates to the filters). Tests
   2, 5.
3. **Provenance**, in [crafting-data](crafting-data.md#phases) phase 4: `mined` rows and vehicle
   rows in `game-item-obtain`.
4. **Truth notes** from the diff ([game-wikelo-trades](../../datasets/game-wikelo-trades.md): its
   "Prerequisites" parse gap closes; changelog), `publish-dry`, publish LIVE and PTU as new
   revisions.
5. **Later**: location templates joined to [game-starmap](../../datasets/game-starmap.md);
   display names on `handIns[]` and `rewards[]` if the Lab page wants them baked here rather than
   joined.

## Open questions

- Copy `requires` / `availability` into the trade (as specced) or publish only a
  `contract` id and let readers join `game-contracts`? Copying costs a few kilobytes and removes
  a second fetch; the parity test keeps them equal.
- Is a finished trade offered again? One in-game check; until then no `repeatable` field.
- What do the five location templates resolve to, and does min 3 / max 3 mean three of them are
  picked per contract?
- Drop `category` and `rewardInferred` in a later `@2` once `handler` and awarded rewards cover
  every trade (3 still rely on the name guess)?
- Should `tags{}` live in a shared dataset, since `game-contracts` publishes the same bare tag
  GUIDs in `requires.completedTags` for every generator?

## Related asks, not in this spec

- Blueprint grant timing and the `missionResults` slot meanings (in-game tests, above).
- Creature-drop and mission-carryable provenance for the 16 hand-ins without a row.
- `TheCollector_FoodOrder` appearing as both a template trade and a contract trade with
  different hand-ins: which one the game offers is not established.
- Reputation reward records behind `repRewards[].amount`, which
  [game-reputation](../../datasets/game-reputation.md) does not list.

## Related

- [game-wikelo-trades](../../datasets/game-wikelo-trades.md): the dataset this extends
- [game-contracts](../../datasets/game-contracts.md): where the availability fields are read today
- [game-item-obtain](../../datasets/game-item-obtain.md): hand-in and reward provenance
- [crafting-data](crafting-data.md): owns the shared item-provenance design
- [dump-reuse](dump-reuse.md): `_schema` bump rule and revisions
- [backlog](../next/backlog.md): where this is queued, beside the older Wikelo leftovers
