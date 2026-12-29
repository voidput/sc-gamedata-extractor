---
title: sc-gamedata docs
tags: [docs]
updated: 2026-12-28
---

# sc-gamedata docs

Vault index (Obsidian). Plain-link twin: [README.md](README.md).

## Plans

- [[plans/README]] — ([open](plans/README.md)) — plans index: now, next, later, specs
- [[changelog]] — ([open](changelog.md)) — what changed in the extractor and the published data, by day
- [[plans/now/todo]] — ([open](plans/now/todo.md)) — active sprint
- [[plans/next/backlog]] — ([open](plans/next/backlog.md)) — confirmed backlog
- [[plans/later/ideas]] — ([open](plans/later/ideas.md)) — ice box

## Specs

- [[dump-enhancements]] — ([open](plans/specs/dump-enhancements.md)) — port starorg-codex derived fields into published dumps, strip prose (active)
- [[rust-pipeline]] — ([open](plans/specs/rust-pipeline.md)) — Rust crate here as the dataset producer (active)
- [[tool-data-sync]] — ([open](plans/specs/tool-data-sync.md)) — dumps hub fans out to snares, MCsim, Bindscape via GHA, LIVE + PTU (active)
- [[flight-model-blocks]] — ([open](plans/specs/flight-model-blocks.md)) — game-ships flight: boost from the block the flight-model flag selects, both blocks named, new-model fields moved (draft)
- [[crafting-data]] — ([open](plans/specs/crafting-data.md)) — game-blueprints: quality-to-stat modifiers per slot, properties, fabricators, starter blueprints; owns item provenance (draft)
- [[wikelo-trades-data]] — ([open](plans/specs/wikelo-trades-data.md)) — game-wikelo-trades: prerequisites, availability, tags and locations joined onto each trade (draft)
- [[cargo-grid-data]] — ([open](plans/specs/cargo-grid-data.md)) — cargo grid cells and item sizes on ships, cargoHandling, landingPadSizes; phase 1 built, docking, pads and grid position open (active)
- [[stealth-signature-data]] — ([open](plans/specs/stealth-signature-data.md)) — game-ship-components radar rules, cross-section globals, radar group modifiers, heat-to-IR and spikes; game-ships thruster items and base signatures; no schema bump (draft)
- [[dump-reuse]] — ([open](plans/specs/dump-reuse.md)) — build.json manifest, _schema, game-npc-loadouts for starorg-codex reuse (done)
- [[consumer-datasets]] — ([open](plans/specs/consumer-datasets.md)) — dataset asks from snares/MCsim/Bindscape/sc-telemetry: game-fire gaps, game-ordnance, ship capabilities (done)
- [[cross-dataset-derivations]] — ([open](plans/specs/cross-dataset-derivations.md)) — joins over published datasets: reverse links, missions × reputation/starmap, tag index, resource chain, per-ship totals (done)

## DataCore

The raw game records, documented per system. Datasets are built from these.

- [[datacore/README]] — ([open](datacore/README.md)) — every record folder on LIVE and PTU, which dataset reads it, how the notes are made
- [[fire]] — ([open](datacore/fire.md)) — fire rules, what ignites, what burns, extinguishing, and what game-fire still leaves in the records
- [[item-resource-network]] — ([open](datacore/item-resource-network.md)) — power, coolant and heat, fuel, life support, misfires and wear
- [[damage-health]] — ([open](datacore/damage-health.md)) — damage types, resistances, armour, penetration, shields, explosions
- [[ordnance-sensors]] — ([open](datacore/ordnance-sensors.md)) — missiles, bombs, mines, countermeasures, radar, signatures, lock
- [[quantum-flight]] — ([open](datacore/quantum-flight.md)) — quantum drives, interdiction, jump points, thrusters, IFCS, fuel
- [[rooms-atmosphere]] — ([open](datacore/rooms-atmosphere.md)) — rooms, connectors, gases, life support, what the air does to an actor
- [[live-vs-ptu]] — ([open](datacore/live-vs-ptu.md)) — every folder, struct and field that differs between 4.10.201.48085 and 5.0.202.46035

## Consumers

Tool repos that read the published datasets.

- [[consumers/README]] — ([open](consumers/README.md)) — consumers index
- [[snares]] — ([open](consumers/snares.md)) — quantum snare planner; bakes starmap, ship-components, quantum and ships, LIVE and PTU
- [[mcsim]] — ([open](consumers/mcsim.md)) — fire, time-to-kill and ordnance pages; its TTK model and hypotheses
- [[bindscape]] — ([open](consumers/bindscape.md)) — HOTAS and keybinding editor; bakes game-keybinds and game-attributes
- [[sc-telemetry]] — ([open](consumers/sc-telemetry.md)) — Game Telemetry API bridge; ship capabilities and action labels
- [[scmcp]] — ([open](consumers/scmcp.md)) — MCP server; dataset diffs across build tags and local search
- [[starorg-codex]] — ([open](consumers/starorg-codex.md)) — desktop app; dump reader for the installed build, obtain hints, missing names

## Datasets

- [[datasets/README]] — ([open](datasets/README.md)) — the data pack: what a tag holds, header fields, dependencies, consumer matrix
- [[game-ammo]] — ([open](datasets/game-ammo.md)) — Every `AmmoParams` record
- [[game-armor]] — ([open](datasets/game-armor.md)) — Personal armour and clothing
- [[game-atmosphere]] — ([open](datasets/game-atmosphere.md)) — The room-system reference: gas and heat transfer rates, every gas, composition and atmosphere state, room classes, connector sets, and the player's pressure, oxygen, temperature and radiation thresholds
- [[game-attributes]] — ([open](datasets/game-attributes.md)) — The game's default option values (graphics, audio, camera, flight, HUD, input), one row per `<Attr>` in…
- [[game-blueprints]] — ([open](datasets/game-blueprints.md)) — Crafting blueprints
- [[game-bodies]] — ([open](datasets/game-bodies.md)) — Planets and moons: radius, gravity, atmosphere state and gas mix, with a derived pressure and density curve
- [[game-cargo]] — ([open](datasets/game-cargo.md)) — What NPC and mission ships spawn carrying (`CargoManifest` records), and the freight elevator and…
- [[game-commodities]] — ([open](datasets/game-commodities.md)) — Every resource type the economy knows (metals, gases, processed goods and the placeholder groups for heat,…
- [[game-console]] — ([open](datasets/game-console.md)) — Console variables and commands from the game executable, with flags, defaults, help text and the quality-preset groups
- [[datasets/console/README]] — ([open](datasets/console/README.md)) — console reference: every variable and command by category, with flags, defaults and help
- [[console-ai]] — ([open](datasets/console/console-ai.md)) — console variables, category `ai`
- [[console-ca]] — ([open](datasets/console/console-ca.md)) — console variables, category `ca`
- [[console-e]] — ([open](datasets/console/console-e.md)) — console variables, category `e`
- [[console-es]] — ([open](datasets/console/console-es.md)) — console variables, category `es`
- [[console-fx]] — ([open](datasets/console/console-fx.md)) — console variables, category `fx`
- [[console-g]] — ([open](datasets/console/console-g.md)) — console variables, category `g`
- [[console-i]] — ([open](datasets/console/console-i.md)) — console variables, category `i`
- [[console-net]] — ([open](datasets/console/console-net.md)) — console variables, category `net`
- [[console-other]] — ([open](datasets/console/console-other.md)) — console variables, category `other`
- [[console-p]] — ([open](datasets/console/console-p.md)) — console variables, category `p`
- [[console-pl]] — ([open](datasets/console/console-pl.md)) — console variables, category `pl`
- [[console-r]] — ([open](datasets/console/console-r.md)) — console variables, category `r`
- [[console-s]] — ([open](datasets/console/console-s.md)) — console variables, category `s`
- [[console-sys]] — ([open](datasets/console/console-sys.md)) — console variables, category `sys`
- [[console-ui]] — ([open](datasets/console/console-ui.md)) — console variables, category `ui`
- [[console-v]] — ([open](datasets/console/console-v.md)) — console variables, category `v`
- [[console-w]] — ([open](datasets/console/console-w.md)) — console variables, category `w`
- [[game-consumables]] — ([open](datasets/game-consumables.md)) — Medpens, pills, food and drink, and what taking one does
- [[game-containers]] — ([open](datasets/game-containers.md)) — Every `InventoryContainer` record
- [[game-contracts]] — ([open](datasets/game-contracts.md)) — Contract generator contracts: cooldown and respawn timers, prerequisites, rewards, subcontract ids
- [[game-fire]] — ([open](datasets/game-fire.md)) — The fire-hazard rules every fire obeys (ignition by damage type, oxygen window, spread, room heat, player…
- [[game-fps-weapons]] — ([open](datasets/game-fps-weapons.md)) — A thin catalogue of personal weapons
- [[game-item-obtain]] — ([open](datasets/game-item-obtain.md)) — Where each item comes from, worked out once per build
- [[game-item-sources]] — ([open](datasets/game-item-sources.md)) — Where items spawn and what hands them out
- [[game-item-tags]] — ([open](datasets/game-item-tags.md)) — Every item record that carries record-level tags, with those tags resolved from GUIDs to paths…
- [[game-keybinds]] — ([open](datasets/game-keybinds.md)) — The game's default control bindings
- [[game-law]] — ([open](datasets/game-law.md)) — The law system
- [[game-loot]] — ([open](datasets/game-loot.md)) — Loot tables and archetypes with their weights, in the game's own shape, compacted
- [[game-manufacturers]] — ([open](datasets/game-manufacturers.md)) — The in-fiction companies behind ships, components and gear
- [[game-mining-spawns]] — ([open](datasets/game-mining-spawns.md)) — Where ores spawn
- [[game-mining]] — ([open](datasets/game-mining.md)) — The physics of breaking rock, per mineable element
- [[game-missions]] — ([open](datasets/game-missions.md)) — Every `MissionBrokerEntry` record, the contracts the mobiGlas contract manager offers
- [[game-npc-loadouts]] — ([open](datasets/game-npc-loadouts.md)) — What each NPC type (actor) can spawn wearing and wielding, which is what its body can be looted for…
- [[game-ordnance]] — ([open](datasets/game-ordnance.md)) — Guided ordnance and what launches and decoys it: missiles with seeker, fuse and flight phases, bombs, mines, countermeasure ammo and launchers, racks, controllers, and each ship's rack and controller ids
- [[game-paints]] — ([open](datasets/game-paints.md)) — Every ship paint and the vehicles it fits, by the game's port tag rule
- [[game-quantum]] — ([open](datasets/game-quantum.md)) — The global quantum-travel rules every quantum drive obeys
- [[game-refining]] — ([open](datasets/game-refining.md)) — What the client knows about refining
- [[game-reputation]] — ([open](datasets/game-reputation.md)) — Every reputation rank (`SReputationStandingParams` record)
- [[game-salvage]] — ([open](datasets/game-salvage.md)) — The global salvage constants
- [[game-search-index]] — ([open](datasets/game-search-index.md)) — The fuzzy-find entries, precomputed
- [[game-ship-components]] — ([open](datasets/game-ship-components.md)) — Everything that slots into a ship and carries a stat
- [[game-ships]] — ([open](datasets/game-ships.md)) — Every ship and ground vehicle record
- [[game-shops]] — ([open](datasets/game-shops.md)) — The global rules that every shop and commodity kiosk applies
- [[game-starmap]] — ([open](datasets/game-starmap.md)) — Every `StarMapObject` record (star systems, stars, planets, moons, stations, outposts, points of interest,…
- [[game-strings-english]] — ([open](datasets/game-strings-english.md)) — The English string table (`global.ini`) as a dataset
- [[game-tag-index]] — ([open](datasets/game-tag-index.md)) — Tag path → the items carrying it and the loot records selecting it (derived)
- [[game-weapons]] — ([open](datasets/game-weapons.md)) — The combat baseline
- [[game-wikelo-trades]] — ([open](datasets/game-wikelo-trades.md)) — Wikelo Emporium barter trades
