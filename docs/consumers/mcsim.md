---
title: MCsim (voidput/MCsim)
tags: [docs, consumers]
updated: 2026-11-30
---

# MCsim (voidput/MCsim)

MCsim (MultiCrew Sim, local clone `~/git/persim`) is the crew-combat toolset at mcsim.starorg.tools: a turret coverage sim plus the Fire targets (`fire.html`), Time to kill (`ttk.html`) and Missiles & countermeasures (`ordnance.html`) pages. Its Python bakes read parsed datasets from `$SC_GAMEDATA/data` (LIVE) or `data-ptu` (PTU), default a sibling checkout `../sc-gamedata`. `data-sync.yml` runs on the `gamedata-published` dispatch or `workflow_dispatch` (tag, LIVE|PTU): it sparse-clones the dumps tag, links its `data/` as the channel's dir, skips when the committed `fire*.json` holds a newer build, runs `build_fire.py` then `build_ttk.py`, commits `public/{fire,ttk}{,-ptu}.json` and `*-channels.json` as `data: <CHANNEL> <build>`, and deploys Pages. The ordnance bake (`build_ordnance.py`) still reads raw records and stays local; its committed `ordnance*.json` feeds the TTK bake. Pinned commit: `4cda5ad`.

## Reads

| Dataset | Fields / keys it uses | Where |
|---|---|---|
| [game-fire](../datasets/game-fire.md) | `_build`; `rules` (FireHazardGlobalParams fields); `items[]` by lower-cased `recordName` stem: `health`, `damageMultipliers`, `ignite[]` (`state`, `belowHealthRatio`, `chance`, `strength`, `radius`), `deathExplosion` / `hitExplosion` (`damage`, `minRadius`, `maxRadius`), `overheat` (`warning`, `at`, `recovery`), `misfireTemperature`, `temperature` (`coolingEqualizationRate`, `temperatureDifference`, `heatGen`, `minCoolingTemperature`, `enabled`), `misfire` (`fireByLevel`, `trigger`, `window`), `misfireParams` (`conditions[]` of type `SMisfireStatCondition`, `window`, `levels[][].effects`), `size` | `scripts/build_fire.py:54`, `:78-84`, `:86-118`, `:121-122`, `:143-160`, `:285-288` |
| [game-ships](../datasets/game-ships.md) | Fire: `vehicles[]` `recordName`, `movementClass`, `displayName` / `name`, `size`, `role`, loadout slots (`radars`, `powerPlants`, `coolers`, `shields`, `quantumDrives`, `jumpDrives`, `lifeSupport`, `batteries`, `fuelTanks`, `quantumFuelTanks`, `missiles`) with `item`, `count`, `ports[]{name, flags}`, `armor.health` / `deflection` / `damageMultiplier`, `totals.shieldHealth`. TTK: `hullDefinitions`, `hull.health` / `definition` / `vitalHealthMin` / `parts`, `loadout.shields` / `weapons[].stations[]{port, control, controllableTags}` / `missiles` / `seats`, `totals.shieldHealth` / `shieldRegen`, `shieldEmitter.faceType`, `armor.poolResistances`, `damageModel.componentPenetrationDamageMultiplier`, `crewSize`. Ordnance: `crossSection`, `boundingBox`, emitter slots, `countermeasures` (`ammo`, `capacity`, `count`), `armor.signals`, `flight` `pitch` / `yaw` / `roll` / `scmSpeed`, `totals.armorHealth` | `scripts/build_fire.py:37-43`, `:163-228`, `:285`; `scripts/build_ttk.py:164-176`, `:194-271`, `:292`; `scripts/build_ordnance.py:272-333` |
| [game-ship-components](../datasets/game-ship-components.md) | Every category list by `recordName` stem: `name`, `size`, `durability.selfRepair` (`count`, `seconds`, `healthRatio`), `distortionMax`, `distortion` (`max`, `decayDelay`, `decayRate`, `warningRatio`, `powerOnlyAtMax`); `shields[]` `detail.absorption` / `resistance` (min, max per type), `stats.MaxShieldHealth` / `MaxShieldRegen` / `DamagedRegenDelay` / `DownedRegenDelay`; `em` / `ir` of the emitter slots | `scripts/build_fire.py:125-133`, `:194-211`; `scripts/build_ttk.py:144-161`; `scripts/build_ordnance.py:65`, `:274-295` |
| [game-weapons](../datasets/game-weapons.md) | `shipWeapons[]` with `type == "WeaponGun"` and `size >= 1`: `recordName`, `name`, `size`, `manufacturer`, `ammo.damage`, `ammo.damagePerShot`, `modes[0].alpha` / `fireRate` / `kind` / `dps`, `alpha`, `fireRate`, `dps`, `sustainedDps`, `burst` (`shots`, `seconds`, `limit`), `range`, `speed`, `penetration`, `ammo.penetration`, `ammo.penetrationRadius.near`. `missiles[]`: `recordName`, `name`, `size`, `damage`, `explosionRadius`, `speed`, `trackingSignal` | `scripts/build_fire.py:136-140`, `:246-273`; `scripts/build_ttk.py:50-90`, `:126-141`; `scripts/build_ordnance.py:81-86` |
| [game-blueprints](../datasets/game-blueprints.md), [game-item-sources](../datasets/game-item-sources.md), [game-loot](../datasets/game-loot.md), [game-missions](../datasets/game-missions.md), [game-wikelo-trades](../datasets/game-wikelo-trades.md) | No fields: the whole file text, lower-cased, is searched for each gun's record id to flag "craft" (blueprints) or "loot" (the other four). All optional | `scripts/build_ttk.py:98-125` |

`build_data.py` is a separate, local-only per-ship bake for the turret sim (outputs gitignored). It reads `game-weapons` `shipWeapons` stats and `game-ships` `flight`, `totals` and `boundingBox` from the sibling checkout (`scripts/build_data.py:208-236`, `:290-314`), and opens the raw ammo record for `inheritVelocity`, which `game-weapons` drops.

## Contracts

- `game-ships._build` equals `game-fire._build`, or `build_fire.py` exits (`:285-288`). Publish writes one extract, so this holds ([consumer-datasets](../plans/specs/consumer-datasets.md#contracts-to-keep-no-change-never-break)).
- A tag must carry `game-ships`, `game-ship-components`, `game-fire` and `game-weapons`, or the sync skips it (`.github/workflows/data-sync.yml:107-109`). The build (payload, else `build.json.build`, else the tag) must be dotted numbers for the no-regress guard (`:98-126`).
- `game-fire`: keep the fuel-tank rows and `hitExplosion` in their built shape ([items 1 and 2](../plans/specs/consumer-datasets.md#1-game-fire-fuel-tanks-mcsim)). `misfire` keeps meaning "can start a fire", `temperature` stays the rate form (read without a guard), `misfireParams` stays separate ([game-fire](../datasets/game-fire.md)).
- `game-fire` `hitExplosion` totals stay equal to `game-weapons` `missiles[].damageTotal` ([game-weapons](../datasets/game-weapons.md)).
- Joins are by lower-cased `recordName` stem (text after the last `.`) and loadout `item`; a name that looks like a record id (`[A-Za-z0-9]+(_[A-Za-z0-9]+)+`) is treated as missing (`build_fire.py:198`, `:223`).
- `ports[]` per loadout entry with `flags` as a word list; an entry without `ports` turns port data off for that part (`build_fire.py:180-184`, [game-ships](../datasets/game-ships.md)).
- General rules for every dataset: `_build` equals the tag, the `_schema` stem equals the file stem ([datasets README](../datasets/README.md#consumers)).

## Its own models and hypotheses

These are MCsim's readings, labelled as such in its own code and pages, not record facts.

- **`invisible` port flag.** A part whose every port is flagged `invisible` is "probably not a physical item in the ship"; not a targeting flag, since small ships flag nearly everything. The page can rank such parts last, drop them or add a cost penalty ([src/firemodel.ts:139-147](https://github.com/voidput/MCsim/blob/4cda5ad/src/firemodel.ts), [src/fire/lib.ts](https://github.com/voidput/MCsim/blob/4cda5ad/src/fire/lib.ts)).
- **Distortion misfire.** Reads the misfire condition's `distortion` ratio as "pool at or above ratio × max", which the records do not settle ([src/firemodel.ts:81-86](https://github.com/voidput/MCsim/blob/4cda5ad/src/firemodel.ts)).
- **Heat cascade.** Temperature equalises at `coolingEqualizationRate` per `temperatureDifference`, and a burning room is taken to sit at the rules' 900 K convection temperature ([src/firemodel.ts:225-229](https://github.com/voidput/MCsim/blob/4cda5ad/src/firemodel.ts)).
- **TTK damage path.** Shield absorption and resistance range ends, deflection as a threshold, the armour pool vs hull split and hull health are marked "Hypothesis" step by step ([src/ttkmodel.ts:1-20](https://github.com/voidput/MCsim/blob/4cda5ad/src/ttkmodel.ts)). Its research report checks 25 of the "How it's counted" claims: 6 proven, 10 supported, 5 contradicted, 4 unknown ([docs/research/ttk-how-its-counted.md](https://github.com/voidput/MCsim/blob/4cda5ad/docs/research/ttk-how-its-counted.md)).
- **TTK bake choices.** Beams become 10 energy ticks a second ("every beam record's damagePerSecond is DamageEnergy"); one absorption/resistance set is baked for all shield generators, with a warning when one differs; per-hit damage is ammo damage scaled to the first mode's `alpha`; where a gun can be had comes from text matches in five datasets, not shops ([scripts/build_ttk.py](https://github.com/voidput/MCsim/blob/4cda5ad/scripts/build_ttk.py)).
- **Ordnance.** Which missile controller governs which missile is not linked in the records: a controller named "torpedo" governs size 6 and up, else the largest non-turret controller governs all ([scripts/missile_controllers.py](https://github.com/voidput/MCsim/blob/4cda5ad/scripts/missile_controllers.py)). Every lock and countermeasure combining rule is a hypothesis with a switch; EM and CS scales are assumed ×1000 ([src/cm.ts](https://github.com/voidput/MCsim/blob/4cda5ad/src/cm.ts)).
- **Ship list.** Spaceships only, an id regex skips AI, template, wreck and event variants, and variants sharing a display name collapse to the shortest id ([scripts/build_fire.py:37](https://github.com/voidput/MCsim/blob/4cda5ad/scripts/build_fire.py)).

## Its docs

- [README.md](https://github.com/voidput/MCsim/blob/4cda5ad/README.md): "Data sources", "Fire targets (`fire.html`)" and "Missiles & countermeasures (`ordnance.html`)" say which records each page bakes from.
- [docs/research/ttk-how-its-counted.md](https://github.com/voidput/MCsim/blob/4cda5ad/docs/research/ttk-how-its-counted.md): verdicts on the TTK model's claims, and section 4 lists fields MCsim would want from sc-gamedata.

## Related

- [game-fire](../datasets/game-fire.md): the fire bake's main input
- [game-ships](../datasets/game-ships.md): loadouts, port flags, hull and shield emitter for all three bakes
- [game-ship-components](../datasets/game-ship-components.md): self-repair, distortion, shields, signatures
- [game-weapons](../datasets/game-weapons.md): guns and missiles for fire and TTK
- [game-ordnance](../datasets/game-ordnance.md): the dataset meant to replace the raw-record ordnance bake
- [fire](../datacore/fire.md) and [damage-health](../datacore/damage-health.md): the records behind the fire and TTK models
- [ordnance-sensors](../datacore/ordnance-sensors.md): missiles, racks, controllers, countermeasures
- [consumer-datasets](../plans/specs/consumer-datasets.md): fuel tanks, `hitExplosion`, `game-ordnance` asks
- [tool-data-sync](../plans/specs/tool-data-sync.md): steps 6 and 7, the fire and ordnance moves
