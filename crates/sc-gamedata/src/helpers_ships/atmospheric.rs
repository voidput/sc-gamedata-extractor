//! Atmospheric flight: the raw IFCS values that shape how a ship flies in air.
//!
//! Every flight controller carries the same block of aerodynamic coefficients, curves and
//! thruster efficiency curves; only its aero surfaces (and, on a few, one curve) are its
//! own. Publishing the block per ship would repeat it some 277 times, so it is split:
//!
//! - `rules.atmosphericFlight`: per field, the value most controllers have;
//! - `flightControllers.<controller>.atmospheric`: only the fields where that controller
//!   differs;
//! - `flightControllers.<controller>.aeroSurfaces`: its surfaces, minus the surface fields
//!   that are the same on every surface of every controller (those sit in
//!   `rules.atmosphericFlight.aeroSurface`).
//!
//! A vehicle reaches its controller's entry through `vehicles[].flight.controller`; many
//! vehicles share one controller, so the surfaces are not repeated per vehicle.
//!
//! Values are copied as recorded (`_Type_` keys removed). Nothing is derived: what the
//! game computes from them (drag, lift, top speed in air) is not in the records.

use crate::entity::component;
use crate::records::GameRecord;
use serde_json::{Map, Value};
use std::collections::HashMap;

/// Where a group of fields sits in `IFCSParams`, and the key it is published under
/// (`""`: at the top of the block).
const GROUPS: &[(&str, &str)] = &[
    ("aerodynamics", "atmosphericFlightParams.aerodynamicsParams"),
    (
        "commandControl",
        "atmosphericFlightParams.commandControlParams",
    ),
    ("thrusterEfficiency", "thrusterEfficiencyParams"),
    ("legacyThrusterEfficiency", "legacyThrusterEfficiencyParams"),
];

/// Top-level `IFCSParams` numbers of the block.
const TOP: &[&str] = &["liftMultiplier", "dragMultiplier", "scmMaxDragMultiplier"];

/// Left out: animation variable names, not flight values.
const SKIPPED: &[&str] = &["surfaceAnimations"];

/// `value` without its `_Type_` keys, at every depth.
pub fn clean(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(k, _)| *k != "_Type_")
                .map(|(k, v)| (k.clone(), clean(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(clean).collect()),
        other => other.clone(),
    }
}

fn at<'a>(map: &'a Map<String, Value>, dotted: &str) -> Option<&'a Map<String, Value>> {
    let mut parts = dotted.split('.');
    let mut cur = map.get(parts.next()?)?.as_object()?;
    for part in parts {
        cur = cur.get(part)?.as_object()?;
    }
    Some(cur)
}

/// A controller's block as `(group, field, value)` rows, in record order.
fn fields(ifcs: &Map<String, Value>) -> Vec<(&'static str, String, Value)> {
    let mut out = Vec::new();
    for key in TOP {
        if let Some(v) = ifcs.get(*key).filter(|v| !v.is_null()) {
            out.push(("", (*key).to_string(), clean(v)));
        }
    }
    for (group, path) in GROUPS {
        for (k, v) in at(ifcs, path).into_iter().flatten() {
            if k != "_Type_" && !SKIPPED.contains(&k.as_str()) && !v.is_null() {
                out.push((*group, k.clone(), clean(v)));
            }
        }
    }
    out
}

/// A controller's aero surfaces, cleaned; empty strings (unset part names) dropped.
fn surfaces(ifcs: &Map<String, Value>) -> Vec<Map<String, Value>> {
    ifcs.get("aeroSurfaces")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| match clean(s) {
            Value::Object(m) => Some(
                m.into_iter()
                    .filter(|(_, v)| v.as_str() != Some(""))
                    .collect(),
            ),
            _ => None,
        })
        .collect()
}

fn insert(block: &mut Map<String, Value>, group: &str, key: String, value: Value) {
    if group.is_empty() {
        block.insert(key, value);
        return;
    }
    if let Value::Object(g) = block
        .entry(group)
        .or_insert_with(|| Value::Object(Map::new()))
    {
        g.insert(key, value);
    }
}

/// A field of the block: its group (`""` at the top) and name.
type Slot = (&'static str, String);

/// The values most flight controllers share.
#[derive(Debug, Default)]
pub struct AtmosphericRules {
    controllers: usize,
    /// `(group, field)` -> the most common value.
    common: HashMap<Slot, Value>,
    /// `(group, field)` in first-seen order, for a stable output.
    order: Vec<Slot>,
    /// Surface fields with one value on every surface of every controller.
    surface: Map<String, Value>,
}

impl AtmosphericRules {
    /// From every flight controller given, in the order given (the order breaks ties: of
    /// two equally common values the one seen first is the rule).
    pub fn build<'a>(controllers: impl IntoIterator<Item = &'a GameRecord>) -> Self {
        let mut rules = Self::default();
        // (group, field) -> value text -> (count, first seen, value)
        let mut seen: HashMap<Slot, HashMap<String, (usize, usize, Value)>> = HashMap::new();
        // field -> the one value, or None once two were seen
        let mut surface: Vec<(String, Option<Value>)> = Vec::new();
        let mut surfaces_seen = 0usize;
        let mut tick = 0usize;
        for record in controllers {
            let Some(ifcs) = component(record, "IFCSParams") else {
                continue;
            };
            rules.controllers += 1;
            for (group, key, value) in fields(ifcs) {
                let slot = (group, key);
                if !seen.contains_key(&slot) {
                    rules.order.push(slot.clone());
                }
                tick += 1;
                let entry = seen
                    .entry(slot)
                    .or_default()
                    .entry(value.to_string())
                    .or_insert((0, tick, value));
                entry.0 += 1;
            }
            for s in surfaces(ifcs) {
                for (k, v) in &s {
                    match surface.iter_mut().find(|(name, _)| name == k) {
                        Some((_, held)) => {
                            if held.as_ref() != Some(v) {
                                *held = None;
                            }
                        }
                        // A field first seen on a later surface is not on every surface.
                        None => surface.push((k.clone(), (surfaces_seen == 0).then(|| v.clone()))),
                    }
                }
                // A field this surface lacks is not on every surface either.
                for (name, held) in &mut surface {
                    if !s.contains_key(name) {
                        *held = None;
                    }
                }
                surfaces_seen += 1;
            }
        }
        for (slot, values) in seen {
            if let Some((_, _, value)) = values
                .into_values()
                .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)))
            {
                rules.common.insert(slot, value);
            }
        }
        rules.surface = surface
            .into_iter()
            .filter_map(|(k, v)| Some((k, v?)))
            .collect();
        rules
    }

    /// `rules.atmosphericFlight`; `None` when no controller was seen.
    pub fn block(&self) -> Option<Map<String, Value>> {
        if self.controllers == 0 {
            return None;
        }
        let mut block = Map::new();
        block.insert("controllers".into(), Value::from(self.controllers));
        for slot in &self.order {
            if let Some(v) = self.common.get(slot) {
                insert(&mut block, slot.0, slot.1.clone(), v.clone());
            }
        }
        if !self.surface.is_empty() {
            block.insert("aeroSurface".into(), Value::Object(self.surface.clone()));
        }
        Some(block)
    }

    /// `flightControllers.<name>.atmospheric`: the fields where this controller differs from the rules;
    /// `None` when it differs nowhere.
    pub fn differences(&self, controller: &GameRecord) -> Option<Map<String, Value>> {
        let ifcs = component(controller, "IFCSParams")?;
        let mut out = Map::new();
        for (group, key, value) in fields(ifcs) {
            if self.common.get(&(group, key.clone())) != Some(&value) {
                insert(&mut out, group, key, value);
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// `flightControllers.<name>.aeroSurfaces`: the controller's surfaces without the fields the rules hold;
    /// `None` when it has none.
    pub fn surfaces(&self, controller: &GameRecord) -> Option<Vec<Map<String, Value>>> {
        let ifcs = component(controller, "IFCSParams")?;
        let list: Vec<Map<String, Value>> = surfaces(ifcs)
            .into_iter()
            .map(|s| {
                s.into_iter()
                    .filter(|(k, _)| !self.surface.contains_key(k))
                    .collect()
            })
            .collect();
        (!list.is_empty()).then_some(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::normalize_record;
    use serde_json::json;

    fn controller(short: &str, ifcs: Value) -> GameRecord {
        let mut ifcs = ifcs;
        ifcs["_Type_"] = json!("IFCSParams");
        normalize_record(
            json!({"_RecordName_": format!("EntityClassDefinition.{short}"), "_RecordValue_": {
                "_Type_": "EntityClassDefinition", "Components": [ifcs]}}),
            &format!(
                "libs/foundry/records/entities/scitem/ships/controller/{}",
                short.to_lowercase()
            ),
        )
        .unwrap()
    }

    fn surface(name: &str, x: f64, flat: bool) -> Value {
        json!({"_Type_": "AeroSurface", "name": name, "size": {"_Type_": "Vec2", "x": x, "y": 2.0},
               "flatPlateSurface": flat, "criticalAngle": 16.0, "detachParentPartName": ""})
    }

    fn ifcs(drag: f64, roll_y: f64, surfaces: Vec<Value>) -> Value {
        json!({"scmSpeed": 200, "liftMultiplier": 7.0, "dragMultiplier": drag,
            "atmosphericFlightParams": {"_Type_": "AtmosphericFlightParams",
                "aerodynamicsParams": {"_Type_": "AerodynamicsParams", "baseDragCoefficient": 1.2,
                    "surfaceAnimations": {"pitchVariable": "pitchDeflection"},
                    "yawInducedRollCoefficient": {"_Type_": "BezierCurve", "useLUT": false,
                        "points": [{"_Type_": "Vec2", "x": 0.0, "y": roll_y}]}},
                "aerodynamicFXParams": {"machConeFXStart": 0.6}},
            "thrusterEfficiencyParams": {"_Type_": "SIFCSThrusterEfficiencyParams", "maxSupportedAtmosphericEfficiency": 1.5},
            "aeroSurfaces": surfaces})
    }

    #[test]
    fn strips_type_keys_at_every_depth() {
        assert_eq!(
            clean(&json!({"_Type_": "A", "p": [{"_Type_": "Vec2", "x": 1}], "n": 2})),
            json!({"p": [{"x": 1}], "n": 2})
        );
    }

    /// Three controllers: two agree on everything, the third has its own drag multiplier
    /// and roll curve. The rules hold the majority; only the third carries differences.
    #[test]
    fn the_majority_is_the_rule_and_a_ship_carries_only_its_differences() {
        let a = controller(
            "A",
            ifcs(
                5.0,
                0.1,
                vec![surface("Wing", 4.0, false), surface("drag", 2.0, true)],
            ),
        );
        let b = controller("B", ifcs(5.0, 0.1, vec![surface("Wing", 6.0, false)]));
        let c = controller("C", ifcs(9.0, 0.3, vec![]));
        let rules = AtmosphericRules::build([&a, &b, &c]);
        assert_eq!(
            Value::Object(rules.block().unwrap()),
            json!({"controllers": 3, "liftMultiplier": 7.0, "dragMultiplier": 5.0,
                "aerodynamics": {"baseDragCoefficient": 1.2,
                    "yawInducedRollCoefficient": {"useLUT": false, "points": [{"x": 0.0, "y": 0.1}]}},
                "thrusterEfficiency": {"maxSupportedAtmosphericEfficiency": 1.5},
                "aeroSurface": {"criticalAngle": 16.0}})
        );
        assert_eq!(rules.differences(&a), None);
        assert_eq!(
            rules.differences(&c).map(Value::Object),
            Some(json!({"dragMultiplier": 9.0,
                "aerodynamics": {"yawInducedRollCoefficient": {"useLUT": false, "points": [{"x": 0.0, "y": 0.3}]}}}))
        );
        // A surface keeps what varies; the unset part name and the shared angle are gone.
        assert_eq!(
            rules
                .surfaces(&a)
                .map(|s| s.into_iter().map(Value::Object).collect::<Vec<_>>()),
            Some(vec![
                json!({"name": "Wing", "size": {"x": 4.0, "y": 2.0}, "flatPlateSurface": false}),
                json!({"name": "drag", "size": {"x": 2.0, "y": 2.0}, "flatPlateSurface": true}),
            ])
        );
        assert_eq!(rules.surfaces(&c), None);
    }

    /// One controller each way: the first seen is the rule.
    #[test]
    fn a_tie_goes_to_the_first_controller() {
        let a = controller("A", ifcs(5.0, 0.1, vec![]));
        let b = controller("B", ifcs(9.0, 0.1, vec![]));
        let rules = AtmosphericRules::build([&a, &b]);
        assert_eq!(rules.block().unwrap()["dragMultiplier"], 5.0);
        assert_eq!(
            rules.differences(&b).map(Value::Object),
            Some(json!({"dragMultiplier": 9.0}))
        );
    }

    #[test]
    fn no_controller_no_rules() {
        let none = controller("X", json!({}));
        let mut bare = none.clone();
        bare.value = json!({"Components": []});
        let rules = AtmosphericRules::build([&bare]);
        assert!(rules.block().is_none());
        assert!(rules.differences(&bare).is_none());
    }
}
