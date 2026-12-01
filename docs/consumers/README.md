---
title: Consumers
tags: [docs, consumers]
updated: 2026-11-30
---

# Consumers

One note per tool repo that reads the published datasets: what it reads (with file:line at a pinned commit), the contracts it needs kept, and the models it adds on top of the records. The per-file matrix is in [datasets README, consumers](../datasets/README.md#consumers).

- [snares](snares.md): quantum snare planner; bakes starmap, ship-components, quantum and ships from the dumps on every Pages deploy, LIVE and PTU.
- [MCsim](mcsim.md): fire, time-to-kill and ordnance pages; CI bakes fire and TTK from game-fire, ships, ship-components and weapons, ordnance stays a local raw-record bake.
- [Bindscape](bindscape.md): HOTAS and keybinding editor; bakes game-keybinds and game-attributes into its action catalogue and option defaults, LIVE and PTU.
- [sc-telemetry](sc-telemetry.md): local Game Telemetry API bridge; ship capabilities from game-ships and game-salvage, action labels from game-keybinds, opt-in verified hub fetch.
- [SCMCP](scmcp.md): MCP server; diffs 14 datasets across build tags and searches any local `game-*.json`.
- [starorg-codex](starorg-codex.md): desktop app; its dump reader takes 27 datasets for the exact installed build, verified against `build.json`, else extracts locally.
