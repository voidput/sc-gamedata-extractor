//! `first-seen.json`: for every blueprint and contract id, the first published build it
//! appears in. Built from the published builds of the dumps checkout (one per tag) plus
//! the build being published, so it is rebuilt whole on every publish and never depends
//! on the order the builds were published in.
//!
//! The file lives at the root of the dumps repo, outside `data/` and outside
//! `build.json`'s file list: it describes the tag history, not one build, so a reader
//! takes it from `main`, not from a build tag.
//!
//! ```json
//! {
//!   "_schema": "first-seen@1",
//!   "builds": [{"build": "4.10.201.48085", "version": "4.10", "channel": "LIVE", "patch": "4.10.0"}],
//!   "kinds": {
//!     "blueprints": {
//!       "dataset": "game-blueprints.json",
//!       "builds": [0, 1],
//!       "baseline": 0,
//!       "entries": {"<id>": [firstSeen, firstLive, lastSeen?]}
//!     }
//!   }
//! }
//! ```
//!
//! Every number is an index into `builds`, which is in version order. `firstLive` is
//! `null` for an id no LIVE build holds. `lastSeen` is written only for an id the newest
//! build of the kind no longer holds. An entry whose `firstSeen` equals the kind's
//! `baseline` was already there in the oldest build the kind is published for: only "at
//! or before that build" is known.

use crate::publish::compare_builds;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// The file name, at the root of the dumps repo.
pub const FILE: &str = "first-seen.json";
pub const SCHEMA: &str = "first-seen@1";

/// `(kind, dataset file, collection key)`: the record lists that are indexed, by `id`.
pub const KINDS: &[(&str, &str, &str)] = &[
    ("blueprints", "game-blueprints.json", "blueprints"),
    ("contracts", "game-contracts.json", "contracts"),
];

const ASSUMPTIONS: &[&str] = &[
    "builds are in version order, not publish order; every index points into builds[]",
    "an entry whose firstSeen equals its kind's baseline was already in the oldest build published for that kind: only 'at or before that build' is known",
    "a kind's builds[] lists the builds its dataset was published for; a build missing from it says nothing about the ids, so firstSeen is the first published sighting and can be later than the build that added the record",
    "ids are the DataCore record ids: a record the game re-keys shows as one id ending and another starting",
    "an id that disappears and comes back keeps its first sighting; lastSeen is written only when the newest build of the kind lacks the id",
    "channel is null for builds published before build.json recorded it; firstLive only counts builds whose channel is LIVE",
    "records the extractor started to read in a later revision look new in the first build published with it",
];

/// One published build and the ids it holds, per kind. A kind is absent when the build
/// was published without that dataset.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuildIds {
    pub build: String,
    /// `build.json` `channel`.
    pub channel: Option<String>,
    /// `build.json` `patch`, e.g. `5.0.0`.
    pub patch: Option<String>,
    pub ids: BTreeMap<&'static str, BTreeSet<String>>,
}

impl BuildIds {
    /// Record the ids of `dataset` (the parsed file of `kind`); nothing when the
    /// collection is missing.
    pub fn add_dataset(&mut self, kind: &'static str, collection: &str, dataset: &Value) {
        if let Some(ids) = ids_of(dataset, collection) {
            self.ids.insert(kind, ids);
        }
    }
}

/// The `id` of every record in `dataset[collection]`; `None` when that is not a list.
pub fn ids_of(dataset: &Value, collection: &str) -> Option<BTreeSet<String>> {
    Some(
        dataset
            .get(collection)?
            .as_array()?
            .iter()
            .filter_map(|r| r.get("id")?.as_str())
            .filter(|id| !id.is_empty())
            .map(str::to_string)
            .collect(),
    )
}

/// The short game version: the first two numbers of the patch, else of the build.
pub fn game_version(build: &str, patch: Option<&str>) -> String {
    let of = |s: &str| {
        let mut parts = s.split('.');
        match (parts.next(), parts.next()) {
            (Some(a), Some(b)) if !a.is_empty() && !b.is_empty() => Some(format!("{a}.{b}")),
            _ => None,
        }
    };
    patch
        .and_then(of)
        .or_else(|| of(build))
        .unwrap_or_else(|| build.to_string())
}

/// The index over `builds` (any order; a build given twice keeps its last copy).
pub fn build_index(mut builds: Vec<BuildIds>) -> Value {
    let mut unique: BTreeMap<String, BuildIds> = BTreeMap::new();
    for b in builds.drain(..) {
        unique.insert(b.build.clone(), b);
    }
    let mut builds: Vec<BuildIds> = unique.into_values().collect();
    builds.sort_by(|a, b| compare_builds(&a.build, &b.build));

    let listed: Vec<Value> = builds
        .iter()
        .map(|b| {
            json!({
                "build": b.build,
                "version": game_version(&b.build, b.patch.as_deref()),
                "channel": b.channel,
                "patch": b.patch,
            })
        })
        .collect();

    let mut kinds = Map::new();
    for (kind, file, _) in KINDS {
        let with: Vec<usize> = (0..builds.len())
            .filter(|i| builds[*i].ids.contains_key(kind))
            .collect();
        let Some((&baseline, &newest)) = with.first().zip(with.last()) else {
            continue;
        };
        // id -> (first, first LIVE, last)
        let mut seen: BTreeMap<&str, (usize, Option<usize>, usize)> = BTreeMap::new();
        for &i in &with {
            let live = builds[i].channel.as_deref() == Some("LIVE");
            for id in &builds[i].ids[kind] {
                let e = seen.entry(id).or_insert((i, None, i));
                e.2 = i;
                if live && e.1.is_none() {
                    e.1 = Some(i);
                }
            }
        }
        let mut entries = Map::new();
        for (id, (first, live, last)) in seen {
            let mut row = vec![json!(first), json!(live)];
            if last != newest {
                row.push(json!(last));
            }
            entries.insert(id.to_string(), Value::Array(row));
        }
        kinds.insert(
            (*kind).to_string(),
            json!({
                "dataset": file,
                "builds": with,
                "baseline": baseline,
                "entries": entries,
            }),
        );
    }

    json!({
        "_schema": SCHEMA,
        "_source": "published builds of sc-gamedata-dumps",
        "_assumptions": ASSUMPTIONS,
        "builds": listed,
        "kinds": kinds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(name: &str, channel: Option<&str>, kinds: &[(&'static str, &[&str])]) -> BuildIds {
        BuildIds {
            build: name.into(),
            channel: channel.map(str::to_string),
            patch: None,
            ids: kinds
                .iter()
                .map(|(k, ids)| (*k, ids.iter().map(|s| s.to_string()).collect()))
                .collect(),
        }
    }

    #[test]
    fn version_from_patch_then_build() {
        assert_eq!(game_version("5.0.205.33738", Some("5.0.0")), "5.0");
        assert_eq!(game_version("4.10.201.48085", None), "4.10");
        assert_eq!(game_version("4.10.201.48085", Some("4.11.2")), "4.11");
    }

    #[test]
    fn ids_of_reads_the_collection() {
        let d = json!({"blueprints": [{"id": "a"}, {"id": ""}, {"name": "x"}, {"id": "b"}]});
        let ids: Vec<String> = ids_of(&d, "blueprints").unwrap().into_iter().collect();
        assert_eq!(ids, ["a", "b"]);
        assert!(ids_of(&d, "contracts").is_none());
    }

    #[test]
    fn first_sighting_in_version_order() {
        // Given out of order, with a PTU build between two LIVE ones.
        let index = build_index(vec![
            build(
                "5.0.205.1",
                Some("LIVE"),
                &[("blueprints", &["a", "b", "c"])],
            ),
            build(
                "4.10.201.1",
                Some("LIVE"),
                &[("blueprints", &["a", "gone"])],
            ),
            build("5.0.202.1", Some("PTU"), &[("blueprints", &["a", "b"])]),
        ]);
        let builds: Vec<&str> = index["builds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["build"].as_str().unwrap())
            .collect();
        assert_eq!(builds, ["4.10.201.1", "5.0.202.1", "5.0.205.1"]);
        assert_eq!(index["builds"][1]["version"], "5.0");
        let k = &index["kinds"]["blueprints"];
        assert_eq!(k["baseline"], 0);
        assert_eq!(k["builds"], json!([0, 1, 2]));
        assert_eq!(k["entries"]["a"], json!([0, 0]));
        // First seen on PTU, first LIVE one build later.
        assert_eq!(k["entries"]["b"], json!([1, 2]));
        assert_eq!(k["entries"]["c"], json!([2, 2]));
        // Removed: its last build is written.
        assert_eq!(k["entries"]["gone"], json!([0, 0, 0]));
        assert!(index["kinds"].get("contracts").is_none());
    }

    #[test]
    fn a_returning_id_keeps_its_first_sighting() {
        let index = build_index(vec![
            build("5.0.1.1", Some("PTU"), &[("blueprints", &["a"])]),
            build("5.0.2.1", Some("PTU"), &[("blueprints", &[])]),
            build("5.0.3.1", Some("PTU"), &[("blueprints", &["a"])]),
        ]);
        // Never on LIVE, present in the newest build: no lastSeen.
        assert_eq!(
            index["kinds"]["blueprints"]["entries"]["a"],
            json!([0, null])
        );
    }

    #[test]
    fn a_kind_covers_only_the_builds_published_with_it() {
        let index = build_index(vec![
            build("4.10.1.1", None, &[("blueprints", &["a"])]),
            build(
                "4.10.2.1",
                Some("LIVE"),
                &[("blueprints", &["a"]), ("contracts", &["x"])],
            ),
            build("5.0.1.1", Some("PTU"), &[("blueprints", &["a"])]),
            build(
                "5.0.2.1",
                Some("PTU"),
                &[("blueprints", &["a"]), ("contracts", &["x", "y"])],
            ),
        ]);
        let c = &index["kinds"]["contracts"];
        assert_eq!(c["builds"], json!([1, 3]));
        assert_eq!(c["baseline"], 1);
        assert_eq!(c["entries"]["x"], json!([1, 1]));
        assert_eq!(c["entries"]["y"], json!([3, null]));
        // A build without a channel is not counted as LIVE.
        assert_eq!(index["kinds"]["blueprints"]["entries"]["a"], json!([0, 1]));
        assert_eq!(index["builds"][0]["channel"], Value::Null);
    }

    #[test]
    fn a_build_given_twice_keeps_the_last_copy() {
        let index = build_index(vec![
            build("5.0.1.1", Some("PTU"), &[("blueprints", &["old"])]),
            build("5.0.1.1", Some("LIVE"), &[("blueprints", &["new"])]),
        ]);
        assert_eq!(index["builds"].as_array().unwrap().len(), 1);
        let e = index["kinds"]["blueprints"]["entries"].as_object().unwrap();
        assert_eq!(e.keys().collect::<Vec<_>>(), ["new"]);
    }
}
