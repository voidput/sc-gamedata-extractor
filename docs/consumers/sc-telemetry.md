---
title: sc-telemetry (voidput/sc-telemetry)
tags: [docs, consumers]
updated: 2026-11-30
---

# sc-telemetry (voidput/sc-telemetry)

sc-telemetry is an unofficial client, documentation and local dashboard for Star Citizen's local Game Telemetry API (a gRPC service the game client can host on localhost). It has no public site: it runs as a local bridge. It uses three datasets to say what the current ship can do (mining, salvage, refuel and so on, because the game answers OK to those mode actions on any ship), to describe nearby ships, and to label triggerable actions with their keybinds. Sources, first found wins: `--gamedata PATH` / `$SCTELEMETRY_GAMEDATA` (a file or directory), else `<repo>/.tmp/gamedata/<channel>/`. That folder is filled by hand or by the opt-in hub fetch (`--gamedata-fetch`, `sctelemetry/gamedata_hub.py`), which reads the installed build of the configured channel (LIVE or PTU) from `build_manifest.id` and downloads exactly that tag's files from `raw.githubusercontent.com/voidput/sc-gamedata-dumps`, never another build. The dump reader is on branch `feat/gamedata-hub`. Pinned commit: `ed3bc0f`.

## Reads

| Dataset | Fields / keys it uses | Where |
|---|---|---|
| [game-ships](../datasets/game-ships.md) | `_build`; `vehicles[]` `recordName` (class = text after `EntityClassDefinition.`), `displayName` / `name`, `role`, `career`, `size`, `crewSize`, `manufacturerCode` / `manufacturerName` (else `manufacturer`), `capabilities` (11 booleans, `cargo_scu`, `cargoKnown`); fallback `derive_caps`: `loadout.weapons[].type`, `loadout.turrets` / `radars` / `quantumDrives` / `quantumEnforcement` / `missileRacks` / `cargoGrids`, `totals.cargoScu` | `sctelemetry/shipcaps.py:82-108`, `:115-143`, `:163-170`, `:177-200`, `:276-278` |
| [game-ships](../datasets/game-ships.md) (speed walls, uncommitted on 2026-12-28) | `_build`; `vehicles[]` `recordName`, `flight.scmSpeed`, `flight.boostSpeedForward`, `flight.boostSpeedBackward`: the limits its measured figures are banded against. It does not read `flight.speedWall` | `sctelemetry/speedwall.py` `load_walls` |
| [game-salvage](../datasets/game-salvage.md) | `vehicles` or `ships`: a list of class or record names, or objects with `recordName` / `class` / `className` | `sctelemetry/shipcaps.py:29`, `:66-79`, `:273-275` |
| [game-keybinds](../datasets/game-keybinds.md) | `actionmaps[]` `name`; `actions[]` `name`, `label`, `activationMode`, `defaults` (`keyboard`, `mouse`, `gamepad`, `joystick`) | `sctelemetry/keybinds.py:31-61` |
| all three (hub fetch) | `_build`, `_schema`, plus `build.json` `build` and `files[]` (`name` or `data/<name>`, `bytes`, `sha256`) | `sctelemetry/gamedata_hub.py:36`, `:40`, `:93-129` |

## Contracts

From [consumer-datasets](../plans/specs/consumer-datasets.md#contracts-to-keep-no-change-never-break) and the hub checks in `gamedata_hub.py:110-129`:

- `build.json.build` equals the tag; each `files[]` entry's `bytes` and `sha256` match the published bytes. A local copy counts as current only when its sha256 matches, so hashes are always computed from the bytes of the same publish ([dump-reuse](../plans/specs/dump-reuse.md#f-revisions-instead-of-silent-tag-moves-2026-11-25)).
- Every dataset has `_build` equal to the tag, and the `_schema` text before `@` equals the file stem.
- Tags match `^\d+(\.\d+){2,3}$` and equal the game's own build string (`Data.RequestedP4kVersion`, else `Data.Version`, `gamedata_hub.py:43-59`). Revision tags `<build>-r<n>` do not match and are never fetched.
- `game-ships`, `game-salvage` and `game-keybinds` stay at `data/<name>.json`.
- `vehicles[].capabilities` keeps the key names `cargo_scu` and `cargoKnown`; tell sc-telemetry before renaming. Only boolean flags count; a missing key falls back to `derive_caps` (`shipcaps.py:115-126`).
- `game-salvage` `vehicles` keeps one of the shapes `salvage_classes` accepts.
- `game-keybinds` keeps `defaults` per device kind and `label` even when descriptions are redacted; action `name`s keep matching the telemetry API's triggerable action names ([section 5](../plans/specs/consumer-datasets.md#5-telemetry-action-names--game-keybinds-sc-telemetry-no-change-needed)).

## Its own models and hypotheses

These are sc-telemetry's rules, not record facts.

- **`derive_caps`.** Capabilities from the default loadout and the role text: `mining` from `WeaponMining` or a "mining" role, `salvage` from the role or the salvage list (never weapon names), `guns` from `WeaponGun` or turrets, `cargo` from `totals.cargoScu` or cargo grids, and so on. The dataset's `capabilities` copies these rules; they are sc-telemetry's, not the game's ([shipcaps.py:82-108](https://github.com/voidput/sc-telemetry/blob/ed3bc0f/sctelemetry/shipcaps.py)).
- **`cargo: false` means unknown**, not "carries none"; the dashboard shows `?` ([docs/telemetry/api-spec.md](https://github.com/voidput/sc-telemetry/blob/ed3bc0f/docs/telemetry/api-spec.md#85-action-state-map-ship-capabilities-shield-faces)).
- **Variants** sharing a class merge: a flag is on if any variant has it, `cargo_scu` is the largest, descriptive fields come from the first variant ([shipcaps.py:146-200](https://github.com/voidput/sc-telemetry/blob/ed3bc0f/sctelemetry/shipcaps.py)).
- **Manufacturer names** fall back to a built-in code table, with `_2025`-style suffixes stripped ([shipcaps.py:34-41](https://github.com/voidput/sc-telemetry/blob/ed3bc0f/sctelemetry/shipcaps.py)).
- **Speed walls.** `python -m sctelemetry.speedwall` measures, from its own recordings, what the records lack: acceleration and G below and above `flight.scmSpeed`, the fall back to it after boost, and seconds from rest to it (`measured-speed-walls@1`, `_measured: true`). One player's flying, scalar speed only; never record data and not published in the dumps repo.
- **Keybinds.** Telemetry action names are taken verbatim as keybind action names (checked on all 112 of a PTU list); label, activation mode and defaults come from the first actionmap that has them ([keybinds.py:1-11](https://github.com/voidput/sc-telemetry/blob/ed3bc0f/sctelemetry/keybinds.py)).
- **Gating.** A `false` capability shows the button as `N/A` but it can still be pressed, since game data may be stale or the loadout modified ([docs/telemetry/action-state-map.md](https://github.com/voidput/sc-telemetry/blob/ed3bc0f/docs/telemetry/action-state-map.md#operator-modes-and-ship-capabilities)).

## Its docs

- [README.md, "Ship capabilities (optional)"](https://github.com/voidput/sc-telemetry/blob/ed3bc0f/README.md#ship-capabilities-optional): where the datasets go and the opt-in hub fetch.
- [docs/telemetry/api-spec.md §8.5](https://github.com/voidput/sc-telemetry/blob/ed3bc0f/docs/telemetry/api-spec.md#85-action-state-map-ship-capabilities-shield-faces): capability endpoints, source priority, hub fetch checks and the derivation rules.
- [docs/telemetry/action-state-map.md](https://github.com/voidput/sc-telemetry/blob/ed3bc0f/docs/telemetry/action-state-map.md#operator-modes-and-ship-capabilities): why mode buttons are gated by game data.
- [docs/telemetry/people-and-lookup.md](https://github.com/voidput/sc-telemetry/blob/ed3bc0f/docs/telemetry/people-and-lookup.md): nearby-ship info from the ships dataset.
- [docs/telemetry/triggerable-actions.md](https://github.com/voidput/sc-telemetry/blob/ed3bc0f/docs/telemetry/triggerable-actions.md): the triggerable actions whose names match `game-keybinds`.

## Related

- [game-ships](../datasets/game-ships.md): `capabilities` and the identity fields it reads
- [game-salvage](../datasets/game-salvage.md): the vehicle list behind the salvage flag
- [game-keybinds](../datasets/game-keybinds.md): action labels and default inputs
- [datasets README](../datasets/README.md#what-a-published-tag-contains): `build.json` and the published files it verifies
- [consumer-datasets](../plans/specs/consumer-datasets.md#4-game-ships-capabilities-sc-telemetry): the capabilities ask and its rules
- [dump-reuse](../plans/specs/dump-reuse.md#f-revisions-instead-of-silent-tag-moves-2026-11-25): revisions and why hashes must match the bytes
