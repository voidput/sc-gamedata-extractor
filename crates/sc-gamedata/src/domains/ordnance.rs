//! Ordnance: guided missiles and torpedoes, bombs, mines, the racks and controllers that
//! launch them, and the countermeasures that decoy them (Rust only; MCsim's
//! `build_ordnance.py` read these fields raw before this dataset existed).
//!
//! Records are picked by component, not by file name (`docs/datacore/ordnance-sensors.md`,
//! "game-ordnance spec, field by field"):
//!
//! - `missiles[]`: ship items with `SCItemMissileParams` (ship missiles, torpedoes, ground
//!   missiles `gmisl_*`, the Venom rocket). Seeker and lock (`targetingParams`), fuse and
//!   lifetime, the three flight phases with their acceleration limits (`GCSParams`), the
//!   missile's own emission with its signature index named, and the hit explosion.
//! - `bombs[]` (`SCItemBombParams`) and `mines[]` (`SCItemSpaceMineParams`): the same fuse
//!   block and explosion; bombs add their drag fields.
//! - `countermeasureAmmo[]`: `AmmoParams` whose `projectileParams.typeParams` is a flare or
//!   chaff struct; `countermeasureLaunchers[]`: ship items of type `WeaponDefensive` with an
//!   ammo container, with their first fire action.
//! - `racks[]` (`SCItemMissileRackParams`, missile, ground and bomb racks) and
//!   `controllers[]` (`SCItemMissileControllerParams`, including the two Idris turrets).
//! - `ships[]`: per vehicle, the racks and controllers its default loadout names, joined by
//!   `entityClassName`, or by the file name of `entityClassReference` when the class name is
//!   empty (game-ships' `loadout_entries`; about half of the rack and controller entries
//!   use the reference). An entry with no nested loadout also counts what the named item's
//!   own default loadout names, one level deep (modules, remote turrets).
//! - `rules.signatureTypes`: the eight signature slots of `RadarSystemGlobalParams`, which
//!   name the index of every per-signature list.
//!
//! Templates (a placeholder name, or `_template` in the record name) are left out and
//! listed in `summary.skippedTemplates`.

use crate::domain::{Domain, DomainError, ParseContext, field};
use crate::domains::fire::{Explosion, Range, parse_explosion};
use crate::domains::ships::{is_vehicle_path, loadout_entries};
use crate::entity::{component, referenced_name};
use crate::helpers_items::item_common::{ItemIdentity, attach_def, item_identity};
use crate::helpers_items::locale_compare;
use crate::localization::Localization;
use crate::records::{GameRecord, RecordSet, at, num, str_};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};

pub static DOMAIN: Ordnance = Ordnance;

pub struct Ordnance;

/// Stated where a field rests on a reading the records do not spell out.
pub const ASSUMPTIONS: &[&str] = &[
    "Signature index order: rules.signatureTypes names the eight entries of RadarSystemGlobalParams.signatureSystemParams.signatureTypeParams; that the same order applies to emissionsParams (missiles[].emission.signature) and to radarObjectParams signatures (countermeasureAmmo[].radarSignatures) is inference from the records (docs/datacore/ordnance-sensors.md, Signatures).",
    "Signature keys: a displayName of the form @hud_scanning_info_<key>_signature gives <key> (ir, em, cs, db, rs, id); any other displayName (@LOC_EMPTY on indices 6 and 7) keeps the index as its key.",
    "Templates are left out: a row whose name is a placeholder or whose record name contains _template (summary.skippedTemplates lists them).",
];

/// `{x, y, z}` of a `Vec3`, when all three are numbers.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

fn vec3(value: Option<&Value>) -> Option<Vec3> {
    let v = value?;
    Some(Vec3 {
        x: num(v.get("x"))?,
        y: num(v.get("y"))?,
        z: num(v.get("z"))?,
    })
}

/// One of the eight signature slots.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SignatureType {
    pub index: usize,
    /// `ir`, `em`, `cs`, `db`, `rs`, `id`, or the index for an unnamed slot.
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

/// The key of a signature slot from its `displayName`.
pub fn signature_key(display_name: Option<&str>, index: usize) -> String {
    display_name
        .and_then(|d| d.strip_prefix("@hud_scanning_info_"))
        .and_then(|d| d.strip_suffix("_signature"))
        .filter(|k| !k.is_empty())
        .map_or_else(|| index.to_string(), str::to_string)
}

/// `RadarSystemGlobalParams.signatureSystemParams.signatureTypeParams`, in index order;
/// empty when the record is not in the set.
pub fn signature_types(records: &RecordSet) -> Vec<SignatureType> {
    let Some(global) = records.of_type("RadarSystemGlobalParams").next() else {
        return Vec::new();
    };
    at(&global.value, "signatureSystemParams.signatureTypeParams")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(index, t)| {
            let display_name = str_(t.get("displayName"));
            SignatureType {
                index,
                key: signature_key(display_name, index),
                display_name: display_name.map(str::to_string),
            }
        })
        .collect()
}

/// A per-signature list keyed by signature (`{ir: .., em: .., "6": ..}`); `None` without the
/// signature types.
pub fn keyed_by_signature(list: &[Value], types: &[SignatureType]) -> Option<Map<String, Value>> {
    if types.is_empty() {
        return None;
    }
    Some(
        list.iter()
            .enumerate()
            .map(|(i, v)| {
                let key = types
                    .get(i)
                    .map_or_else(|| i.to_string(), |t| t.key.clone());
                (key, v.clone())
            })
            .collect(),
    )
}

/// Identity of an item row: name and `AttachDef` fields, record name and GUID.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ident {
    #[serde(flatten)]
    pub identity: ItemIdentity,
    pub record_name: String,
    pub id: String,
}

fn ident(record: &GameRecord, localization: &Localization) -> Ident {
    Ident {
        identity: item_identity(record, localization),
        record_name: record.name.clone(),
        id: record.id.clone(),
    }
}

/// The fuse and lifetime block every missile, bomb and mine component shares.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fuse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_lifetime: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_lifetime: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arm_time: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignite_time: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collision_delay_time: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explosion_safety_distance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub projectile_proximity: Option<f64>,
}

fn fuse_of(p: &Map<String, Value>) -> Fuse {
    let n = |k: &str| num(p.get(k));
    Fuse {
        enable_lifetime: p.get("enableLifetime").and_then(Value::as_bool),
        max_lifetime: n("maxLifetime"),
        arm_time: n("armTime"),
        ignite_time: n("igniteTime"),
        collision_delay_time: n("collisionDelayTime"),
        explosion_safety_distance: n("explosionSafetyDistance"),
        projectile_proximity: n("projectileProximity"),
    }
}

/// The active entry of `emissionsParams`: the ordnance's own signature.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Emission {
    pub index: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rise_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decay_rate: Option<f64>,
}

fn emission_of(p: &Map<String, Value>, types: &[SignatureType]) -> Option<Emission> {
    let list = p.get("emissionsParams")?.as_array()?;
    let (index, e) = list
        .iter()
        .enumerate()
        .find(|(_, e)| e.get("active").and_then(Value::as_bool) == Some(true))?;
    Some(Emission {
        index,
        signature: types.get(index).map(|t| t.key.clone()),
        min: num(e.get("minValue")),
        max: num(e.get("maxValue")),
        rise_rate: num(e.get("riseRate")),
        decay_rate: num(e.get("decayRate")),
    })
}

/// `clusterParams` (`SOrdnanceClusterParams`), when set.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cluster {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_detach_time: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impact_detach_time: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detach_delay: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detach_speed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detach_angle_increment: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detach_angle_relative_to_gravity: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detach_angle_initial: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detach_angle_reset_count: Option<f64>,
}

fn cluster_of(p: &Map<String, Value>) -> Option<Cluster> {
    let c = p.get("clusterParams")?.as_object()?;
    let n = |k: &str| num(c.get(k));
    Some(Cluster {
        launch_detach_time: n("launchDetachTime"),
        impact_detach_time: n("impactDetachTime"),
        detach_delay: n("detachDelay"),
        detach_speed: n("detachSpeed"),
        detach_angle_increment: n("detachAngleIncrement"),
        detach_angle_relative_to_gravity: c
            .get("detachAngleRelativeToGravity")
            .and_then(Value::as_bool),
        detach_angle_initial: n("detachAngleInitial"),
        detach_angle_reset_count: n("detachAngleResetCount"),
    })
}

/// `STargetingParams`: seeker and lock, under the record's names.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Targeting {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_signal_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_signal_min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_signal_amplifier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_time: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locking_angle: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_ratio_for_lock: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_increase_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_decrease_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_range_min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_range_max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_resolution_radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_resolution_falloff_power: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal_resilience_min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal_resilience_max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_dumb_firing: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_times_can_miss: Option<f64>,
}

fn targeting_of(t: Option<&Value>) -> Targeting {
    let n = |k: &str| num(t.and_then(|t| t.get(k)));
    Targeting {
        tracking_signal_type: str_(t.and_then(|t| t.get("trackingSignalType"))).map(str::to_string),
        tracking_signal_min: n("trackingSignalMin"),
        lock_signal_amplifier: n("lockSignalAmplifier"),
        lock_time: n("lockTime"),
        locking_angle: n("lockingAngle"),
        min_ratio_for_lock: n("minRatioForLock"),
        lock_increase_rate: n("lockIncreaseRate"),
        lock_decrease_rate: n("lockDecreaseRate"),
        lock_range_min: n("lockRangeMin"),
        lock_range_max: n("lockRangeMax"),
        lock_resolution_radius: n("lockResolutionRadius"),
        lock_resolution_falloff_power: n("lockResolutionFalloffPower"),
        signal_resilience_min: n("signalResilienceMin"),
        signal_resilience_max: n("signalResilienceMax"),
        allow_dumb_firing: t.and_then(|t| t.get("allowDumbFiring")).and_then(Value::as_bool),
        max_times_can_miss: n("maxTimesCanMiss"),
    }
}

/// One `SGuidanceAndControlPhaseParams`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Phase {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angular_speed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_linear_acceleration_positive: Option<Vec3>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_linear_acceleration_negative: Option<Vec3>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_rotation_accel: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid_aggression: Option<f64>,
}

fn phase_of(p: Option<&Value>) -> Option<Phase> {
    let p = p?.as_object()?;
    Some(Phase {
        angular_speed: num(p.get("angularSpeed")),
        max_linear_acceleration_positive: vec3(p.get("maxLinearAccelerationPositive")),
        max_linear_acceleration_negative: vec3(p.get("maxLinearAccelerationNegative")),
        max_rotation_accel: num(p.get("maxRotationAccel")),
        pid_aggression: num(p.get("pidAggression")),
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Phases {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boost: Option<Phase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intercept: Option<Phase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminal: Option<Phase>,
}

/// `pidProportionalTerm`, `pidIntegralTerm`, `pidDerivativeTerm`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pid {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proportional: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integral: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub derivative: Option<f64>,
}

/// `SGuidanceAndControlParams` (`GCSParams`).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Guidance {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_dumb_missile: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dumbfire_rotation_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linear_speed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boost_phase_duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminal_phase_engagement_time: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminal_phase_engagement_angle: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuel_tank_size: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<Pid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phases: Option<Phases>,
}

fn guidance_of(g: Option<&Value>) -> Guidance {
    let Some(g) = g.and_then(Value::as_object) else {
        return Guidance::default();
    };
    let n = |k: &str| num(g.get(k));
    let pid = Pid {
        proportional: n("pidProportionalTerm"),
        integral: n("pidIntegralTerm"),
        derivative: n("pidDerivativeTerm"),
    };
    let phases = Phases {
        boost: phase_of(g.get("boostPhase")),
        intercept: phase_of(g.get("interceptPhase")),
        terminal: phase_of(g.get("terminalPhase")),
    };
    Guidance {
        is_dumb_missile: g.get("isDumbMissile").and_then(Value::as_bool),
        dumbfire_rotation_scale: n("dumbfireRotationScale"),
        linear_speed: n("linearSpeed"),
        boost_phase_duration: n("boostPhaseDuration"),
        terminal_phase_engagement_time: n("terminalPhaseEngagementTime"),
        terminal_phase_engagement_angle: n("terminalPhaseEngagementAngle"),
        fuel_tank_size: n("fuelTankSize"),
        pid: (pid.proportional.is_some() || pid.integral.is_some() || pid.derivative.is_some())
            .then_some(pid),
        phases: (phases.boost.is_some() || phases.intercept.is_some() || phases.terminal.is_some())
            .then_some(phases),
    }
}

fn health(record: &GameRecord) -> Option<f64> {
    num(component(record, "SHealthComponentParams").and_then(|h| h.get("Health")))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Missile {
    #[serde(flatten)]
    pub ident: Ident,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<f64>,
    /// `AttachDef.inventoryOccupancyVolume`: the item's storage volume, micro-SCU.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume_micro_scu: Option<f64>,
    #[serde(flatten)]
    pub fuse: Fuse,
    #[serde(flatten)]
    pub targeting: Targeting,
    #[serde(flatten)]
    pub guidance: Guidance,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emission: Option<Emission>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explosion: Option<Explosion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cluster: Option<Cluster>,
}

pub fn parse_missile(
    record: &GameRecord,
    localization: &Localization,
    types: &[SignatureType],
) -> Option<Missile> {
    let p = component(record, "SCItemMissileParams")?;
    Some(Missile {
        ident: ident(record, localization),
        health: health(record),
        volume_micro_scu: crate::helpers_ships::item_common::volume_of(record),
        fuse: fuse_of(p),
        targeting: targeting_of(p.get("targetingParams")),
        guidance: guidance_of(p.get("GCSParams")),
        emission: emission_of(p, types),
        explosion: parse_explosion(p.get("explosionParams")),
        cluster: cluster_of(p),
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bomb {
    #[serde(flatten)]
    pub ident: Ident,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<f64>,
    /// `AttachDef.inventoryOccupancyVolume`: the item's storage volume, micro-SCU.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume_micro_scu: Option<f64>,
    #[serde(flatten)]
    pub fuse: Fuse,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drag_area_radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub centre_of_pressure_offset_y: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_drop_angle_from_flat_flight: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emission: Option<Emission>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explosion: Option<Explosion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cluster: Option<Cluster>,
}

pub fn parse_bomb(
    record: &GameRecord,
    localization: &Localization,
    types: &[SignatureType],
) -> Option<Bomb> {
    let p = component(record, "SCItemBombParams")?;
    Some(Bomb {
        ident: ident(record, localization),
        health: health(record),
        volume_micro_scu: crate::helpers_ships::item_common::volume_of(record),
        fuse: fuse_of(p),
        drag_area_radius: num(p.get("dragAreaRadius")),
        centre_of_pressure_offset_y: num(p.get("centreOfPressureOffsetY")),
        maximum_drop_angle_from_flat_flight: num(p.get("maximumDropAngleFromFlatFlight")),
        emission: emission_of(p, types),
        explosion: parse_explosion(p.get("explosionParams")),
        cluster: cluster_of(p),
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mine {
    #[serde(flatten)]
    pub ident: Ident,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<f64>,
    /// `AttachDef.inventoryOccupancyVolume`: the item's storage volume, micro-SCU.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume_micro_scu: Option<f64>,
    #[serde(flatten)]
    pub fuse: Fuse,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emission: Option<Emission>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explosion: Option<Explosion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cluster: Option<Cluster>,
}

pub fn parse_mine(
    record: &GameRecord,
    localization: &Localization,
    types: &[SignatureType],
) -> Option<Mine> {
    let p = component(record, "SCItemSpaceMineParams")?;
    Some(Mine {
        ident: ident(record, localization),
        health: health(record),
        volume_micro_scu: crate::helpers_ships::item_common::volume_of(record),
        fuse: fuse_of(p),
        emission: emission_of(p, types),
        explosion: parse_explosion(p.get("explosionParams")),
        cluster: cluster_of(p),
    })
}

/// A flare or chaff round (`AmmoParams` with `CounterMeasureProjectileParams`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CountermeasureAmmo {
    /// The key game-ships `loadout.countermeasures[].ammo` and `countermeasureLaunchers[].ammo` use.
    pub ammo: String,
    pub record_name: String,
    pub id: String,
    /// `Flare` or `Chaff`.
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifetime: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inherit_velocity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_infrared: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_infrared: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_electromagnetic: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_electromagnetic: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cross_section: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cross_section: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_decibel: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_decibel: Option<f64>,
    /// Chaff: `radiusRange` of the volume.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius_range: Option<Range>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume_spawn_delay: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume_lifetime: Option<f64>,
    /// `radarObjectParams.radarProperties.baseSignatureParams.signatures`, keyed by signature;
    /// flares only (chaff has `radarObjectParams` null).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radar_signatures: Option<Map<String, Value>>,
    /// Countermeasure launchers whose ammo container references this record.
    pub launchers: usize,
}

const CM_TYPES: &[(&str, &str)] = &[
    ("CounterMeasureFlareParams", "Flare"),
    ("CounterMeasureChaffParams", "Chaff"),
];

fn parse_countermeasure_ammo(
    record: &GameRecord,
    types: &[SignatureType],
    launchers: &HashMap<String, usize>,
) -> Option<CountermeasureAmmo> {
    let v = &record.value;
    let tp = at(v, "projectileParams.typeParams")?;
    let ty = str_(tp.get("_Type_"))?;
    let (_, kind) = CM_TYPES.iter().find(|(t, _)| *t == ty)?;
    let n = |k: &str| num(tp.get(k));
    let radius_range = tp.get("radiusRange").and_then(Value::as_object).map(|r| Range {
        min: num(r.get("minimum")),
        max: num(r.get("maximum")),
    });
    let radar_signatures = at(v, "radarObjectParams.radarProperties.baseSignatureParams.signatures")
        .and_then(Value::as_array)
        .and_then(|list| keyed_by_signature(list, types));
    let path = Value::String(record.record_path.clone());
    Some(CountermeasureAmmo {
        ammo: referenced_name(Some(&path))
            .unwrap_or(&record.short_name)
            .to_string(),
        record_name: record.name.clone(),
        id: record.id.clone(),
        kind: (*kind).to_string(),
        speed: num(v.get("speed")),
        lifetime: num(v.get("lifetime")),
        inherit_velocity: num(v.get("inheritVelocity")),
        start_infrared: n("StartInfrared"),
        end_infrared: n("EndInfrared"),
        start_electromagnetic: n("StartElectromagnetic"),
        end_electromagnetic: n("EndElectromagnetic"),
        start_cross_section: n("StartCrossSection"),
        end_cross_section: n("EndCrossSection"),
        start_decibel: n("StartDecibel"),
        end_decibel: n("EndDecibel"),
        radius_range,
        volume_spawn_delay: n("volumeSpawnDelay"),
        volume_lifetime: n("volumeLifetime"),
        radar_signatures,
        launchers: launchers.get(&record.id).copied().unwrap_or(0),
    })
}

/// A launcher's first fire action.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FireAction {
    /// `SWeaponActionFireSingleParams` or `SWeaponActionFireBurstParams`.
    #[serde(rename = "type")]
    pub ty: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fire_rate: Option<f64>,
    /// Burst actions only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooldown_time: Option<f64>,
    /// Burst actions only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot_count: Option<f64>,
    /// `launchParams.spreadParams.{min, max}`.
    pub spread: Range,
}

const FIRE_ACTIONS: &[&str] = &["SWeaponActionFireSingleParams", "SWeaponActionFireBurstParams"];

/// The first single or burst fire action with a `fireRate`, depth first.
fn first_fire_action(value: &Value) -> Option<&Map<String, Value>> {
    match value {
        Value::Object(m) => {
            let ty = m.get("_Type_").and_then(Value::as_str);
            if ty.is_some_and(|t| FIRE_ACTIONS.contains(&t)) && m.contains_key("fireRate") {
                return Some(m);
            }
            m.values().find_map(first_fire_action)
        }
        Value::Array(a) => a.iter().find_map(first_fire_action),
        _ => None,
    }
}

fn fire_action_of(record: &GameRecord) -> Option<FireAction> {
    let a = first_fire_action(&record.value)?;
    let spread = at(&Value::Object(a.clone()), "launchParams.spreadParams")
        .map(|s| Range {
            min: num(s.get("min")),
            max: num(s.get("max")),
        })
        .unwrap_or_default();
    Some(FireAction {
        ty: str_(a.get("_Type_")).unwrap_or_default().to_string(),
        fire_rate: num(a.get("fireRate")),
        cooldown_time: num(a.get("cooldownTime")),
        shot_count: num(a.get("shotCount")),
        spread,
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CountermeasureLauncher {
    #[serde(flatten)]
    pub ident: Ident,
    /// Key of the referenced ammo record (as `countermeasureAmmo[].ammo`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ammo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_ammo_count: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_ammo_count: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fire_action: Option<FireAction>,
}

fn is_countermeasure_launcher(record: &GameRecord) -> bool {
    str_(attach_def(record).get("Type")) == Some("WeaponDefensive")
        && component(record, "SAmmoContainerComponentParams").is_some()
}

fn parse_countermeasure_launcher(
    record: &GameRecord,
    localization: &Localization,
) -> Option<CountermeasureLauncher> {
    if !is_countermeasure_launcher(record) {
        return None;
    }
    let c = component(record, "SAmmoContainerComponentParams")?;
    Some(CountermeasureLauncher {
        ident: ident(record, localization),
        ammo: referenced_name(c.get("ammoParamsRecord")).map(str::to_string),
        initial_ammo_count: num(c.get("initialAmmoCount")),
        max_ammo_count: num(c.get("maxAmmoCount")),
        fire_action: fire_action_of(record),
    })
}

/// One `SItemPortDefTypes` entry of a rack port.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortType {
    #[serde(rename = "type")]
    pub ty: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sub_types: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RackPort {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_size: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_size: Option<f64>,
    pub types: Vec<PortType>,
}

/// Port types that hold ordnance.
const ORDNANCE_PORT_TYPES: &[&str] = &["Missile", "Bomb"];

fn rack_ports(record: &GameRecord) -> Vec<RackPort> {
    let ports = component(record, "SItemPortContainerComponentParams")
        .and_then(|c| c.get("Ports"))
        .and_then(Value::as_array);
    ports
        .into_iter()
        .flatten()
        .filter_map(|p| {
            let types: Vec<PortType> = p
                .get("Types")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|t| {
                    let ty = str_(t.get("Type")).filter(|t| ORDNANCE_PORT_TYPES.contains(t))?;
                    Some(PortType {
                        ty: ty.to_string(),
                        sub_types: t
                            .get("SubTypes")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .filter_map(|s| str_(Some(s)).map(str::to_string))
                            .collect(),
                    })
                })
                .collect();
            if types.is_empty() {
                return None;
            }
            Some(RackPort {
                name: str_(p.get("Name")).unwrap_or_default().to_string(),
                min_size: num(p.get("MinSize")),
                max_size: num(p.get("MaxSize")),
                types,
            })
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rack {
    #[serde(flatten)]
    pub ident: Ident,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_delay: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detach_velocity_forward: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detach_velocity_up: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detach_velocity_right: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relative_detach_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignite_on_pylon: Option<bool>,
    pub ports: Vec<RackPort>,
}

pub fn parse_rack(record: &GameRecord, localization: &Localization) -> Option<Rack> {
    let p = component(record, "SCItemMissileRackParams")?;
    let n = |k: &str| num(p.get(k));
    Some(Rack {
        ident: ident(record, localization),
        launch_delay: n("launchDelay"),
        detach_velocity_forward: n("detachVelocityForward"),
        detach_velocity_up: n("detachVelocityUp"),
        detach_velocity_right: n("detachVelocityRight"),
        relative_detach_type: str_(p.get("relativeDetachType")).map(str::to_string),
        ignite_on_pylon: p.get("igniteOnPylon").and_then(Value::as_bool),
        ports: rack_ports(record),
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Controller {
    #[serde(flatten)]
    pub ident: Ident,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_armed_missiles: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_cooldown_time: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_angle_at_min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_angle_at_max: Option<f64>,
}

pub fn parse_controller(record: &GameRecord, localization: &Localization) -> Option<Controller> {
    let p = component(record, "SCItemMissileControllerParams")?;
    let n = |k: &str| num(p.get(k));
    Some(Controller {
        ident: ident(record, localization),
        max_armed_missiles: n("maxArmedMissiles"),
        launch_cooldown_time: n("launchCooldownTime"),
        lock_angle_at_min: n("lockAngleAtMin"),
        lock_angle_at_max: n("lockAngleAtMax"),
    })
}

/// An item named in a loadout, with how many entries name it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fitted {
    /// The record's short name (`recordName` without `EntityClassDefinition.`).
    pub item: String,
    pub count: usize,
}

/// A vehicle's racks and missile controllers from its default loadout.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipLinks {
    pub record_name: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub racks: Vec<Fitted>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub controllers: Vec<Fitted>,
}

/// Which of `racks` (lower-case short name -> short name) and `controllers` a vehicle's
/// loadout names; `None` when it names neither. An entry with no nested loadout also
/// counts what the named item's own default loadout names (`items`: lower-case short name
/// -> ship item record), one level deep: a module or remote turret often carries its racks
/// or controller there rather than in the vehicle's tree.
fn ship_links(
    record: &GameRecord,
    racks: &HashMap<String, String>,
    controllers: &HashMap<String, String>,
    items: &HashMap<String, &GameRecord>,
) -> Option<ShipLinks> {
    let mut found: [BTreeMap<String, usize>; 2] = [BTreeMap::new(), BTreeMap::new()];
    let mut count = |name: &str| {
        let key = name.to_lowercase();
        for (i, index) in [racks, controllers].into_iter().enumerate() {
            if let Some(short) = index.get(&key) {
                *found[i].entry(short.clone()).or_default() += 1;
            }
        }
    };
    let entries = loadout_entries(record);
    for (n, e) in entries.iter().enumerate() {
        count(&e.item);
        let leaf = !entries.iter().any(|c| c.parent == Some(n));
        if let Some(own) = items.get(&e.item.to_lowercase()).filter(|_| leaf) {
            for inner in loadout_entries(own) {
                count(&inner.item);
            }
        }
    }
    let to_list = |m: &BTreeMap<String, usize>| -> Vec<Fitted> {
        m.iter()
            .map(|(item, count)| Fitted {
                item: item.clone(),
                count: *count,
            })
            .collect()
    };
    let links = ShipLinks {
        record_name: record.name.clone(),
        racks: to_list(&found[0]),
        controllers: to_list(&found[1]),
    };
    (!links.racks.is_empty() || !links.controllers.is_empty()).then_some(links)
}

/// Where ship items live.
const SHIP_ITEMS: &str = "entities/scitem/ships/";

fn under(record: &GameRecord, folder: &str) -> bool {
    record.record_path.to_lowercase().contains(folder)
}

fn is_template(ident: &Ident) -> bool {
    ident.identity.is_template == Some(true)
        || ident.record_name.to_lowercase().contains("_template")
}

/// Size, then record name.
fn by_size(a: &Ident, b: &Ident) -> std::cmp::Ordering {
    let d = a.identity.size.unwrap_or(0.0) - b.identity.size.unwrap_or(0.0);
    d.partial_cmp(&0.0)
        .unwrap_or(std::cmp::Ordering::Equal)
        .then_with(|| locale_compare(&a.record_name, &b.record_name))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Summary {
    missiles: usize,
    bombs: usize,
    mines: usize,
    countermeasure_ammo: usize,
    countermeasure_launchers: usize,
    racks: usize,
    controllers: usize,
    ships: usize,
    skipped_templates: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    signature_types: Vec<SignatureType>,
}

impl Domain for Ordnance {
    fn name(&self) -> &'static str {
        "game-ordnance"
    }
    fn schema_version(&self) -> u32 {
        1
    }

    fn description(&self) -> &'static str {
        "Missiles, torpedoes, bombs and mines with seeker, lock, fuse, flight phases, own emission and blast; missile and bomb racks, missile controllers, countermeasure ammo and launchers; per ship the racks and controllers its loadout names."
    }

    fn filters(&self) -> &'static [&'static str] {
        &[
            "**/entities/scitem/ships/**",
            "**/entities/spaceships/**",
            "**/entities/groundvehicles/**",
            "**/ammoparams/**",
            RADAR_GLOBAL_FILTER,
        ]
    }

    fn needs_localization(&self) -> bool {
        true
    }

    fn parse(&self, ctx: &ParseContext<'_>) -> Result<Map<String, Value>, DomainError> {
        let loc = ctx.localization;
        let types = signature_types(ctx.records);
        let items: Vec<&GameRecord> = ctx
            .records
            .of_type("EntityClassDefinition")
            .filter(|r| under(r, SHIP_ITEMS))
            .collect();
        let mut skipped_templates = Vec::new();
        let mut keep = |i: &Ident| {
            if is_template(i) {
                skipped_templates.push(i.record_name.clone());
                false
            } else {
                true
            }
        };

        let mut missiles: Vec<Missile> = items
            .iter()
            .filter_map(|r| parse_missile(r, loc, &types))
            .filter(|m| keep(&m.ident))
            .collect();
        missiles.sort_by(|a, b| by_size(&a.ident, &b.ident));
        let mut bombs: Vec<Bomb> = items
            .iter()
            .filter_map(|r| parse_bomb(r, loc, &types))
            .filter(|m| keep(&m.ident))
            .collect();
        bombs.sort_by(|a, b| by_size(&a.ident, &b.ident));
        let mut mines: Vec<Mine> = items
            .iter()
            .filter_map(|r| parse_mine(r, loc, &types))
            .filter(|m| keep(&m.ident))
            .collect();
        mines.sort_by(|a, b| by_size(&a.ident, &b.ident));

        let mut launchers: Vec<CountermeasureLauncher> = items
            .iter()
            .filter_map(|r| parse_countermeasure_launcher(r, loc))
            .collect();
        launchers.sort_by(|a, b| by_size(&a.ident, &b.ident));
        let mut launchers_by_ammo: HashMap<String, usize> = HashMap::new();
        for r in items.iter().filter(|r| is_countermeasure_launcher(r)) {
            let target = component(r, "SAmmoContainerComponentParams")
                .and_then(|c| ctx.records.follow(c.get("ammoParamsRecord")));
            if let Some(t) = target {
                *launchers_by_ammo.entry(t.id.clone()).or_default() += 1;
            }
        }
        let mut ammo: Vec<CountermeasureAmmo> = ctx
            .records
            .of_type("AmmoParams")
            .filter_map(|r| parse_countermeasure_ammo(r, &types, &launchers_by_ammo))
            .collect();
        ammo.sort_by(|a, b| locale_compare(&a.ammo, &b.ammo));

        let mut racks: Vec<Rack> = items.iter().filter_map(|r| parse_rack(r, loc)).collect();
        racks.sort_by(|a, b| by_size(&a.ident, &b.ident));
        let mut controllers: Vec<Controller> = items
            .iter()
            .filter_map(|r| parse_controller(r, loc))
            .collect();
        controllers.sort_by(|a, b| by_size(&a.ident, &b.ident));

        let short_index = |rows: Vec<&Ident>| -> HashMap<String, String> {
            rows.into_iter()
                .map(|i| {
                    let short = i
                        .record_name
                        .split_once('.')
                        .map_or(i.record_name.as_str(), |(_, s)| s)
                        .to_string();
                    (short.to_lowercase(), short)
                })
                .collect()
        };
        let rack_index = short_index(racks.iter().map(|r| &r.ident).collect());
        let controller_index = short_index(controllers.iter().map(|c| &c.ident).collect());
        let item_index: HashMap<String, &GameRecord> = items
            .iter()
            .map(|r| {
                let short = r.name.split_once('.').map_or(r.name.as_str(), |(_, s)| s);
                (short.to_lowercase(), *r)
            })
            .collect();
        let mut ships: Vec<ShipLinks> = ctx
            .records
            .of_type("EntityClassDefinition")
            .filter(|r| is_vehicle_path(&r.record_path))
            .filter(|r| component(r, "VehicleComponentParams").is_some())
            .filter_map(|r| ship_links(r, &rack_index, &controller_index, &item_index))
            .collect();
        ships.sort_by(|a, b| locale_compare(&a.record_name, &b.record_name));

        skipped_templates.sort_by(|a, b| locale_compare(a, b));
        let summary = Summary {
            missiles: missiles.len(),
            bombs: bombs.len(),
            mines: mines.len(),
            countermeasure_ammo: ammo.len(),
            countermeasure_launchers: launchers.len(),
            racks: racks.len(),
            controllers: controllers.len(),
            ships: ships.len(),
            skipped_templates,
        };
        let mut body = Map::new();
        body.insert("_assumptions".into(), json!(ASSUMPTIONS));
        field(
            &mut body,
            "rules",
            &Rules {
                signature_types: types,
            },
        )?;
        field(&mut body, "missiles", &missiles)?;
        field(&mut body, "bombs", &bombs)?;
        field(&mut body, "mines", &mines)?;
        field(&mut body, "countermeasureAmmo", &ammo)?;
        field(&mut body, "countermeasureLaunchers", &launchers)?;
        field(&mut body, "racks", &racks)?;
        field(&mut body, "controllers", &controllers)?;
        field(&mut body, "ships", &ships)?;
        field(&mut body, "summary", &summary)?;
        Ok(body)
    }
}

/// The record holding the eight signature slots (`radarsystem/radarsystemglobalparams`).
pub const RADAR_GLOBAL_FILTER: &str = "**/radarsystem/radarsystemglobalparams*";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::NoFiles;
    use crate::records::normalize_record;

    fn parse(records: Vec<GameRecord>) -> Map<String, Value> {
        let set = RecordSet::new(records);
        // Real names for the fixtures' name keys, so they are not placeholders (templates).
        let loc = crate::localization::parse_global_ini(
            "item_NameMissile3=Viper III\nitem_NameBomb5=Bomb\nitem_NameSpaceMine3=Mine",
        );
        DOMAIN
            .parse(&ParseContext::new(&set, &loc, &NoFiles))
            .unwrap()
    }

    fn rec(ty: &str, short: &str, path: &str, value: Value) -> GameRecord {
        let mut v = value;
        v["_Type_"] = json!(ty);
        normalize_record(
            json!({"_RecordName_": format!("{ty}.{short}"), "_RecordId_": format!("id-{short}"), "_RecordValue_": v}),
            &format!("libs/foundry/records/{path}"),
        )
        .unwrap()
    }

    fn item(short: &str, folder: &str, components: Value) -> GameRecord {
        rec(
            "EntityClassDefinition",
            short,
            &format!("entities/scitem/ships/{folder}/{}", short.to_lowercase()),
            json!({"Components": components}),
        )
    }

    fn attach(ty: &str, sub: &str, size: u32) -> Value {
        json!({"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": ty, "SubType": sub,
            "Size": size, "Localization": {"Name": format!("@item_Name{ty}{size}")}}})
    }

    fn global() -> GameRecord {
        let names = [
            "@hud_scanning_info_ir_signature",
            "@hud_scanning_info_em_signature",
            "@hud_scanning_info_cs_signature",
            "@hud_scanning_info_db_signature",
            "@hud_scanning_info_rs_signature",
            "@hud_scanning_info_id_signature",
            "@LOC_EMPTY",
            "@LOC_EMPTY",
        ];
        let list: Vec<Value> = names.iter().map(|n| json!({"displayName": n})).collect();
        rec(
            "RadarSystemGlobalParams",
            "RadarSystemGlobalParams",
            "radarsystem/radarsystemglobalparams",
            json!({"signatureSystemParams": {"signatureTypeParams": list}}),
        )
    }

    fn emissions(active: usize) -> Value {
        Value::Array(
            (0..8)
                .map(|i| {
                    if i == active {
                        json!({"active": true, "minValue": 15000.0, "maxValue": 50000.0,
                            "riseRate": 7500.0, "decayRate": 7500.0})
                    } else {
                        json!({"active": false, "minValue": 1500.0, "maxValue": 1500.0,
                            "riseRate": 100.0, "decayRate": 100.0})
                    }
                })
                .collect(),
        )
    }

    fn phase(turn: f64, fwd: f64) -> Value {
        json!({"angularSpeed": turn,
            "maxLinearAccelerationPositive": {"x": 75.0, "y": fwd, "z": 75.0},
            "maxLinearAccelerationNegative": {"x": -75.0, "y": -240.0, "z": -75.0},
            "maxRotationAccel": 105.0, "pidAggression": 1.0})
    }

    fn viper() -> GameRecord {
        item(
            "MISL_S03_IR_NOVP_Viper",
            "weapons/missiles",
            json!([attach("Missile", "Missile", 3),
                {"_Type_": "SCItemMissileParams", "enableLifetime": true, "maxLifetime": 35.0,
                 "armTime": 1.5, "igniteTime": 0.3, "collisionDelayTime": 0.5,
                 "explosionSafetyDistance": 5.0, "projectileProximity": 0.5,
                 "explosionParams": {"minRadius": 7.0, "maxRadius": 11.0,
                    "damage": {"DamagePhysical": 2650.0, "DamageEnergy": 0.0}},
                 "clusterParams": null,
                 "emissionsParams": emissions(0),
                 "GCSParams": {"isDumbMissile": false, "dumbfireRotationScale": 0.5,
                    "linearSpeed": 857.5, "boostPhaseDuration": 2.0,
                    "terminalPhaseEngagementTime": 1.5, "terminalPhaseEngagementAngle": 45.0,
                    "fuelTankSize": 45.0, "pidIntegralTerm": 0.5, "pidDerivativeTerm": 10.0,
                    "pidProportionalTerm": 100.0,
                    "boostPhase": phase(165.0, 260.0), "interceptPhase": phase(400.0, 550.0),
                    "terminalPhase": phase(475.0, 725.0)},
                 "targetingParams": {"trackingSignalType": "Infrared", "trackingSignalMin": 19.7,
                    "lockSignalAmplifier": 2.5, "lockTime": 1.0, "lockingAngle": 60.0,
                    "minRatioForLock": 1.0, "lockIncreaseRate": 1.3, "lockDecreaseRate": 9999.0,
                    "lockRangeMin": 1900.0, "lockRangeMax": 25000.0,
                    "lockResolutionRadius": 700.0, "lockResolutionFalloffPower": 4.5,
                    "signalResilienceMin": 1.0, "signalResilienceMax": 1.7,
                    "allowDumbFiring": true, "maxTimesCanMiss": -1}},
                {"_Type_": "SHealthComponentParams", "Health": 25.0}]),
        )
    }

    #[test]
    fn signature_keys_come_from_display_names_and_unnamed_slots_stay_numeric() {
        assert_eq!(signature_key(Some("@hud_scanning_info_ir_signature"), 0), "ir");
        assert_eq!(signature_key(Some("@LOC_EMPTY"), 6), "6");
        assert_eq!(signature_key(None, 7), "7");
        let set = RecordSet::new(vec![global()]);
        let keys: Vec<String> = signature_types(&set).into_iter().map(|t| t.key).collect();
        assert_eq!(keys, ["ir", "em", "cs", "db", "rs", "id", "6", "7"]);
        let list: Vec<Value> = (0..8).map(|i| json!(i)).collect();
        let keyed = keyed_by_signature(&list, &signature_types(&set)).unwrap();
        assert_eq!(keyed["cs"], json!(2));
        assert_eq!(keyed["7"], json!(7));
        assert!(keyed_by_signature(&list, &[]).is_none());
    }

    #[test]
    fn missile_reads_seeker_fuse_phases_emission_and_blast() {
        let body = parse(vec![global(), viper()]);
        let m = &body["missiles"][0];
        assert_eq!(m["recordName"], json!("EntityClassDefinition.MISL_S03_IR_NOVP_Viper"));
        assert_eq!(m["type"], json!("Missile"));
        assert_eq!(m["size"], json!(3.0));
        assert_eq!(m["health"], json!(25.0));
        // fuse
        assert_eq!(m["enableLifetime"], json!(true));
        assert_eq!(m["armTime"], json!(1.5));
        assert_eq!(m["igniteTime"], json!(0.3));
        assert_eq!(m["collisionDelayTime"], json!(0.5));
        assert_eq!(m["explosionSafetyDistance"], json!(5.0));
        assert_eq!(m["projectileProximity"], json!(0.5));
        // seeker
        assert_eq!(m["trackingSignalType"], json!("Infrared"));
        assert_eq!(m["trackingSignalMin"], json!(19.7));
        assert_eq!(m["lockSignalAmplifier"], json!(2.5));
        assert_eq!(m["minRatioForLock"], json!(1.0));
        assert_eq!(m["lockIncreaseRate"], json!(1.3));
        assert_eq!(m["lockDecreaseRate"], json!(9999.0));
        assert_eq!(m["lockResolutionRadius"], json!(700.0));
        assert_eq!(m["lockResolutionFalloffPower"], json!(4.5));
        assert_eq!(m["signalResilienceMin"], json!(1.0));
        assert_eq!(m["signalResilienceMax"], json!(1.7));
        assert_eq!(m["maxTimesCanMiss"], json!(-1.0));
        assert_eq!(m["allowDumbFiring"], json!(true));
        // guidance
        assert_eq!(m["linearSpeed"], json!(857.5));
        assert_eq!(m["terminalPhaseEngagementTime"], json!(1.5));
        assert_eq!(m["terminalPhaseEngagementAngle"], json!(45.0));
        assert_eq!(m["fuelTankSize"], json!(45.0));
        assert_eq!(
            m["pid"],
            json!({"proportional": 100.0, "integral": 0.5, "derivative": 10.0})
        );
        assert_eq!(
            m["phases"]["boost"],
            json!({"angularSpeed": 165.0,
                "maxLinearAccelerationPositive": {"x": 75.0, "y": 260.0, "z": 75.0},
                "maxLinearAccelerationNegative": {"x": -75.0, "y": -240.0, "z": -75.0},
                "maxRotationAccel": 105.0, "pidAggression": 1.0})
        );
        assert_eq!(m["phases"]["terminal"]["angularSpeed"], json!(475.0));
        assert_eq!(m["phases"]["intercept"]["maxLinearAccelerationPositive"]["y"], json!(550.0));
        // emission and blast
        assert_eq!(
            m["emission"],
            json!({"index": 0, "signature": "ir", "min": 15000.0, "max": 50000.0,
                "riseRate": 7500.0, "decayRate": 7500.0})
        );
        assert_eq!(
            m["explosion"],
            json!({"damage": {"physical": 2650.0}, "minRadius": 7.0, "maxRadius": 11.0})
        );
        assert!(m.get("cluster").is_none());
        assert_eq!(body["rules"]["signatureTypes"][1]["key"], json!("em"));
        assert_eq!(body["summary"]["missiles"], json!(1));
    }

    #[test]
    fn emission_without_signature_types_keeps_only_the_index() {
        let body = parse(vec![viper()]);
        assert_eq!(body["missiles"][0]["emission"]["index"], json!(0));
        assert!(body["missiles"][0]["emission"].get("signature").is_none());
        assert_eq!(body["rules"]["signatureTypes"], json!([]));
    }

    #[test]
    fn templates_are_skipped_and_listed() {
        let mut t = viper();
        t.name = "EntityClassDefinition.misl_s10_template".into();
        // A placeholder name (no string for the key) is a template too.
        let mut unnamed = viper();
        unnamed.name = "EntityClassDefinition.MISL_Unnamed".into();
        unnamed.value["Components"][0] = attach("Missile", "Torpedo", 9);
        let body = parse(vec![t, unnamed, viper()]);
        assert_eq!(body["summary"]["missiles"], json!(1));
        assert_eq!(
            body["summary"]["skippedTemplates"],
            json!([
                "EntityClassDefinition.misl_s10_template",
                "EntityClassDefinition.MISL_Unnamed"
            ])
        );
    }

    #[test]
    fn cluster_params_are_read_when_set() {
        let mut r = viper();
        let comps = r.value["Components"].as_array_mut().unwrap();
        comps[1]["clusterParams"] = json!({"launchDetachTime": 2.0, "impactDetachTime": 5.0,
            "detachDelay": 0.1, "detachSpeed": 50.0, "detachAngleIncrement": 51.0,
            "detachAngleRelativeToGravity": false, "detachAngleInitial": 0.0,
            "detachAngleResetCount": 0});
        let body = parse(vec![r]);
        assert_eq!(
            body["missiles"][0]["cluster"],
            json!({"launchDetachTime": 2.0, "impactDetachTime": 5.0, "detachDelay": 0.1,
                "detachSpeed": 50.0, "detachAngleIncrement": 51.0,
                "detachAngleRelativeToGravity": false, "detachAngleInitial": 0.0,
                "detachAngleResetCount": 0.0})
        );
    }

    #[test]
    fn bombs_and_mines_carry_fuse_drag_emission_and_blast() {
        let bomb = item(
            "BOMB_S05_FSKI",
            "weapons/missiles",
            json!([attach("Bomb", "Utility", 5),
                {"_Type_": "SCItemBombParams", "enableLifetime": true, "maxLifetime": 300.0,
                 "armTime": 3.0, "igniteTime": 0.2, "explosionSafetyDistance": 50.0,
                 "projectileProximity": 0.5, "dragAreaRadius": 0.5,
                 "centreOfPressureOffsetY": 1.5, "maximumDropAngleFromFlatFlight": 90.0,
                 "explosionParams": {"minRadius": 100.0, "maxRadius": 100.0,
                    "damage": {"DamagePhysical": 22346.0, "DamageEnergy": 24356.0}},
                 "emissionsParams": emissions(1)}]),
        );
        let mine = item(
            "MINE_Test",
            "weapons/missiles",
            json!([attach("SpaceMine", "UNDEFINED", 3),
                {"_Type_": "SCItemSpaceMineParams", "enableLifetime": false, "maxLifetime": 30.0,
                 "armTime": 1.5, "projectileProximity": 50.0,
                 "explosionParams": {"minRadius": 12.0, "maxRadius": 15.13,
                    "damage": {"DamagePhysical": 26065.49}},
                 "emissionsParams": emissions(0)}]),
        );
        let body = parse(vec![global(), bomb, mine]);
        let b = &body["bombs"][0];
        assert_eq!(b["armTime"], json!(3.0));
        assert_eq!(b["dragAreaRadius"], json!(0.5));
        assert_eq!(b["centreOfPressureOffsetY"], json!(1.5));
        assert_eq!(b["maximumDropAngleFromFlatFlight"], json!(90.0));
        assert_eq!(b["emission"]["signature"], json!("em"));
        assert_eq!(
            b["explosion"]["damage"],
            json!({"physical": 22346.0, "energy": 24356.0})
        );
        assert_eq!(b["explosion"]["minRadius"], json!(100.0));
        assert!(b.get("trackingSignalType").is_none());
        let m = &body["mines"][0];
        assert_eq!(m["enableLifetime"], json!(false));
        assert_eq!(m["projectileProximity"], json!(50.0));
        assert_eq!(m["explosion"]["maxRadius"], json!(15.13));
        assert!(m.get("subType").is_none());
        assert_eq!(body["summary"]["bombs"], json!(1));
        assert_eq!(body["summary"]["mines"], json!(1));
    }

    fn cm_launcher(short: &str, ammo: &str, action: Value) -> GameRecord {
        item(
            short,
            "countermeasures",
            json!([attach("WeaponDefensive", "CountermeasureLauncher", 1),
                {"_Type_": "SCItemWeaponComponentParams", "fireActions": [action]},
                {"_Type_": "SAmmoContainerComponentParams", "initialAmmoCount": 48,
                 "maxAmmoCount": 48,
                 "ammoParamsRecord": format!("file://./../../../libs/foundry/records/ammoparams/vehicle/ammoparams.{ammo}.json")}]),
        )
    }

    #[test]
    fn countermeasure_ammo_and_launchers() {
        let flare = rec(
            "AmmoParams",
            "BEHR_Flare",
            "ammoparams/vehicle/ammoparams.behr_flare",
            json!({"speed": 65.0, "lifetime": 8.0, "inheritVelocity": 1.0,
                "projectileParams": {"typeParams": {"_Type_": "CounterMeasureFlareParams",
                    "StartInfrared": 20000.0, "EndInfrared": 20000.0,
                    "StartElectromagnetic": 20000.0, "EndElectromagnetic": 20000.0,
                    "StartCrossSection": 6500.0, "EndCrossSection": 6500.0,
                    "StartDecibel": 0.0, "EndDecibel": 0.0}},
                "radarObjectParams": {"radarProperties": {"baseSignatureParams": {
                    "signatures": [14000.0, 10000.0, 3000.0, 0.0, 0.0, 0.0, 0.0, 0.0]}}}}),
        );
        let chaff = rec(
            "AmmoParams",
            "TALN_Chaff",
            "ammoparams/vehicle/ammoparams.taln_chaff",
            json!({"speed": 180.0, "lifetime": 0.8, "inheritVelocity": 1.0,
                "radarObjectParams": null,
                "projectileParams": {"typeParams": {"_Type_": "CounterMeasureChaffParams",
                    "volumeSpawnDelay": 1.0, "volumeLifetime": 8.0,
                    "radiusRange": {"minimum": 400.0, "maximum": 400.0},
                    "StartInfrared": 30000.0, "EndInfrared": 30000.0}}}),
        );
        let bullet = rec(
            "AmmoParams",
            "Bullet",
            "ammoparams/vehicle/bullet",
            json!({"speed": 1000.0, "projectileParams": {"typeParams": null}}),
        );
        let single = cm_launcher(
            "AEGS_CML_Flare",
            "behr_flare",
            json!({"_Type_": "SWeaponActionFireSingleParams", "fireRate": 50,
                "launchParams": {"spreadParams": {"min": 0.0, "max": 0.0}}}),
        );
        let burst = cm_launcher(
            "AEGS_CML_Chaff",
            "taln_chaff",
            json!({"_Type_": "SWeaponActionFireBurstParams", "shotCount": 1, "fireRate": 450,
                "cooldownTime": 0.5, "launchParams": {"spreadParams": {"min": 4.0, "max": 10.0}}}),
        );
        let body = parse(vec![global(), flare, chaff, bullet, single, burst]);
        let ammo = body["countermeasureAmmo"].as_array().unwrap();
        assert_eq!(ammo.len(), 2);
        let f = &ammo[0];
        assert_eq!(f["ammo"], json!("behr_flare"));
        assert_eq!(f["kind"], json!("Flare"));
        assert_eq!(f["speed"], json!(65.0));
        assert_eq!(f["inheritVelocity"], json!(1.0));
        assert_eq!(f["startCrossSection"], json!(6500.0));
        assert_eq!(f["radarSignatures"]["ir"], json!(14000.0));
        assert_eq!(f["radarSignatures"]["cs"], json!(3000.0));
        assert_eq!(f["launchers"], json!(1));
        assert!(f.get("radiusRange").is_none());
        let c = &ammo[1];
        assert_eq!(c["kind"], json!("Chaff"));
        assert_eq!(c["radiusRange"], json!({"min": 400.0, "max": 400.0}));
        assert_eq!(c["volumeSpawnDelay"], json!(1.0));
        assert_eq!(c["volumeLifetime"], json!(8.0));
        assert!(c.get("radarSignatures").is_none());
        let l = body["countermeasureLaunchers"].as_array().unwrap();
        let by = |name: &str| {
            l.iter()
                .find(|x| x["recordName"] == json!(format!("EntityClassDefinition.{name}")))
                .unwrap()
        };
        let s = by("AEGS_CML_Flare");
        assert_eq!(s["ammo"], json!("behr_flare"));
        assert_eq!(s["maxAmmoCount"], json!(48.0));
        assert_eq!(
            s["fireAction"],
            json!({"type": "SWeaponActionFireSingleParams", "fireRate": 50.0,
                "spread": {"min": 0.0, "max": 0.0}})
        );
        let b = by("AEGS_CML_Chaff");
        assert_eq!(b["fireAction"]["cooldownTime"], json!(0.5));
        assert_eq!(b["fireAction"]["shotCount"], json!(1.0));
        assert_eq!(b["fireAction"]["spread"], json!({"min": 4.0, "max": 10.0}));
    }

    fn rack(short: &str, folder: &str, ports: Value) -> GameRecord {
        item(
            short,
            folder,
            json!([attach("MissileLauncher", "MissileRack", 5),
                {"_Type_": "SCItemMissileRackParams", "launchDelay": 0.125,
                 "detachVelocityRight": 0.0, "detachVelocityForward": 60.0,
                 "detachVelocityUp": -2.5, "relativeDetachType": "Ordnance",
                 "igniteOnPylon": false},
                {"_Type_": "SItemPortContainerComponentParams", "Ports": ports}]),
        )
    }

    #[test]
    fn racks_controllers_and_ship_links() {
        let silo = rack(
            "MRCK_S05_Silo",
            "missile_racks",
            json!([{"Name": "missile_01_attach", "MinSize": 5, "MaxSize": 5,
                    "Types": [{"Type": "Missile", "SubTypes": ["Torpedo"]}]},
                   {"Name": "door", "Types": [{"Type": "AttachedPart", "SubTypes": []}]}]),
        );
        let bomb_rack = rack(
            "BMBRCK_S05_Test",
            "bombcompartments",
            json!([{"Name": "bomb_01", "MinSize": 1, "MaxSize": 5,
                    "Types": [{"Type": "Bomb", "SubTypes": ["Utility"]}]}]),
        );
        let controller = item(
            "Controller_Missile",
            "controller",
            json!([attach("MissileController", "UNDEFINED", 1),
                {"_Type_": "SCItemMissileControllerParams", "lockAngleAtMin": 18.0,
                 "lockAngleAtMax": 18.0, "maxArmedMissiles": 4, "launchCooldownTime": 4.0}]),
        );
        let turret = item(
            "AEGS_Idris_Turret",
            "turret",
            json!([attach("Turret", "MannedTurret", 7),
                {"_Type_": "SCItemMissileControllerParams", "lockAngleAtMin": 18.0,
                 "lockAngleAtMax": 8.0, "maxArmedMissiles": 4, "launchCooldownTime": 4.0}]),
        );
        let ship = rec(
            "EntityClassDefinition",
            "AEGS_Test",
            "entities/spaceships/aegs_test",
            json!({"Components": [
                {"_Type_": "VehicleComponentParams", "vehicleName": "@x"},
                {"_Type_": "SEntityComponentDefaultLoadoutParams", "loadout": {"entries": [
                    {"itemPortName": "hardpoint_rack_l", "entityClassName": "MRCK_S05_Silo",
                     "loadout": {"entries": [{"itemPortName": "missile_01_attach",
                        "entityClassName": "MISL_X"}]}},
                    {"itemPortName": "hardpoint_rack_r", "entityClassName": "mrck_s05_silo"},
                    {"itemPortName": "hardpoint_controller", "entityClassName": "Controller_Missile"},
                    {"itemPortName": "hardpoint_turret", "entityClassName": "AEGS_Idris_Turret"}]}}]}),
        );
        let plain = rec(
            "EntityClassDefinition",
            "AEGS_Plain",
            "entities/spaceships/aegs_plain",
            json!({"Components": [{"_Type_": "VehicleComponentParams", "vehicleName": "@x"}]}),
        );
        let body = parse(vec![silo, bomb_rack, controller, turret, ship, plain]);
        let racks = body["racks"].as_array().unwrap();
        assert_eq!(racks.len(), 2);
        let silo = racks
            .iter()
            .find(|r| r["recordName"] == json!("EntityClassDefinition.MRCK_S05_Silo"))
            .unwrap();
        assert_eq!(silo["launchDelay"], json!(0.125));
        assert_eq!(silo["detachVelocityForward"], json!(60.0));
        assert_eq!(silo["detachVelocityUp"], json!(-2.5));
        assert_eq!(silo["detachVelocityRight"], json!(0.0));
        assert_eq!(silo["relativeDetachType"], json!("Ordnance"));
        assert_eq!(silo["igniteOnPylon"], json!(false));
        assert_eq!(
            silo["ports"],
            json!([{"name": "missile_01_attach", "minSize": 5.0, "maxSize": 5.0,
                "types": [{"type": "Missile", "subTypes": ["Torpedo"]}]}])
        );
        let bomb = racks
            .iter()
            .find(|r| r["recordName"] == json!("EntityClassDefinition.BMBRCK_S05_Test"))
            .unwrap();
        assert_eq!(bomb["ports"][0]["types"][0], json!({"type": "Bomb", "subTypes": ["Utility"]}));
        let controllers = body["controllers"].as_array().unwrap();
        assert_eq!(controllers.len(), 2);
        assert_eq!(controllers[0]["maxArmedMissiles"], json!(4.0));
        assert_eq!(controllers[0]["launchCooldownTime"], json!(4.0));
        assert_eq!(controllers[1]["lockAngleAtMax"], json!(8.0));
        assert_eq!(
            body["ships"],
            json!([{"recordName": "EntityClassDefinition.AEGS_Test",
                "racks": [{"item": "MRCK_S05_Silo", "count": 2}],
                "controllers": [{"item": "AEGS_Idris_Turret", "count": 1},
                    {"item": "Controller_Missile", "count": 1}]}])
        );
        assert_eq!(body["summary"]["ships"], json!(1));
    }

    #[test]
    fn ship_links_read_a_fitted_items_own_loadout_one_level() {
        let silo = rack(
            "MRCK_S05_Silo",
            "missile_racks",
            json!([{"Name": "missile_01_attach", "MinSize": 5, "MaxSize": 5,
                    "Types": [{"Type": "Missile", "SubTypes": ["Torpedo"]}]}]),
        );
        let controller = item(
            "Controller_Missile",
            "controller",
            json!([attach("MissileController", "UNDEFINED", 1),
                {"_Type_": "SCItemMissileControllerParams", "lockAngleAtMin": 18.0,
                 "lockAngleAtMax": 18.0, "maxArmedMissiles": 4, "launchCooldownTime": 4.0}]),
        );
        // A module whose own default loadout fits two racks and a controller.
        let module = item(
            "Test_Module",
            "module",
            json!([attach("Module", "UNDEFINED", 1),
                {"_Type_": "SEntityComponentDefaultLoadoutParams", "loadout": {"entries": [
                    {"itemPortName": "rack_01", "entityClassReference":
                        "file://./entities/scitem/ships/missile_racks/mrck_s05_silo.json"},
                    {"itemPortName": "rack_02", "entityClassName": "MRCK_S05_Silo"},
                    {"itemPortName": "mc", "entityClassName": "Controller_Missile"}]}}]),
        );
        let ship = |short: &str, nested: bool| {
            let mut entry = json!({"itemPortName": "hardpoint_module", "entityClassName": "Test_Module"});
            if nested {
                // The vehicle overrides the module's contents: its own tree wins.
                entry["loadout"] = json!({"entries": [{"itemPortName": "rack_01",
                    "entityClassName": "MRCK_S05_Silo"}]});
            }
            rec(
                "EntityClassDefinition",
                short,
                &format!("entities/spaceships/{}", short.to_lowercase()),
                json!({"Components": [
                    {"_Type_": "VehicleComponentParams", "vehicleName": "@x"},
                    {"_Type_": "SEntityComponentDefaultLoadoutParams",
                     "loadout": {"entries": [entry]}}]}),
            )
        };
        let body = parse(vec![
            silo,
            controller,
            module,
            ship("AEGS_Leaf", false),
            ship("AEGS_Nested", true),
        ]);
        assert_eq!(
            body["ships"],
            json!([
                {"recordName": "EntityClassDefinition.AEGS_Leaf",
                 "racks": [{"item": "MRCK_S05_Silo", "count": 2}],
                 "controllers": [{"item": "Controller_Missile", "count": 1}]},
                {"recordName": "EntityClassDefinition.AEGS_Nested",
                 "racks": [{"item": "MRCK_S05_Silo", "count": 1}]}])
        );
    }
}
