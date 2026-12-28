---
title: Flight model blocks
tags: [docs, plans, specs]
updated: 2026-12-13
status: draft
---

# Flight model blocks

[game-ships](../../datasets/game-ships.md) publishes boost from the wrong one of two parameter
sets on every flight controller. This spec makes the dataset name the set it publishes, pick it
from the game's own model flag, and keep the other set under its own key. Raised by the
maneuver-trainer review in StarOrg Lab on 2026-12-13. Draft: nothing here is built.

Rules, as in [dump-enhancements](dump-enhancements.md#rules-for-every-item): values come from
records, anything resting on an assumption is marked, no prose, size growth measured with
`publish-dry`.

## Problem and evidence

Every `IFCSParams` record ([flight controller](../../datacore/quantum-flight.md#flight-controller-ifcsparams))
carries two boost blocks with the same 24 keys: `afterburner` and `afterburnerNew`. It also
carries two sets of rate and acceleration data: top-level fields (`maxAngularVelocity`,
`positive/negativeLinearScale`, `positive/negativeAngularScale`, `linearAccelDecay`,
`angularAccelDecay`, `pitchYawLimiterType`, `linearLimiterType`) and the structs `speedProfile`,
`accelerationData` and `jerkProfile`.

The extractor mixes them. `parse_flight` (`crates/sc-gamedata/src/domains/ships.rs:956`):

| Published field | Record field | ships.rs | Set |
|---|---|---|---|
| `flight.pitch` / `roll` / `yaw` | `maxAngularVelocity` x / y / z, falling back to `speedProfile.angularVelocity` | 960-963, 982-984 | legacy, new as fallback |
| `flight.scmSpeed`, `maxSpeed`, `boostSpeedForward`, `boostSpeedBackward` | same names, top level | 977-980 | shared |
| `flight.boostCapacitor.{max, regenPerSecond, regenDelay}` | `afterburnerNew.capacitorMax` / `capacitorRegenPerSec` / `capacitorRegenDelayAfterUse` | 964-970, 985 | **new** |
| `flight.positive/negativeLinearScale`, `positive/negativeAngularScale` | same names, top level | 987-990 | legacy |
| `flight.positive/negativeLinearTimeToFullSpeed` | `speedProfile.positive/negativeLinearTimeToFullSpeed` | 991-998 | **new** |
| `flight.linearAccelDecay`, `angularAccelDecay` | same names, top level | 999-1000 | legacy |
| `flight.boost.*` (12 fields) | `afterburnerNew.*` (`parse_boost`) | 964, 1001, 1006-1023 | **new** |
| `flight.boost.durationEstimate` | `afterburnerNew.capacitorMax / capacitorAfterburnerIdleCost` | 1024-1027; `ASSUMPTIONS` at 75 | **new** |

The record never reaches the dataset through any other path: `parse_flight` has one caller
(ships.rs:1342). The TypeScript under `src/` no longer parses flight (`src/engagement.ts` only).
The [starorg-codex](../../consumers/starorg-codex.md) copy of the extractor has the same read
(`crates/starorg-gamedata/src/domains/ships.rs:307`).

Gladius, `entities/scitem/ships/controller/controller_flight_aegs_gladius.json` (LIVE, line
numbers in the extracted record):

| Field | `afterburner` (line 1556) | `afterburnerNew` (line 835) | Published today |
|---|---|---|---|
| `afterburnAccelMultiplierPositive` | 1.3, 1.55, 1.3 | 1.3, 1.55, 1.3 | same |
| `afterburnAccelMultiplierNegative` | 1.3, **1.4, 1.35** (1563) | 1.3, 1.2, 1.3 (842) | 1.3, 1.2, 1.3 |
| `afterburnAngVelocityMultiplier` | **1.2, 1.2, 1.2** (1588) | 1.15, 1.0, 1.15 (867) | 1.15, 1.0, 1.15 |
| `afterburnAngAccelMultiplier` | **1.2, 1.2, 1.2** | 1.15, 1.0, 1.15 | 1.15, 1.0, 1.15 |
| `afterburnLinSpeedMultiplierPositive` / `Negative` | **1.0, 1.0, 1.0** both | 1.2, 1.35, 1.2 / 1.2, 1.0, 1.2 | the new values |
| capacitor max / idle cost / regen / delay, threshold, ramp up / down | 20 / 1 / 0.75 / 0.2, 0.25, 0.6 / 0.3 | identical | same |

Top level: `maxAngularVelocity` 68, 200, 52 (1527); `positiveLinearScale` z 1.036 (1532),
`negativeLinearScale` z 0.518 (1537); `pitchYawLimiterType` `Ellipsoid` (1552);
`linearLimiterType` `NormalizedUniformWithMaxRadius` (1553). `speedProfile` (450):
`positiveLinearTimeToFullSpeed` 1.85, 1.64, 1.85; `angularVelocity` 77, 200, 55;
`angularVelocityLimiter` `Ellipsoid`; `linearVelocityLimiter`
`NormalizedUniformWithMaxRadiusForwardOnly`.

Boosted roll is 200 × 1.2 = 240 deg/s from `afterburner` and 200 × 1.0 = 200 from
`afterburnerNew`.

Across all controllers (277 LIVE, 275 PTU; counted from the records):

- Both blocks exist on every controller, with the same key set. No controller has one block.
- The blocks differ on every controller. `afterburnAccelMultiplierNegative`,
  `afterburnAngAccelMultiplier` and `afterburnAngVelocityMultiplier` differ on all of them;
  `afterburnAccelMultiplierPositive` on 272 (270 PTU); `afterburnerRampDownTime` on 244 (242);
  `capacitorRegenDelayAfterUse` on 206 (204); `afterburnerRampUpTime` on 149 (147);
  `afterburnerCapacitorThresholdRatio` on 48; `capacitorMax` on 27;
  `capacitorAfterburnerIdleCost` and `capacitorRegenPerSec` on 13 each.
- `afterburnerNew` is close to a placeholder. It has one value across all 277 controllers for
  the capacitor (20 / 1 / 0.75 / 0.2), threshold (0.25), ramp (0.6 / 0.3), pre-delay and both
  angular multipliers (1.15, 1.0, 1.15), and 4 distinct accel multipliers (258 controllers share
  one). The only controllers with a non-unit `afterburnLinSpeedMultiplier*` are the five Gladius
  ones. `afterburner` is tuned per ship: 29 distinct positive accel multipliers, 14 regen delays,
  12 ramp-up times, 8 capacitor sizes.
- `speedProfile` is the same kind of placeholder: `positiveLinearTimeToFullSpeed` is 3, 3, 3 on
  257 of 277 (8 distinct), `angularVelocity` is 60, 200, 60 on 252. It differs from
  `maxAngularVelocity` on all 277.
- `pitchYawLimiterType` is `Ellipsoid` and `linearLimiterType` is
  `NormalizedUniformWithMaxRadius` on all 277 (275 PTU). The new-model limiters in `speedProfile`
  are `Ellipsoid` and `NormalizedUniformWithMaxRadiusForwardOnly` on all of them.

What that does to the published data, per LIVE vehicle with `flight` (1029; 191 distinct
controllers; PTU 1036 and 191):

| Published today | Vehicles where the legacy block differs |
|---|---|
| `flight.boost.angVelocityMultiplier`, `angAccelMultiplier`, `accelMultiplierNegative` | 1029 (all) |
| `flight.boost.accelMultiplierPositive` | 1006 |
| `flight.boost.rampUpTime` or `rampDownTime` | 891 |
| `flight.boostCapacitor.regenDelay` | 794 |
| `flight.boost.thresholdRatio` | 184 |
| `flight.boost.durationEstimate` | 144 |
| `flight.boostCapacitor.max` | 141 |
| `flight.boostCapacitor.regenPerSecond` | 97 |

Largest differences (legacy against published):

- Capacitor: Cutlass Black / Blue / Red 2800 with idle cost 20 and regen 100 (published 20 / 1 /
  0.75; `durationEstimate` 140 s against 20 s). Idris and Javelin 1500 / 50 / 50. Bengal 1000 /
  50 / 50. Nox and Pulse LX 10 / 4 / 4 (2.5 s against 20 s), X1 Velocity 11 / 4 / 4, X1 and
  Pulse 15 / 2 / 2. Sixteen light fighters and racers at 25 (Mustang Gamma and Omega, Buccaneer,
  Sabre Firebird / Peregrine / Raven, M50, 350r, Merlin, Archimedes, Fury LX, Razor LX).
- Boosted roll: Mustang Gamma and Omega 282 deg/s against 235, Fury LX 276 against 230, Pitbull
  and 85X 264 against 220.
- Angular multipliers of 1.5, 2.0, 1.5 on 17 controllers (Hammerhead, Tiburon, Liberator,
  Starlifter C2 / A2 / M2, 600i, 890 Jump, Constellation Mk5, Galaxy, Perseus, Polaris): boosted
  roll is double the published figure, e.g. Hammerhead 60 deg/s against 30.
- Accel multipliers: Javelin, Bengal, Nox, Pulse LX and X1 Velocity differ by 0.8 on an axis.

The [game-ships note](../../datasets/game-ships.md#flight) says "On LIVE every published
controller has the same scalars". That uniformity is the placeholder block, not the game.

## What is live, and how we know

Game-data evidence (ours):

1. `ifcs/ifcsgamemodeparams_default.json` (`SIFCSGameModeParams`, the only record of its type):
   `enableNewModel` false, `enforceLegacyEspForNewModel` false. Read from the full DataCore dumps
   under `.tmp/dcb-live` (LIVE 4.10.201.48085) and `.tmp/dcb-ptu` (PTU 5.0.202.46035), line 7 in
   both. All 24 `GameMode` records have `ifcsParams: null` on both channels, so no game mode
   swaps in another params record. That the default record applies when `ifcsParams` is null is
   an inference from the name.
2. [game-console](../../datasets/game-console.md), read from the executable:
   `v_ifcs2.new_model_enabled_forced`, default -1, `DEV_ONLY`, help "This allows enabling the new
   model via user.cfgs even if the game mode is set. Set to 1 to force on and 0 to force off."
   Present with the same default on LIVE 4.10.201.48085 and PTU 5.0.203.55743. So the code has a
   new model, the game mode decides, and nothing forces it on.
   `v_ifcs2.new_model_linear_time_goal_overwrite` ("Overwrites and uses time to max speed if
   above 0") ties time-to-full-speed to the new model.
3. Naming: `noFuelParamsLegacy`, `modifiersLegacy`, `legacyThrusterEfficiencyParams` sit beside
   `noFuelParams`, `modifiers`, `thrusterEfficiencyParams` in the same record. The un-suffixed
   `afterburner` beside `afterburnerNew` follows the same old / new split.
4. Shape: the new-model values are placeholders on nearly every ship (above). A set of values
   that is uniform across 277 ships is not what players fly.

None of the four says in so many words "boost reads `afterburner` when `enableNewModel` is
false". The mapping from the flag to the block is an inference from 2, 3 and 4.

Third-party verification (not ours, not data): in-game measurements of the Gladius reported by
the maneuver-trainer review match the legacy block where the blocks differ (boosted rotation
× 1.2 on all three axes, backward boost accel × 1.4, downward × 1.35) and match both where they
agree (forward 1.55, lateral and up 1.3, SCM 226, boost 520 / 268, rates 68 / 52 / 200, drain
5 % / s, regen 3.75 % / s, threshold 0.25). The measured up : down ratio (0.496) matches
top-level `LinearScale` z (0.518 / 1.036 = 0.500), not `accelerationData` (1.0 / 1.0). None of
these numbers is copied into a dataset.

One test to run ourselves before phase 2: boosted roll rate on a stock Gladius on LIVE, 240
deg/s (legacy) or 200 (new). The two readings are 20 % apart, far outside timing error. Until it
is run, "legacy is live" stays an inference backed by a third party.

By set, under `enableNewModel` false:

| Set | Fields | State |
|---|---|---|
| Legacy | `afterburner`, `maxAngularVelocity`, top-level `*LinearScale` / `*AngularScale`, `linearAccelDecay`, `angularAccelDecay`, `pitchYawLimiterType`, `linearLimiterType` | Live (inference; Gladius verified by third party) |
| New | `afterburnerNew`, `speedProfile.*`, `accelerationData.*`, `jerkProfile.*` | Not live |
| Shared | `scmSpeed`, `maxSpeed`, `boostSpeedForward`, `boostSpeedBackward` | Live |
| Not established | `ifcsCoreParams` (the `v_ifcs2.new_model_core_*` variables suggest new model only), `thrusterEfficiencyParams` against `legacyThrusterEfficiencyParams` | Left as published |

`…LinearTimeToFullSpeed` is not live, and it is not speed / acceleration under either model as
far as the records say. The maneuver-trainer review found `speedLimit / timeToFullSpeed` off
from in-game acceleration by 25 % to 3.6 ×.

### Claims from the review that did not hold as stated

- "`enableNewModel` is false on LIVE 4.10.201.48085": true, but not readable from
  `extracted-data/` or `extracted-data-ptu/`. Those trees hold no `ifcs/` folder (and the Rust
  pipeline no longer reads them: it opens `Data.p4k` directly). The value comes from the census
  dumps in `.tmp/`.
- PTU: the flag was read at 5.0.202.46035. The published PTU datasets are 5.0.203.55743, and no
  dump of that build's DataCore is on disk. For 5.0.203 the evidence is the executable variable
  (default -1) and that all 1036 published `flight.boost` objects equal `afterburnerNew` in the
  5.0.202 controller records, so the controllers did not change. The flag itself is unread there
  until phase 1 runs.
- "Consumers were reading time-to-full-speed as speed / acceleration": no shipped consumer code
  reads it (see [Schema and back-compat](#schema-and-back-compat)). It appears only in draft
  specs in StarOrg Lab.
- "Values that agree between both blocks match what the dataset publishes": true for the
  Gladius only. The capacitor, threshold and ramp agree on the Gladius and differ on most other
  ships (table above), so `flight.boostCapacitor` is in scope, not just `flight.boost`.
- [quantum-flight](../../datacore/quantum-flight.md#flight-controller-ifcsparams) says
  `accelerationData.*Scale` "equals the top-level scales on 117 of 277". Counted now: all four
  vectors equal on 1 controller (`rsi_bengal`), the two linear ones on 89. Fix with the truth
  notes in phase 4.

## Dataset change

### Recommended: select by the flag, name the choice, keep both

In [game-ships](../../datasets/game-ships.md):

```json
"rules": {
  "flightModel": {
    "enableNewModel": false,
    "enforceLegacyEspForNewModel": false,
    "source": "ifcs/ifcsgamemodeparams_default",
    "gameModeOverrides": 0,
    "live": "legacy"
  }
},
"vehicles": [{
  "flight": {
    "controller": "Controller_Flight_AEGS_Gladius",
    "scmSpeed": 226, "maxSpeed": 1193, "boostSpeedForward": 520, "boostSpeedBackward": 268,
    "pitch": 68, "yaw": 52, "roll": 200,
    "pitchYawLimiterType": "Ellipsoid",
    "linearLimiterType": "NormalizedUniformWithMaxRadius",
    "positiveLinearScale": {"x": 1, "y": 1, "z": 1.036},
    "negativeLinearScale": {"x": 1, "y": 1, "z": 0.518},
    "linearAccelDecay": 6, "angularAccelDecay": 12,
    "boostModel": "legacy",
    "boostCapacitor": {"max": 20, "regenPerSecond": 0.75, "regenDelay": 0.2},
    "boost": {"accelMultiplierNegative": {"x": 1.3, "y": 1.4, "z": 1.35},
              "angVelocityMultiplier": {"x": 1.2, "y": 1.2, "z": 1.2}, "durationEstimate": 20},
    "boostNew": {"capacitor": {"max": 20, "regenPerSecond": 0.75, "regenDelay": 0.2},
                 "accelMultiplierNegative": {"x": 1.3, "y": 1.2, "z": 1.3},
                 "angVelocityMultiplier": {"x": 1.15, "y": 1, "z": 1.15}},
    "newModel": {
      "positiveLinearTimeToFullSpeed": {"x": 1.85, "y": 1.64, "z": 1.85},
      "negativeLinearTimeToFullSpeed": {"x": 1.85, "y": 1.5, "z": 1.85},
      "angularVelocity": {"x": 77, "y": 200, "z": 55},
      "angularVelocityLimiter": "Ellipsoid",
      "linearVelocityLimiter": "NormalizedUniformWithMaxRadiusForwardOnly"
    }
  }
}]
```

- **`rules.flightModel`**: the flag as recorded, once per dataset, so once per channel and
  build. `gameModeOverrides` counts `GameMode` records with a non-null `ifcsParams`. `live` is
  `"legacy"` when `enableNewModel` is false and no override exists, `"new"` when it is true and
  no override exists, and absent otherwise (see guards). It sits in `rules` beside `gameModes`
  (ships.rs:2011), which is already where game-mode switches live. Not in `build.json`: that
  file is the manifest ([dump-reuse](dump-reuse.md#a-buildjson-as-the-per-tag-manifest)), and a
  reader of `game-ships.json` should not need a second file to know what `flight.boost` means.
- **`flight.boostModel`**: `"legacy"` or `"new"`, copied from `rules.flightModel.live`. Per
  vehicle so a consumer that keeps one vehicle object keeps the label with it.
- **`flight.boost`** and **`flight.boostCapacitor`**: same keys and shapes as today, read from
  the block `boostModel` names. `durationEstimate` follows. Under the current flag both now come
  from `afterburner`.
- **The other block** under its own name with the same fields plus its `capacitor`:
  `flight.boostNew` while legacy is live, `flight.boostLegacy` if the flag ever flips. No
  `durationEstimate` on it.
- **`flight.pitchYawLimiterType`**, **`flight.linearLimiterType`**: copied.
- **`flight.newModel`**: `speedProfile.positive/negativeLinearTimeToFullSpeed` (moved from the
  top of `flight`), `speedProfile.angularVelocity`, `angularVelocityLimiter`,
  `linearVelocityLimiter`. The two top-level `…LinearTimeToFullSpeed` keys are removed.
- **`pitch` / `yaw` / `roll`**: from `maxAngularVelocity` while legacy is live. The fallback to
  `speedProfile.angularVelocity` (ships.rs:963) goes: it never fires (all 277 have
  `maxAngularVelocity`) and it would publish a new-model value under a live name.
- **`_assumptions`**: replace the `durationEstimate` entry (ships.rs:75) so it names the selected
  block, and add one entry: `flight.newModel` and `flight.boostNew` are recorded values of the
  model that `rules.flightModel.enableNewModel` switches on; they are not in effect while it is
  false; which block the flag selects is an inference. `_schema` is a version string, so the
  note goes in `_assumptions`, which is where this dataset keeps them.
- Nothing is selected on a guess. If the flag record is missing, or a game mode overrides it,
  `live` and `boostModel` are omitted, `flight.boost` and `flight.boostCapacitor` are omitted,
  and both blocks are published as `boostLegacy` and `boostNew`. The run prints a warning.

### Simpler option: switch the source block

Change `afterburnerNew` to `afterburner` at ships.rs:964 and update the doc comments. One line,
no shape change, and under today's flag `flight.boost` and `flight.boostCapacitor` come out the
same as in the recommended design.

Not recommended:

- It is the same silent guess in the other direction. Nothing in the file says which block was
  read, and a reader cannot tell a dataset from before the fix from one after.
- The flag exists so the model can be switched on. PTU is one build line ahead and still false,
  but when it flips, every boost value is wrong again with no signal. The recommended design
  follows the flag and the guard below fails the build that flips it.
- Time-to-full-speed stays at the top of `flight` under a name that reads as live.
- The limiter types and the new-model values, which the StarOrg Lab specs ask for, are still
  missing, so a second change follows anyway.

Cost of the recommended design: about 12 more fields on 1029 vehicles for the second block and
`newModel`. Measure with `publish-dry`; published `game-ships.json` is the number to report.

## Schema and back-compat

Values that consumers can already read change meaning (`flight.boost.*`,
`flight.boostCapacitor.*`) and two keys move, so by the
[bump rule](dump-reuse.md#b-_schema-per-dataset) `game-ships@1` becomes `game-ships@2`
(ships.rs:1890).

Consumers, from [docs/consumers](../../consumers/README.md) and a read-only grep of the sibling
checkouts on 2026-12-13:

| Consumer | Checkout | Reads `flight` | Reads `flight.boost`, `boostCapacitor` or time-to-full-speed |
|---|---|---|---|
| [snares](../../consumers/snares.md) | `sc-lab/snares`, `sc-lab/starorg-lab/src/snares` | no | no |
| [MCsim](../../consumers/mcsim.md) | `sc-lab/mcsim` | `scripts/build_data.py:302`: `scmSpeed`, `boostSpeedForward`, `maxSpeed`, `pitch`, `yaw`, `roll` | no |
| StarOrg Lab bakers | `sc-lab/starorg-lab` | `scripts/build_ordnance.py:310, 333`: rates and `scmSpeed` | no shipped code. Draft specs do: `docs/plans/specs/maneuver-trainer.md:50-53` (all three, and it asks for this spec), `loadout-workbench.md:73, 133` (all three, "time to full speed copied per axis"), `ship-ranking-and-patch-diff.md` |
| [Bindscape](../../consumers/bindscape.md) | `scsticks` | no | no |
| [sc-telemetry](../../consumers/sc-telemetry.md) | `sc-telemetry` | no (its `flight.instruments.boost` is the telemetry API, not this dataset) | no |
| [SCMCP](../../consumers/scmcp.md) | `SCMCP` | no; `versions.ts` diffs whole `vehicles` objects, so the change shows as a diff on every ship | no |
| [starorg-codex](../../consumers/starorg-codex.md) | `starorg-codex` | `crates/starorg-core/src/model/ships.rs:212`: speeds and rates; `enhance/ships.rs:107` prints boost speeds | no. Its own extractor copy reads `afterburnerNew` for `boostCapacitor` (`crates/starorg-gamedata/src/domains/ships.rs:307`) but the app model drops it |
| hullprint | `hullprint` | no (`scripts/build_data.py:24`: size, role, crew, cross-section) | no |
| sc-gamedata | this repo | `changes.rs:223`: `flight.boostSpeedForward` | no |

So no shipped reader breaks on values. Two things do need action:

- **starorg-codex pins the version.** `DUMP_USE` lists `game-ships` with `schemas: &[1]`
  (`crates/starorg-mcp/src/prebuilt.rs:230`). At `@2` the app skips the dumped file and extracts
  ships locally until that row lists 2. That is the designed fallback, not a failure, but tell
  the codex session before publishing, and fix its extractor copy in the same pass
  ([rust-pipeline](rust-pipeline.md#steps) step 6).
- **StarOrg Lab specs** quote the current values (Gladius "angular 1.15 / 1.0 / 1.15", "Read
  from `afterburnerNew`"). Point them at this spec when it goes active.

sc-telemetry checks only that `_schema` starts with the file stem
(`sctelemetry/gamedata_hub.py:125`), so `@2` passes there.

Changelog entry (draft, for the day it ships):

> **[game-ships](datasets/game-ships.md): `flight.boost` and `flight.boostCapacitor` now come
> from the block the game's flight-model flag selects** (`afterburner` while
> `ifcsgamemodeparams_default.enableNewModel` is false; they were read from `afterburnerNew`).
> `flight.boostModel` and `rules.flightModel` say which. The other block is kept as
> `flight.boostNew`. `positive/negativeLinearTimeToFullSpeed` moved under `flight.newModel`
> (new-model values, not in effect). New: `flight.pitchYawLimiterType`,
> `flight.linearLimiterType`. `_schema` is `game-ships@2`. Values change on every vehicle with a
> flight controller (1029 LIVE): boosted rotation on all of them, capacitor size on 141.

Published builds: republish the two current tags, LIVE 4.10.201.48085 and PTU 5.0.203.55743, as
a new revision each ([dump-reuse F](dump-reuse.md#f-revisions-instead-of-silent-tag-moves-2026-11-25)).
The data is wrong today, readers re-fetch on a revision change, and the old revision tags stay
addressable. Older build tags are left as they are: their `game-ships@1` says which reading they
carry, and their archives are not on disk to re-extract. The dataset note records that `@1`
boost fields are the new-model block.

## Tests

In `crates/sc-gamedata/src/domains/ships.rs` (`mod tests`, beside `flight_axes_decay_and_boost`
at 2643), unless noted:

1. **Gladius fixture, both blocks.** A trimmed copy of the real Gladius `IFCSParams` with both
   blocks and the limiters. With the flag false: `boostModel` is `legacy`,
   `boost.angVelocityMultiplier` is 1.2 / 1.2 / 1.2, `boost.accelMultiplierNegative` is 1.3 /
   1.4 / 1.35, `boostNew.angVelocityMultiplier` is 1.15 / 1.0 / 1.15,
   `boostNew.accelMultiplierNegative` is 1.3 / 1.2 / 1.3, `newModel.positiveLinearTimeToFullSpeed`
   is 1.85 / 1.64 / 1.85, no top-level `…TimeToFullSpeed` key, both limiter types present. With
   the flag true: the two blocks swap names and `boostModel` is `new`.
2. **Capacitor follows the block.** A Cutlass-shaped fixture (legacy 2800 / 20 / 100 / 0.7, new
   20 / 1 / 0.75 / 0.2): `boostCapacitor.max` 2800, `boost.durationEstimate` 140,
   `boostNew.capacitor.max` 20.
3. **One block only.** A controller with `afterburner` and no `afterburnerNew` (and the
   reverse) fails the domain with the controller's name. No controller is like that today, so a
   failure means the record shape changed and the mapping needs a look.
4. **Flag missing or overridden.** No `SIFCSGameModeParams` record, or a `GameMode` with a
   non-null `ifcsParams`: `rules.flightModel.live` absent, no `flight.boost`, both blocks under
   explicit names, a warning in the run summary.
5. **Flag flip between builds.** `diff.rs` / `notes.rs`: `rules.flightModel.enableNewModel`
   differing between two builds is reported at the top of the notes, not as one changed key
   among thousands. `publish` refuses a build whose flag differs from the previous published
   build of the same channel unless `--accept-flight-model` is passed, so a flip is a decision,
   not a side effect.
6. **LIVE and PTU, real archives** (`tests/live.rs`): on each installed channel, the flag record
   is present; every controller has both blocks; `rules.flightModel` is in the output; for every
   vehicle, `flight.boost` equals the block `boostModel` names. LIVE and PTU are asserted
   separately and are allowed to disagree: a PTU flip with LIVE still false is a valid state.
7. `pipeline::tests::every_domain_stamps_its_schema_after_build` picks up `game-ships@2` with no
   change.

## Phases

1. **Confirm.** Read `enableNewModel` from PTU 5.0.203.55743 (`make census`, or the one record).
   Fly the Gladius roll test on LIVE. If roll reads 200, stop: the inference is wrong and this
   spec is rewritten around the evidence.
2. **Extractor.** Add `ifcs/` to the ships domain's records (as `gamemode/` was for
   `rules.gameModes`, ships.rs:80), `rules.flightModel`, block selection in `parse_flight` /
   `parse_boost`, `boostModel`, the other block, the limiter types, `flight.newModel`, the
   `_assumptions` text, `schema_version` 2. Tests 1 to 4 and 7.
3. **Guards.** Tests 5 and 6, the publish refusal.
4. **Truth notes** from the diff: [game-ships](../../datasets/game-ships.md) `flight` tables and
   the "same scalars" sentence, [quantum-flight](../../datacore/quantum-flight.md) (the
   "which is live" cells, the 117 of 277 count), the changelog entry.
5. **Publish.** `publish-dry` for the size, then republish LIVE and PTU as new revisions. Tell
   starorg-codex (`schemas` row) and StarOrg Lab (spec text) first.
6. **Consumer side**, tracked in those repos: codex accepts `@2` and fixes its extractor copy.

## Related asks, not in this spec

Recorded so they are not lost. Not designed here.

- Ship mass is [not in the DataCore](../../datacore/README.md#what-the-datacore-does-not-hold),
  and thrust / mass with the IFCS scales does not reproduce in-game acceleration, so per-axis
  acceleration cannot come from the extractor.
- Published 2026-12-28 as recorded, additively, under
  [`flightControllers[].model`](../../datasets/game-ships.md#rulesatmosphericflight-and-flightcontrollers-raw-atmospheric-flight-values):
  the limiter types, `speedProfile`, `accelerationData`, `jerkProfile`, `bootWaitTime` / `spoolUpTime`
  and the `afterburner` block as `boostLegacy`. That covers the two items below. It does not do this
  spec: `flight.boost` still reads `afterburnerNew` and nothing names which set is live.
- `jerkProfile` (`linJerkTime`, `angJerkTime`, decays) is in every controller record and in no
  dataset.
- `ifcsCoreParams.spoolUpTime` (3 on all 277) is in the record and in no dataset.
- `inheritVelocity` on the ammo record is not on `ammo` in
  [game-weapons](../../datasets/game-weapons.md#derivable-data) or [game-ammo](../../datasets/game-ammo.md);
  MCsim reads it raw.

## Open questions

- Is the flag-to-block mapping right? Phase 1's roll test answers it for boost. Nothing we hold
  answers it for `ifcsCoreParams` or the thruster efficiency pair.
- Is `enableNewModel` still false on PTU 5.0.203.55743? Unread (phase 1).
- If the flag flips, is `maxAngularVelocity` or `speedProfile.angularVelocity` the rate set?
  The design only moves the boost blocks with the flag and keeps `pitch` / `yaw` / `roll` on
  `maxAngularVelocity`. Decide when a build with the flag set exists to test against.
- `accelerationData.*Scale` and `jerkProfile` belong in `flight.newModel` by the same logic.
  Left out to keep this change to what is already published plus what was asked for.
- Publish the limiter types per vehicle (as specced) or once in `rules.flightModel` with a count,
  given they are constant on all 277 today?
- Key for the non-selected block: `boostNew` / `boostLegacy` switching with the flag (as
  specced), or always both explicit keys with `boost` a third copy? The second is simpler to
  read and costs one more block per vehicle.
- Should `v_ifcs2.new_model_enabled_forced`'s default be copied into `rules.flightModel` as a
  second witness, or is the link to [game-console](../../datasets/game-console.md) enough?
- Republish older tags if their archives turn up, or leave `@1` history as it is?

## Related

- [game-ships](../../datasets/game-ships.md): the `flight` block this changes
- [quantum-flight](../../datacore/quantum-flight.md#flight-controller-ifcsparams): the flight controller record and both blocks
- [game-console](../../datasets/game-console.md): the `v_ifcs2.new_model_*` variables
- [dump-reuse](dump-reuse.md): `_schema` bump rule and revisions
- [consumers](../../consumers/README.md): who reads `flight`
- [backlog](../next/backlog.md): where this is queued
