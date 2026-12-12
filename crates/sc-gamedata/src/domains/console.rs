//! Console: every console variable and command the game registers, the quality presets
//! that set them and the config files shipped with the engine.
//!
//! Three sources, none of them a DataCore record:
//!
//! - `Bin64/StarCitizen.exe`, beside `Data.p4k`: the registration calls, read by
//!   [`crate::exe_console`]. Name, type, default, flags and help text of each variable;
//!   name, flags and help of each command; the names the executable prints for the flag
//!   bits.
//! - `Engine/Config/CVarGroups/*.cfg` in the archive: one file per variable group
//!   (`sys_spec_Shading`), a `[default]` section and one section per level.
//! - `Engine/Config/*.cfg` in the archive: plain lists of console lines.
//!
//! `game-attributes` already carries the Options screen defaults; this dataset only notes,
//! per variable, which options drive it (`options`).

use super::keybinds::{path_ends_with, read_profile_file};
use crate::domain::{Domain, DomainError, ParseContext, field, files_matching};
use crate::exe_console::{self, ConsoleScan, Default as ExeDefault, Method};
use crate::helpers_world::js_trim;
use crate::source::EXE_ENTRY;
use crate::xml::children_named;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};

pub static DOMAIN: Console = Console;

pub struct Console;

const GROUP_GLOB: &str = "Engine/Config/CVarGroups/*.cfg";
const CONFIG_GLOB: &str = "Engine/Config/*.cfg";
const ATTRIBUTES_GLOB: &str = "**/Libs/Config/Profiles/default/attributes.xml";
const GLOBS: &[&str] = &[GROUP_GLOB, CONFIG_GLOB, ATTRIBUTES_GLOB];

const ASSUMPTIONS: &[&str] = &[
    "cvars and commands are the registration calls found in Bin64/StarCitizen.exe: a virtual call on the console object through one of the ten methods the executable names in its own 'already registered' messages. The console's method table has no marked start; the start used is the one offset under which the calls carry the arguments those methods take.",
    "A name is listed because the executable registers it. Nothing in the files says which names a retail client accepts at its console or from USER.cfg; flagNames gives the flags as the executable prints them (WHITELIST_CONSOLE, DEV_ONLY, ...) and what each flag does is not stated in the files.",
    "flagNames holds only the bits the executable has a printed name for; flags is the whole value, so a bit without a name shows there only.",
    "default is the constant the registration call passes. defaultFrom 'static' means the call passes the variable's own value and default is that variable's initial value in the executable's data; code that changes the variable before registering it would make the real default differ. default null means the value is computed at run time.",
    "Each function is read in address order, not along its branches: where two branches set an argument differently before a registration, the value reported is the one written last in the code, which is not always the one that reaches the call.",
    "Not found: names built at run time (i_tobiiProfile0.*), names registered from a table in a loop (q_Shader*), and calls whose console object could not be followed and whose arguments do not have a registration's shape (summary.skippedCalls). A name that game-attributes or a config file uses and that is absent here is either one of those or no longer in the executable; registered false marks it without saying which.",
    "cvarGroups are the files as written: defaultLevel is the '= N' line of [default], default the value in [default], levels the value each numbered section sets. A level section lists only what differs from [default]. What a level number means in the Options screen is not stated in these files.",
    "configs are the other files under Engine/Config, as shipped; whether and when the game loads each one is not stated in the files.",
];

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct FlagRow {
    bit: u32,
    name: String,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct CVarRow {
    name: String,
    /// The name up to its first `_` or `.`, lower-cased (`r`, `pl`, `sys`); null when the
    /// name has neither.
    prefix: Option<String>,
    /// `int`, `float`, `string` or `int64`.
    r#type: &'static str,
    default: Value,
    /// `call` or `static`; null when `default` is null.
    default_from: Option<&'static str>,
    /// The variable is one in game code, registered by address (`Register`), rather than
    /// one the console owns (`RegisterInt`, ...).
    bound: bool,
    flags: Option<u32>,
    flag_names: Vec<String>,
    help: Option<String>,
    /// `game-attributes` option names whose `cvar` this is.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    options: Vec<String>,
    /// `cvarGroups` names that set this variable.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    groups: Vec<String>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct CommandRow {
    name: String,
    prefix: Option<String>,
    /// `function` (runs game code) or `script` (runs the console line in `script`).
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    script: Option<String>,
    flags: Option<u32>,
    flag_names: Vec<String>,
    help: Option<String>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct GroupVar {
    name: String,
    /// Value in `[default]`, or null when only level sections set it.
    default: Option<String>,
    /// Level section -> value, for the sections that set it.
    levels: BTreeMap<String, String>,
    /// In `cvars` (or itself a group); null when the executable was not read.
    registered: Option<bool>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct GroupRow {
    name: String,
    file: String,
    default_level: Option<String>,
    /// Section names other than `default`, in file order.
    levels: Vec<String>,
    cvars: Vec<GroupVar>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct ConfigLine {
    name: String,
    /// Text after the name (`=` or a space apart), or null for a bare word.
    value: Option<String>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct ConfigRow {
    file: String,
    lines: Vec<ConfigLine>,
}

/// A config line without its comment: `;` to the end, or `--` at the start or after a
/// space.
fn strip_comment(line: &str) -> &str {
    let mut end = line.find(';').unwrap_or(line.len());
    if let Some(i) = line.find("--")
        && (i == 0 || line[..i].ends_with([' ', '\t']))
    {
        end = end.min(i);
    }
    line[..end].trim()
}

fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '#'))
}

/// `name = value`, `name value` or a bare `name`.
fn config_line(line: &str) -> Option<ConfigLine> {
    let line = strip_comment(line);
    let (name, value) = match line.split_once('=') {
        Some((n, v)) if valid_name(n.trim()) => (n.trim(), Some(v.trim())),
        _ => match line.split_once([' ', '\t']) {
            Some((n, v)) => (n, Some(v.trim())),
            None => (line, None),
        },
    };
    (!name.is_empty()).then(|| ConfigLine {
        name: name.to_string(),
        value: value.filter(|v| !v.is_empty()).map(str::to_string),
    })
}

/// The category a name files itself under: the part before its first `_` or `.`.
fn prefix(name: &str) -> Option<String> {
    let end = name.find(['_', '.']).filter(|&i| i > 0)?;
    Some(name[..end].to_lowercase())
}

fn stem(path: &str) -> &str {
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    file.rsplit_once('.').map_or(file, |(s, _)| s)
}

/// One `CVarGroups/<name>.cfg`.
fn parse_group(file: &str, text: &str) -> GroupRow {
    let mut row = GroupRow {
        name: stem(file).to_string(),
        file: file.to_string(),
        default_level: None,
        levels: Vec::new(),
        cvars: Vec::new(),
    };
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut section: Option<String> = None;
    for raw in text.lines() {
        let line = strip_comment(raw);
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let name = name.trim().to_string();
            if !name.eq_ignore_ascii_case("default") && !row.levels.contains(&name) {
                row.levels.push(name.clone());
            }
            section = Some(name);
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let (name, value) = (name.trim(), value.trim().to_string());
        let Some(section) = &section else { continue };
        let in_default = section.eq_ignore_ascii_case("default");
        if name.is_empty() {
            if in_default {
                row.default_level = Some(value);
            }
            continue;
        }
        let i = *index.entry(name.to_lowercase()).or_insert_with(|| {
            row.cvars.push(GroupVar {
                name: name.to_string(),
                default: None,
                levels: BTreeMap::new(),
                registered: None,
            });
            row.cvars.len() - 1
        });
        if in_default {
            row.cvars[i].default = Some(value);
        } else {
            row.cvars[i].levels.insert(section.clone(), value);
        }
    }
    row
}

fn text_of(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)).into_owned()
}

/// Archive files a glob selects, as (forward-slash path, text), sorted by path.
fn read_texts(ctx: &ParseContext<'_>, glob: &str) -> Vec<(String, String)> {
    let mut hits: Vec<(String, &str)> = files_matching(ctx.files, &[glob])
        .into_iter()
        .map(|n| (n.replace('\\', "/"), n))
        .collect();
    hits.sort();
    hits.into_iter()
        .filter_map(|(path, name)| match ctx.files.read(name) {
            Ok(bytes) => Some((path, text_of(&bytes))),
            Err(e) => {
                ctx.warn(format!("game-console: {path}: {e}"));
                None
            }
        })
        .collect()
}

/// Lower-cased cvar -> the option names in the defaults `attributes.xml` that drive it.
fn option_cvars(ctx: &ParseContext<'_>) -> Vec<(String, String)> {
    let root = match read_profile_file(ctx.files, &[ATTRIBUTES_GLOB], |p| {
        path_ends_with(p, "attributes.xml")
    }) {
        Some(Ok(root)) => root,
        Some(Err(e)) => {
            ctx.warn(format!("game-console: {e}"));
            return Vec::new();
        }
        None => return Vec::new(),
    };
    children_named(&root, "Attr")
        .filter_map(|a| {
            let name = js_trim(a.attr("name")?);
            let cvar = js_trim(a.attr("cvar")?);
            (!name.is_empty() && !cvar.is_empty()).then(|| (cvar.to_string(), name.to_string()))
        })
        .collect()
}

fn flag_names(flags: Option<u32>, table: &[(u32, String)]) -> Vec<String> {
    let Some(f) = flags else { return Vec::new() };
    table
        .iter()
        .filter(|(bit, _)| f & bit != 0)
        .map(|(_, name)| name.clone())
        .collect()
}

fn push_unique(list: &mut Vec<String>, value: &str) {
    if !list.iter().any(|v| v == value) {
        list.push(value.to_string());
    }
}

fn build(
    scan: Option<ConsoleScan>,
    mut groups: Vec<GroupRow>,
    configs: Vec<ConfigRow>,
    options: &[(String, String)],
) -> Result<Map<String, Value>, DomainError> {
    let read_exe = scan.is_some();
    let scan = scan.unwrap_or_default();

    let mut by_option: HashMap<String, Vec<String>> = HashMap::new();
    for (cvar, option) in options {
        push_unique(by_option.entry(cvar.to_lowercase()).or_default(), option);
    }
    let mut by_group: HashMap<String, Vec<String>> = HashMap::new();
    for g in &groups {
        for v in &g.cvars {
            push_unique(by_group.entry(v.name.to_lowercase()).or_default(), &g.name);
        }
    }

    let cvars: Vec<CVarRow> = scan
        .cvars
        .iter()
        .map(|c| {
            let lower = c.name.to_lowercase();
            let default = match &c.default {
                Some(ExeDefault::Int(i)) => json!(i),
                Some(ExeDefault::Float(f)) => json!(f),
                Some(ExeDefault::Text(s)) => json!(s),
                None => Value::Null,
            };
            CVarRow {
                name: c.name.clone(),
                prefix: prefix(&c.name),
                r#type: c.method.value_type(),
                default_from: c
                    .default
                    .as_ref()
                    .map(|_| if c.default_static { "static" } else { "call" }),
                default,
                bound: c.method.bound(),
                flags: c.flags,
                flag_names: flag_names(c.flags, &scan.flags),
                help: c.help.clone(),
                options: by_option.get(&lower).cloned().unwrap_or_default(),
                groups: by_group.get(&lower).cloned().unwrap_or_default(),
            }
        })
        .collect();
    let commands: Vec<CommandRow> = scan
        .commands
        .iter()
        .map(|c| CommandRow {
            name: c.name.clone(),
            prefix: prefix(&c.name),
            kind: if c.method == Method::AddCommandScript {
                "script"
            } else {
                "function"
            },
            script: c.script.clone(),
            flags: c.flags,
            flag_names: flag_names(c.flags, &scan.flags),
            help: c.help.clone(),
        })
        .collect();

    let known: HashSet<String> = cvars
        .iter()
        .map(|c| c.name.to_lowercase())
        .chain(groups.iter().map(|g| g.name.to_lowercase()))
        .collect();
    if read_exe {
        for g in &mut groups {
            for v in &mut g.cvars {
                v.registered = Some(known.contains(&v.name.to_lowercase()));
            }
        }
    }

    let mut by_type: BTreeMap<&str, usize> = BTreeMap::new();
    let mut by_flag: BTreeMap<&str, usize> = BTreeMap::new();
    let (mut constant, mut fixed, mut unknown) = (0, 0, 0);
    let mut by_prefix: BTreeMap<&str, usize> = BTreeMap::new();
    for c in &cvars {
        *by_prefix.entry(c.prefix.as_deref().unwrap_or("")).or_default() += 1;
        *by_type.entry(c.r#type).or_default() += 1;
        for f in &c.flag_names {
            *by_flag.entry(f.as_str()).or_default() += 1;
        }
        match c.default_from {
            Some("static") => fixed += 1,
            Some(_) => constant += 1,
            None => unknown += 1,
        }
    }
    let option_names: HashSet<String> = by_option.keys().cloned().collect();
    let group_vars: HashSet<String> = by_group.keys().cloned().collect();
    let absent = |names: &HashSet<String>| -> Value {
        if read_exe {
            json!(names.iter().filter(|n| !known.contains(*n)).count())
        } else {
            Value::Null
        }
    };
    let summary = json!({
        "executableRead": read_exe,
        "cvars": cvars.len(),
        "cvarsByType": by_type,
        "cvarsByFlag": by_flag,
        "cvarsByPrefix": by_prefix,
        "defaults": { "call": constant, "static": fixed, "unknown": unknown },
        "commands": commands.len(),
        "skippedCalls": scan.skipped,
        "cvarGroups": groups.len(),
        "groupCvars": group_vars.len(),
        "groupCvarsNotRegistered": absent(&group_vars),
        "configs": configs.len(),
        "optionCvars": option_names.len(),
        "optionCvarsNotRegistered": absent(&option_names),
    });

    let flags: Vec<FlagRow> = scan
        .flags
        .iter()
        .map(|(bit, name)| FlagRow {
            bit: *bit,
            name: name.clone(),
        })
        .collect();
    let mut body = Map::new();
    field(&mut body, "_assumptions", &ASSUMPTIONS)?;
    field(&mut body, "flags", &flags)?;
    field(&mut body, "cvars", &cvars)?;
    field(&mut body, "commands", &commands)?;
    field(&mut body, "cvarGroups", &groups)?;
    field(&mut body, "configs", &configs)?;
    body.insert("summary".to_string(), summary);
    Ok(body)
}

impl Domain for Console {
    fn name(&self) -> &'static str {
        "game-console"
    }
    fn schema_version(&self) -> u32 {
        1
    }

    fn description(&self) -> &'static str {
        "Console variables and commands registered by StarCitizen.exe, with the cvar groups and config files in the archive."
    }

    fn filters(&self) -> &'static [&'static str] {
        &[]
    }

    fn files(&self) -> &'static [&'static str] {
        GLOBS
    }

    fn parse(&self, ctx: &ParseContext<'_>) -> Result<Map<String, Value>, DomainError> {
        let scan = match ctx.files.read(EXE_ENTRY) {
            Ok(bytes) => match exe_console::scan(&bytes) {
                Ok(scan) => Some(scan),
                Err(e) => {
                    ctx.warn(format!("game-console: {EXE_ENTRY}: {e}; no cvars or commands"));
                    None
                }
            },
            Err(e) => {
                ctx.warn(format!(
                    "game-console: the game executable was not read ({e}); no cvars or commands"
                ));
                None
            }
        };
        let groups: Vec<GroupRow> = read_texts(ctx, GROUP_GLOB)
            .iter()
            .map(|(path, text)| parse_group(path, text))
            .collect();
        let configs: Vec<ConfigRow> = read_texts(ctx, CONFIG_GLOB)
            .into_iter()
            .map(|(file, text)| ConfigRow {
                lines: text.lines().filter_map(config_line).collect(),
                file,
            })
            .collect();
        build(scan, groups, configs, &option_cvars(ctx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exe_console::{CVar, Command};
    use crate::fixtures::MemFiles;
    use crate::localization::Localization;
    use crate::records::RecordSet;

    const GROUP: &str = "[default]\n; default of this CVarGroup\n= 3\n\nq_ShaderGeneral=2\nr_Fog = 1 ; note\n;r_Off=1\n\n[1]\nq_ShaderGeneral=0\n\n[4]\nq_ShaderGeneral=3\ne_Extra=9\n";

    #[test]
    fn group_file_keeps_default_and_levels() {
        let g = parse_group("Engine/Config/CVarGroups/sys_spec_Shading.cfg", GROUP);
        assert_eq!(g.name, "sys_spec_Shading");
        assert_eq!(g.default_level.as_deref(), Some("3"));
        assert_eq!(g.levels, ["1", "4"]);
        assert_eq!(g.cvars.len(), 3);
        assert_eq!(g.cvars[0].name, "q_ShaderGeneral");
        assert_eq!(g.cvars[0].default.as_deref(), Some("2"));
        assert_eq!(g.cvars[0].levels["1"], "0");
        assert_eq!(g.cvars[0].levels["4"], "3");
        assert_eq!(g.cvars[1].default.as_deref(), Some("1"), "comment stripped");
        assert_eq!(g.cvars[2].default, None, "set only by a level");
        assert_eq!(g.cvars[2].levels["4"], "9");
    }

    #[test]
    fn config_lines_split_name_and_value() {
        let line = |s| config_line(s).map(|l| (l.name, l.value));
        assert_eq!(line("r_Beams = 1"), Some(("r_Beams".into(), Some("1".into()))));
        assert_eq!(
            line("Capture_folder CaptureOutput"),
            Some(("Capture_folder".into(), Some("CaptureOutput".into())))
        );
        assert_eq!(line("ConsoleHide"), Some(("ConsoleHide".into(), None)));
        assert_eq!(
            line("bind p \"r_measureOverdraw 4\""),
            Some(("bind".into(), Some("p \"r_measureOverdraw 4\"".into())))
        );
        assert_eq!(line("-- a comment"), None);
        assert_eq!(line("  ; another"), None);
        assert_eq!(
            line("e_Decals = 1 -- trailing"),
            Some(("e_Decals".into(), Some("1".into())))
        );
    }

    fn scan() -> ConsoleScan {
        ConsoleScan {
            cvars: vec![
                CVar {
                    name: "q_ShaderGeneral".into(),
                    method: Method::BindInt,
                    default: Some(ExeDefault::Int(2)),
                    default_static: false,
                    flags: Some(0x600),
                    help: Some("Shader quality".into()),
                },
                CVar {
                    name: "sys_maxFps".into(),
                    method: Method::BindFloat,
                    default: None,
                    default_static: false,
                    flags: Some(0x1),
                    help: None,
                },
            ],
            commands: vec![Command {
                name: "quit".into(),
                method: Method::AddCommandFunc,
                script: None,
                flags: Some(0x200),
                help: Some("Quits the game".into()),
            }],
            flags: vec![
                (0x200, "WHITELIST_CONSOLE".into()),
                (0x400, "WHITELIST_ENGINE".into()),
            ],
            skipped: 2,
        }
    }

    fn s_prefix(body: &Map<String, Value>) -> Value {
        body["summary"]["cvarsByPrefix"].clone()
    }

    #[test]
    fn rows_join_flags_options_and_groups() {
        let groups = vec![parse_group("Engine/Config/CVarGroups/sys_spec_Shading.cfg", GROUP)];
        let options = vec![
            ("Q_SHADERGENERAL".to_string(), "ShaderQuality".to_string()),
            ("r_gone".to_string(), "Gone".to_string()),
        ];
        let body = build(Some(scan()), groups, Vec::new(), &options).unwrap();
        let c = &body["cvars"][0];
        assert_eq!(c["name"], "q_ShaderGeneral");
        assert_eq!(c["prefix"], "q");
        assert_eq!(c["type"], "int");
        assert_eq!(c["default"], 2);
        assert_eq!(c["defaultFrom"], "call");
        assert_eq!(c["bound"], true);
        assert_eq!(c["flagNames"], json!(["WHITELIST_CONSOLE", "WHITELIST_ENGINE"]));
        assert_eq!(c["options"], json!(["ShaderQuality"]));
        assert_eq!(c["groups"], json!(["sys_spec_Shading"]));
        let f = &body["cvars"][1];
        assert_eq!(f["default"], Value::Null);
        assert_eq!(f["defaultFrom"], Value::Null);
        assert_eq!(f["flagNames"], json!([]), "bit 1 has no printed name");
        assert!(f.get("options").is_none());
        assert_eq!(body["commands"][0]["prefix"], Value::Null);
        assert_eq!(prefix("pl_pit.forceSoftwareCursor").as_deref(), Some("pl"));
        assert_eq!(prefix("r.GraphicsRenderer").as_deref(), Some("r"));
        assert_eq!(prefix("_odd"), None);
        assert_eq!(s_prefix(&body), json!({"q": 1, "sys": 1}));
        assert_eq!(body["commands"][0]["kind"], "function");
        assert_eq!(body["commands"][0]["flagNames"], json!(["WHITELIST_CONSOLE"]));
        let vars = &body["cvarGroups"][0]["cvars"];
        assert_eq!(vars[0]["registered"], true);
        assert_eq!(vars[1]["registered"], false);
        let s = &body["summary"];
        assert_eq!(s["cvars"], 2);
        assert_eq!(s["defaults"], json!({"call": 1, "static": 0, "unknown": 1}));
        assert_eq!(s["groupCvarsNotRegistered"], 2);
        assert_eq!(s["optionCvarsNotRegistered"], 1);
        assert_eq!(s["skippedCalls"], 2);
    }

    #[test]
    fn without_the_executable_only_the_archive_files_come_out() {
        let mut files = MemFiles::default();
        files.insert(
            r"Engine\Config\CVarGroups\sys_spec_Shading.cfg",
            GROUP.as_bytes().to_vec(),
        );
        files.insert(r"Engine\Config\recording.cfg", b"r_Beams = 1\n".to_vec());
        files.insert(r"Engine\Config\other.txt", b"x".to_vec());
        let (records, loc) = (RecordSet::default(), Localization::new());
        let ctx = ParseContext::new(&records, &loc, &files);
        let body = DOMAIN.parse(&ctx).unwrap();
        assert_eq!(body["cvars"], json!([]));
        assert_eq!(body["summary"]["executableRead"], false);
        assert_eq!(body["summary"]["groupCvarsNotRegistered"], Value::Null);
        assert_eq!(body["cvarGroups"][0]["cvars"][0]["registered"], Value::Null);
        assert_eq!(body["configs"][0]["file"], "Engine/Config/recording.cfg");
        assert_eq!(body["configs"].as_array().unwrap().len(), 1);
        assert_eq!(ctx.take_warnings().len(), 1);
    }
}
