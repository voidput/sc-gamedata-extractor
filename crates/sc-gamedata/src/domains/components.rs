//! Ship components: everything that slots into a ship and carries a stat (port of
//! `sc-gamedata/src/domains/components.ts`, output `game-ship-components`).
//!
//! Every ship item is an `EntityClassDefinition` whose `Components` array holds one typed
//! params struct per aspect. Two of those matter here:
//!
//! - `SAttachableComponentParams.AttachDef` carries the common item facts: Type, Size,
//!   Grade, Manufacturer and the localized name.
//! - A category-specific struct carries the stats, e.g. `SCItemShieldGeneratorParams`.
//!
//! Category is decided by which params struct is present, falling back to `AttachDef.Type`
//! for items whose only stats live on the shared resource struct (power plants, coolers,
//! life support). Paths mislead: a glob for "shield" under ships also matches a seat blast
//! shield, which has no shield generator at all.
//!
//! Every component carries the same headline columns a loadout site shows: `power` drawn,
//! `em`/`ir` emitted, `health`, `mass` and `distortionMax`. Category stats sit in `stats` as
//! a flat numeric map; structured extras (resistance tables, armour multipliers) in
//! `detail`.
//!
//! `item-common.ts` lives in [`crate::helpers_ships::item_common`].

use crate::collate::locale_compare;
use crate::domain::{Domain, DomainError, ParseContext, field};
use crate::domains::containers::parse_container;
use crate::entity::{component, components, referenced_name};
use crate::helpers_ships::item_common::{
    damage_type_map, damage_type_ranges, distortion_max_of, distortion_of, durability_of,
    health_of, item_identity, mass_of, resource_profile, volume_of,
};
use crate::helpers_ships::item_common::{network_states, power_bands, power_min, power_priority};
use crate::helpers_ships::{at_map, number};
use crate::localization::{LocRefs, Localization};
use crate::records::{GameRecord, RecordSet, array, at, num, str_};
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::HashMap;

pub static DOMAIN: Components = Components;

pub struct Components;

/// One component. Field order is the TypeScript return literal's.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Component {
    pub name: String,
    /// True when the record has no real display name, i.e. a template or stub.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_template: Option<bool>,
    /// `nameKey`, `descriptionKey`, `nameStatus`, copied from the identity.
    #[serde(flatten)]
    pub loc: LocRefs,
    pub record_name: String,
    pub id: String,
    pub category: &'static str,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub ty: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grade: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manufacturer: Option<String>,
    /// Power drawn per second while online.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub em: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ir: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mass: Option<f64>,
    /// Distortion absorbed before the item shuts down.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distortion_max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub durability: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distortion: Option<Map<String, Value>>,
    /// Inventory volume, micro-SCU.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<f64>,
    pub stats: Map<String, Value>,
    /// Category-specific structure that does not flatten to one number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Map<String, Value>>,
    /// `ItemResourceComponentParams.defaultPriority`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_priority: Option<f64>,
    /// `minimumConsumptionFraction` of the power draw in the state `power` comes from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_min: Option<f64>,
    /// Registered `powerRanges` bands of that state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_bands: Option<Vec<Value>>,
    /// Every resource-network state with its deltas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub states: Option<Vec<Value>>,
    /// `quantumEnforcement` only: `snare` or `dampener`, by [`interdiction_kind`]. A rule,
    /// not a record field; stated in the dataset's `_assumptions`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<&'static str>,
}

impl Component {
    /// A stat as a number.
    pub fn stat(&self, key: &str) -> Option<f64> {
        self.stats.get(key).and_then(Value::as_f64)
    }
}

/// Inventory containers by lower-case short name, for cargo grid capacity.
pub type ContainerIndex<'a> = HashMap<String, &'a GameRecord>;

/// `indexContainers`: records under `/inventorycontainers/` by lower-case short name.
pub fn index_containers(records: &RecordSet) -> ContainerIndex<'_> {
    let mut index = HashMap::new();
    for r in records.iter() {
        if r.record_path
            .to_lowercase()
            .contains("/inventorycontainers/")
        {
            index.insert(r.short_name.to_lowercase(), r);
        }
    }
    index
}

struct Parsed {
    stats: Map<String, Value>,
    /// `None` values are JS `undefined` entries, dropped later.
    detail: Option<Vec<(&'static str, Option<Value>)>>,
}

impl Parsed {
    fn stats(stats: Map<String, Value>) -> Self {
        Self {
            stats,
            detail: None,
        }
    }
}

type Picker = fn(&Map<String, Value>, &GameRecord, Option<&ContainerIndex<'_>>) -> Parsed;

struct Category {
    category: &'static str,
    /// The stats struct that identifies the category, if it has one.
    params: Option<&'static str>,
    /// Otherwise, or additionally, the `AttachDef.Type` values that do.
    types: Option<&'static [&'static str]>,
    pick: Picker,
}

/// `pickStats`: numeric fields only, keyed by their last path segment.
fn pick_stats(params: &Map<String, Value>, fields: &[&str]) -> Map<String, Value> {
    let mut stats = Map::new();
    for f in fields {
        if let Some(v) = num(at_map(params, f)) {
            let key = f.rsplit('.').next().unwrap_or(f);
            stats.insert(key.to_string(), number(v));
        }
    }
    stats
}

/// `splineJumpParams` fields read beside `splineDriveSpeed`: every gameplay number of the
/// struct (the `VFX*` / `ShaderNode*` presentation velocities, interactions, states and
/// effect tags are left out). Published raw as `spline` + the field name, after
/// `splineDriveSpeed`. The records do not state when a drive uses these instead of
/// `params`, so nothing is computed from them.
const SPLINE_JUMP_FIELDS: &[&str] = &[
    "cooldownTime",
    "stageOneAccelRate",
    "stageTwoAccelRate",
    "engageSpeed",
    "spoolUpTime",
    "interdictionEffectTime",
    "calibrationRate",
    "minCalibrationRequirement",
    "maxCalibrationRequirement",
    "calibrationProcessAngleLimit",
    "calibrationWarningAngleLimit",
    "calibrationDelayInSeconds",
];

/// Appends `splineJumpParams` ([`SPLINE_JUMP_FIELDS`]) to a quantum drive's stats as
/// `splineCooldownTime`, `splineStageOneAccelRate`, ...
fn spline_jump_stats(params: &Map<String, Value>, stats: &mut Map<String, Value>) {
    for f in SPLINE_JUMP_FIELDS {
        if let Some(v) = num(at_map(params, &format!("splineJumpParams.{f}"))) {
            let mut key = String::from("spline");
            let mut chars = f.chars();
            if let Some(first) = chars.next() {
                key.extend(first.to_uppercase());
                key.push_str(chars.as_str());
            }
            stats.insert(key, number(v));
        }
    }
}

/// `SCItemQuantumDriveParams.params` fields read after the drive's other stats, under their
/// own names: the interdiction effect time and the calibration aim and delay fields that
/// only the spline copy published before.
const DRIVE_EXTRA_FIELDS: &[&str] = &[
    "params.interdictionEffectTime",
    "params.calibrationProcessAngleLimit",
    "params.calibrationWarningAngleLimit",
    "params.calibrationDelayInSeconds",
];

/// Interdiction device fields beyond the six read first, as (record path, stat name). The
/// pulse and the jammer each carry `maxPowerDraw` and `greenZoneCheckRange`, so those get
/// a `pulse` / `jammer` prefix; the existing `maxPowerDraw` stays the jammer's value.
const INTERDICTION_EXTRA_FIELDS: &[(&str, &str)] = &[
    (
        "quantumInterdictionPulseSettings.activationPhaseDuration_seconds",
        "activationPhaseDuration_seconds",
    ),
    (
        "quantumInterdictionPulseSettings.disperseChargeTimeSeconds",
        "disperseChargeTimeSeconds",
    ),
    (
        "quantumInterdictionPulseSettings.increaseChargeRateTimeSeconds",
        "increaseChargeRateTimeSeconds",
    ),
    (
        "quantumInterdictionPulseSettings.decreaseChargeRateTimeSeconds",
        "decreaseChargeRateTimeSeconds",
    ),
    (
        "quantumInterdictionPulseSettings.greenZoneCheckRange",
        "pulseGreenZoneCheckRange",
    ),
    (
        "quantumInterdictionPulseSettings.stopChargingPowerDrawFraction",
        "stopChargingPowerDrawFraction",
    ),
    (
        "quantumInterdictionPulseSettings.maxChargeRatePowerDrawFraction",
        "maxChargeRatePowerDrawFraction",
    ),
    (
        "quantumInterdictionPulseSettings.activePowerDrawFraction",
        "activePowerDrawFraction",
    ),
    (
        "quantumInterdictionPulseSettings.tetheringPowerDrawFraction",
        "tetheringPowerDrawFraction",
    ),
    (
        "quantumInterdictionPulseSettings.maxPowerDraw",
        "pulseMaxPowerDraw",
    ),
    ("jammerSettings.maxPowerDraw", "jammerMaxPowerDraw"),
    ("jammerSettings.greenZoneCheckRange", "jammerGreenZoneCheckRange"),
    ("basePowerDrawFraction", "basePowerDrawFraction"),
    ("pulsePowerFraction", "pulsePowerFraction"),
    ("jammerPowerFraction", "jammerPowerFraction"),
];

/// Appends [`INTERDICTION_EXTRA_FIELDS`] to an interdiction device's stats.
fn interdiction_extra_stats(params: &Map<String, Value>, stats: &mut Map<String, Value>) {
    for (path, key) in INTERDICTION_EXTRA_FIELDS {
        if let Some(v) = num(at_map(params, path)) {
            stats.insert((*key).to_string(), number(v));
        }
    }
}

/// A pulse radius above this many metres is a snare; at or below it the device only jams.
/// The records store "no snare" as `radiusMeters` 1 (four player dampeners); the NPC
/// `qig_prototype` has 10, the snares 20,000.
pub const SNARE_RADIUS_MIN_M: f64 = 100.0;

/// `snare` when `radiusMeters` > [`SNARE_RADIUS_MIN_M`], else `dampener`; `None` without
/// a radius.
pub fn interdiction_kind(radius_meters: Option<f64>) -> Option<&'static str> {
    radius_meters.map(|r| {
        if r > SNARE_RADIUS_MIN_M {
            "snare"
        } else {
            "dampener"
        }
    })
}

/// The dataset's `_assumptions` note for `quantumEnforcement[].kind`.
pub const INTERDICTION_KIND_ASSUMPTIONS: &str = "quantumEnforcement[].kind is a rule, not a record field: \"snare\" when stats.radiusMeters (SCItemQuantumInterdictionGeneratorParams.quantumInterdictionPulseSettings.radiusMeters) is above 100 m, else \"dampener\". The records store \"no snare\" as a 1 m radius; the NPC qig_prototype (10 m) is a dampener by this rule.";

/// The dataset's `_assumptions` note for `jumpDrives[].stats.jumpFuelEstimate`.
pub const JUMP_FUEL_ASSUMPTIONS: &str = "jumpDrives[].stats.jumpFuelEstimate = SJumpPointParams.requiredFuel of the jump point entity (entities/jumppoints/jumppoint_permanent) x the drive's fuelUsageEfficiencyMultiplier. The records do not state that the two multiply, nor the fuel unit.";

/// `JumpDriveFlightParams` fields a jump drive's `flightTuning` record carries, as
/// (record path, stat name). Axes keep the record's x / y / z names.
const TUNNEL_FIELDS: &[(&str, &str)] = &[
    ("linear.maxSpeed", "tunnelMaxSpeed"),
    ("linear.linearAccelDecay", "tunnelLinearAccelDecay"),
    ("rotation.maxAngularVelocity.x", "tunnelMaxAngularVelocityX"),
    ("rotation.maxAngularVelocity.y", "tunnelMaxAngularVelocityY"),
    ("rotation.maxAngularVelocity.z", "tunnelMaxAngularVelocityZ"),
    (
        "rotation.angularAccelerationDecay",
        "tunnelAngularAccelerationDecay",
    ),
    ("respoolTime", "tunnelRespoolTime"),
    ("exitRecoverySpeed", "tunnelExitRecoverySpeed"),
];

/// The six linear acceleration components of a flight tuning record.
const TUNNEL_LINEAR_ACCEL: &[(&str, &str)] = &[
    (
        "linear.linearAccelerationPositive.x",
        "tunnelLinearAccelerationPositiveX",
    ),
    (
        "linear.linearAccelerationPositive.y",
        "tunnelLinearAccelerationPositiveY",
    ),
    (
        "linear.linearAccelerationPositive.z",
        "tunnelLinearAccelerationPositiveZ",
    ),
    (
        "linear.linearAccelerationNegative.x",
        "tunnelLinearAccelerationNegativeX",
    ),
    (
        "linear.linearAccelerationNegative.y",
        "tunnelLinearAccelerationNegativeY",
    ),
    (
        "linear.linearAccelerationNegative.z",
        "tunnelLinearAccelerationNegativeZ",
    ),
];

/// Appends the in-tunnel flight figures of a jump drive's `flightTuning` record. The
/// linear acceleration is always one key per axis and sign component, so the keys stay
/// the same when a patch tunes one axis apart from the others.
fn tunnel_stats(tuning: &Value, stats: &mut Map<String, Value>) {
    let (first, rest) = TUNNEL_FIELDS.split_at(1);
    for (path, key) in first.iter().chain(TUNNEL_LINEAR_ACCEL).chain(rest) {
        if let Some(v) = num(at(tuning, path)) {
            stats.insert((*key).to_string(), number(v));
        }
    }
}

/// `SJumpPointParams.requiredFuel` of the first jump point entity in the set.
pub fn jump_point_required_fuel(records: &RecordSet) -> Option<f64> {
    records.of_type("EntityClassDefinition").find_map(|r| {
        num(component(r, "SJumpPointParams").and_then(|c| c.get("requiredFuel")))
    })
}

/// Jump drive joins that need other records: the `flightTuning` record's tunnel figures
/// ([`tunnel_stats`], its name in `detail.flightTuning`) and `jumpFuelEstimate`. True when
/// an estimate was added.
fn join_jump_drive(
    c: &mut Component,
    record: &GameRecord,
    records: &RecordSet,
    required_fuel: Option<f64>,
) -> bool {
    let Some(params) = find_params(record, "SCItemJumpDriveParams") else {
        return false;
    };
    if let Some(tuning) = records.follow(params.get("flightTuning")) {
        tunnel_stats(&tuning.value, &mut c.stats);
        c.detail
            .get_or_insert_with(Map::new)
            .insert("flightTuning".into(), Value::String(tuning.short_name.clone()));
    }
    let estimate = required_fuel.zip(c.stat("fuelUsageEfficiencyMultiplier"));
    if let Some((fuel, multiplier)) = estimate {
        c.stats
            .insert("jumpFuelEstimate".into(), number(fuel * multiplier));
    }
    estimate.is_some()
}

/// `pickNumeric`: every top-level number on a struct.
fn pick_numeric(params: &Map<String, Value>) -> Map<String, Value> {
    params
        .iter()
        .filter(|(_, v)| v.is_number())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

fn component_or_empty<'a>(record: &'a GameRecord, ty: &str) -> &'a Map<String, Value> {
    static EMPTY: std::sync::LazyLock<Map<String, Value>> = std::sync::LazyLock::new(Map::new);
    component(record, ty).unwrap_or(&EMPTY)
}

/// Ports that accept the given item type: how many, and the largest size they take.
fn ports_of_type(record: &GameRecord, ty: &str) -> (usize, Option<f64>) {
    let ports = array(component(record, "SItemPortContainerComponentParams").and_then(|c| c.get("Ports")));
    let matching: Vec<&Value> = ports
        .iter()
        .filter(|p| p.is_object())
        .filter(|p| {
            array(p.get("Types"))
                .iter()
                .any(|t| at(t, "Type").and_then(Value::as_str) == Some(ty))
        })
        .collect();
    let size = matching
        .iter()
        .filter_map(|p| num(p.get("MaxSize")))
        .reduce(f64::max);
    (matching.len(), size)
}

/// What the item generates per second of one resource, under a stat name.
fn generated(record: &GameRecord, resource: &str, name: &str) -> Map<String, Value> {
    let mut m = Map::new();
    if let Some(v) = resource_profile(record).generated(resource) {
        m.insert(name.to_string(), number(v));
    }
    m
}

/// Unbounded ranges read 3.4e38; that is a sentinel, not a figure.
const UNBOUNDED: f64 = 1e30;

fn resource_capacity(record: &GameRecord) -> Map<String, Value> {
    pick_stats(
        component_or_empty(record, "ResourceContainer"),
        &["capacity.standardCargoUnits"],
    )
}

const CATEGORIES: &[Category] = &[
    Category {
        category: "shields",
        params: Some("SCItemShieldGeneratorParams"),
        types: None,
        pick: |s, _, _| Parsed {
            stats: pick_stats(
                s,
                &[
                    "MaxShieldHealth",
                    "MaxShieldRegen",
                    "DecayRatio",
                    "DownedRegenDelay",
                    "DamagedRegenDelay",
                    "ReservePoolDrainRateRatio",
                    "ReservePoolMaxHealthRatio",
                    "ReservePoolRegenRateRatio",
                    "ElectricalChargeDamageResistance",
                    "stunParams.maxStunTime",
                    "stunParams.minStunTime",
                    "stunParams.minAlphaDamageRatio",
                    "stunParams.maxAlphaDamageRatio",
                    "ReservePoolInitialHealthRatio",
                ],
            ),
            detail: Some(vec![
                (
                    "resistance",
                    damage_type_ranges(s.get("ShieldResistance")).map(Value::Object),
                ),
                (
                    "absorption",
                    damage_type_ranges(s.get("ShieldAbsorption")).map(Value::Object),
                ),
            ]),
        },
    },
    Category {
        category: "quantumDrives",
        params: Some("SCItemQuantumDriveParams"),
        types: None,
        pick: |s, _, _| {
            let mut stats = pick_stats(
                s,
                &[
                    "quantumFuelRequirement",
                    "jumpRange",
                    "disconnectRange",
                    "params.driveSpeed",
                    "params.cooldownTime",
                    "params.stageOneAccelRate",
                    "params.stageTwoAccelRate",
                    "params.spoolUpTime",
                    "params.engageSpeed",
                    "params.calibrationRate",
                    "params.minCalibrationRequirement",
                    "params.maxCalibrationRequirement",
                    "heatParams.inFlightThermalEnergyDraw",
                ],
            );
            if stats
                .get("jumpRange")
                .and_then(Value::as_f64)
                .unwrap_or(0.0)
                > UNBOUNDED
            {
                // `delete`: later keys keep their order.
                stats.shift_remove("jumpRange");
            }
            if let Some(spline) = num(at_map(s, "splineJumpParams.driveSpeed")) {
                stats.insert("splineDriveSpeed".into(), number(spline));
            }
            spline_jump_stats(s, &mut stats);
            stats.extend(pick_stats(s, DRIVE_EXTRA_FIELDS));
            Parsed::stats(stats)
        },
    },
    Category {
        category: "radars",
        params: Some("SCItemRadarComponentParams"),
        types: None,
        pick: |s, _, _| {
            let detection = s.get("signatureDetection").and_then(Value::as_array).map(|a| {
                Value::Array(
                    a.iter()
                        .map(|d| {
                            let mut o = Map::new();
                            if let Some(x) = num(at(d, "sensitivity")) {
                                o.insert("sensitivity".into(), number(x));
                            }
                            if let Some(x) = num(at(d, "piercing")) {
                                o.insert("piercing".into(), number(x));
                            }
                            let flag = |k: &str| at(d, k).and_then(Value::as_bool) == Some(true);
                            o.insert("passive".into(), Value::Bool(flag("permitPassiveDetection")));
                            o.insert("active".into(), Value::Bool(flag("permitActiveDetection")));
                            Value::Object(o)
                        })
                        .collect(),
                )
            });
            Parsed {
                stats: pick_stats(
                    s,
                    &[
                        "detectionLifetime",
                        "physicalRadarRange",
                        "pingProperties.cooldownTime",
                    ],
                ),
                detail: Some(vec![("signatureDetection", detection)]),
            }
        },
    },
    Category {
        category: "countermeasures",
        params: None,
        types: Some(&["WeaponDefensive"]),
        pick: |_, record, _| {
            let container = component_or_empty(record, "SAmmoContainerComponentParams");
            Parsed {
                stats: pick_stats(container, &["maxAmmoCount", "maxRestockCount"]),
                detail: Some(vec![(
                    "ammo",
                    referenced_name(container.get("ammoParamsRecord"))
                        .map(|n| Value::String(n.to_string())),
                )]),
            }
        },
    },
    Category {
        category: "weapons",
        params: Some("SCItemWeaponComponentParams"),
        types: None,
        pick: |s, record, _| {
            let mut stats = pick_stats(
                s,
                &["connectionParams.simplifiedHeatParams.overheatTemperature"],
            );
            for (k, v) in pick_stats(
                component_or_empty(record, "SAmmoContainerComponentParams"),
                &["maxAmmoCount"],
            ) {
                stats.insert(k, v);
            }
            Parsed::stats(stats)
        },
    },
    Category {
        category: "missiles",
        params: Some("SCItemMissileParams"),
        types: None,
        pick: |s, _, _| {
            Parsed::stats(pick_stats(
                s,
                &[
                    "targetingParams.lockTime",
                    "targetingParams.lockRangeMax",
                    "explosionParams.maxRadius",
                    "GCSParams.linearSpeed",
                    "maxLifetime",
                ],
            ))
        },
    },
    Category {
        category: "powerPlants",
        params: None,
        types: Some(&["PowerPlant"]),
        pick: |_, record, _| Parsed::stats(generated(record, "Power", "powerOutput")),
    },
    Category {
        category: "coolers",
        params: None,
        types: Some(&["Cooler"]),
        pick: |_, record, _| Parsed::stats(generated(record, "Coolant", "coolantOutput")),
    },
    Category {
        category: "lifeSupport",
        params: None,
        types: Some(&["LifeSupportGenerator"]),
        pick: |_, record, _| {
            Parsed::stats(generated(record, "LifeSupport", "lifeSupportOutput"))
        },
    },
    Category {
        category: "thrusters",
        params: Some("SCItemThrusterParams"),
        types: None,
        pick: |s, _, _| {
            let mut stats = pick_stats(
                s,
                &[
                    "thrustCapacity",
                    "fuelBurnRatePer10KNewton",
                    "minHealthThrustMultiplier",
                ],
            );
            thruster_extra_stats(s, &mut stats);
            Parsed {
                stats,
                detail: Some(vec![
                    (
                        "thrusterType",
                        str_(s.get("thrusterType")).map(|t| Value::String(t.to_string())),
                    ),
                    (
                        "onlyActiveInVTOL",
                        (s.get("onlyActiveInVTOL").and_then(Value::as_bool) == Some(true))
                            .then_some(Value::Bool(true)),
                    ),
                ]),
            }
        },
    },
    Category {
        category: "quantumFuelTanks",
        params: Some("SCItemFuelTankParams"),
        types: Some(&["QuantumFuelTank"]),
        pick: |s, record, _| Parsed::stats(fuel_tank_stats(s, record)),
    },
    Category {
        category: "fuelTanks",
        params: Some("SCItemFuelTankParams"),
        types: None,
        pick: |s, record, _| Parsed::stats(fuel_tank_stats(s, record)),
    },
    Category {
        category: "armor",
        params: Some("SCItemVehicleArmorParams"),
        types: None,
        pick: |s, _, _| Parsed {
            stats: pick_stats(
                s,
                &[
                    "signalInfrared",
                    "signalElectromagnetic",
                    "signalCrossSection",
                ],
            ),
            detail: Some(vec![
                (
                    "damageMultiplier",
                    damage_type_map(s.get("damageMultiplier")).map(Value::Object),
                ),
                (
                    "deflection",
                    damage_type_map(at_map(s, "armorDeflection.deflectionValue"))
                        .map(Value::Object),
                ),
                (
                    "penetrationAbsorption",
                    damage_type_map(at_map(
                        s,
                        "armorPenetrationResistance.penetrationAbsorptionForType",
                    ))
                    .map(Value::Object),
                ),
            ]),
        },
    },
    Category {
        category: "missileRacks",
        params: Some("SCItemMissileRackParams"),
        types: None,
        pick: |_, record, _| {
            let (count, size) = ports_of_type(record, "Missile");
            let mut stats = Map::new();
            stats.insert("missileCount".into(), Value::from(count));
            if let Some(size) = size {
                stats.insert("missileSize".into(), number(size));
            }
            Parsed::stats(stats)
        },
    },
    Category {
        category: "cargoGrids",
        params: Some("SCItemInventoryContainerComponentParams"),
        types: Some(&["CargoGrid"]),
        pick: |s, _, containers| {
            let name = referenced_name(s.get("containerParams"));
            let container = name
                .and_then(|n| containers.and_then(|c| c.get(&n.to_lowercase())))
                .copied();
            let parsed = container.map(parse_container);
            let mut stats = Map::new();
            if let Some(scu) = parsed.as_ref().and_then(|p| p.approx_scu) {
                stats.insert("scu".into(), number(scu));
            }
            Parsed {
                stats,
                detail: Some(vec![
                    ("container", name.map(|n| Value::String(n.to_string()))),
                    (
                        "interiorDimensions",
                        parsed
                            .and_then(|p| p.interior_dimensions)
                            .map(Value::Object),
                    ),
                ]),
            }
        },
    },
    Category {
        category: "jumpDrives",
        params: Some("SCItemJumpDriveParams"),
        types: None,
        pick: |s, _, _| {
            Parsed::stats(pick_stats(
                s,
                &[
                    "alignmentRate",
                    "alignmentDecayRate",
                    "tuningRate",
                    "tuningDecayRate",
                    "fuelUsageEfficiencyMultiplier",
                ],
            ))
        },
    },
    Category {
        category: "quantumEnforcement",
        params: Some("SCItemQuantumInterdictionGeneratorParams"),
        types: None,
        pick: |s, _, _| {
            let mut stats = pick_stats(
                s,
                &[
                    "jammerSettings.jammerRange",
                    "jammerSettings.maxPowerDraw",
                    "quantumInterdictionPulseSettings.chargeTimeSecs",
                    "quantumInterdictionPulseSettings.dischargeTimeSecs",
                    "quantumInterdictionPulseSettings.cooldownTimeSecs",
                    "quantumInterdictionPulseSettings.radiusMeters",
                ],
            );
            interdiction_extra_stats(s, &mut stats);
            Parsed::stats(stats)
        },
    },
    Category {
        category: "emp",
        params: Some("SCItemEMPParams"),
        types: None,
        pick: |s, _, _| Parsed::stats(pick_numeric(s)),
    },
    Category {
        category: "selfDestruct",
        params: Some("SSCItemSelfDestructComponentParams"),
        types: None,
        pick: |s, _, _| Parsed::stats(pick_stats(s, &["damage", "minRadius", "radius", "time"])),
    },
    Category {
        category: "batteries",
        params: None,
        types: Some(&["Battery"]),
        pick: |_, record, _| Parsed::stats(resource_capacity(record)),
    },
    Category {
        // Gimbal and fixed mounts: no stats struct, but the gun size they take matters.
        category: "mounts",
        params: None,
        types: Some(&["Turret"]),
        pick: |_, record, _| {
            let (count, size) = ports_of_type(record, "WeaponGun");
            let mut stats = Map::new();
            stats.insert("gunCount".into(), Value::from(count));
            if let Some(size) = size {
                stats.insert("gunSize".into(), number(size));
            }
            Parsed::stats(stats)
        },
    },
    Category {
        // Last, so the one intake that also carries a fuel tank stays under `fuelTanks`.
        category: "fuelIntakes",
        params: Some("SCItemFuelIntakeParams"),
        types: None,
        pick: |s, _, _| Parsed::stats(pick_stats(s, FUEL_INTAKE_FIELDS)),
    },
];

/// `SCItemFuelIntakeParams` fields, published as recorded.
const FUEL_INTAKE_FIELDS: &[&str] = &["fuelPushRate", "minimumRate"];

/// Thruster fields beside the first three: `thrustCapacityNew` when non-zero (0 on all but
/// 72 LIVE thrusters), and `fuelBurnRatePer10KNewtonRN` in the unit the record uses
/// (`SStandardResourceUnit` as `fuelBurnRatePer10KNewtonRN`, `SMicroResourceUnit` as
/// `fuelBurnRatePer10KNewtonRNMicro`; the scale between the two is not stated).
fn thruster_extra_stats(s: &Map<String, Value>, stats: &mut Map<String, Value>) {
    if let Some(v) = num(s.get("thrustCapacityNew")).filter(|v| *v != 0.0) {
        stats.insert("thrustCapacityNew".into(), number(v));
    }
    let rn = s.get("fuelBurnRatePer10KNewtonRN");
    if let Some(v) = num(rn.and_then(|r| at(r, "standardResourceUnits"))) {
        stats.insert("fuelBurnRatePer10KNewtonRN".into(), number(v));
    } else if let Some(v) = num(rn.and_then(|r| at(r, "microResourceUnits"))) {
        stats.insert("fuelBurnRatePer10KNewtonRNMicro".into(), number(v));
    }
}

/// A tank's capacity, then its flow multipliers, then the intake fields when the item also
/// carries `SCItemFuelIntakeParams`.
fn fuel_tank_stats(s: &Map<String, Value>, record: &GameRecord) -> Map<String, Value> {
    let mut stats = resource_capacity(record);
    for (k, v) in pick_stats(
        s,
        &["hydrogenMaxFlowMultiplier", "quantumMaxFlowMultiplier"],
    ) {
        stats.insert(k, v);
    }
    for (k, v) in pick_stats(
        component_or_empty(record, "SCItemFuelIntakeParams"),
        FUEL_INTAKE_FIELDS,
    ) {
        stats.insert(k, v);
    }
    stats
}

/// Per-type `Threshold`, entry `DamageCap` and `DamageCapLimit` of a `DamageResistances`
/// table, non-zero entries only, as `{type: value}`.
fn resistance_entries(table: Option<&Value>, field: &str) -> Option<Value> {
    let obj = table?.as_object()?;
    let mut out = Map::new();
    for (key, entry) in obj {
        let Some(prefix) = key.strip_suffix("Resistance").filter(|p| !p.is_empty()) else {
            continue;
        };
        if let Some(v) = num(at(entry, field)).filter(|v| *v != 0.0) {
            out.insert(prefix.to_ascii_lowercase(), number(v));
        }
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

/// Durability fields beside [`durability_of`]'s, appended to its block: resistance
/// thresholds and caps and the pool `DamageCap` when non-zero, and the four health flags
/// only where they take their minority value (`PushDamageUpPartsHeirarchyWhenDead` false,
/// `DetachFromItemPortOnDeath` true, `IsRepairable` false, `IsSalvagable` false).
fn durability_extra(record: &GameRecord, durability: Option<Map<String, Value>>) -> Option<Map<String, Value>> {
    let Some(health) = component(record, "SHealthComponentParams") else {
        return durability;
    };
    let table = health.get("DamageResistances");
    let flag = |k: &str| health.get(k).and_then(Value::as_bool);
    let extra: Vec<(&str, Option<Value>)> = vec![
        ("thresholds", resistance_entries(table, "Threshold")),
        ("damageCaps", resistance_entries(table, "DamageCap")),
        ("damageCapLimits", resistance_entries(table, "DamageCapLimit")),
        (
            "damageCap",
            num(health.get("DamageCap"))
                .filter(|v| *v != 0.0)
                .map(number),
        ),
        (
            "pushDamageToParentWhenDead",
            (flag("PushDamageUpPartsHeirarchyWhenDead") == Some(false))
                .then_some(Value::Bool(false)),
        ),
        (
            "detachFromPortOnDeath",
            (flag("DetachFromItemPortOnDeath") == Some(true)).then_some(Value::Bool(true)),
        ),
        (
            "repairable",
            (flag("IsRepairable") == Some(false)).then_some(Value::Bool(false)),
        ),
        (
            "salvageable",
            (flag("IsSalvagable") == Some(false)).then_some(Value::Bool(false)),
        ),
    ];
    let mut out = durability.unwrap_or_default();
    for (k, v) in extra {
        if let Some(v) = v {
            out.insert(k.to_string(), v);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// [`distortion_of`] plus `powerOnlyAtMax` (`PowerChangeOnlyAtMaxDistortion`, as recorded).
fn distortion_extra(record: &GameRecord, distortion: Option<Map<String, Value>>) -> Option<Map<String, Value>> {
    let mut out = distortion?;
    if let Some(b) = component(record, "SDistortionParams")
        .and_then(|d| d.get("PowerChangeOnlyAtMaxDistortion"))
        .and_then(Value::as_bool)
    {
        out.insert("powerOnlyAtMax".into(), Value::Bool(b));
    }
    Some(out)
}

fn find_params<'a>(record: &'a GameRecord, ty: &str) -> Option<&'a Map<String, Value>> {
    components(record).find(|c| c.get("_Type_").and_then(Value::as_str) == Some(ty))
}

/// `parseComponent`: the first category whose params struct (and/or type) the item has.
pub fn parse_component(
    record: &GameRecord,
    localization: &Localization,
    containers: Option<&ContainerIndex<'_>>,
) -> Option<Component> {
    let identity = item_identity(record, localization);
    let empty = Map::new();

    for cat in CATEGORIES {
        let found = cat.params.and_then(|p| find_params(record, p));
        if cat.params.is_some() && found.is_none() {
            continue;
        }
        if let Some(types) = cat.types
            && !identity.ty.as_deref().is_some_and(|t| types.contains(&t))
        {
            continue;
        }
        // Swappable mounts live under weapon_mounts; a ship's own turrets share the Turret
        // type but are part of the hull, not a component anyone swaps.
        if cat.category == "mounts"
            && !record
                .record_path
                .to_lowercase()
                .contains("/weapon_mounts/")
        {
            continue;
        }

        let picked = (cat.pick)(found.unwrap_or(&empty), record, containers);
        let detail: Option<Map<String, Value>> = picked.detail.map(|d| {
            d.into_iter()
                .filter_map(|(k, v)| v.map(|v| (k.to_string(), v)))
                .collect()
        });
        let resources = resource_profile(record);
        let kind = if cat.category == "quantumEnforcement" {
            interdiction_kind(picked.stats.get("radiusMeters").and_then(Value::as_f64))
        } else {
            None
        };

        return Some(Component {
            name: identity.name,
            is_template: identity.is_template,
            loc: identity.loc,
            record_name: record.name.clone(),
            id: record.id.clone(),
            category: cat.category,
            ty: identity.ty,
            sub_type: identity.sub_type,
            size: identity.size,
            grade: identity.grade,
            manufacturer: identity.manufacturer,
            power: resources.power,
            em: resources.em,
            ir: resources.ir,
            health: health_of(record),
            mass: mass_of(record),
            distortion_max: distortion_max_of(record),
            durability: durability_extra(record, durability_of(record)),
            distortion: distortion_extra(record, distortion_of(record)),
            volume: volume_of(record),
            stats: picked.stats,
            detail: detail.filter(|d| !d.is_empty()),
            power_priority: power_priority(record),
            power_min: power_min(record),
            power_bands: power_bands(record),
            states: network_states(record),
            kind,
        });
    }
    None
}

/// Every component in the set, grouped by category in first-seen order, each group sorted
/// by size then name (as the domain outputs them).
pub fn parse_components(
    records: &RecordSet,
    localization: &Localization,
) -> Vec<(&'static str, Vec<Component>)> {
    let containers = index_containers(records);
    let required_fuel = jump_point_required_fuel(records);
    let mut by_category: Vec<(&'static str, Vec<Component>)> = Vec::new();
    for record in records.of_type("EntityClassDefinition") {
        let Some(mut c) = parse_component(record, localization, Some(&containers)) else {
            continue;
        };
        if c.category == "jumpDrives" {
            join_jump_drive(&mut c, record, records, required_fuel);
        }
        match by_category.iter_mut().find(|(k, _)| *k == c.category) {
            Some((_, list)) => list.push(c),
            None => by_category.push((c.category, vec![c])),
        }
    }
    for (_, list) in &mut by_category {
        list.sort_by(|a, b| {
            let d = a.size.unwrap_or(0.0) - b.size.unwrap_or(0.0);
            d.partial_cmp(&0.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| locale_compare(&a.name, &b.name))
        });
    }
    by_category
}

/// Adds `detail.signatureDetectionByType` to each radar: the `signatureDetection` entries
/// keyed by signature (`ir`, `em`, `cs`, `db`, `rs`, `id`; unnamed slots by index), from
/// `RadarSystemGlobalParams`. The array is kept as it is.
fn name_radar_signatures(
    by_category: &mut [(&'static str, Vec<Component>)],
    types: &[crate::domains::ordnance::SignatureType],
) {
    for (_, list) in by_category.iter_mut().filter(|(c, _)| *c == "radars") {
        for c in list.iter_mut() {
            let Some(detail) = c.detail.as_mut() else {
                continue;
            };
            let keyed = detail
                .get("signatureDetection")
                .and_then(Value::as_array)
                .and_then(|a| crate::domains::ordnance::keyed_by_signature(a, types));
            if let Some(k) = keyed {
                detail.insert("signatureDetectionByType".into(), Value::Object(k));
            }
        }
    }
}

impl Domain for Components {
    fn name(&self) -> &'static str {
        "game-ship-components"
    }
    fn schema_version(&self) -> u32 {
        1
    }

    fn description(&self) -> &'static str {
        "Ship shields, quantum drives, power plants, coolers, radars, thrusters, fuel tanks, armour, cargo grids and more, with their stats."
    }

    fn filters(&self) -> &'static [&'static str] {
        // The jump point entity carries `requiredFuel` for `jumpFuelEstimate`.
        &[
            "**/entities/scitem/ships/**",
            "**/inventorycontainers/**",
            crate::domains::ordnance::RADAR_GLOBAL_FILTER,
            "**/entities/jumppoints/**",
        ]
    }

    fn needs_localization(&self) -> bool {
        true
    }

    fn parse(&self, ctx: &ParseContext<'_>) -> Result<Map<String, Value>, DomainError> {
        let mut by_category = parse_components(ctx.records, ctx.localization);
        let types = crate::domains::ordnance::signature_types(ctx.records);
        name_radar_signatures(&mut by_category, &types);
        let mut body = Map::new();
        let has = |cat: &str, f: fn(&Component) -> bool| {
            by_category
                .iter()
                .any(|(k, l)| *k == cat && l.iter().any(f))
        };
        let mut assumptions = Vec::new();
        if has("quantumEnforcement", |c| c.kind.is_some()) {
            assumptions.push(Value::from(INTERDICTION_KIND_ASSUMPTIONS));
        }
        if has("jumpDrives", |c| c.stats.contains_key("jumpFuelEstimate")) {
            assumptions.push(Value::from(JUMP_FUEL_ASSUMPTIONS));
        }
        if !assumptions.is_empty() {
            body.insert("_assumptions".into(), Value::Array(assumptions));
        }
        let mut summary = Map::new();
        for (category, list) in &by_category {
            summary.insert((*category).to_string(), Value::from(list.len()));
            field(&mut body, category, list)?;
        }
        body.insert("summary".into(), Value::Object(summary));
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    // Cases from sc-gamedata src/domains/components.test.ts.
    use super::*;
    use crate::domain::NoFiles;
    use crate::localization::{is_placeholder_name, parse_global_ini};
    use crate::records::normalize_record;
    use serde_json::json;

    fn localization() -> Localization {
        parse_global_ini("item_NameShield=5SA 'Rhada'")
    }

    fn entity(short: &str, path: &str, components: Value) -> GameRecord {
        normalize_record(
            json!({"_RecordName_": format!("EntityClassDefinition.{short}"), "_RecordId_": format!("id-{short}"),
                "_RecordValue_": {"_Type_": "EntityClassDefinition", "Components": components}}),
            &format!("libs/foundry/records/entities/scitem/ships/{path}/{short}"),
        )
        .unwrap()
    }

    fn ship_item(short: &str, params_type: &str, stats: Value, name_key: &str) -> GameRecord {
        let mut p = stats;
        p["_Type_"] = json!(params_type);
        entity(
            short,
            "x",
            json!([{"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "Shield",
                "SubType": "UNDEFINED", "Size": 2, "Grade": 1, "Localization": {"Name": name_key}}}, p]),
        )
    }

    fn ship_item_of_type(short: &str, ty: &str, extra: Vec<Value>, path: &str) -> GameRecord {
        let mut list = vec![json!({"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": ty,
            "SubType": "UNDEFINED", "Size": 1, "Grade": 3,
            "Manufacturer": "file://./x/scitemmanufacturer.aegs.json",
            "Localization": {"Name": "@item_NameShield"}}})];
        list.extend(extra);
        entity(short, path, Value::Array(list))
    }


    #[test]
    fn placeholder_names() {
        for p in [None, Some(""), Some("@item_NameMissing"), Some("<= PLACEHOLDER =>"), Some("@LOC_PLACEHOLDER")] {
            assert!(is_placeholder_name(p), "{p:?}");
        }
        assert!(!is_placeholder_name(Some("5SA 'Rhada'")));
    }

    #[test]
    fn categorises_by_params_struct_and_reads_the_stats() {
        let r = ship_item(
            "SHLD_Test",
            "SCItemShieldGeneratorParams",
            json!({"MaxShieldHealth": 7200, "MaxShieldRegen": 1584, "DownedRegenDelay": 9.17, "Irrelevant": "ignored"}),
            "@item_NameShield",
        );
        let c = parse_component(&r, &localization(), None).unwrap();
        assert_eq!(c.category, "shields");
        assert_eq!(c.name, "5SA 'Rhada'");
        assert_eq!((c.size, c.grade), (Some(2.0), Some(1.0)));
        assert_eq!(c.sub_type, None);
        assert_eq!(
            Value::Object(c.stats),
            json!({"MaxShieldHealth": 7200.0, "MaxShieldRegen": 1584.0, "DownedRegenDelay": 9.17})
        );
    }

    #[test]
    fn falls_back_to_the_record_code_and_flags_templates() {
        let r = ship_item(
            "QDRV_S01_Template",
            "SCItemQuantumDriveParams",
            json!({"jumpRange": 1}),
            "@LOC_PLACEHOLDER",
        );
        let c = parse_component(&r, &localization(), None).unwrap();
        assert_eq!(c.name, "QDRV_S01_Template");
        assert_eq!(c.is_template, Some(true));
    }

    #[test]
    fn ignores_unknown_categories_and_non_numeric_stats() {
        let seat = ship_item(
            "MISC_BlastShield_SeatAccess",
            "SCItemSeatAccessParams",
            json!({}),
            "@item_NameShield",
        );
        assert!(parse_component(&seat, &localization(), None).is_none());
        let r = ship_item(
            "X",
            "SCItemShieldGeneratorParams",
            json!({"MaxShieldHealth": null}),
            "@item_NameShield",
        );
        assert!(parse_component(&r, &localization(), None).unwrap().stats.is_empty());
    }

    #[test]
    fn groups_components_by_category_and_counts_them() {
        let set = RecordSet::new(vec![
            ship_item("A", "SCItemShieldGeneratorParams", json!({"MaxShieldHealth": 100}), "@item_NameShield"),
            ship_item("B", "SCItemShieldGeneratorParams", json!({"MaxShieldHealth": 200}), "@item_NameShield"),
            ship_item("C", "SCItemQuantumDriveParams", json!({"jumpRange": 5}), "@item_NameShield"),
        ]);
        let loc = localization();
        let body = DOMAIN.parse(&ParseContext::new(&set, &loc, &NoFiles)).unwrap();
        assert_eq!(body["summary"], json!({"shields": 2, "quantumDrives": 1}));
        let keys: Vec<_> = body.keys().cloned().collect();
        assert_eq!(keys, vec!["shields", "quantumDrives", "summary"]);
    }

    fn online(deltas: Value) -> Value {
        json!({"_Type_": "ItemResourceComponentParams", "states": [{"name": "Online", "deltas": deltas,
            "signatureParams": {"EMSignature": {"nominalSignature": 7920}}}]})
    }

    #[test]
    fn reads_a_power_plants_output_off_the_resource_network() {
        let plant = ship_item_of_type(
            "POWR_Test",
            "PowerPlant",
            vec![
                online(json!([{"generation": {"resource": "Power", "resourceAmountPerSecond": {"units": 16}}}])),
                json!({"_Type_": "SHealthComponentParams", "Health": 270}),
                json!({"_Type_": "SEntityPhysicsControllerParams", "PhysType": {"Mass": 250}}),
                json!({"_Type_": "SDistortionParams", "Maximum": 4100}),
            ],
            "x",
        );
        let c = parse_component(&plant, &localization(), None).unwrap();
        assert_eq!(c.category, "powerPlants");
        assert_eq!(c.manufacturer.as_deref(), Some("AEGS"));
        assert_eq!((c.em, c.health, c.mass, c.distortion_max), (Some(7920.0), Some(270.0), Some(250.0), Some(4100.0)));
        assert_eq!(c.durability.unwrap()["health"], 270.0);
        assert_eq!(Value::Object(c.stats), json!({"powerOutput": 16.0}));
    }

    #[test]
    fn carries_power_priority_bands_min_and_states() {
        let cooler = ship_item_of_type(
            "COOL_Test",
            "Cooler",
            vec![json!({"_Type_": "ItemResourceComponentParams", "defaultPriority": 30, "states": [
                {"name": "Online", "deltas": [{"_Type_": "ItemResourceDeltaConversion",
                    "minimumConsumptionFraction": 0.5,
                    "consumption": {"resource": "Power", "resourceAmountPerSecond": {"units": 2}},
                    "generation": {"resource": "Coolant", "resourceAmountPerSecond": {"standardResourceUnits": 20}}}],
                 "powerRanges": {"low": {"start": 1, "modifier": 0.7, "registerRange": true}}}]})],
            "x",
        );
        let c = parse_component(&cooler, &localization(), None).unwrap();
        let v = serde_json::to_value(&c).unwrap();
        assert_eq!(v["power"], json!(2.0));
        assert_eq!(v["powerPriority"], json!(30.0));
        assert_eq!(v["powerMin"], json!(0.5));
        assert_eq!(v["powerBands"], json!([{"band": "low", "start": 1.0, "modifier": 0.7, "registered": true}]));
        assert_eq!(
            v["states"],
            json!([{"name": "Online",
                "consumption": [{"resource": "Power", "amount": 2.0, "unit": "segment", "delta": "conversion", "minFraction": 0.5}],
                "generation": [{"resource": "Coolant", "amount": 20.0, "unit": "standard", "delta": "conversion"}]}])
        );
        // The existing stat keeps its value.
        assert_eq!(v["stats"], json!({"coolantOutput": 20.0}));
    }

    #[test]
    fn countermeasure_launcher_sorts_before_its_weapon_struct() {
        let launcher = ship_item_of_type(
            "CML_Test",
            "WeaponDefensive",
            vec![
                json!({"_Type_": "SCItemWeaponComponentParams", "fireActions": []}),
                json!({"_Type_": "SAmmoContainerComponentParams", "maxAmmoCount": 48,
                    "ammoParamsRecord": "file://./x/ammoparams.behr_flare.json"}),
            ],
            "x",
        );
        let c = parse_component(&launcher, &localization(), None).unwrap();
        assert_eq!(c.category, "countermeasures");
        assert_eq!(Value::Object(c.stats), json!({"maxAmmoCount": 48.0}));
        assert_eq!(c.detail.map(Value::Object), Some(json!({"ammo": "behr_flare"})));
    }

    #[test]
    fn shield_resistance_table_is_detail() {
        let shield = ship_item(
            "SHLD_Test",
            "SCItemShieldGeneratorParams",
            json!({"MaxShieldHealth": 3168, "ShieldResistance": [{"Min": 0, "Max": 0.25}],
                "ShieldAbsorption": [{"Min": 0, "Max": 0.45}, {"Min": 1, "Max": 1}]}),
            "@item_NameShield",
        );
        let c = parse_component(&shield, &localization(), None).unwrap();
        assert_eq!(
            c.detail.map(Value::Object),
            Some(json!({"resistance": {"physical": {"min": 0.0, "max": 0.25}},
                "absorption": {"physical": {"min": 0.0, "max": 0.45}, "energy": {"min": 1.0, "max": 1.0}}}))
        );
    }

    #[test]
    fn drops_the_unbounded_jump_range_sentinel() {
        let drive = ship_item(
            "QDRV_Test",
            "SCItemQuantumDriveParams",
            json!({"jumpRange": 3.402823e38, "params": {"driveSpeed": 161410900, "spoolUpTime": 4.4}}),
            "@item_NameShield",
        );
        let c = parse_component(&drive, &localization(), None).unwrap();
        assert_eq!(Value::Object(c.stats), json!({"driveSpeed": 161410900.0, "spoolUpTime": 4.4}));
    }

    #[test]
    fn reads_spline_jump_params_after_spline_drive_speed() {
        let drive = ship_item(
            "QDRV_Test",
            "SCItemQuantumDriveParams",
            json!({"params": {"driveSpeed": 2.0e8},
                "splineJumpParams": {"driveSpeed": 400000, "cooldownTime": 22.14,
                    "stageOneAccelRate": 250, "stageTwoAccelRate": 50000, "engageSpeed": 1500,
                    "VFXPinchEffectTime": 2.5, "spoolUpTime": 6, "calibrationDelayInSeconds": 1.5}}),
            "@item_NameShield",
        );
        let c = parse_component(&drive, &localization(), None).unwrap();
        assert_eq!(
            Value::Object(c.stats).to_string(),
            json!({"driveSpeed": 2.0e8, "splineDriveSpeed": 400000.0, "splineCooldownTime": 22.14,
                "splineStageOneAccelRate": 250.0, "splineStageTwoAccelRate": 50000.0,
                "splineEngageSpeed": 1500.0, "splineSpoolUpTime": 6.0,
                "splineCalibrationDelayInSeconds": 1.5})
            .to_string()
        );
    }

    #[test]
    fn reads_the_drives_interdiction_effect_and_calibration_aim_after_the_spline_copy() {
        let drive = ship_item(
            "QDRV_Test",
            "SCItemQuantumDriveParams",
            json!({"params": {"driveSpeed": 161410900, "interdictionEffectTime": 2.5,
                    "calibrationProcessAngleLimit": 5.0, "calibrationWarningAngleLimit": 8.0,
                    "calibrationDelayInSeconds": 1.5},
                "splineJumpParams": {"interdictionEffectTime": 5.0}}),
            "@item_NameShield",
        );
        let c = parse_component(&drive, &localization(), None).unwrap();
        assert_eq!(
            Value::Object(c.stats).to_string(),
            json!({"driveSpeed": 161410900.0, "splineInterdictionEffectTime": 5.0,
                "interdictionEffectTime": 2.5, "calibrationProcessAngleLimit": 5.0,
                "calibrationWarningAngleLimit": 8.0, "calibrationDelayInSeconds": 1.5})
            .to_string()
        );
        assert_eq!(c.kind, None, "kind is for interdiction devices only");
    }

    fn interdiction_device(radius: f64) -> GameRecord {
        // Trimmed from qed_wetk_s03_reynie.json (LIVE 4.10.201.48085).
        ship_item(
            "QED_Test",
            "SCItemQuantumInterdictionGeneratorParams",
            json!({"jammerSettings": {"jammerRange": 12000.0, "maxPowerDraw": 200.0, "greenZoneCheckRange": 4000.0},
                "quantumInterdictionPulseSettings": {"chargeTimeSecs": 90.0, "dischargeTimeSecs": 30.0,
                    "cooldownTimeSecs": 1.0, "radiusMeters": radius, "decreaseChargeRateTimeSeconds": 1.5,
                    "increaseChargeRateTimeSeconds": 3.5, "activationPhaseDuration_seconds": 3.0,
                    "disperseChargeTimeSeconds": 5.0, "maxPowerDraw": 1100.0,
                    "stopChargingPowerDrawFraction": 0.2, "maxChargeRatePowerDrawFraction": 0.85,
                    "activePowerDrawFraction": 0.95, "tetheringPowerDrawFraction": 0.8,
                    "greenZoneCheckRange": 30000.0},
                "basePowerDrawFraction": 0.18, "pulsePowerFraction": 0.82, "jammerPowerFraction": 0.18}),
            "@item_NameShield",
        )
    }

    #[test]
    fn interdiction_device_keeps_the_jammer_max_power_draw_and_adds_the_pulse_fields() {
        let c = parse_component(&interdiction_device(20000.0), &localization(), None).unwrap();
        assert_eq!(c.category, "quantumEnforcement");
        assert_eq!(
            Value::Object(c.stats).to_string(),
            json!({"jammerRange": 12000.0, "maxPowerDraw": 200.0, "chargeTimeSecs": 90.0,
                "dischargeTimeSecs": 30.0, "cooldownTimeSecs": 1.0, "radiusMeters": 20000.0,
                "activationPhaseDuration_seconds": 3.0, "disperseChargeTimeSeconds": 5.0,
                "increaseChargeRateTimeSeconds": 3.5, "decreaseChargeRateTimeSeconds": 1.5,
                "pulseGreenZoneCheckRange": 30000.0, "stopChargingPowerDrawFraction": 0.2,
                "maxChargeRatePowerDrawFraction": 0.85, "activePowerDrawFraction": 0.95,
                "tetheringPowerDrawFraction": 0.8, "pulseMaxPowerDraw": 1100.0,
                "jammerMaxPowerDraw": 200.0, "jammerGreenZoneCheckRange": 4000.0,
                "basePowerDrawFraction": 0.18, "pulsePowerFraction": 0.82, "jammerPowerFraction": 0.18})
            .to_string()
        );
        assert_eq!(c.kind, Some("snare"));
    }

    #[test]
    fn interdiction_kind_is_snare_above_100_m() {
        assert_eq!(interdiction_kind(Some(20000.0)), Some("snare"));
        assert_eq!(interdiction_kind(Some(100.0)), Some("dampener"));
        assert_eq!(interdiction_kind(Some(10.0)), Some("dampener"));
        assert_eq!(interdiction_kind(Some(1.0)), Some("dampener"));
        assert_eq!(interdiction_kind(None), None);
        let c = parse_component(&interdiction_device(1.0), &localization(), None).unwrap();
        let json = serde_json::to_value(&c).unwrap();
        assert_eq!(json["kind"], "dampener");
        let shield = ship_item("S", "SCItemShieldGeneratorParams", json!({}), "@item_NameShield");
        let json = serde_json::to_value(parse_component(&shield, &localization(), None).unwrap()).unwrap();
        assert!(json.get("kind").is_none());
    }

    fn record(ty: &str, path: &str, value: Value) -> GameRecord {
        let mut v = value;
        v["_Type_"] = json!(ty);
        let short = path.rsplit('/').next().unwrap();
        normalize_record(
            json!({"_RecordName_": format!("{ty}.{short}"), "_RecordId_": format!("id-{short}"), "_RecordValue_": v}),
            &format!("libs/foundry/records/{path}"),
        )
        .unwrap()
    }

    fn jump_drive_set(tuning_accel_y: f64) -> RecordSet {
        let drive = ship_item(
            "JDRV_Test",
            "SCItemJumpDriveParams",
            json!({"alignmentRate": 0.33, "fuelUsageEfficiencyMultiplier": 1.5,
                "flightTuning": "file://./../../libs/foundry/records/entities/scitem/ships/jumpdrive/jumpdriveflighttuning/jumpdriveflighttuning_s01.json"}),
            "@item_NameShield",
        );
        let v3 = |x: f64, y: f64, z: f64| json!({"_Type_": "Vec3", "x": x, "y": y, "z": z});
        // Trimmed from jumpdriveflighttuning_s01.json (LIVE 4.10.201.48085).
        let tuning = record(
            "JumpDriveFlightParams",
            "entities/scitem/ships/jumpdrive/jumpdriveflighttuning/jumpdriveflighttuning_s01",
            json!({"respoolTime": 3.0, "exitRecoverySpeed": 200.0,
                "rotation": {"maxAngularVelocity": v3(60.0, 180.0, 60.0), "angularAccelerationDecay": 2.0},
                "linear": {"linearAccelerationPositive": v3(500.0, tuning_accel_y, 500.0),
                    "linearAccelerationNegative": v3(500.0, 500.0, 500.0), "maxSpeed": 1300.0,
                    "linearAccelDecay": 2.0}}),
        );
        let jump_point = record(
            "EntityClassDefinition",
            "entities/jumppoints/jumppoint_permanent",
            json!({"Components": [{"_Type_": "SJumpPointParams", "linkingRange": 80000.0, "requiredFuel": 240000.0}]}),
        );
        RecordSet::new(vec![drive, tuning, jump_point])
    }

    #[test]
    fn jump_drive_joins_its_flight_tuning_and_estimates_fuel() {
        let set = jump_drive_set(500.0);
        let loc = localization();
        let body = DOMAIN.parse(&ParseContext::new(&set, &loc, &NoFiles)).unwrap();
        let d = &body["jumpDrives"][0];
        assert_eq!(
            d["stats"].to_string(),
            json!({"alignmentRate": 0.33, "fuelUsageEfficiencyMultiplier": 1.5,
                "tunnelMaxSpeed": 1300.0,
                "tunnelLinearAccelerationPositiveX": 500.0,
                "tunnelLinearAccelerationPositiveY": 500.0,
                "tunnelLinearAccelerationPositiveZ": 500.0,
                "tunnelLinearAccelerationNegativeX": 500.0,
                "tunnelLinearAccelerationNegativeY": 500.0,
                "tunnelLinearAccelerationNegativeZ": 500.0,
                "tunnelLinearAccelDecay": 2.0, "tunnelMaxAngularVelocityX": 60.0,
                "tunnelMaxAngularVelocityY": 180.0, "tunnelMaxAngularVelocityZ": 60.0,
                "tunnelAngularAccelerationDecay": 2.0, "tunnelRespoolTime": 3.0,
                "tunnelExitRecoverySpeed": 200.0, "jumpFuelEstimate": 360000.0})
            .to_string()
        );
        assert_eq!(d["detail"], json!({"flightTuning": "jumpdriveflighttuning_s01"}));
        assert_eq!(body["_assumptions"], json!([JUMP_FUEL_ASSUMPTIONS]));
        assert_eq!(body["summary"], json!({"jumpDrives": 1}), "the jump point is no component");
    }

    #[test]
    fn unequal_tunnel_acceleration_keeps_the_same_keys() {
        let set = jump_drive_set(450.0);
        let (_, list) = parse_components(&set, &localization()).remove(0);
        let s = &list[0].stats;
        assert!(!s.contains_key("tunnelLinearAcceleration"));
        assert_eq!(s["tunnelLinearAccelerationPositiveX"], json!(500.0));
        assert_eq!(s["tunnelLinearAccelerationPositiveY"], json!(450.0));
        assert_eq!(s["tunnelLinearAccelerationNegativeZ"], json!(500.0));
    }

    #[test]
    fn interdiction_kind_rule_goes_in_the_assumptions() {
        let set = RecordSet::new(vec![interdiction_device(1.0)]);
        let loc = localization();
        let body = DOMAIN.parse(&ParseContext::new(&set, &loc, &NoFiles)).unwrap();
        assert_eq!(body["_assumptions"], json!([INTERDICTION_KIND_ASSUMPTIONS]));
        let set = RecordSet::new(vec![ship_item("A", "SCItemShieldGeneratorParams", json!({}), "@item_NameShield")]);
        let body = DOMAIN.parse(&ParseContext::new(&set, &loc, &NoFiles)).unwrap();
        assert!(!body.contains_key("_assumptions"));
    }

    #[test]
    fn cargo_grid_capacity_through_its_inventory_container() {
        let grid = ship_item_of_type(
            "DRAK_Cutlass_CargoGrid_Main",
            "CargoGrid",
            vec![json!({"_Type_": "SCItemInventoryContainerComponentParams",
                "containerParams": "file://./x/inventorycontainers/ships/drak_cutlass_cargogrid_main.json"})],
            "x",
        );
        let container = normalize_record(
            json!({"_RecordName_": "InventoryContainer.drak_cutlass_cargogrid_main", "_RecordId_": "c",
                "_RecordValue_": {"_Type_": "InventoryContainer",
                    "interiorDimensions": {"_Type_": "Vec3", "x": 5, "y": 6.25, "z": 2.5}}}),
            "libs/foundry/records/inventorycontainers/ships/drak_cutlass_cargogrid_main",
        )
        .unwrap();
        let mut index = ContainerIndex::new();
        index.insert("drak_cutlass_cargogrid_main".into(), &container);
        let c = parse_component(&grid, &localization(), Some(&index)).unwrap();
        assert_eq!(Value::Object(c.stats), json!({"scu": 40.0}));
        assert_eq!(c.detail.unwrap()["container"], "drak_cutlass_cargogrid_main");
    }

    #[test]
    fn counts_gun_slots_on_a_swappable_mount_and_ignores_a_ships_turret() {
        let ports = json!({"_Type_": "SItemPortContainerComponentParams",
            "Ports": [{"Name": "hardpoint_class_2", "MaxSize": 3, "Types": [{"Type": "WeaponGun"}]}]});
        let mount = ship_item_of_type("Mount_Gimbal_S3", "Turret", vec![ports.clone()], "weapon_mounts/gimbal");
        let c = parse_component(&mount, &localization(), None).unwrap();
        assert_eq!(c.category, "mounts");
        assert_eq!(Value::Object(c.stats), json!({"gunCount": 1, "gunSize": 3.0}));
        let turret = ship_item_of_type(
            "DRAK_Cutlass_Turret",
            "Turret",
            vec![ports, json!({"_Type_": "SCItemTurretParams"})],
            "turret",
        );
        assert!(parse_component(&turret, &localization(), None).is_none());
    }

    #[test]
    fn radar_signature_detection_gets_a_twin_keyed_by_signature() {
        let detection: Vec<Value> = (0..8)
            .map(|i| json!({"sensitivity": f64::from(i) / 10.0, "piercing": 0.25,
                "permitPassiveDetection": i < 2, "permitActiveDetection": true}))
            .collect();
        let radar = ship_item(
            "RADR_Test",
            "SCItemRadarComponentParams",
            json!({"signatureDetection": detection}),
            "@item_NameShield",
        );
        let names = ["ir", "em", "cs", "db", "rs", "id"]
            .iter()
            .map(|k| format!("@hud_scanning_info_{k}_signature"))
            .chain(["@LOC_EMPTY".to_string(), "@LOC_EMPTY".to_string()])
            .map(|n| json!({"displayName": n}))
            .collect::<Vec<_>>();
        let global = normalize_record(
            json!({"_RecordName_": "RadarSystemGlobalParams.RadarSystemGlobalParams", "_RecordId_": "g",
                "_RecordValue_": {"_Type_": "RadarSystemGlobalParams",
                    "signatureSystemParams": {"signatureTypeParams": names}}}),
            "libs/foundry/records/radarsystem/radarsystemglobalparams",
        )
        .unwrap();
        let loc = localization();
        let with = RecordSet::new(vec![radar.clone(), global]);
        let body = DOMAIN.parse(&ParseContext::new(&with, &loc, &NoFiles)).unwrap();
        let detail = &body["radars"][0]["detail"];
        assert_eq!(detail["signatureDetection"].as_array().unwrap().len(), 8);
        assert_eq!(
            detail["signatureDetectionByType"]["em"],
            json!({"sensitivity": 0.1, "piercing": 0.25, "passive": true, "active": true})
        );
        assert_eq!(detail["signatureDetectionByType"]["rs"], detail["signatureDetection"][4]);
        assert_eq!(detail["signatureDetectionByType"]["7"], detail["signatureDetection"][7]);
        let keys: Vec<&String> = detail["signatureDetectionByType"].as_object().unwrap().keys().collect();
        assert_eq!(keys, ["ir", "em", "cs", "db", "rs", "id", "6", "7"]);
        // Without the global record the array stays alone.
        let without = RecordSet::new(vec![radar]);
        let body = DOMAIN.parse(&ParseContext::new(&without, &loc, &NoFiles)).unwrap();
        assert!(body["radars"][0]["detail"].get("signatureDetectionByType").is_none());
    }

    #[test]
    fn shield_stun_mapping_and_reserve_initial_ratio() {
        let shield = ship_item(
            "SHLD_Test",
            "SCItemShieldGeneratorParams",
            json!({"MaxShieldHealth": 3168, "ReservePoolInitialHealthRatio": 1.0,
                "stunParams": {"minAlphaDamageRatio": 0.005, "maxAlphaDamageRatio": 0.15,
                    "minStunTime": 0, "maxStunTime": 12}}),
            "@item_NameShield",
        );
        let c = parse_component(&shield, &localization(), None).unwrap();
        assert_eq!(
            Value::Object(c.stats).to_string(),
            json!({"MaxShieldHealth": 3168.0, "maxStunTime": 12.0, "minStunTime": 0.0,
                "minAlphaDamageRatio": 0.005, "maxAlphaDamageRatio": 0.15,
                "ReservePoolInitialHealthRatio": 1.0})
            .to_string()
        );
    }

    #[test]
    fn thruster_new_thrust_rn_burn_and_vtol() {
        let thruster = |extra: Value| {
            let mut p = json!({"thrustCapacity": 2324002, "fuelBurnRatePer10KNewton": 0.125,
                "thrusterType": "Main"});
            if let (Some(o), Value::Object(e)) = (p.as_object_mut(), extra) {
                o.extend(e);
            }
            ship_item("THR_Test", "SCItemThrusterParams", p, "@item_NameShield")
        };
        let c = parse_component(
            &thruster(json!({"thrustCapacityNew": 2123176, "onlyActiveInVTOL": true,
                "fuelBurnRatePer10KNewtonRN": {"_Type_": "SStandardResourceUnit", "standardResourceUnits": 2.37e-7}})),
            &localization(),
            None,
        )
        .unwrap();
        assert_eq!(c.stat("thrustCapacityNew"), Some(2123176.0));
        assert_eq!(c.stat("fuelBurnRatePer10KNewtonRN"), Some(2.37e-7));
        assert_eq!(
            c.detail.map(Value::Object),
            Some(json!({"thrusterType": "Main", "onlyActiveInVTOL": true}))
        );
        let c = parse_component(
            &thruster(json!({"thrustCapacityNew": 0, "onlyActiveInVTOL": false,
                "fuelBurnRatePer10KNewtonRN": {"_Type_": "SMicroResourceUnit", "microResourceUnits": 7}})),
            &localization(),
            None,
        )
        .unwrap();
        assert_eq!(c.stat("thrustCapacityNew"), None, "zero is not set");
        assert_eq!(c.stat("fuelBurnRatePer10KNewtonRNMicro"), Some(7.0));
        assert_eq!(c.stat("fuelBurnRatePer10KNewtonRN"), None);
        assert_eq!(c.detail.map(Value::Object), Some(json!({"thrusterType": "Main"})));
    }

    #[test]
    fn fuel_flow_multipliers_and_intakes() {
        let capacity = json!({"_Type_": "ResourceContainer", "capacity": {"standardCargoUnits": 4.8}});
        let pod = ship_item_of_type(
            "FUEL_Pod",
            "ExternalFuelTank",
            vec![
                json!({"_Type_": "SCItemFuelTankParams", "hydrogenMaxFlowMultiplier": 2.15, "quantumMaxFlowMultiplier": 1.0}),
                capacity.clone(),
            ],
            "fueltanks",
        );
        let c = parse_component(&pod, &localization(), None).unwrap();
        assert_eq!(c.category, "fuelTanks");
        assert_eq!(
            Value::Object(c.stats).to_string(),
            json!({"standardCargoUnits": 4.8, "hydrogenMaxFlowMultiplier": 2.15, "quantumMaxFlowMultiplier": 1.0}).to_string()
        );
        let intake = ship_item_of_type(
            "INTK_Test",
            "FuelIntake",
            vec![json!({"_Type_": "SCItemFuelIntakeParams", "fuelPushRate": 11.0, "minimumRate": 0.2})],
            "fuel_intakes",
        );
        let c = parse_component(&intake, &localization(), None).unwrap();
        assert_eq!(c.category, "fuelIntakes");
        assert_eq!(Value::Object(c.stats), json!({"fuelPushRate": 11.0, "minimumRate": 0.2}));
        // An intake that is also a tank stays a tank and carries the intake fields.
        let both = ship_item_of_type(
            "INTK_Tank",
            "FuelIntake",
            vec![
                json!({"_Type_": "SCItemFuelIntakeParams", "fuelPushRate": 0.5, "minimumRate": 0.2}),
                json!({"_Type_": "SCItemFuelTankParams", "hydrogenMaxFlowMultiplier": 1.0}),
                capacity,
            ],
            "fuel_intakes",
        );
        let c = parse_component(&both, &localization(), None).unwrap();
        assert_eq!(c.category, "fuelTanks");
        assert_eq!(c.stat("fuelPushRate"), Some(0.5));
        assert_eq!(c.stat("hydrogenMaxFlowMultiplier"), Some(1.0));
    }

    #[test]
    fn durability_thresholds_caps_and_minority_flags() {
        let health = |extra: Value| {
            let mut h = json!({"_Type_": "SHealthComponentParams", "Health": 500, "DamageCap": 0,
                "DamageResistances": {"IgnoreMeleeDamage": false,
                    "PhysicalResistance": {"Multiplier": 1, "Threshold": 1.0, "DamageCap": 0, "DamageCapLimit": 0},
                    "EnergyResistance": {"Multiplier": 1, "Threshold": 0, "DamageCap": 45, "DamageCapLimit": 0}},
                "PushDamageUpPartsHeirarchyWhenDead": true, "DetachFromItemPortOnDeath": false,
                "IsRepairable": true, "IsSalvagable": true});
            if let (Some(o), Value::Object(e)) = (h.as_object_mut(), extra) {
                o.extend(e);
            }
            ship_item_of_type("POWR_T", "PowerPlant", vec![h], "x")
        };
        let d = parse_component(&health(json!({})), &localization(), None)
            .unwrap()
            .durability
            .unwrap();
        assert_eq!(
            Value::Object(d).to_string(),
            json!({"health": 500.0, "thresholds": {"physical": 1.0}, "damageCaps": {"energy": 45.0}}).to_string()
        );
        let d = parse_component(
            &health(json!({"DamageCap": 500, "PushDamageUpPartsHeirarchyWhenDead": false,
                "DetachFromItemPortOnDeath": true, "IsRepairable": false, "IsSalvagable": false,
                "DamageResistances": {"PhysicalResistance": {"Multiplier": 0.9, "Threshold": 0}}})),
            &localization(),
            None,
        )
        .unwrap()
        .durability
        .unwrap();
        assert_eq!(
            Value::Object(d).to_string(),
            json!({"health": 500.0, "resistances": {"physical": 0.9}, "damageCap": 500.0,
                "pushDamageToParentWhenDead": false, "detachFromPortOnDeath": true,
                "repairable": false, "salvageable": false})
            .to_string()
        );
    }

    #[test]
    fn distortion_power_only_at_max() {
        let item = |flag: bool| {
            ship_item_of_type(
                "POWR_T",
                "PowerPlant",
                vec![json!({"_Type_": "SDistortionParams", "Maximum": 4100,
                    "PowerChangeOnlyAtMaxDistortion": flag})],
                "x",
            )
        };
        let d = parse_component(&item(true), &localization(), None).unwrap().distortion.unwrap();
        assert_eq!(Value::Object(d), json!({"max": 4100.0, "powerOnlyAtMax": true}));
        let d = parse_component(&item(false), &localization(), None).unwrap().distortion.unwrap();
        assert_eq!(d["powerOnlyAtMax"], json!(false));
        let bare = ship_item_of_type("POWR_U", "PowerPlant", vec![], "x");
        assert!(parse_component(&bare, &localization(), None).unwrap().distortion.is_none());
    }
}
