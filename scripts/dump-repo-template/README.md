# sc-gamedata-dumps

Per-build snapshots of Star Citizen game data, parsed into JSON.

One commit per game build, tagged with that build string. The tag list is the
patch history — which makes this the only place to read what a value *was* in a
past patch, since every live API only ever serves the build it is synced to.

```
git tag                       # every published build
git show <build>:data/game-ships.json
```

Consumed by [SCMCP](https://github.com/voidput/SCMCP) (`sc_list_builds`,
`sc_diff_versions`). Files are fetched by tag sha and cached, so a published
build never changes.

## Datasets

`game-ammo` · `game-armor` · `game-atmosphere` · `game-attributes` ·
`game-blueprints` · `game-bodies` · `game-cargo` · `game-commodities` ·
`game-console` · `game-consumables` · `game-containers` · `game-contracts` · `game-fire` ·
`game-fps-weapons` · `game-item-obtain` · `game-item-sources` · `game-item-tags`
· `game-keybinds` · `game-law` · `game-loot` · `game-manufacturers` ·
`game-mining` · `game-mining-spawns` · `game-missions` · `game-npc-loadouts` ·
`game-ordnance` · `game-paints` · `game-quantum` · `game-refining` ·
`game-reputation` · `game-salvage` · `game-search-index` ·
`game-ship-components` · `game-ships` · `game-shops` · `game-starmap` ·
`game-strings-english` · `game-tag-index` · `game-weapons` ·
`game-wikelo-trades`

Each file is an envelope — `_source`, `_extracted`, `_build` — wrapping named
collections. The `by*` keys are derived indexes over the same records, not
additional records.

## First seen

`first-seen.json` (repo root, read it from `main`) says which published build
each blueprint and contract `id` first appears in. `builds[]` is in version
order; `kinds.<kind>.entries[id]` is `[firstSeen, firstLive, lastSeen?]`, each an
index into `builds[]`. `firstLive` is `null` for an id no LIVE build holds, and
`lastSeen` is there only for an id the newest build lacks. An entry whose
`firstSeen` equals the kind's `baseline` was already in the oldest published
build, so only "at or before" is known. The file's `_assumptions` list the
limits.

## What is not here

Localisation is limited to name keys. Descriptive text, dialogue and mission
briefings are not published. No game assets, binaries, models, textures or audio
are published, and never will be.

## Notice

This is an unofficial Star Citizen fan project, published non-commercially.

This site is not endorsed by or affiliated with the Cloud Imperium or Roberts
Space Industries group of companies. All game content and materials are
copyright Cloud Imperium Rights LLC and Cloud Imperium Rights Ltd. Star
Citizen®, Squadron 42®, Roberts Space Industries®, and Cloud Imperium® are
registered trademarks of Cloud Imperium Rights LLC. All rights reserved.

It will be removed on request from Cloud Imperium Games. See [NOTICE](NOTICE).

## Automation

`.github/workflows/release.yml` creates or updates the GitHub release of a build
tag as `github-actions[bot]` and uploads the tag's `build.json`. The publish
starts it with the title and notes; it then starts `fanout` for the tag.

`.github/workflows/fanout.yml` runs when a release is published or edited (or by
hand with a `tag` input). It reads `build.json` at that tag (older tags have
none: it falls back to the channel named in the release title, then to the
prerelease flag: prerelease = PTU, else LIVE) and sends a
`repository_dispatch` event `gamedata-published` with `{tag, build, channel}` to
[starorg-lab](https://github.com/voidput/starorg-lab) (which also bakes the
snares data) and
[scsticks](https://github.com/voidput/scsticks), whose `data-sync.yml` re-bakes
from the datasets at that tag. Only LIVE and PTU are dispatched; other channels
are logged and skipped. One failing tool does not block the others.

It needs the repo secret `TOOLS_DISPATCH_TOKEN`: a fine-grained PAT (or GitHub
App token) with **Contents: write** on those three repos only.
