---
title: sc-gamedata docs
tags: [docs]
updated: 2026-12-28
---

# sc-gamedata docs

Plain-markdown index. Obsidian index: [Home.md](Home.md).

## Plans

- [Plans index](plans/README.md) — now, next, later, specs
- [Changelog](changelog.md) — what changed in the extractor and the published data, by day
- [Active sprint](plans/now/todo.md)
- [Backlog](plans/next/backlog.md)
- [Ideas](plans/later/ideas.md)

## Specs

- [Dump enhancements](plans/specs/dump-enhancements.md) — port starorg-codex derived fields into published dumps, strip prose (active)
- [Rust pipeline](plans/specs/rust-pipeline.md) — Rust crate here as the dataset producer (active)
- [Tool data sync](plans/specs/tool-data-sync.md) — dumps hub fans out to snares, MCsim, Bindscape via GHA, LIVE + PTU (active)
- [Flight model blocks](plans/specs/flight-model-blocks.md) — game-ships flight: boost from the block the flight-model flag selects, both blocks named, new-model fields moved (draft)
- [Crafting data](plans/specs/crafting-data.md) — game-blueprints: quality-to-stat modifiers per slot, properties, fabricators, starter blueprints; owns item provenance (draft)
- [Wikelo trades data](plans/specs/wikelo-trades-data.md) — game-wikelo-trades: prerequisites, availability, tags and locations joined onto each trade (draft)
- [Cargo grid data](plans/specs/cargo-grid-data.md) — cargo grid cells and item sizes on ships, cargoHandling, landingPadSizes; phase 1 built, docking, pads and grid position open (active)
- [Stealth signature data](plans/specs/stealth-signature-data.md) — game-ship-components radar rules, cross-section globals, radar group modifiers, heat-to-IR and spikes; game-ships thruster items and base signatures; no schema bump (draft)
- [Dump reuse](plans/specs/dump-reuse.md) — build.json manifest, _schema, game-npc-loadouts for starorg-codex reuse (done)
- [Consumer datasets](plans/specs/consumer-datasets.md) — dataset asks from snares/MCsim/Bindscape/sc-telemetry: game-fire gaps, game-ordnance, ship capabilities (done)
- [Cross-dataset derivations](plans/specs/cross-dataset-derivations.md) — joins over published datasets: reverse links, missions × reputation/starmap, tag index, resource chain, per-ship totals (done)

## DataCore

The raw game records, documented per system. Datasets are built from these.

- [The data file: DataCore record map](datacore/README.md) — every record folder on LIVE and PTU, which dataset reads it, how the notes are made
- [Fire in the game records](datacore/fire.md) — fire rules, what ignites, what burns, extinguishing, and what game-fire still leaves in the records
- [Item resource network](datacore/item-resource-network.md) — power, coolant and heat, fuel, life support, misfires and wear
- [Damage and health](datacore/damage-health.md) — damage types, resistances, armour, penetration, shields, explosions
- [Ordnance and sensors](datacore/ordnance-sensors.md) — missiles, bombs, mines, countermeasures, radar, signatures, lock
- [Quantum and flight](datacore/quantum-flight.md) — quantum drives, interdiction, jump points, thrusters, IFCS, fuel
- [Rooms and atmosphere](datacore/rooms-atmosphere.md) — rooms, connectors, gases, life support, what the air does to an actor
- [LIVE vs PTU](datacore/live-vs-ptu.md) — every folder, struct and field that differs between 4.10.201.48085 and 5.0.202.46035

## Consumers

Tool repos that read the published datasets.

- [Consumers index](consumers/README.md)
- [snares](consumers/snares.md) — quantum snare planner; bakes starmap, ship-components, quantum and ships, LIVE and PTU
- [MCsim](consumers/mcsim.md) — fire, time-to-kill and ordnance pages; its TTK model and hypotheses
- [Bindscape](consumers/bindscape.md) — HOTAS and keybinding editor; bakes game-keybinds and game-attributes
- [sc-telemetry](consumers/sc-telemetry.md) — Game Telemetry API bridge; ship capabilities and action labels
- [SCMCP](consumers/scmcp.md) — MCP server; dataset diffs across build tags and local search
- [starorg-codex](consumers/starorg-codex.md) — desktop app; dump reader for the installed build, obtain hints, missing names

## Datasets

- [The data pack](datasets/README.md) — what a tag holds, header fields, dependencies, consumer matrix
- [game-ammo](datasets/game-ammo.md) — Every `AmmoParams` record
- [game-armor](datasets/game-armor.md) — Personal armour and clothing
- [game-atmosphere](datasets/game-atmosphere.md) — The room-system reference: gas and heat transfer rates, every gas, composition and atmosphere state, room classes, connector sets, and the player's pressure, oxygen, temperature and radiation thresholds
- [game-attributes](datasets/game-attributes.md) — The game's default option values (graphics, audio, camera, flight, HUD, input), one row per `<Attr>` in…
- [game-blueprints](datasets/game-blueprints.md) — Crafting blueprints
- [game-bodies](datasets/game-bodies.md) — Planets and moons: radius, gravity, atmosphere state and gas mix, with a derived pressure and density curve
- [game-cargo](datasets/game-cargo.md) — What NPC and mission ships spawn carrying (`CargoManifest` records), and the freight elevator and…
- [game-commodities](datasets/game-commodities.md) — Every resource type the economy knows (metals, gases, processed goods and the placeholder groups for heat,…
- [game-console](datasets/game-console.md) — Console variables and commands from the game executable, with flags, defaults, help text and the quality-preset groups
- [Console reference](datasets/console/README.md) — every console variable and command by category, with flags, defaults and help
- [console-ai](datasets/console/console-ai.md) — console variables, category `ai`
- [console-ca](datasets/console/console-ca.md) — console variables, category `ca`
- [console-e](datasets/console/console-e.md) — console variables, category `e`
- [console-es](datasets/console/console-es.md) — console variables, category `es`
- [console-fx](datasets/console/console-fx.md) — console variables, category `fx`
- [console-g](datasets/console/console-g.md) — console variables, category `g`
- [console-i](datasets/console/console-i.md) — console variables, category `i`
- [console-net](datasets/console/console-net.md) — console variables, category `net`
- [console-other](datasets/console/console-other.md) — console variables, category `other`
- [console-p](datasets/console/console-p.md) — console variables, category `p`
- [console-pl](datasets/console/console-pl.md) — console variables, category `pl`
- [console-r](datasets/console/console-r.md) — console variables, category `r`
- [console-s](datasets/console/console-s.md) — console variables, category `s`
- [console-sys](datasets/console/console-sys.md) — console variables, category `sys`
- [console-ui](datasets/console/console-ui.md) — console variables, category `ui`
- [console-v](datasets/console/console-v.md) — console variables, category `v`
- [console-w](datasets/console/console-w.md) — console variables, category `w`
- [game-consumables](datasets/game-consumables.md) — Medpens, pills, food and drink, and what taking one does
- [game-containers](datasets/game-containers.md) — Every `InventoryContainer` record
- [game-contracts](datasets/game-contracts.md) — Contract generator contracts: cooldown and respawn timers, prerequisites, rewards, subcontract ids
- [game-fire](datasets/game-fire.md) — The fire-hazard rules every fire obeys (ignition by damage type, oxygen window, spread, room heat, player…
- [game-fps-weapons](datasets/game-fps-weapons.md) — A thin catalogue of personal weapons
- [game-item-obtain](datasets/game-item-obtain.md) — Where each item comes from, worked out once per build
- [game-item-sources](datasets/game-item-sources.md) — Where items spawn and what hands them out
- [game-item-tags](datasets/game-item-tags.md) — Every item record that carries record-level tags, with those tags resolved from GUIDs to paths…
- [game-keybinds](datasets/game-keybinds.md) — The game's default control bindings
- [game-law](datasets/game-law.md) — The law system
- [game-loot](datasets/game-loot.md) — Loot tables and archetypes with their weights, in the game's own shape, compacted
- [game-manufacturers](datasets/game-manufacturers.md) — The in-fiction companies behind ships, components and gear
- [game-mining-spawns](datasets/game-mining-spawns.md) — Where ores spawn
- [game-mining](datasets/game-mining.md) — The physics of breaking rock, per mineable element
- [game-missions](datasets/game-missions.md) — Every `MissionBrokerEntry` record, the contracts the mobiGlas contract manager offers
- [game-npc-loadouts](datasets/game-npc-loadouts.md) — What each NPC type (actor) can spawn wearing and wielding, which is what its body can be looted for…
- [game-ordnance](datasets/game-ordnance.md) — Guided ordnance and what launches and decoys it: missiles with seeker, fuse and flight phases, bombs, mines, countermeasure ammo and launchers, racks, controllers, and each ship's rack and controller ids
- [game-paints](datasets/game-paints.md) — Every ship paint and the vehicles it fits, by the game's port tag rule
- [game-quantum](datasets/game-quantum.md) — The global quantum-travel rules every quantum drive obeys
- [game-refining](datasets/game-refining.md) — What the client knows about refining
- [game-reputation](datasets/game-reputation.md) — Every reputation rank (`SReputationStandingParams` record)
- [game-salvage](datasets/game-salvage.md) — The global salvage constants
- [game-search-index](datasets/game-search-index.md) — The fuzzy-find entries, precomputed
- [game-ship-components](datasets/game-ship-components.md) — Everything that slots into a ship and carries a stat
- [game-ships](datasets/game-ships.md) — Every ship and ground vehicle record
- [game-shops](datasets/game-shops.md) — The global rules that every shop and commodity kiosk applies
- [game-starmap](datasets/game-starmap.md) — Every `StarMapObject` record (star systems, stars, planets, moons, stations, outposts, points of interest,…
- [game-strings-english](datasets/game-strings-english.md) — The English string table (`global.ini`) as a dataset
- [game-tag-index](datasets/game-tag-index.md) — Tag path → the items carrying it and the loot records selecting it (derived)
- [game-weapons](datasets/game-weapons.md) — The combat baseline
- [game-wikelo-trades](datasets/game-wikelo-trades.md) — Wikelo Emporium barter trades
