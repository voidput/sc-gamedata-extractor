---
title: Bindscape (voidput/scsticks)
tags: [docs, consumers]
updated: 2026-11-30
---

# Bindscape (voidput/scsticks)

Bindscape (repo `voidput/scsticks`) is the HOTAS and keybinding editor at bindscape.starorg.tools: it edits Star Citizen actionmaps and game settings against the game's own action catalogue and option defaults. It reads [game-keybinds](../datasets/game-keybinds.md) and [game-attributes](../datasets/game-attributes.md) through two importers that write `public/data/games/star-citizen/actions.json` and `attributes.json` (LIVE) or `actions-ptu.json` and `attributes-ptu.json` (PTU, `--channel PTU`). `data-sync.yml` runs on the `gamedata-published` repository dispatch or a `workflow_dispatch` (tag, LIVE|PTU; `make publish` sends the latter), sparse-clones the tag's `data/`, skips a file whose committed bake has a newer `_build`, runs both importers, records a build-to-build entry in `changelog.json` (`scripts/data_changelog.mjs`), runs `npm test` (LIVE is gated by it; PTU only reports missing curated keys), commits and deploys. Run by hand, the importers default to a sibling checkout (`../sc-gamedata/data/`). Pinned commit: `bb08250`.

## Reads

| Dataset | Fields / keys it uses | Where |
|---|---|---|
| [game-keybinds](../datasets/game-keybinds.md) | `actionmaps` (required), `_schema` (must be `game-keybinds@1` when present), `_build`; per map `name`, `label` (maps `debug`, `flycam`, `server_renderer` or labelled "(dev only)" dropped); per action `name`, `label`, `defaults.keyboard` / `mouse` / `gamepad` / `joystick`, `optionGroup`, `category`, `activationMode`, `perDeviceActivation`, `flags.noModifiers`, `states[]{name, label}`; `optionTrees[]` `type`, `groups[]` `name`, `label`, `parent`, `showInvert`, `showCurve`, `invert`, `exponent`; `activationModes[]` `name` plus its non-null fields | `scripts/import_sc_keybinds.js:27-35`, `:55-58`, `:69-93`, `:98-114`, `:118-121`, `:125` |
| [game-attributes](../datasets/game-attributes.md) | `attributes` (required), `_schema` (must be `game-attributes@1` when present), `_build`, `version`; per row `platform` (PC rows: null or containing `pc`), `name`, `cvar`, `default`, `label`, `labelKey`, `confirmation` | `scripts/import_sc_attributes.js:25-31`, `:36-46`, `:48-57`, `:61-62` |

## Contracts

- Never redact `label`, `labelKey`, `optionTrees` (`showInvert`, `showCurve`, `invert`, `exponent`, `parent`), `optionGroup`, `platform`, `confirmation` or `version`; never add them to `PROSE_FIELDS` or the Rust redaction list ([consumer-datasets](../plans/specs/consumer-datasets.md#contracts-to-keep-no-change-never-break), [tool-data-sync](../plans/specs/tool-data-sync.md) step 5).
- `_schema` stays `game-keybinds@1` and `game-attributes@1` unless the importers change: any other value fails the bake (`import_sc_keybinds.js:33-35`, `import_sc_attributes.js:29-31`).
- Action and attribute names keep matching the hand-curated keys in `settings.json`, `presets.json` and `essentials.json`: a LIVE rename fails `npm test` and stops the sync ([tool-data-sync](../plans/specs/tool-data-sync.md) step 5).
- `defaults` stays a per-device-kind map of input strings; `_build` is copied through and is what the sync's no-regress guard compares.
- General rules for every dataset: `_build` equals the tag, the `_schema` stem equals the file stem ([datasets README](../datasets/README.md#consumers)).

## Its own models and hypotheses

These are Bindscape's choices, not record facts.

- **Dev-only maps** (`debug`, `flycam`, `server_renderer`) are dropped as "unusable on live servers" ([import_sc_keybinds.js:55-58](https://github.com/voidput/scsticks/blob/bb08250/scripts/import_sc_keybinds.js)).
- **Input form.** Defaults are reordered to modifiers first (`u+lshift` to `lshift+u`), and two modifiers with no key take the last as the key ([import_sc_keybinds.js:37-50](https://github.com/voidput/scsticks/blob/bb08250/scripts/import_sc_keybinds.js)). Defaults are applied to device instance 1 of each kind (`kb1`, `mo1`, `gp1`, `js1`) ([docs/data-formats.md](https://github.com/voidput/scsticks/blob/bb08250/docs/data-formats.md)).
- **Option trees.** `UIShow*` 1 is read as a shown leaf, -1 as a section whose setting cascades, 0 or absent as hidden; only shown or cascading groups are offered ([import_sc_keybinds.js:95-98](https://github.com/voidput/scsticks/blob/bb08250/scripts/import_sc_keybinds.js)). Activation mode numbers are kept as written because "units are not stated in the file" (`:116-117`).
- **Attributes.** One entry per option name: the first PC-specific row gives the default and every `cvar` is kept ([import_sc_attributes.js:33-46](https://github.com/voidput/scsticks/blob/bb08250/scripts/import_sc_attributes.js)).
- **Curated layers.** `essentials.json` (bindings people miss) and `settings.json` (categories, types, ranges, help) are hand-made on top of the game data ([essential-bindings spec](https://github.com/voidput/scsticks/blob/bb08250/docs/plans/specs/essential-bindings.md), [docs/data-formats.md](https://github.com/voidput/scsticks/blob/bb08250/docs/data-formats.md)).

## Its docs

- [docs/data-formats.md](https://github.com/voidput/scsticks/blob/bb08250/docs/data-formats.md): the shapes of `actions.json`, the `*-ptu.json` channel files, `changelog.json` and `attributes.json` / `settings.json` / `presets.json`.
- [docs/tooling.md](https://github.com/voidput/scsticks/blob/bb08250/docs/tooling.md): the two importer commands and when to run them.
- [docs/plans/specs/game-data-channels-changelog.md](https://github.com/voidput/scsticks/blob/bb08250/docs/plans/specs/game-data-channels-changelog.md): the PTU channel and the game data changelog, with measured LIVE/PTU deltas.
- [docs/plans/specs/essential-bindings.md](https://github.com/voidput/scsticks/blob/bb08250/docs/plans/specs/essential-bindings.md): the curated essentials list and its action ids.
- [docs/plans/specs/game-settings.md](https://github.com/voidput/scsticks/blob/bb08250/docs/plans/specs/game-settings.md): the settings editor built on `game-attributes`.

## Related

- [game-keybinds](../datasets/game-keybinds.md): the action catalogue it bakes
- [game-attributes](../datasets/game-attributes.md): the option defaults it bakes
- [game-strings-english](../datasets/game-strings-english.md): where the resolved labels come from
- [datasets README, redaction](../datasets/README.md#redaction): why its label fields stay unredacted
- [consumer-datasets](../plans/specs/consumer-datasets.md): the Bindscape contract
- [tool-data-sync](../plans/specs/tool-data-sync.md): step 5, its data sync
