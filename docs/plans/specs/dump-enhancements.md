---
title: Dump enhancements from starorg-codex
tags: [plans, specs, dumps]
updated: 2026-11-30
status: active
---

# Dump enhancements from starorg-codex

Add to the published dumps (voidput/sc-gamedata-dumps) what the [starorg-codex](../../consumers/starorg-codex.md) app
(`~/git/starorg-codex`) already works out from the game data, and fix the prose leak. Source
of this plan: a read-only gap analysis of both repos on 2026-11-23 (sc-gamedata HEAD
`a9097c91f`).

The app logic these items port is specified on the codex side (pinned at `e7252b5`):

- [obtain-hints](https://github.com/voidput/starorg-codex/blob/e7252b5/docs/plans/specs/obtain-hints.md): the "where to get it" join over item-tags, loot, item-sources, blueprints, Wikelo trades, mining spawns and commodities. Origin of items [3](#3-game-item-obtain-loot-odds-per-item), [4a](#4a-area-place-classification), [5](#5-mining-one-ore-key-totals-per-belt-hand-spots) and [10](#10-wikelo-reward-resolved-at-parse-time).
- [missing-names](https://github.com/voidput/starorg-codex/blob/e7252b5/docs/plans/specs/missing-names.md): name keys stock `global.ini` lacks, the `,P` flag suffix and the raw-key guard. Origin of items [1](#1-localisation-key-refs-on-every-named-record) (`nameStatus`) and [8](#8-generated-name-fallback). Its curated names stay in the app (see [Keep in the app](#keep-in-the-app-do-not-dump)).
- The app as a consumer of the dumps: [starorg-codex](../../consumers/starorg-codex.md).

## Rules for every item

- **Rust parity.** Every new field must also be added to the app's Rust port
  (`crates/starorg-gamedata/src/domains/*`, checked by `compare.rs`), or the app's Diff of a
  published build against a local one shows it as noise. Each item is one sc-gamedata PR and one
  starorg-codex PR.
- **Estimates say so.** A field that rests on an assumption the data does not state gets an
  `Estimate` suffix (`perRollEstimate`, `shareEstimate`) and an `_assumptions` note in the file.
- **Heuristics are tagged.** A field taken from a hand-written table carries
  `placeSource: "heuristic" | "curated" | "data"` (or the matching `*Source` field).
- **No prose, no assets.** Localisation keys and names only. Nothing UEX-derived.
- **Size.** Measure the growth per build with `npm run publish-dump -- --dry-run` and list it in
  the PR. Budget for everything here: about +3 MB on a published build of about 37 MB.
- **No publish from a working branch.** `make publish` only after merge, on a real build.

## Found during the analysis

- **Prose is published.** `scripts/publish-dump.mjs` (about line 125) redacts only the strings
  file. `description` text in `data/`: missions 917 KB, ships 411 KB, starmap 176 KB,
  commodities 63 KB, manufacturers 26 KB, refining 2 KB. That is about 1.6 MB per build, and it
  is already in published tags.
- **No localisation keys in any dataset.** [game-item-tags](../../datasets/game-item-tags.md) replaces a placeholder name with
  `record.shortName` plus `isTemplate` (`src/domains/item-tags.ts` 111-120). All 12,896 items
  have a non-empty name, so consumers cannot see which names are missing.
- **`src/query/` has only obtain, where, shops and fuzzy.** The mined, quality, commodities and
  sells queries exist only in Rust.
- **[game-item-sources](../../datasets/game-item-sources.md) areas have no place.** There are 167 areas, 2,989 configs and 6,879
  slots; the app's place table is `AREA_PLACES` in `crates/starorg-mcp/src/hints.rs` 73-106.
- **`oreSpawns[].system` says `"Aaronhalo"`** for the Aaron Halo belt; the app patches it in
  `system_name`.
- **Quality bands are raw.** There are no clipped steps and no shares.
- **Missions have no item links**, and their givers stay as `~mission(...)` tokens.

## Decisions (settled 2026-11-23)

1. **Short mission titles stay.** [Item 2](#2-strip-prose-at-publish) keeps `title` when it is under 120 characters (it reads
   as a name) beside `titleKey`; longer mission text and every `description` go.
2. **`description` is stripped at once, no deprecation release.** [SCMCP](../../consumers/scmcp.md)'s only dump read is the
   vendored ship preview (`src/vendor/sc-gamedata/fuzzy.ts` line 249, from this repo's
   `src/query/fuzzy.ts`). It is guarded by `typeof`, so the preview just loses its text. The
   `description` read in SCMCP `src/index.ts` is UEX marketplace data, not the dump.
3. **Patch notes summarise [game-item-obtain](../../datasets/game-item-obtain.md).** Counts plus the top movers by odds change; it
   is never skipped.

## Progress (2026-11-23)

TS side of items 1, 2, 7, 6 and 10 built in the working tree, uncommitted, measured on
LIVE 4.10.201.48085 (415 tests pass). The Rust parity for all five is on starorg-codex
`feat/dump-loc-keys`, uncommitted: 23 of 28 datasets are byte-identical. Ships, fps-weapons,
item-tags and search-index differ only by stale 2026-11-01 records left in sc-gamedata
`extracted-data` (fix: a clean re-extract), and strings-english has no golden.

**Codex side, checked 2026-11-27** (reported by the starorg-codex session, verified in `~/git/starorg-codex`):

- The Rust parity for items 1, 2, 7, 6 and 10 is still uncommitted on `feat/dump-loc-keys`, now fast-forwarded to `dev` (18 files, compiles, starorg-gamedata tests pass). `dev` itself has no `nameKey` / `nameStatus` yet.
- [Item 4a](#4a-area-place-classification): the app's `area_place_name` fix for contested zones is done on codex `dev` (`crates/starorg-mcp/src/hints.rs`, with a test).
- [game-fire](../../datasets/game-fire.md) will not be ported into the codex (`crates/starorg-gamedata`); decided by the user on 2026-11-27. The Rust parity rule in this spec does not expect a codex side for `game-fire`, nor for [game-ordnance](../../datasets/game-ordnance.md) and [game-atmosphere](../../datasets/game-atmosphere.md) unless decided otherwise. The consumer matrix shows no codex reader for them.

**Open:** the app's Diff (`starorg-core/src/dev/diff.rs`) has no redaction alignment, for
strings or for prose, so a published build diffed against a local one shows removed text as
noise. It needs an `alignProse`/`alignRedaction` port.
Deviations from the item text:

- **1:** `nameStatus` is omitted when `real`, the way `isTemplate` is omitted when false.
  - Blueprints get no keys: 1,633 of 1,634 `blueprintName` refs are placeholders, and the
    real name comes from the product item.
  - Missions use `titleKey` and `giverKey` in place of `nameKey`.
  - `localize` itself now retries `,P`, so the per-domain retries in commodities and law
    are gone. This recovers 394 item names and some ship, component, starmap and weapon
    names (names change in the next notes).
  - "PH - …" now counts as a placeholder.
  - Cost: +1.82 MB minified (item-tags alone is +0.94 MB), over the 0.8 to 1.0 MB
    estimate, but net of item 2 it is about +0.2 MB.
- **2:** the rules live in `scripts/redact.mjs`, the sizes are −1.64 MB on 4.10.200 data,
  and `diff` aligns a full side with a prose-redacted one through `_redacted`.
- **7:** there is also a `subgroupLabel`.
  - `configs[]` became a top-level `damageGroups[]`: the 3 configs are identical, and only 1
    resource is volatile.
  - +65 KB together with item 6.
- **6:** steps carry the range clipped to min-max, and shares are rounded to 1e-8 for
  cross-implementation byte parity.
  - The per-rock `qualityScale` effect is deferred, because the game files don't state how
    it applies.
- **10:** `trades[].rewards[]` (a list, since weighted choices exist) joins generator
  contracts by template path, reading `ContractResult_Item` and `ItemAwardEntityClass`
  (success results only). 51 of 53 trades now carry the award.
  - `rewardMismatch` checks vehicle trades only; the others are named by codename.
  - **Gap found:** 37 generator contracts on the shared
    `itemresourcegathering_thecollector` template (Idris, Asgard, apar HMG, …) carry their
    hand-ins in overrides and appear in no trade. They are listed in
    `summary.contractsWithoutTemplateTrade`. Turning them into trades is a candidate
    follow-up.

### Progress 2026-11-25: 4a and 3 (Rust only, `crates/sc-gamedata`, uncommitted)

Built Rust-only (the TS parse is being retired on `feat/rust-switchover`), measured on LIVE
4.10.201.48085.

- **4a** (`domains/item_sources.rs`, `classify_area`): `areas[].place{label, kind}`, `family`,
  `isTest` (omitted when false) and `placeSource`, and `summary.unplacedAreas[]`.
  - `kind` is the name word that placed the area (`distributioncentre`); `label` is the short
    place name (`Distribution centres`).
  - The rule order is the app's `area_place_name`: Rock Cracker first (`curated`), then no
    place for test and `special_*` presets, then the first `AREA_PLACES` match (`heuristic`).
  - **Deviation from the app (review fix):** the app's test rule (`first word contains "test"`)
    also catches `contestedzones`, so its `contestedzone` and `ghostarena` keys never match and
    the five contested-zone presets get no place. Here `contest*` words are not tests, so those
    five are `Contested zones` (`heuristic`). The app's `area_place_name` has the same fix on codex `dev` (2026-11-27).
  - LIVE has 167 areas: 151 heuristic, 3 curated, 1 test (`cave_full_test`) and 12 unplaced. The
    unplaced ones are the generic, food, hightech and lowtech themes, `soo`, `tsg` and four
    `special_*` event presets.
  - Cost: +14.6 KB minified (1,419,702 to 1,434,344 B).
  - Not built: the `loot_tree.rs` leaf names (UI shaping, kept in the app). The patch-notes
    listing of `unplacedAreas` is not built either.
- **3** (`src/item_obtain.rs`): `game-item-obtain.json` is **derived** from the item-tags,
  loot, item-sources, blueprints and wikelo-trades datasets, like the search index.
  - It is rebuilt after every extract that leaves its inputs on disk, and removed when an input
    is missing.
  - It is a real dataset, not in `DERIVED_FILES`: it is snapshotted, diffed and published.
  - It uses the existing `query::obtain::BulkObtain` (`areas_all`, rayon), plus a new
    `BulkObtain::other_tables` on the same memoised pool sizes.
  - **Deviation, for size:** spawn points and table names are listed once (`spawns[]`,
    `tables[]`), and each item's rows are index arrays:
    - `loot[[spawn, kind, scoreEstimate, perRollEstimate]]`, named by `lootColumns`, for the
      top 12 areas;
    - `otherTables[[table, perRollEstimate]]`, capped at 12, with `otherTablesTotal`.
    - Objects per row were 19.4 MB minified; index arrays are 3.45 MB.
    - Rows of one item that differ only in that index are merged: the first column is the
      sorted index list, so the columns are `spawns` / `tables`
      (`loot[[spawns[], kind, scoreEstimate, perRollEstimate]]`,
      `otherTables[[tables[], perRollEstimate]]`). Merged rows rank by scoreEstimate
      (perRollEstimate) descending, then first index. `areasTotal` / `otherTablesTotal`
      still count areas and tables; `summary.lootRows` counts merged rows. A fifth
      `_assumptions` entry says so. LIVE: 44,677 loot rows to 10,508 (other tables 44,135
      to 14,300); minified (`jq -c`) 3,480,844 to 2,242,559 B, gzip -9 128,300 to
      107,041 B, pretty 8,683,498 to 5,577,306 B.
  - A spawn carries `area, config, entity, entityName, table, slotShare, fillChance, chance,
    maxResults, contents, size, rarity` and `raritySource: "name"` (the fallback from the
    config name).
  - The other fields: `eligibility`, `areasTotal`, `contractAwards[]`, `wikelo[]{trade, amount,
    source: award|inferred}` (from the resolved `trades[].rewards[]` of [item 10](#10-wikelo-reward-resolved-at-parse-time)), and
    `blueprints[]{recordName, rewardContracts}`.
  - `_assumptions` holds the even-pick note. Odds are rounded to 4 significant digits.
  - LIVE: 5,930 items, 44,677 loot rows and 2,513 spawns. Cost: +3.45 MB minified (8.5 MB
    pretty), just over the +2 to 3 MB budget; with the merged rows above, +2.24 MB (5.6 MB
    pretty), inside it. The obtain step takes 1.3 s, which is inside the
    run-to-run noise of the full extract (19 to 23 s).
  - **Acceptance:**
    - 20 sample items (random loot with up to 12 and with more than 12 areas, fixed, loose,
      contract awards, wikelo, blueprints) match the app's `obtain-hints.json`
      (`4.10.201.48085-83ea8280`) after the app's row grouping, within 1e-3 relative.
    - They also match the per-item `sc-gamedata obtain --json` path (areas, other tables,
      awards, blueprints).
    - All 4,003 hinted items match: rows and `lootTotal` exactly where every area is kept, and
      as a prefix otherwise. This holds with the contested-zone places left out, as the app
      has none (see 4a); with them, 236 items differ from the hints in a place label only.
    - Review checks: every `spawns[]` row is found in [game-item-sources](../../datasets/game-item-sources.md) (slot share, fill
      chance, chance, max results, tags); `scoreEstimate` recomputes from the row for all
      44,677 rows; 66 random items match the TypeScript `obtain` (all kept rows, other tables,
      awards, blueprints, eligibility); two parses give the same bytes.
    - 30 items more than the app have rows, because item 1 recovered their names, so they are
      no longer templates.
  - **Open:**
    - Only classes in [game-item-tags](../../datasets/game-item-tags.md) are listed, as in the `obtain` query. Dropped on LIVE:
      217 blueprint products (ship shields, radars, weapons), 27 Wikelo vehicle rewards and 1
      contract award (a ship), plus 2 inferred Wikelo rewards that name no item.
    - Rows point at `spawns[]` by position, so one new spawn point shifts the indexes after it
      and a build diff shows every such row as changed. The patch-notes summary has to resolve
      the indexes before comparing.
    - The patch-notes summary ([decision 3](#decisions-settled-2026-11-23)) is not built.
    - The starorg-codex Rust parity does not apply, since the dataset is already built from
      the shared query code.
    - The golden compare flags item-sources (new fields) and item-obtain (no golden) until the
      goldens are rebuilt.

**Item 5 (2026-11-25), Rust only** (`crates/sc-gamedata`, branch `feat/rust-mining`, no TS
per the switchover), measured on LIVE 4.10.201.48085. Accepted: `ores.sadaryx` has no belt
and two spots, `v3slotpreset_rockcracker` and `_sandbox` (slotShare 1, place "Rock Cracker,
Nyx", `curated`). Size: +190 KB compact on mining-spawns (666,497 to 856,304 B; gzip 25,808
to 35,890), +2.7 KB on commodities.

- **Deviation:** the per-ore data is a new top-level `ores` map keyed by `oreKey`, not
  `oreLocations[ore].belts[]`. `oreLocations` stays a list of names, because the app's Dev
  table reads it as an index.
  - Each entry has `elements[]`, `resources[]`, `belts[]` and `spots[]`.
  - `belts[]` sums the spawn groups per (location, rock). Each belt has
    `place`/`placeSource`, `system`, `kind`, `tier`, `spawnShare` and the percent range.
  - A spawn entry counts once. 55 of 268 rocks list an element twice in their composition
    (Quantainium at 5.7-11.7 and 28.3-78.3), so summing `oreSpawns` rows doubles the share.
    The percent range is the lowest and highest bound over the parts, not their total.
  - `query/mined.rs` `report` now matches: it divides a (location, rock)'s summed rows by
    the number of parts of the ore in the rock's composition (`rocks[].ores`), rounds to
    1e-5 like the dataset, and spans the percent range over the parts. Quantainium at
    Stanton4a: 0.24024 before, 0.12012 now (the record's value). A check of the query
    against `ores[].belts[]` over the LIVE parse: 567 belts, 0 share and 0 range mismatches,
    none missing or extra. No CLI command runs the query (only `query::commodities` takes
    it as a callback), so the check calls `where_mined` directly.
  - `spots[]` gives the best rock per slot preset: `area`, `rock`, `slotShare`, `configs`.
    It skips slots of weight 0.
- `oreKey` is `ore_core` of the element key. `resource` and `minedAs[]` come from the
  element's own `resourceType`, not from name matching, since the spellings differ:
  `aluminium_ore` is `Ore_Aluminum`, `sileron_ore` is `Ore_Stileron`. The data also says
  that `flowstone` is `Aphorite` and `testelement_balance` is `Copper`.
- `system` is now fixed on both `locations[]` and `oreSpawns[]` (this is not additive):
  - `Aaronhalo` and `Stanton2c` become `Stanton`.
  - The non-system stems (`Lagrange`, `Asteroidcluster`, `Resourcerush`, …) are dropped,
    so 147 oreSpawns rows have no system.
  - A stem counts as a system when it starts with a star map system's name (with Stanton,
    Pyro and Nyx as the fallback), so a system a build adds is kept. `AaronHalo` to
    `Stanton` is curated.
  - The records don't say which system the Lagrange points are in.
- `locations[].place` is new, and `belt_place` keeps stems that aren't systems:
  `ResourceRush_Gold` reads `Resource Rush Gold` (the app gives `Gold`).
- `_assumptions` has four entries: `spawnShare` can't be compared across mining kinds, the
  percent range spans a rock's parts, how `place` is built per `placeSource`, and where
  `system` comes from.
- **Open:**
  - `spots[].place` uses only the app's rock-cracker rule, so the other area places wait
    on [4a](#4a-area-place-classification) (join `spots[].area` to `game-item-sources` `areas[].name`).
  - The starorg-codex Rust parity change is not done.

### Progress 2026-11-30: 10 and 5 extended (`f453fcefc`, published LIVE r8, PTU r4)

- **10, Wikelo** (`domains/wikelo.rs`): contracts of `thecollector` that carry their own
  `HaulingOverride` hand-ins and no template trade become trades too (`source: "contract"`,
  keyed by `id`; `summary.fromContracts`). Trades gain `title`, `description`,
  `maxPerPlayer`, `blueprintRewards[]` and `notForRelease`; resource hand-ins carry
  `kind: "resource"`. `rewardMismatch` is checked on template trades only. Details:
  [game-wikelo-trades](../../datasets/game-wikelo-trades.md).
- **5, mining** (`domains/mining_spawns.rs`, `domains/bodies.rs`): a body with no
  `HarvestableProviderPreset` gets its ores from its planet file (`resourceDistributions` plus
  the `Libs/Planets/resources` library). PTU 5.0 adds `Nyx1` (`source: "planetFile"`, 19
  entries); LIVE is unchanged. [game-bodies](../../datasets/game-bodies.md) gains `bodies[].resources[]` and `planetResources[]`.
- **Accept rule for 5 still unmet on PTU:** the planet file places no Sadaryx, Aphorite or
  Dolivine on Nyx I; what places them is not found (backlog).
- **starorg-codex:** Wikelo port matches our output byte for byte on both channels; its dump
  rules now require `summary.fromContracts` and `summary.planetFileLocations`.

## Items, in build order

| # | Item | Effort | Size per build |
|---|---|---|---|
| 1 | Localisation key refs on every named record | S-M | +0.8 to 1.0 MB |
| 2 | Strip prose from non-string datasets at publish | S | -1.6 MB |
| 7 | Commodity derived flags and reverse links | S | +30 KB |
| 6 | Quality steps and share estimates | S | +40 KB |
| 10 | Wikelo reward resolved at parse time | S | under 10 KB |
| 4a | Area place classification | S | +15 KB |
| 5 | Mining: one ore key, totals per belt, hand spots | M | +150 to 250 KB |
| 3 | [game-item-obtain](../../datasets/game-item-obtain.md): loot odds per item | L | +2 to 3 MB |
| 8 | Generated-name fallback | M | +0.3 MB |
| 9 | Mission and quest item links | M | +200 to 400 KB |
| 4b | Area placement from object containers | L | +0.3 to 0.5 MB |

### 1. Localisation key refs on every named record

- **Add:** `nameKey`, `descriptionKey` and `nameStatus: real | placeholder | unresolved | empty`.
- **Where:** item-tags, [ships](../../datasets/game-ships.md), [ship-components](../../datasets/game-ship-components.md), [weapons](../../datasets/game-weapons.md), [commodities](../../datasets/game-commodities.md) (resources and items),
  [missions](../../datasets/game-missions.md) (title, giver, description), [starmap](../../datasets/game-starmap.md), [manufacturers](../../datasets/game-manufacturers.md) and [blueprints](../../datasets/game-blueprints.md).
- **Port from:**
  - `crates/starorg-data/src/gamedata/mod.rs` pass 6 (`item_names`, `item_descs`,
    `resource_descs`, including the rule that a resource owns its key);
  - `crates/starorg-gamedata/src/localization.rs` (`is_unresolved`, the `,P` retry).
- **Accept when:**
  - every record with a name has `nameKey`;
  - `nameStatus` counts per dataset appear in the dry-run output;
  - a test covers a placeholder, an unresolved key and a `,P` key.

### 2. Strip prose at publish

- **Change:** extend `redactStrings` in `scripts/publish-dump.mjs` to drop `description` (and
  long mission text) from missions, ships, starmap, commodities, manufacturers and [refining](../../datasets/game-refining.md).
  - Keep `descriptionKey`.
  - Stamp `_redacted: [fields]` in each file.
  - The local `data/` copy stays full.
- **Depends on:** [1](#1-localisation-key-refs-on-every-named-record).
- **Accept when:**
  - a test publishes a fixture and finds no `description` string in any published dataset;
  - the dry run shows the size drop;
  - the README's [redaction paragraph](../../datasets/README.md#redaction) states exactly what is removed.

### 7. Commodity derived flags and reverse links

- **Add to `resources[]`:**
  - `groupLabel`;
  - `tradable` (false for HeatPlaceholder and PowerPlaceholder);
  - `raw`, `rawSources[]` (exact name matches only), `volatile` and `densityIsDefault`
    (density 1.0 is the engine default, not a measurement);
  - `cargo[]{className, kind, capacityScu}`;
  - `configs[]` deduplicated from `damage[]`.
- **Port from:** `crates/starorg-gamedata/src/query/commodities.rs`.
- **Accept when:** tests cover a placeholder (not tradable), a raw ore with its refined
  counterpart, and a default density.

### 6. Quality steps and share estimates

- **Add:** `resources[].quality.steps[]{start, end, shown, shareEstimate}`, the same per
  `locationOverrides[]`, and the `qualityScale` effect per rock where it applies.
- **Port from:** `crates/starorg-gamedata/src/query/quality.rs`: clip bands to min-max, use the
  erf CDF, and use the half-step integer window.
- **Rules:**
  - omit `shareEstimate` when there is no stddev;
  - `_assumptions` states that sampling is assumed to be a truncated normal.
- **Accept when:**
  - the shares sum to 1 within 1e-6;
  - Aphorite reproduces the app's known example: a roll in 201-399 shows as 348.

### 10. Wikelo reward resolved at parse time

- **Add:**
  - `trades[].reward{item, amount, source: award | inferred}`, joining `contractAwards` in the
    domain and keeping `rewardInferred`;
  - `summary.rewardMismatch[]` wherever the inferred reward and the award disagree.
- **Port from:** `crates/starorg-gamedata/src/query/obtain.rs` (award first, inferred as the
  fallback) and `crates/starorg-gamedata/src/query/where_.rs`.

### 4a. Area place classification

- **Add:** `areas[].place{label, kind}`, `family` (v3, multi, classic), `isTest`,
  `placeSource: "heuristic"` and `summary.unplacedAreas[]`.
- **Port from:**
  - `crates/starorg-mcp/src/hints.rs` (`AREA_PLACES`, where the first prefix match wins, so
    order matters; `area_place_name`);
  - `crates/starorg-mcp/src/loot_tree.rs` (`place_of`, the misspelling word map,
    `PLACE_QUALIFIERS`, `ACRONYMS`);
  - `crates/starorg-gamedata/src/query/mined.rs` (`area_place`, the Rock Cracker rule, which is
    `curated`).
- **Patch notes:** list `unplacedAreas`, so a new CIG preset is flagged on the build it appears.

### 5. Mining: one ore key, totals per belt, hand spots

- **Add to [game-mining-spawns](../../datasets/game-mining-spawns.md):**
  - `oreKey`, normalised, so `MinableElement_FPS_Sadaryx`, `quantainium_raw`, `Raw_X` and
    `ResourceType.X` become one key;
  - `resource`, the ResourceType name;
  - a `place` label (Keeger Belt, Lagrange points, "<System> asteroid fields");
  - a fixed `system`;
  - `oreLocations[ore].belts[]`, summed per (location, rock);
  - `spots[]{area, rock, slotShare}` from loot-area slots.
- **Add to [commodity resources](../../datasets/game-commodities.md):** a reverse `minedAs[]`.
- **Port from:** `crates/starorg-gamedata/src/query/mined.rs` (`ore_core`, `ores_for`, belt
  summing, spots) and `crates/starorg-mcp/src/hints.rs` (`belt_place`, `system_name`).
- **Rules:**
  - `spawnShare` is not comparable across mining kinds: document that and do not normalise it;
  - the last-word fallback in `ores_for` stays in queries, not in the dump.
- **Depends on:** [4a](#4a-area-place-classification), for the spot place names.
- **Accept when:** Sadaryx appears with a spot (the Rock Cracker in Nyx) and no belt.

### 3. `game-item-obtain`: loot odds per item

- **New dataset, keyed by class:**
  - `eligibility{canLoot, reason, rarity}`;
  - `loot[]{area, config, kind: loot|fixed|loose, entity, table, slotShare, perRollEstimate,
    maxResults, scoreEstimate, contents, size, rarity}` for the top 12 areas, plus
    `areasTotal`;
  - `otherTables[]` (tables no container uses: enemies, bosses);
  - `contractAwards[]`, `wikelo[]` and `blueprints[]`;
  - `_assumptions`: an even pick inside a loot pool.
- **Port from:**
  - `crates/starorg-gamedata/src/query/obtain.rs` (`BulkObtain`, the memoised pool sizes,
    `rank_areas`);
  - `crates/starorg-mcp/src/sources.rs` (`loot_container` tag reads);
  - `crates/starorg-mcp/src/hints.rs` (the rarity fallback from the config name).

  TypeScript has only the per-item path (`src/query/obtain.ts`); port the bulk path, and memoise
  it, since Rust takes 0.6 s with rayon.
- **Depends on:** [4a](#4a-area-place-classification).
- **Accept when:**
  - output for 20 sample items matches the app's WHERE TO GET data for the same build
    (`obtain-hints.json`, game-only parts) within rounding;
  - the parse-time increase is reported.

### 8. Generated-name fallback

- **Add:** `nameGenerated` and `nameRule: variant | base | description | readable`, on item-tags
  and [search-index](../../datasets/game-search-index.md) rows whose `nameStatus` is not `real`. Never overwrite `name`.
- **Port from:** `crates/starorg-core/src/enhance/names.rs` (`Resolver`, `readable`,
  `variant_base`, `maker_codes`, `HIDDEN_TYPES`).
  - Port only the strict rules (exactly one match).
  - Loose sibling guessing was measured wrong; do not port it.
  - The curated `missing-names.patch.toml` stays in the app.
- **Patch notes:** count the visible items with no real name per build (88 on LIVE 4.10).

### 9. Mission and quest item links

- **Add:**
  - `missions[].spawnsItems[]` (from `autoSpawnSettings.inventoryItems`);
  - `missions[].haulingItems[]` (from `haulingOrderContent`);
  - a reverse `usedByMissions[]`, capped with a total, or a small `game-quest-items` dataset
    that groups siblings sharing a description key.
- **Port from:**
  - `crates/starorg-data/src/gamedata/mod.rs` pass 5;
  - `crates/starorg-data/src/gamedata/missions.rs`;
  - `crates/starorg-core/src/model/quest.rs`.
- **Also:** resolve the `~mission(Contractor|...)` giver tokens where the contractor record is
  known.

### 4b. Area placement from object containers

- **Add:** `areas[].usedAt[]{location, system, spawnPoints}`, read with the existing
  `src/socpak.ts`, with `placeSource: "data"` wherever it confirms or replaces 4a.
- **Risk:** coverage of procedural spawns is unknown. Report how many areas it places and how
  many it misses.

## Keep in the app (do not dump)

- **UEX joins** (shops, kiosk prices, sell and buy, `ShopCategory`, stale flags): third-party,
  player-reported data that changes with fetch time, not with the build. Only `commodity_key`
  could ship, as a plain field.
- **The curated `missing-names.patch.toml`:** editorial content.
- **The WHERE TO GET hint text:** it is prose and depends on the locale.
- **UI shaping:** loot tree levels, `unique_labels`, the open budgets, the row caps and container
  label wording.
- **Fuzzy matching:** place-query tiers and the `ores_for` last-word fallback.
- **Per-build caches:** `obtain-hints.json` and the store layer.

## Follow-ups in starorg-codex once fields exist

Replace the app's own computation with dump fields, keeping the old code as a fallback for older
builds:

| Dump field | Replaces in the app |
|---|---|
| mining `system` and `place` (after 5) | `system_name` and `belt_place` in `crates/starorg-mcp/src/hints.rs` |
| `areas[].place` (after 4a) | `AREA_PLACES` |
| `blueprints[].rewardedBy` and `rewardPools` | the blueprint, contract and pool join used for hints |
| search-index `family` and `noise` | overlapping parts of `item_kind` in `loot_tree.rs` |
| `isTemplate` and `nameStatus` (after 1) | placeholder detection in `crates/starorg-mcp/src/loot.rs` `item_name` |
| `oreSpawns[].qualityScale` (already in the dump, not yet used) | adds a per-rock effective quality in `quality.rs` |

## Kickoff

A new session in `~/git/sc-gamedata` can start with:

> Implement `docs/plans/specs/dump-enhancements.md` (decisions are settled). Do items 1, 2, 7,
> 6 and 10 as separate branches with tests and a dry-run size report,
> each with its matching starorg-codex Rust parity change. Use workflows. Do not publish.

Flip `status` to `active` when work starts and to `done` when the last item merges.

## Related

- [game-item-tags](../../datasets/game-item-tags.md): item 1 keys and `nameStatus`; item 8 generated names (open)
- [game-ships](../../datasets/game-ships.md): item 1 keys; item 2 strips `description`
- [game-ship-components](../../datasets/game-ship-components.md): item 1 keys
- [game-weapons](../../datasets/game-weapons.md): item 1 keys
- [game-commodities](../../datasets/game-commodities.md): items 1, 2, 7 and 6; `minedAs[]` from item 5
- [game-missions](../../datasets/game-missions.md): items 1 and 2; item 9 item links and givers
- [game-starmap](../../datasets/game-starmap.md): items 1 and 2
- [game-manufacturers](../../datasets/game-manufacturers.md): items 1 and 2
- [game-blueprints](../../datasets/game-blueprints.md): item 1 (no keys: placeholder names); `rewardPools` for the app's hints
- [game-refining](../../datasets/game-refining.md): item 2 strips its descriptions
- [game-wikelo-trades](../../datasets/game-wikelo-trades.md): item 10 rewards and the 2026-11-30 contract trades
- [game-item-sources](../../datasets/game-item-sources.md): item 4a area places; item 4b placement (open)
- [game-mining-spawns](../../datasets/game-mining-spawns.md): item 5 ore keys, belts and spots
- [game-bodies](../../datasets/game-bodies.md): item 5 planet-file resources
- [game-item-obtain](../../datasets/game-item-obtain.md): item 3, the derived loot odds per item
- [game-search-index](../../datasets/game-search-index.md): item 8 generated names (open)
- [data pack conventions](../../datasets/README.md#conventions): the `Estimate`, `placeSource` and loc-key rules this spec set
- [cross-dataset-derivations D2](cross-dataset-derivations.md#d2-missions-joined-to-reputation-starmap-and-law): built together with item 9's item links and giver resolution
- [dump-reuse](dump-reuse.md): the closed codex reuse spec that sends further asks here
- [rust-pipeline](rust-pipeline.md): the crate copy that took items 1, 2, 7, 6 and 10
- [now](../now/todo.md) and [backlog](../next/backlog.md): the open items
