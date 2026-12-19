//! Real-data checks against LIVE and the golden dumps. `#[ignore]`: they need a game
//! install (read only) and an sc-gamedata checkout (read only). Output goes to `.tmp/`.
//!
//! ```text
//! SC_DATA_P4K=/path/to/LIVE/Data.p4k GOLDEN_DIR=~/git/sc-gamedata/data \
//!   cargo test --release -p sc-gamedata --test live -- --ignored --nocapture
//! ```
//! Prefer `scripts/compare-gamedata.sh`, which runs every domain.

use sc_gamedata::compare::{Outcome, compare_text};
use sc_gamedata::domain::NoFiles;
use sc_gamedata::domains;
use sc_gamedata::output::iso_now;
use sc_gamedata::pipeline::{self, Game};
use sc_gamedata::source::{self, DataCoreSource};
use std::path::PathBuf;

fn golden_dir() -> PathBuf {
    std::env::var_os("GOLDEN_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_default();
            home.join("git/sc-gamedata/data")
        })
}

/// Datasets whose golden dump (sc-gamedata `data/`, build 4.10.200.58746) was built from
/// stale extracted records, so ours is right and the golden is not: 54 vehicles and two
/// items renamed or removed before that build (see the crate README, "Status").
const STALE_GOLDEN: &[&str] = &["game-fps-weapons", "game-item-tags", "game-ships"];

#[test]
#[ignore = "needs a LIVE install and the golden dumps"]
fn registered_domains_match_golden_on_live() {
    let p4k = source::find_data_p4k(None, "LIVE").expect("LIVE Data.p4k");
    let files = source::open(&p4k, false).expect("open archive");
    let records = DataCoreSource::parse(&files.dcb).expect("DataCore");
    let game = Game {
        records: &records,
        localization: &files.localization,
        files: &NoFiles,
        build: files.build.clone(),
    };
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.tmp/gamedata-live-test");
    std::fs::create_dir_all(&out).unwrap();
    let mut failures = Vec::new();
    for d in domains::all().into_iter().filter(|d| d.files().is_empty()) {
        let ds = pipeline::run(d, &game, &iso_now()).unwrap();
        let text = ds.to_json();
        std::fs::write(out.join(format!("{}.json", ds.name)), &text).unwrap();
        let golden = std::fs::read_to_string(golden_dir().join(format!("{}.json", ds.name)));
        let outcome = match golden {
            Ok(g) => compare_text(&text, &g),
            Err(_) => Outcome::MissingGolden,
        };
        println!("{}", outcome.report(ds.name, 20));
        if !outcome.is_ok() {
            failures.push(ds.name);
        }
    }
    let unexpected: Vec<_> = failures
        .iter()
        .filter(|f| !STALE_GOLDEN.contains(f))
        .collect();
    assert!(unexpected.is_empty(), "differ from golden: {unexpected:?}");
}

/// Modifier count and blueprints with a modifier, per build (major.minor.patch), from
/// `docs/plans/specs/crafting-data.md` (LIVE) and the first phase 1 run (PTU 5.0.204.47090).
const CRAFTING_COUNTS: &[(&str, usize, usize)] =
    &[("4.10.201", 5_783, 1_569), ("5.0.204", 5_961, 1_606)];

/// Every cost node under `node`, depth first.
fn raw_cost_nodes<'a>(
    node: &'a serde_json::Value,
    out: &mut Vec<&'a serde_json::Map<String, serde_json::Value>>,
) {
    let Some(obj) = node.as_object() else {
        return;
    };
    if obj
        .get("_Type_")
        .and_then(|t| t.as_str())
        .is_some_and(|t| t.starts_with("CraftingCost_"))
    {
        out.push(obj);
    }
    for option in obj
        .get("options")
        .and_then(|o| o.as_array())
        .into_iter()
        .flatten()
    {
        raw_cost_nodes(option, out);
    }
}

/// Crafting data guards (crafting-data spec, test 7, phase 1), on each installed channel:
/// published modifier counts equal the raw records' on every build (and are within 2 % of
/// `CRAFTING_COUNTS` on a pinned build), every modifier's property published, additive ranges are flat steps,
/// research and results carry nothing, and no context or range type the domain does not read.
#[test]
#[ignore = "needs a game install"]
fn blueprint_modifiers_hold_on_real_archives() {
    use sc_gamedata::domains::blueprints::COST_CONTEXT_TYPES;
    use sc_gamedata::records::RecordSource;
    use serde_json::Value;
    use std::collections::HashSet;

    let mut ran = 0;
    for channel in ["LIVE", "PTU"] {
        let Ok(p4k) = source::find_data_p4k(None, channel) else {
            println!("{channel}: no install, skipped");
            continue;
        };
        ran += 1;
        let files = source::open(&p4k, false).expect("open archive");
        let records = DataCoreSource::parse(&files.dcb).expect("DataCore");
        let build = files.build.clone().unwrap_or_default();
        let mut failures: Vec<String> = Vec::new();
        let mut raw_contexts = 0usize;
        // Modifier entries naming a property, and blueprints with one, read straight from
        // the records: the published counts must equal them on every build.
        let mut raw_modifiers = 0usize;
        let mut raw_with_modifiers = 0usize;

        // Raw records: what the domain would silently drop if the game added it.
        const RANGES: [&str; 2] = [
            "CraftingGameplayPropertyModifierValueRange_Linear",
            "CraftingGameplayPropertyModifierValueRange_LinearIntegerAdditive",
        ];
        for (i, meta) in records.metas().iter().enumerate() {
            // The domain's own selection (`parse`): every record of this type.
            if meta.struct_type != "CraftingBlueprintRecord" {
                continue;
            }
            let Ok(Some(record)) = records.load(i) else {
                continue;
            };
            let name = &record.name;
            let mut record_modifiers = 0usize;
            let tiers = record
                .value
                .pointer("/blueprint/tiers")
                .and_then(Value::as_array);
            for tier in tiers.into_iter().flatten() {
                if let Some(research) = tier.get("research").filter(|r| !r.is_null())
                    && ["unlockRequirements", "researchCosts"]
                        .iter()
                        .any(|k| research.get(*k).is_some_and(|v| !v.is_null()))
                {
                    failures.push(format!("{name}: research carries data"));
                }
                if tier
                    .pointer("/recipe/results/results")
                    .and_then(Value::as_array)
                    .is_some_and(|r| !r.is_empty())
                {
                    failures.push(format!("{name}: recipe.results is not empty"));
                }
                let mut nodes = Vec::new();
                if let Some(root) = tier.pointer("/recipe/costs/mandatoryCost") {
                    raw_cost_nodes(root, &mut nodes);
                }
                for node in nodes {
                    for ctx in node
                        .get("context")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                    {
                        if ctx.is_null() {
                            continue;
                        }
                        raw_contexts += 1;
                        let ty = ctx
                            .get("_Type_")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        if !COST_CONTEXT_TYPES.contains(&ty) {
                            failures.push(format!("{name}: unknown cost context {ty}"));
                        }
                        let mods = ctx
                            .pointer("/gameplayPropertyModifiers/gameplayPropertyModifiers")
                            .and_then(Value::as_array);
                        for m in mods.into_iter().flatten() {
                            if m.get("gameplayPropertyRecord")
                                .and_then(Value::as_str)
                                .is_some_and(|p| !p.is_empty())
                            {
                                record_modifiers += 1;
                            }
                            let types: HashSet<&str> = m
                                .get("valueRanges")
                                .and_then(Value::as_array)
                                .into_iter()
                                .flatten()
                                .filter(|r| !r.is_null())
                                .map(|r| {
                                    r.get("_Type_").and_then(Value::as_str).unwrap_or_default()
                                })
                                .collect();
                            if let Some(t) = types.iter().find(|t| !RANGES.contains(t)) {
                                failures.push(format!("{name}: unknown range type {t}"));
                            }
                            if types.len() > 1 {
                                failures.push(format!("{name}: a modifier mixes range types"));
                            }
                        }
                    }
                }
            }
            raw_modifiers += record_modifiers;
            raw_with_modifiers += usize::from(record_modifiers > 0);
        }

        assert!(
            raw_contexts > 0,
            "{channel}: no cost-node context read from the raw records"
        );

        // The published dataset.
        let game = Game {
            records: &records,
            localization: &files.localization,
            files: &NoFiles,
            build: files.build.clone(),
        };
        let domain = domains::find("game-blueprints").expect("game-blueprints");
        let ds = pipeline::run(domain, &game, &iso_now()).unwrap();
        let body = &ds.value;
        let properties: HashSet<&str> = body["properties"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p["property"].as_str())
            .collect();
        let mut modifiers = 0usize;
        let mut with_modifiers = 0usize;
        fn walk<'a>(node: &'a Value, out: &mut Vec<&'a Value>) {
            out.extend(
                node.get("modifiers")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten(),
            );
            for o in node
                .get("options")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                walk(o, out);
            }
        }
        for b in body["blueprints"].as_array().unwrap() {
            let mut found = Vec::new();
            for tier in b["tiers"].as_array().unwrap() {
                for c in tier["costs"].as_array().unwrap() {
                    walk(c, &mut found);
                }
            }
            if !found.is_empty() {
                with_modifiers += 1;
            }
            modifiers += found.len();
            for m in found {
                let property = m["property"].as_str().unwrap_or_default();
                if !properties.contains(property) {
                    failures.push(format!(
                        "{}: modifier property {property} not in properties[]",
                        b["name"]
                    ));
                }
                if m["kind"] == "additive"
                    && m["ranges"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|r| r["atStart"] != r["atEnd"])
                {
                    failures.push(format!(
                        "{}: sloped additive range on {property}",
                        b["name"]
                    ));
                }
            }
        }
        assert_eq!(body["summary"]["modifiers"], modifiers);
        assert_eq!(body["summary"]["withModifiers"], with_modifiers);
        // Every build: nothing read from the records is lost on the way to the output (a
        // renamed field, a node the parser drops, an unwrapped root Select).
        if modifiers != raw_modifiers {
            failures.push(format!(
                "{modifiers} modifiers published, {raw_modifiers} in the records"
            ));
        }
        if with_modifiers != raw_with_modifiers {
            failures.push(format!(
                "{with_modifiers} blueprints with modifiers published, {raw_with_modifiers} in the records"
            ));
        }
        // Known builds also pin the counts, so a change in the game data is noticed.
        let within =
            |got: usize, want: usize| (got as f64 - want as f64).abs() <= want as f64 * 0.02;
        match CRAFTING_COUNTS
            .iter()
            .find(|(prefix, ..)| build.starts_with(&format!("{prefix}.")))
        {
            Some((prefix, want_mods, want_with)) => {
                if !within(modifiers, *want_mods) {
                    failures.push(format!(
                        "{prefix}: {modifiers} modifiers, expected about {want_mods}"
                    ));
                }
                if !within(with_modifiers, *want_with) {
                    failures.push(format!(
                        "{prefix}: {with_modifiers} blueprints with modifiers, expected about {want_with}"
                    ));
                }
            }
            None => {
                println!(
                    "{channel} {build}: no pinned counts for this build; checked against the records only"
                )
            }
        }
        println!(
            "{channel} {build}: {modifiers} modifiers on {with_modifiers} blueprints, {} properties, {raw_contexts} raw contexts",
            properties.len()
        );
        assert!(
            failures.is_empty(),
            "{channel} {build}:\n{}",
            failures.join("\n")
        );
    }
    assert!(ran > 0, "no channel installed");
}

/// Every published ship radar points at `radarsystem/vehicleradarsystemsharedparams` (so it
/// has no `detail.sharedParams` and `rules.radar.radars` counts it), and every
/// `sensitivityModifiers` entry is the contact-group type (no `type` key). LIVE, then PTU
/// when installed.
#[test]
#[ignore = "needs a LIVE (and optionally PTU) install"]
fn every_radar_uses_the_vehicle_shared_record_and_contact_group_modifiers() {
    for channel in ["LIVE", "PTU"] {
        let Ok(p4k) = source::find_data_p4k(None, channel) else {
            assert_ne!(channel, "LIVE", "LIVE Data.p4k");
            println!("{channel}: no Data.p4k, skipped");
            continue;
        };
        let files = source::open(&p4k, false).expect("open archive");
        let records = DataCoreSource::parse(&files.dcb).expect("DataCore");
        let game = Game {
            records: &records,
            localization: &files.localization,
            files: &NoFiles,
            build: files.build.clone(),
        };
        let ds = pipeline::run(&domains::components::DOMAIN, &game, &iso_now()).unwrap();
        let radars = ds.value["radars"].as_array().expect("radars");
        let mut problems: Vec<String> = ds
            .warnings
            .iter()
            .filter(|w| {
                w.contains("sharedParams")
                    || w.contains("sensitivityModifiers")
                    || w.contains("contact group")
            })
            .cloned()
            .collect();
        for r in radars {
            let name = r["recordName"].as_str().unwrap_or("?");
            if let Some(s) = r["detail"].get("sharedParams") {
                problems.push(format!("{name}: sharedParams {s}"));
            }
            for m in r["detail"]["sensitivityModifiers"]
                .as_array()
                .into_iter()
                .flatten()
            {
                if let Some(t) = m.get("type") {
                    problems.push(format!("{name}: modifier type {t}"));
                }
            }
        }
        assert_eq!(
            ds.value["rules"]["radar"]["radars"].as_u64(),
            Some(radars.len() as u64),
            "{channel}: rules.radar.radars"
        );
        println!(
            "{channel} {:?}: {} radars on the vehicle shared record",
            files.build,
            radars.len()
        );
        assert!(problems.is_empty(), "{channel}: {problems:#?}");
    }
}
