---
title: game-console (game-console.json)
tags: [docs, datasets]
updated: 2026-12-06
---

# game-console (game-console.json)

Every console variable and console command the game registers, with type, default, flags and help text, plus the quality-preset groups and config files that set them. LIVE 4.10.201.48085: 7,015 variables (4,488 int, 2,277 float, 234 string, 16 int64), 441 commands, 25 named flag bits, 21 variable groups, 31 config files. PTU 5.0.203.55743: 7,344 variables, 447 commands, 22 groups. Not published yet; the local file is 2,450,221 bytes (LIVE).

The [console reference](console/README.md) lists every variable and command by category, generated from this dataset by `scripts/docs_console.py` (`make docs-console`).

The Options screen defaults stay in [game-attributes](game-attributes.md). This dataset only notes, per variable, which options drive it.

## Source

- [Not a DataCore record](../datacore/README.md#what-the-datacore-does-not-hold), and mostly not in `Data.p4k` either. The variables and commands come from the game executable, `Bin64/StarCitizen.exe`, which sits beside `Data.p4k`. `ArchiveFiles::beside` (`crates/sc-gamedata/src/source.rs`) serves it under the entry name `Bin64\StarCitizen.exe`.
- Archive files, declared under `Domain::files`: `Engine/Config/CVarGroups/*.cfg` (variable groups), `Engine/Config/*.cfg` (config files), `**/Libs/Config/Profiles/default/attributes.xml` (which option drives which variable).
- Code: `scan` (`crates/sc-gamedata/src/exe_console.rs:753`) reads the executable; `flag_names` (exe_console.rs:664) reads the flag names; `parse_group` (`crates/sc-gamedata/src/domains/console.rs:168`), `config_line` (console.rs:147), `option_cvars` (console.rs:244), `build` (console.rs:279), `Domain::parse` (console.rs:435).
- Derives from no other dataset.

### How the executable is read

The executable registers each name with one call on the console object. The call carries the name, the default, the flags and the help text. `scan` finds those calls in three steps.

1. **Which methods register.** The console has ten registering methods. Each logs its own message when a name is registered twice, such as `[CVARS]: [DUPLICATE] CXConsole::Register(int): variable [%s] is already registered`. The function that loads a message is that method. Its address sits in the console's method table, which gives the method's position. The table has no marker for where it starts, so `scan` takes the one start under which the calls carry the arguments those methods take. On LIVE that start fits 5,802 calls and the next best fits 40.
2. **The calls.** Every function that loads an identifier-like string as the second argument is decoded from its first instruction, following the constants put into the argument registers and stack slots. A call through one of the ten positions on the console object is a registration. A call whose object could not be followed counts only when its arguments have the full shape of a registration.
3. **Flag names.** The executable has a function that prints a flag set. It tests one bit, then prints one name. `flag_names` pairs each tested bit with the name printed after it.

Nothing is run. The file is only read.

## Shape

Top-level keys: `_source`, `_extracted`, `_build`, `_schema: "game-console@1"`, `_assumptions[]` (8), `flags[]`, `cvars[]`, `commands[]`, `cvarGroups[]`, `configs[]`, `summary{}`.

### `flags[]` (25)

`{bit, name}`, ascending. The names are the executable's own: `DEV_ONLY` 4, `DEDI_ONLY` 8, `WHITELIST_SERVICE` 64, `NET_SYNCED` 128, `DUMPTODISK` 256, `WHITELIST_CONSOLE` 512, `WHITELIST_ENGINE` 1024, `SERVER_CONSOLE_CMD` 2048, `SERVER_AUTOCOMPLETE` 4096, `REQUIRE_APP_RESTART` 8192, and 15 more up to `DEPRECATED` 2147483648. Seven bits have no printed name: 1, 2, 16, 32 and three high ones (8388608, 16777216, 33554432).

### `cvars[]`

Sorted by name, case-insensitively.

| Field | Type | Meaning | Source |
|---|---|---|---|
| `name` | string | Variable name as registered | second argument of the call |
| `prefix` | string or null | Category: the name up to its first `_` or `.`, lower-cased (`r`, `pl`, `sys`). null when the name has neither | derived from `name` |
| `type` | string | `int`, `float`, `string` or `int64` | which method registers it |
| `default` | number, string or null | Default value | constant in the call; null when computed at run time |
| `defaultFrom` | string or null | `call`: a constant in the call. `static`: the call passes the variable itself and `default` is its initial value in the executable's data. null when `default` is null | |
| `bound` | bool | The variable lives in game code and is registered by address (`Register`), not owned by the console (`RegisterInt`, `RegisterFloat`, `RegisterString`, `RegisterInt64`) | method |
| `flags` | integer or null | Whole flag value | constant in the call |
| `flagNames` | string[] | Names of the set bits that have one in `flags[]` | |
| `help` | string or null | Help text, line breaks kept | constant in the call |
| `options` | string[] | [game-attributes](game-attributes.md) option names whose `cvar` this is. Absent when none | `attributes.xml` |
| `groups` | string[] | `cvarGroups` names that set this variable. Absent when none | `CVarGroups/*.cfg` |

Example (LIVE):

```json
{"name":"r_VSync","prefix":"r","type":"int","default":1,"defaultFrom":"call","bound":true,"flags":1792,
 "flagNames":["DUMPTODISK","WHITELIST_CONSOLE","WHITELIST_ENGINE"],
 "help":"Toggles vertical sync.\nUsage: r_VSync [0/1]\n0: Disabled\n1: Enabled","options":["VSync"]}
```

### `commands[]`

`{name, prefix, kind, script?, flags, flagNames, help}`. `kind` is `function` (runs game code) or `script` (runs the console line in `script`). LIVE has 440 function commands and 1 script command. Example: `{"name":"quit","prefix":null,"kind":"function","flags":1536,"flagNames":["WHITELIST_CONSOLE","WHITELIST_ENGINE"],"help":"Quits the game"}`.

### `cvarGroups[]` (21 on LIVE)

One per `Engine/Config/CVarGroups/<name>.cfg`. These are the quality presets: `sys_spec_Shading`, `sys_spec_ShadowMaps`, `sys_spec_Full` and so on.

| Field | Type | Meaning |
|---|---|---|
| `name` | string | File name without extension; also the name of the group variable |
| `file` | string | Archive path |
| `defaultLevel` | string or null | The `= N` line of `[default]` |
| `levels` | string[] | Section names other than `default`, in file order (`1`, `2`, `4`, `5`) |
| `cvars[]` | | `{name, default, levels, registered}` |

In `cvars[]`, `default` is the value in `[default]` (null when only level sections set it). `levels` maps a section name to the value that section sets. A level section lists only what differs from `[default]`, so the default level itself has no section. `registered` says whether the name is in `cvars[]` or is itself a group. It is null when the executable was not read.

### `configs[]` (31)

The other files under `Engine/Config`: `{file, lines[]}` with each line as `{name, value}`. `value` is the text after the name, or null for a bare word such as `ConsoleHide`. Comments (`;` and `--`) are dropped.

### `summary{}`

`executableRead`, `cvars`, `cvarsByType`, `cvarsByFlag`, `cvarsByPrefix` (108 prefixes on LIVE; `""` counts the 11 names without one), `defaults` {`call`, `static`, `unknown`}, `commands`, `skippedCalls`, `cvarGroups`, `groupCvars`, `groupCvarsNotRegistered`, `configs`, `optionCvars`, `optionCvarsNotRegistered`.

LIVE: defaults are 5,810 from the call, 317 static and 888 unknown. By flag: `DEV_ONLY` 2,148, `BADGECHECK` 800, `NET_SYNCED` 462, `WHITELIST_ENGINE` 312, `DEDI_ONLY` 265, `RENDERER_CVAR` 223, `DUMPTODISK` 222, `WHITELIST_CONSOLE` 150, `WHITELIST_SERVICE` 82, `REQUIRE_APP_RESTART` 71.

## Limits

- **Listed is not the same as usable.** A name is here because the executable registers it. The files do not say which names a retail client accepts at its console or from `USER.cfg`. `flagNames` gives the flags as the executable names them; what each flag does is not stated in the files.
- **Names not found.** Names built at run time (`i_tobiiProfile0.*`, 20 of them in `attributes.xml`) and names registered from a table in a loop (`q_Shader*`, 10 of them in the groups). On LIVE, 37 of the 329 option variables and 15 of the 129 group variables are not in `cvars[]`. Most of the rest are names the executable no longer holds at all (`r_msaa`, `s_MusicVolume`, `hud_Crosshair`).
- **Unknown defaults.** 888 variables on LIVE get a default computed at run time (`sys_maxFps`, `r.GraphicsRenderer`). They carry `default: null`.
- **Static defaults** are the variable's initial value in the executable. Code that changes the variable before registering it would make the real default differ.
- **Branches.** A function is read in address order, not along its branches. Where two branches set an argument differently before one registration, the value written last in the code is reported.
- **Skipped calls.** `summary.skippedCalls` (2,918 on LIVE) counts calls through the same table positions on other objects. Other interfaces share those positions, so nearly all of these are not registrations.
- **Without the executable** (an archive with no install around it), `cvars[]`, `commands[]` and `flags[]` are empty, `summary.executableRead` is false and a warning is printed. The groups and configs still come out.
