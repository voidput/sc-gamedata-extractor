//! Quantum travel: the global rules every quantum drive obeys (port of
//! `sc-gamedata/src/domains/quantum.ts`).
//!
//! Drive speed, spool and fuel use are per item and live in `game-ship-components`.
//! `QuantumDriveGlobalParams` holds what applies to all of them: where a jump may start,
//! how far a target can be locked, and the spline the trip follows. Notification, music
//! and FX settings are left out. Field names follow the game's own where their meaning is
//! not documented.

use crate::domain::{Domain, DomainError, ParseContext, field};
use crate::entity::component;
use crate::records::{GameRecord, RecordSet, at, num};
use serde::Serialize;
use serde_json::{Map, Value};

pub static DOMAIN: Quantum = Quantum;

pub struct Quantum;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuantumRules {
    /// Metres above a surface before a drive will engage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_altitude_for_quantum: Option<f64>,
    /// Atmospheric pressure above which a drive will not engage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_atmospheric_pressure_for_quantum: Option<f64>,
    /// Metres within which ships can link for a party jump.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_linking_range: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_raycast_dist: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_icon_scale_range: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_delay: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scatter_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrival_radius_scalar: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roll_under_full_rotation_distance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollback_full_rotation_distance: Option<f64>,
}

pub fn parse_quantum_rules(record: &GameRecord) -> QuantumRules {
    let v = &record.value;
    let spline = v.get("splineTraversalParams");
    let s = |k: &str| num(spline.and_then(|s| at(s, k)));
    QuantumRules {
        minimum_altitude_for_quantum: num(v.get("minimumAltitudeForQuantum")),
        maximum_atmospheric_pressure_for_quantum: num(
            v.get("maximumAtmosphericPressureForQuantum"),
        ),
        max_linking_range: num(v.get("maxLinkingRange")),
        max_raycast_dist: num(v.get("maxRaycastDist")),
        max_icon_scale_range: num(v.get("maxIconScaleRange")),
        input_delay: num(v.get("inputDelay")),
        scatter_scale: num(v.get("scatterScale")),
        arrival_radius_scalar: s("arrivalRadiusScalar"),
        roll_under_full_rotation_distance: s("rollUnderFullRotationDistance"),
        rollback_full_rotation_distance: s("rollbackParams.fullRotationDistance"),
    }
}

/// The global jump point rules: `GlobalJumpPointParams`, the tunnel geometry of
/// `GlobalJumpTunnelHostParams.tunnelGenerationParams`, and the jump point entity's
/// `SJumpPointParams`. Copied under the records' own names; what each value does beyond
/// its name is not stated in the records.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct JumpRules {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alignment_angle: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alignment_tolerance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alignment_range: Option<f64>,
    /// `effectParams.tuningParams.requiredTuningAmount`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_tuning_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_closing_time: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ship_pull_in_delay_time: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ship_pull_in_buffer_time: Option<f64>,
    /// `effectParams.openingParams.openingTime`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening_time: Option<f64>,
    /// `effectParams.closingParams.closingTime`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closing_time: Option<f64>,
    /// `tunnelGenerationParams.tunnelLength`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tunnel_length: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tunnel_radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tunnel_radius_gameplay_buffer: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entrance_length: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exit_length: Option<f64>,
    /// `SJumpPointParams.linkingRange` of the jump point entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linking_range: Option<f64>,
    /// `SJumpPointParams.requiredFuel` of the jump point entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_fuel: Option<f64>,
}

impl JumpRules {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// `jump`: the first `GlobalJumpPointParams`, `GlobalJumpTunnelHostParams` and
/// `SJumpPointParams` component in the set. `None` when none of them has a number.
pub fn parse_jump_rules(records: &RecordSet) -> Option<JumpRules> {
    let point = records.of_type("GlobalJumpPointParams").next().map(|r| &r.value);
    let tunnel = records
        .of_type("GlobalJumpTunnelHostParams")
        .next()
        .and_then(|r| r.value.get("tunnelGenerationParams"));
    let entity = records
        .of_type("EntityClassDefinition")
        .find_map(|r| component(r, "SJumpPointParams"));
    let p = |k: &str| num(point.and_then(|v| at(v, k)));
    let t = |k: &str| num(tunnel.and_then(|v| at(v, k)));
    let e = |k: &str| num(entity.and_then(|v| v.get(k)));
    let rules = JumpRules {
        alignment_angle: p("alignmentAngle"),
        alignment_tolerance: p("alignmentTolerance"),
        alignment_range: p("alignmentRange"),
        required_tuning_amount: p("effectParams.tuningParams.requiredTuningAmount"),
        start_closing_time: p("startClosingTime"),
        ship_pull_in_delay_time: p("shipPullInDelayTime"),
        ship_pull_in_buffer_time: p("shipPullInBufferTime"),
        opening_time: p("effectParams.openingParams.openingTime"),
        closing_time: p("effectParams.closingParams.closingTime"),
        tunnel_length: t("tunnelLength"),
        tunnel_radius: t("tunnelRadius"),
        tunnel_radius_gameplay_buffer: t("tunnelRadiusGameplayBuffer"),
        entrance_length: t("entranceLength"),
        exit_length: t("exitLength"),
        linking_range: e("linkingRange"),
        required_fuel: e("requiredFuel"),
    };
    (!rules.is_empty()).then_some(rules)
}

#[derive(Debug, Serialize)]
struct Summary {
    records: usize,
}

impl Domain for Quantum {
    fn name(&self) -> &'static str {
        "game-quantum"
    }
    fn schema_version(&self) -> u32 {
        1
    }

    fn description(&self) -> &'static str {
        "Global quantum travel rules: minimum altitude, atmosphere limit, link range."
    }

    fn filters(&self) -> &'static [&'static str] {
        // `jumppoints/` holds the global jump rules, `entities/jumppoints/` the jump point
        // entity; both match the second filter.
        &["**/globalquantumdriveparams/**", "**/jumppoints/**"]
    }

    fn parse(&self, ctx: &ParseContext<'_>) -> Result<Map<String, Value>, DomainError> {
        let record = ctx
            .records
            .iter()
            .find(|r| r.ty == "QuantumDriveGlobalParams");
        let mut body = Map::new();
        if let Some(r) = record {
            field(&mut body, "rules", &parse_quantum_rules(r))?;
        }
        if let Some(jump) = parse_jump_rules(ctx.records) {
            field(&mut body, "jump", &jump)?;
        }
        field(
            &mut body,
            "summary",
            &Summary {
                records: usize::from(record.is_some()),
            },
        )?;
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::NoFiles;
    use crate::localization::Localization;
    use crate::records::{RecordSet, normalize_record};
    use serde_json::json;

    fn parse(records: Vec<GameRecord>) -> Map<String, Value> {
        let set = RecordSet::new(records);
        let loc = Localization::new();
        DOMAIN.parse(&ParseContext::new(&set, &loc, &NoFiles)).unwrap()
    }

    #[test]
    fn reads_the_rules_and_the_spline() {
        let r = normalize_record(
            json!({"_RecordName_": "QuantumDriveGlobalParams.Q", "_RecordValue_": {
                "_Type_": "QuantumDriveGlobalParams",
                "minimumAltitudeForQuantum": 2000, "maxLinkingRange": 10000.0,
                "inputDelay": 0.5, "scatterScale": "x",
                "splineTraversalParams": {"arrivalRadiusScalar": 1.1,
                    "rollbackParams": {"fullRotationDistance": 2450000}}
            }}),
            "libs/foundry/records/globalquantumdriveparams/q",
        )
        .unwrap();
        let body = parse(vec![r]);
        assert_eq!(
            body["rules"],
            json!({"minimumAltitudeForQuantum": 2000.0, "maxLinkingRange": 10000.0,
                "inputDelay": 0.5, "arrivalRadiusScalar": 1.1,
                "rollbackFullRotationDistance": 2450000.0})
        );
        assert_eq!(body["summary"], json!({"records": 1}));
    }

    #[test]
    fn no_record_omits_rules() {
        let body = parse(vec![]);
        assert!(!body.contains_key("rules"));
        assert!(!body.contains_key("jump"));
        assert_eq!(body["summary"], json!({"records": 0}));
    }

    fn rec(ty: &str, path: &str, value: Value) -> GameRecord {
        let mut v = value;
        v["_Type_"] = json!(ty);
        normalize_record(
            json!({"_RecordName_": format!("{ty}.x"), "_RecordValue_": v}),
            &format!("libs/foundry/records/{path}"),
        )
        .unwrap()
    }

    #[test]
    fn reads_the_jump_rules_from_three_records() {
        let body = parse(vec![
            rec(
                "GlobalJumpPointParams",
                "jumppoints/globaljumppointparams",
                json!({"alignmentAngle": 22.5, "alignmentTolerance": 10.0, "alignmentRange": 15000.0,
                    "startClosingTime": 70.0, "shipPullInDelayTime": 1.5, "shipPullInBufferTime": 15.0,
                    "effectParams": {"tuningParams": {"requiredTuningAmount": 20.0},
                        "openingParams": {"openingTime": 3.0}, "closingParams": {"closingTime": 5.0}}}),
            ),
            rec(
                "GlobalJumpTunnelHostParams",
                "jumppoints/globaljumptunnelhostparams",
                json!({"tunnelGenerationParams": {"tunnelRadius": 1000.0, "tunnelRadiusGameplayBuffer": 100.0,
                    "tunnelLength": 110000.0, "entranceLength": 15000.0, "exitLength": 8000.0}}),
            ),
            rec(
                "EntityClassDefinition",
                "entities/jumppoints/jumppoint_permanent",
                json!({"Components": [{"_Type_": "SJumpPointParams", "linkingRange": 80000.0,
                    "requiredFuel": 240000.0, "jumpGateSuperGuid": ""}]}),
            ),
        ]);
        assert_eq!(
            body["jump"].to_string(),
            json!({"alignmentAngle": 22.5, "alignmentTolerance": 10.0, "alignmentRange": 15000.0,
                "requiredTuningAmount": 20.0, "startClosingTime": 70.0, "shipPullInDelayTime": 1.5,
                "shipPullInBufferTime": 15.0, "openingTime": 3.0, "closingTime": 5.0,
                "tunnelLength": 110000.0, "tunnelRadius": 1000.0, "tunnelRadiusGameplayBuffer": 100.0,
                "entranceLength": 15000.0, "exitLength": 8000.0, "linkingRange": 80000.0,
                "requiredFuel": 240000.0})
            .to_string()
        );
        // The jump records do not count as the quantum rules record.
        assert_eq!(body["summary"], json!({"records": 0}));
    }

    #[test]
    fn jump_rules_without_numbers_are_left_out() {
        let body = parse(vec![rec("GlobalJumpPointParams", "jumppoints/g", json!({"alignmentAngle": "x"}))]);
        assert!(!body.contains_key("jump"));
    }
}
