---
title: SCMCP (voidput/SCMCP)
tags: [docs, consumers]
updated: 2026-11-30
---

# SCMCP (voidput/SCMCP)

SCMCP (Star Citizen MCP) is an MCP server that gives assistants Star Citizen data: UEX economy, the wikis, and two kinds of extracted game data. No site is named in the specs. **Patch history:** `sc_list_builds` and `sc_diff_versions` list the build tags of `voidput/sc-gamedata-dumps` (`SCMCP_DATA_REPO`) through the GitHub API, fetch one collection of one dataset per build from `raw.githubusercontent.com/<repo>/<commit>/data/<file>` and cache it on disk by commit, then diff two builds record by record. **Local data:** `sc_local_datasets`, `sc_search_local`, `sc_read_local_collection` and `sc_get_vocabulary` read every `game-*.json` in `SCMCP_GAME_DATA_DIR`, generically. No channel handling: LIVE and PTU tags are both listed as builds. Pinned commit: `8947a90` (release 1.5.0).

## Reads

Patch history reads one default collection per dataset (`DATASETS`, `src/versions.ts:31-46`) and keys each record by the first string of `className`, `ClassName`, `recordName`, `reference`, `id`, `name` (`keyOf`, `src/versions.ts:246-253`).

| Dataset | Fields / keys it uses | Where |
|---|---|---|
| [game-ships](../datasets/game-ships.md) | `vehicles` | `src/versions.ts:32` |
| [game-ship-components](../datasets/game-ship-components.md) | `weapons` | `src/versions.ts:33` |
| [game-fps-weapons](../datasets/game-fps-weapons.md) | `weapons` | `src/versions.ts:34` |
| [game-ammo](../datasets/game-ammo.md) | `ammo` | `src/versions.ts:35` |
| [game-mining](../datasets/game-mining.md) | `mineableElements` | `src/versions.ts:36` |
| [game-mining-spawns](../datasets/game-mining-spawns.md) | `locations` | `src/versions.ts:37` |
| [game-blueprints](../datasets/game-blueprints.md) | `blueprints` | `src/versions.ts:38` |
| [game-missions](../datasets/game-missions.md) | `missions` | `src/versions.ts:39` |
| [game-reputation](../datasets/game-reputation.md) | `standings` | `src/versions.ts:40` |
| [game-containers](../datasets/game-containers.md) | `containers` | `src/versions.ts:41` |
| [game-starmap](../datasets/game-starmap.md) | `locations` | `src/versions.ts:42` |
| [game-manufacturers](../datasets/game-manufacturers.md) | `manufacturers` | `src/versions.ts:43` |
| [game-wikelo-trades](../datasets/game-wikelo-trades.md) | `trades` | `src/versions.ts:44` |
| [game-strings-english](../datasets/game-strings-english.md) | `strings` | `src/versions.ts:45` |
| every `game-*.json` in `SCMCP_GAME_DATA_DIR` (local) | each top-level array or object not in `META_KEYS` (`_source`, `_extracted`, `_build`, `_extraction-validation`) is a collection; labels from `name`, `displayName`, `debugName`, `title` or `id` | `src/localdata.ts:22`, `:47-90`, `:101-166`, `:180`, `:223` |

The working tree also holds uncommitted item-finder code (`src/itemfinder.ts`, `src/vendor/sc-gamedata/`) that would read more datasets by field. It is not at the pinned commit, so it is not listed here.

## Contracts

- Keep each default collection name above, as a top-level key of an object envelope: a missing one is an error naming the keys that are there (`src/versions.ts:223-232`).
- Keep a stable string `recordName` (or `className`) on records: it is the identity a diff matches across builds (`src/versions.ts:241-253`).
- Files stay at `data/<file>` in the tagged commit (`SCMCP_DATA_REPO_PATH`, default `data`).
- Build tags start with digits, a dot, digits: anything else is not listed as a build (`src/versions.ts:126-128`). That test has no end anchor, so revision tags `<build>-r<n>` also pass it and would list as builds of their own.
- `mineableElements` and `locations` stay arrays ([game-mining](../datasets/game-mining.md), [game-mining-spawns](../datasets/game-mining-spawns.md)).
- General rules for every dataset: `_build` equals the tag, the `_schema` stem equals the file stem ([datasets README](../datasets/README.md#consumers)).

## Its own models and hypotheses

SCMCP adds few readings of its own; these are its choices, not record facts.

- **Identity across patches.** A class or record name is taken as stable across patches where a display name is not ([src/versions.ts:241-253](https://github.com/voidput/SCMCP/blob/8947a90/src/versions.ts)).
- **Default collections.** The `by*` keys are treated as derived indexes and never diffed, so a default always points at the collection of record ([src/versions.ts:25-30](https://github.com/voidput/SCMCP/blob/8947a90/src/versions.ts)).
- **Immutable tags.** Dumps are cached by commit sha as "immutable per tag"; a republished tag gets a new commit and so a new cache entry ([src/versions.ts:53-55](https://github.com/voidput/SCMCP/blob/8947a90/src/versions.ts), `:193-196`).
- **Vocabulary filter.** Labels that are all digits or under 3 characters are dropped as ids, not spoken words ([src/localdata.ts:111-166](https://github.com/voidput/SCMCP/blob/8947a90/src/localdata.ts)).

## Its docs

- [README.md](https://github.com/voidput/SCMCP/blob/8947a90/README.md): "Patch History & Extracted Game Data" lists the tools; "Configuration" gives `SCMCP_DATA_REPO`, `SCMCP_DATA_REPO_PATH` and `SCMCP_GAME_DATA_DIR`.

## Related

- [datasets README, consumers](../datasets/README.md#consumers): the matrix, where every file is generically reachable from SCMCP
- [game-ships](../datasets/game-ships.md) and [game-ship-components](../datasets/game-ship-components.md): the most-diffed collections
- [game-strings-english](../datasets/game-strings-english.md): the string table it diffs for renames
- [dump-reuse](../plans/specs/dump-reuse.md#f-revisions-instead-of-silent-tag-moves-2026-11-25): revision tags beside build tags
- [consumer-datasets](../plans/specs/consumer-datasets.md): the general contracts
