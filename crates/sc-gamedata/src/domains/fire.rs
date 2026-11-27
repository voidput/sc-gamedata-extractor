//! Fire: the global fire-hazard rules and what makes each ship item start one (port of
//! `sc-gamedata/src/domains/fire.ts`).
//!
//! `FireHazardGlobalParams` holds the rules every fire obeys, its per-damage-type arrays in
//! DamageInfo order. An item is listed when it has one of three fire paths: a
//! `FireHazardIgniteEvent` on entering a health state, a death explosion with a thermal
//! part, or a misfire that can pick `SFireMisfireEffect`. Its overheat and misfire
//! temperatures and cooling law come along for the heat estimate.
//!
//! Fuel tanks (`FuelTank`, `QuantumFuelTank`, `ExternalFuelTank`) that have a health pool or a
//! death explosion are listed whatever their fire path. A ship's internal tanks have no
//! `SHealthComponentParams`, so they carry nothing to list and stay out. Explosives (`Missile`, `Bomb`,
//! `SpaceMine`) carry `hitExplosion`, the detonation on hit from their missile, bomb or mine
//! component's `explosionParams`, and are listed when it deals damage.
//!
//! Since the DataCore pass (`docs/datacore/fire.md`): every item with an
//! `EntityComponentFireIgniter` is listed and carries its `igniter` shape; power plants carry
//! `criticalExplosion` (`SHostExplosionEffect`, the ship exploding); items carry the `fireHazard` and
//! `temperatureEnabled` flags; `rules` gains the remaining gameplay fields and the smoke
//! gases; `rooms[]` lists the room classes that can burn with their air, and
//! `extinguishers[]` the hand extinguishers with their magazine.
//!
//! From `docs/datacore/item-resource-network.md`: items carry `misfireParams` (the whole
//! misfire chain, beside the fire-only `misfire`), `overheatEnabled`, `cooling` (the cooling
//! law's form, either form) and `heatGenByState`, both beside `temperature`, which stays the
//! rate-form view MCsim reads; explosions carry their physics radii, pressure,
//! friendly-fire and hit type, and a death explosion its owner's delay; `deathGas` is the gas
//! released on death. `network` holds `ItemResourceNetworkGlobal`, and `thrusterDefaults` the
//! thruster temperature blocks (thrusters have no fire path, so they are never items).

use crate::domain::{Domain, DomainError, ParseContext, field};
use crate::entity::{component, components};
use crate::helpers_items::item_common::{
    DAMAGE_TYPES, attach_def, damage_type_map, item_identity,
};
use crate::helpers_items::{locale_compare, number, round_to, truthy};
use crate::localization::{LocRefs, Localization};
use crate::records::{GameRecord, RecordSet, at, num, ref_short_name, str_};
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::HashMap;

pub static DOMAIN: Fire = Fire;

pub struct Fire;

/// `at` on an optional value (`at(undefined, ...)` is undefined).
fn at_opt<'a>(value: Option<&'a Value>, dotted: &str) -> Option<&'a Value> {
    at(value?, dotted)
}

/// `at` on a component.
fn at_c<'a>(c: Option<&'a Map<String, Value>>, dotted: &str) -> Option<&'a Value> {
    let (head, rest) = dotted
        .split_once('.')
        .map_or((dotted, None), |(h, r)| (h, Some(r)));
    let v = c?.get(head)?;
    match rest {
        Some(r) => at(v, r),
        None => Some(v),
    }
}

/// JavaScript truthiness of any JSON value.
fn js_truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `{min?, max?}`: always an object, empty when neither is set.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Range {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DamageToPlayers {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_damage_temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_damage: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_health: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve_angle: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve_offset: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Extinguishing {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oxygen_reduction: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heat_transfer_multiplier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radiation_absorption: Option<f64>,
}

/// One gas of a composition: its record short name, parts, and share of the total.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GasShare {
    pub gas: String,
    pub parts: f64,
    pub share: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Particulate {
    pub gas: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fog_density: Option<f64>,
}

/// What a fire adds to the room's air (`FireHazardGlobalParams.smoke`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Smoke {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_part: Option<f64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub gases: Vec<GasShare>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub particulate: Option<Particulate>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FireRules {
    #[serde(rename = "fixedFPS", skip_serializing_if = "Option::is_none")]
    pub fixed_fps: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ignition_chance_multiplier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_flash_ignition_threshold_multiplier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explosion_chance_multiplier: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub projectile_chance_multiplier: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collision_chance_multiplier: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_chance_multiplier: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage_type_ignition_modifiers: Option<Map<String, Value>>,
    pub oxygen_pressure_range: Range,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fire_mass_threshold: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_radiation_radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_convection_distance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub standard_convection_temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_connector_ignite_threshold: Option<f64>,
    pub damage_to_players: DamageToPlayers,
    pub extinguishing: Extinguishing,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radiative_factor: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_heat_intensity_output: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface_area_burn_rate_curve_voxels: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface_area_burn_rate_curve_entities: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_connector_max_volume_radius: Option<f64>,
    /// `lightParams.maxHeatReleaseRate`: the top of the heat-release scale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_heat_release_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_smoke_emission: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smoke: Option<Smoke>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IgniteEvent {
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub below_health_ratio: Option<f64>,
    pub chance: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    /// `[x, y, z]` where on the item the fire starts; only when not the origin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<[f64; 3]>,
}

/// `EntityComponentFireIgniter`: the sphere an item lights when one of its fire paths fires.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Igniter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub falloff_exponent: Option<f64>,
}

/// `SHostExplosionEffect` in an item's misfire list (power plants). Not a fire path: the
/// countdown ends in the host ship exploding.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CriticalExplosion {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chance: Option<f64>,
    /// Seconds from critical malfunction to explosion.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub countdown: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_cancel_ratio: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Explosion {
    pub damage: Map<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_radius: Option<f64>,
    /// `ExplosionParams.minPhysRadius` / `maxPhysRadius`: the radii of the physics push.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_phys_radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_phys_radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressure: Option<f64>,
    /// `None`, `Self` or `Team`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub friendly_fire: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hit_type: Option<String>,
    /// Death explosions only: the owner's `SHealthComponentParams.ExplosionDelayTime`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay: Option<f64>,
    /// Death explosions only: the owner's `ExplosionRandomDelayRange`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub random_delay: Option<f64>,
}

impl Explosion {
    fn thermal(&self) -> bool {
        truthy(num(self.damage.get("thermal")))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Misfire {
    pub fire_by_level: Vec<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger: Option<Map<String, Value>>,
    pub window: Range,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Overheat {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Temperature {
    pub enabled: bool,
    pub cooling_equalization_rate: f64,
    pub temperature_difference: f64,
    pub heat_gen: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_cooling_temperature: Option<f64>,
}

/// `EntityTemperature.coolingEqualizationParams` of an item, either form.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Cooling {
    /// `_Type_`: `rateAtDifference` or `multiplier` (an unknown struct keeps its type).
    pub form: String,
    /// `coolingEqualizationMultiplier`, multiplier form only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiplier: Option<f64>,
}

/// One `EntityTemperatureResourceHeatGeneration`: heat made in a resource state.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HeatGen {
    /// Name of the `ItemResourceState` the entry points at.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    /// `baselineTemperatureChange`.
    pub value: f64,
}

/// One `triggerConditions[]` entry of `EntityComponentMisfireParams`, with its struct type.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MisfireCondition {
    #[serde(rename = "type")]
    pub ty: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub degradation: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heat: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distortion: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub critical_conditions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub functionality_min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_time_for_trigger: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mean_time_for_condition: Option<f64>,
    /// Struct types of the effects `misfireArray` points at.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effects: Option<Vec<String>>,
    /// `misfireArray` entries that are null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub null_effects: Option<usize>,
}

/// One weighted pick of a misfire level.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MisfirePick {
    pub weight: f64,
    /// Struct types of the effects the pick points at.
    pub effects: Vec<String>,
}

/// One `misfires[]` entry.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MisfireEffect {
    #[serde(rename = "type")]
    pub ty: String,
    /// Whether any level pick or trigger condition points at this effect.
    pub referenced: bool,
    /// `SLegacyMisfireEventParams.uiSeverity`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regen_reduction_ratio: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_reduction_ratio: Option<f64>,
}

/// The whole `EntityComponentMisfireParams` chain of an item, fire effect or not.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MisfireParams {
    pub window: Range,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<MisfireCondition>,
    pub level_count: usize,
    /// Per level, its weighted picks (an empty level is `[]`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub levels: Vec<Vec<MisfirePick>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<MisfireEffect>,
}

/// One `SHealthComponentParams.DeathGasComposition[]` entry (`SGasMass`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DeathGas {
    /// Short name of the `GasParams` record; absent when the record's gas is null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas: Option<String>,
    pub mass: f64,
}

/// One `networkResources[]` entry of `ItemResourceNetworkGlobal`, by position.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkResource {
    pub index: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_key: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub container_resources: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_shared: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affects_item_functionality: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_must_be_online: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerDistribution {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pools_fill_min: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooler_min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pools_proportion: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool_default_weapons: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool_default_engines: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool_default_shields: Option<f64>,
}

/// `ItemResourceNetworkGlobal`: the resource network's constants.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Network {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_power_to_coolant_ratio: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thruster_coolant_multiplier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_base_conversion_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub misfire_repair_grace_period: Option<f64>,
    /// `powerParams.modifiers[].additiveModifier`, in order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub power_modifiers: Vec<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_power_distribution: Option<PowerDistribution>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<NetworkResource>,
}

/// One distinct thruster temperature block and how many thrusters carry it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThermalSet {
    pub count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooling_form: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooling_equalization_multiplier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooling_equalization_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature_difference: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_cooling_temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overheat_enabled: Option<bool>,
    /// The three thresholds as the record holds them, whatever `overheatEnabled` says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overheat: Option<Overheat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub misfire_temperature: Option<Range>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub heat_gen_by_state: Vec<HeatGen>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fire_hazard: Option<bool>,
    /// `signatureParams.enable`: whether temperature makes IR signature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ir_signature_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_parent_room_occupant: Option<bool>,
}

/// The temperature blocks of every ship thruster (`SCItemThrusterParams`), grouped.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ThrusterDefaults {
    pub thrusters: usize,
    /// Distinct blocks, most common first.
    pub sets: Vec<ThermalSet>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FireItem {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_template: Option<bool>,
    #[serde(flatten)]
    pub loc: LocRefs,
    pub record_name: String,
    pub id: String,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage_multipliers: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignite: Option<Vec<IgniteEvent>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub death_explosion: Option<Explosion>,
    /// Detonation on hit of a missile, bomb or mine (its component's `explosionParams`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hit_explosion: Option<Explosion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub misfire: Option<Misfire>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overheat: Option<Overheat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub misfire_temperature: Option<Range>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<Temperature>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub igniter: Option<Igniter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub critical_explosion: Option<CriticalExplosion>,
    /// `EntityTemperature.fireHazard.enable`: whether the item takes part in fire.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fire_hazard: Option<bool>,
    /// `EntityTemperature.enable`: whether the item tracks its own temperature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature_enabled: Option<bool>,
    /// `itemResourceParams.enableOverheat`, true or false, wherever the record has it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overheat_enabled: Option<bool>,
    /// The full misfire chain; `misfire` stays the fire-only view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub misfire_params: Option<MisfireParams>,
    /// Gas released into the room on death.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub death_gas: Option<Vec<DeathGas>>,
    /// The cooling law's form, for every item with a temperature block (`temperature` only
    /// exists for the rate form).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooling: Option<Cooling>,
    /// Every `stateHeatGenerationValues[]` entry, in record order, either cooling form.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub heat_gen_by_state: Vec<HeatGen>,
}

/// The air a room class starts with.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomAir {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressure: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub humidity: Option<f64>,
    /// Short name of the composition record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<String>,
    /// Oxygen parts over all parts of the composition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oxygen_share: Option<f64>,
}

/// A room class with `EntityComponentFireArea`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FireRoom {
    pub record_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combustibility: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repair_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cockpit: Option<bool>,
    /// `lifeSupport.overrideThermalEnergyCorrectionRatePerCubicMetre`, when not zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thermal_correction_override: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub air: Option<RoomAir>,
}

/// A hand extinguisher (`SWeaponActionFireExtinguisherParams`) and its magazine.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Extinguisher {
    pub record_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cone_angle: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_range_strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strength_falloff_distance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_per_second: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detection_range: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detection_temperature: Option<f64>,
    /// `maxAmmoCount` of the weapon's `ammoContainerRecord`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub magazine_capacity: Option<f64>,
    /// `magazineCapacity / agentPerSecond`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spray_seconds: Option<f64>,
}

/// Ammo whose `ignitionChanceOverride` is set (not -1).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnitionOverride {
    pub record_name: String,
    pub chance: f64,
}

/// `perType`: a positional array keyed by damage type.
fn per_type(value: Option<&Value>) -> Option<Map<String, Value>> {
    let list = value?.as_array()?;
    let mut out = Map::new();
    for (i, x) in list.iter().enumerate() {
        if let (Some(n), Some(ty)) = (num(Some(x)), DAMAGE_TYPES.get(i)) {
            out.insert((*ty).to_string(), number(n));
        }
    }
    (!out.is_empty()).then_some(out)
}

/// `String(value ?? "")` without the `_PointsTo_:` prefix.
fn ptr(value: Option<&Value>) -> String {
    let s = match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    };
    s.replacen("_PointsTo_:", "", 1)
}

/// The object elements of an array, or nothing.
fn as_list(value: Option<&Value>) -> impl Iterator<Item = &Map<String, Value>> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
}

/// The first struct of type `ty` anywhere below `value`, depth first.
fn find_struct<'a>(value: &'a Value, ty: &str) -> Option<&'a Map<String, Value>> {
    match value {
        Value::Object(m) => {
            if m.get("_Type_").and_then(Value::as_str) == Some(ty) {
                return Some(m);
            }
            m.values().find_map(|v| find_struct(v, ty))
        }
        Value::Array(a) => a.iter().find_map(|v| find_struct(v, ty)),
        _ => None,
    }
}

/// A record's name without its type prefix.
fn short_of(record: &GameRecord) -> String {
    record
        .name
        .split_once('.')
        .map_or(record.name.as_str(), |(_, rest)| rest)
        .to_string()
}

/// The gases of an `AtmosphericCompositionTemplate`, with each one's share of the total.
fn gas_shares(records: &RecordSet, composition: &GameRecord) -> Vec<GasShare> {
    let entries: Vec<(String, f64)> = as_list(at(&composition.value, "composition.gases"))
        .filter_map(|g| {
            let gas = records
                .follow(g.get("gasParams"))
                .map(short_of)
                .or_else(|| ref_short_name(g.get("gasParams")).map(str::to_string))?;
            Some((gas, num(g.get("parts"))?))
        })
        .collect();
    let total: f64 = entries.iter().map(|(_, p)| p).sum();
    entries
        .into_iter()
        .map(|(gas, parts)| GasShare {
            gas,
            parts,
            share: if total > 0.0 { round_to(parts / total, 1e4) } else { 0.0 },
        })
        .collect()
}

fn smoke_of(v: &Value, records: &RecordSet) -> Option<Smoke> {
    let smoke = at(v, "smoke")?.as_object()?;
    let gases = records
        .follow(smoke.get("defaultSmokeComposition"))
        .map(|c| gas_shares(records, c))
        .unwrap_or_default();
    let particulate = records
        .follow(smoke.get("particulateMatter"))
        .map(|g| Particulate {
            gas: short_of(g),
            fog_density: num(at(&g.value, "fogDensity")),
        });
    let dynamic_part = num(smoke.get("dynamicPart"));
    (dynamic_part.is_some() || !gases.is_empty() || particulate.is_some()).then_some(Smoke {
        dynamic_part,
        gases,
        particulate,
    })
}

pub fn parse_fire_rules(record: &GameRecord, records: &RecordSet) -> FireRules {
    let v = &record.value;
    let n = |k: &str| num(at(v, k));
    FireRules {
        fixed_fps: n("update.fixedFPS"),
        global_ignition_chance_multiplier: n("ignition.globalIgnitionChanceMultiplier"),
        global_flash_ignition_threshold_multiplier: n(
            "ignition.globalFlashIgnitionThresholdMultiplier",
        ),
        explosion_chance_multiplier: per_type(at(v, "ignition.explosionChanceMultiplier")),
        projectile_chance_multiplier: per_type(at(v, "ignition.projectileChanceMultiplier")),
        collision_chance_multiplier: per_type(at(v, "ignition.collisionChanceMultiplier")),
        fallback_chance_multiplier: per_type(at(v, "ignition.fallbackChanceMultiplier")),
        damage_type_ignition_modifiers: per_type(at(v, "ignition.damageTypeIgnitionModifiers")),
        oxygen_pressure_range: Range {
            min: n("propagation.oxygenPressureRange.minimum"),
            max: n("propagation.oxygenPressureRange.maximum"),
        },
        fire_mass_threshold: n("propagation.fireMassThreshold"),
        maximum_radiation_radius: n("propagation.maximumRadiationRadius"),
        maximum_convection_distance: n("propagation.maximumConvectionDistance"),
        standard_convection_temperature: n("propagation.standardConvectionTemperature"),
        room_connector_ignite_threshold: n("roomConnector.igniteThreshold"),
        damage_to_players: DamageToPlayers {
            minimum_damage_temperature: n("damageToHealth.minimumDamageTemperature"),
            base_damage: n("damageToHealth.baseDamage"),
            reference_health: n("damageToHealth.referenceHealth"),
            curve_angle: n("damageToHealth.curveAngle"),
            curve_offset: n("damageToHealth.curveOffset"),
        },
        extinguishing: Extinguishing {
            oxygen_reduction: n("extinguishing.oxygenReduction"),
            heat_transfer_multiplier: n("extinguishing.heatTransferMultiplier"),
            radiation_absorption: n("extinguishing.radiationAbsorption"),
        },
        radiative_factor: n("propagation.radiativeFactor"),
        minimum_heat_intensity_output: n("propagation.minimumHeatIntensityOutput"),
        surface_area_burn_rate_curve_voxels: n("propagation.surfaceAreaBurnRateCurveVoxels"),
        surface_area_burn_rate_curve_entities: n("propagation.surfaceAreaBurnRateCurveEntities"),
        room_connector_max_volume_radius: n("roomConnector.maxVolumeRadius"),
        max_heat_release_rate: n("lightParams.maxHeatReleaseRate"),
        maximum_smoke_emission: n("defaultEffects.maximumSmokeEmission"),
        smoke: smoke_of(v, records),
    }
}

/// An ExplosionParams struct, or `None` when it deals no damage.
pub fn parse_explosion(value: Option<&Value>) -> Option<Explosion> {
    let damage = damage_type_map(at_opt(value, "damage"))?;
    let dealt: Map<String, Value> = damage
        .into_iter()
        .filter(|(_, x)| x.as_f64() != Some(0.0))
        .collect();
    if dealt.is_empty() {
        return None;
    }
    let text = |k: &str| str_(at_opt(value, k)).map(str::to_string);
    Some(Explosion {
        damage: dealt,
        min_radius: num(at_opt(value, "minRadius")),
        max_radius: num(at_opt(value, "maxRadius")),
        min_phys_radius: num(at_opt(value, "minPhysRadius")),
        max_phys_radius: num(at_opt(value, "maxPhysRadius")),
        pressure: num(at_opt(value, "pressure")),
        friendly_fire: text("friendlyFire"),
        hit_type: text("hitType"),
        delay: None,
        random_delay: None,
    })
}

/// A death explosion with its owner's delay fields (`SHealthComponentParams`).
fn death_explosion_of(health: Option<&Map<String, Value>>) -> Option<Explosion> {
    let mut e = parse_explosion(at_c(health, "DeathExplosionParams"))?;
    e.delay = num(at_c(health, "ExplosionDelayTime"));
    e.random_delay = num(at_c(health, "ExplosionRandomDelayRange"));
    Some(e)
}

fn ignite_events(record: &GameRecord) -> Vec<IgniteEvent> {
    let mut out = Vec::new();
    let machines = components(record).filter(|c| {
        c.get("_Type_").and_then(Value::as_str) == Some("SInteractionStateMachineParams")
    });
    for machine in machines {
        for state_type in as_list(machine.get("StateTypes")) {
            let mut below: HashMap<String, Option<f64>> = HashMap::new();
            for m in as_list(state_type.get("StateModifiers")) {
                for range in as_list(m.get("stateRanges")) {
                    below.insert(ptr(range.get("state")), num(range.get("max")));
                }
            }
            for state in as_list(state_type.get("States")) {
                for ev in as_list(state.get("EnterEventDispatchers")) {
                    if ev.get("_Type_").and_then(Value::as_str) != Some("FireHazardIgniteEvent") {
                        continue;
                    }
                    out.push(IgniteEvent {
                        state: str_(state.get("StateName")).unwrap_or_default().to_string(),
                        below_health_ratio: below
                            .get(&ptr(state.get("_Pointer_")))
                            .copied()
                            .flatten(),
                        chance: num(ev.get("ignitionChance")).unwrap_or(0.0) / 100.0,
                        strength: num(ev.get("ignitionStrength")),
                        radius: num(ev.get("ignitionRadius")),
                        offset: {
                            let axis = |k: &str| num(at_opt(ev.get("offset"), k)).unwrap_or(0.0);
                            let o = [axis("x"), axis("y"), axis("z")];
                            o.iter().any(|x| *x != 0.0).then_some(o)
                        },
                    });
                }
            }
        }
    }
    out
}

fn misfire_of(record: &GameRecord) -> Option<Misfire> {
    let params = component(record, "EntityComponentMisfireParams")?;
    let fire: Vec<String> = as_list(params.get("misfires"))
        .filter(|m| m.get("_Type_").and_then(Value::as_str) == Some("SFireMisfireEffect"))
        .map(|m| ptr(m.get("_Pointer_")))
        .collect();
    if fire.is_empty() {
        return None;
    }
    let weight = |p: &Map<String, Value>| num(p.get("weight")).unwrap_or(0.0);
    let fire_by_level = as_list(params.get("misfireLevels"))
        .map(|level| {
            let picks: Vec<_> = as_list(level.get("misfireProbabilityArray")).collect();
            let total: f64 = picks.iter().map(|p| weight(p)).sum();
            let fires: f64 = picks
                .iter()
                .filter(|p| {
                    p.get("misfireArray")
                        .and_then(Value::as_array)
                        .is_some_and(|a| a.iter().any(|x| fire.contains(&ptr(Some(x)))))
                })
                .map(|p| weight(p))
                .sum();
            if total > 0.0 {
                round_to(fires / total, 1e4)
            } else {
                0.0
            }
        })
        .collect();
    let first = as_list(params.get("triggerConditions")).next();
    let mut trigger = Map::new();
    for key in ["degradation", "damage", "heat", "distortion"] {
        if let Some(n) = num(first.and_then(|f| f.get(key))) {
            trigger.insert(key.into(), number(n));
        }
    }
    Some(Misfire {
        fire_by_level,
        trigger: (!trigger.is_empty()).then_some(trigger),
        window: Range {
            min: num(params.get("minWindowLength")),
            max: num(params.get("maxWindowLength")),
        },
    })
}

fn temperature_of(record: &GameRecord) -> (Option<Overheat>, Option<Range>, Option<Temperature>) {
    let comp = component(record, "SEntityPhysicsControllerParams");
    let Some(t) = at_c(comp, "PhysType.temperature").filter(|t| t.is_object() || t.is_array())
    else {
        return (None, None, None);
    };
    let res = at(t, "itemResourceParams");
    let overheat = js_truthy(at_opt(res, "enableOverheat")).then(|| Overheat {
        warning: num(at_opt(res, "overheatWarningTemperature")),
        at: num(at_opt(res, "overheatTemperature")),
        recovery: num(at_opt(res, "overheatRecoveryTemperature")),
    });
    let mis_max = num(at(t, "misfireTemperatureRange.maximum"));
    let misfire_temperature = truthy(mis_max).then(|| Range {
        min: num(at(t, "misfireTemperatureRange.minimum")),
        max: mis_max,
    });
    let rate = num(at(t, "coolingEqualizationParams.coolingEqualizationRate"));
    let diff = num(at(t, "coolingEqualizationParams.temperatureDifference"));
    let temperature = match (rate, diff) {
        (Some(rate), Some(diff)) if truthy(Some(rate)) && truthy(Some(diff)) => {
            // One entry per state (a quantum drive's Online and Travelling); only one is
            // active, so the max.
            let heat = as_list(at_opt(res, "stateHeatGenerationValues"))
                .map(|h| num(h.get("baselineTemperatureChange")).unwrap_or(0.0))
                .fold(0.0_f64, f64::max);
            Some(Temperature {
                enabled: js_truthy(at(t, "enable")),
                cooling_equalization_rate: rate,
                temperature_difference: diff,
                heat_gen: round_to(heat, 1e4),
                min_cooling_temperature: num(at_opt(res, "minCoolingTemperature")),
            })
        }
        _ => None,
    };
    (overheat, misfire_temperature, temperature)
}

/// `coolingEqualizationParams._Type_` as a short form name; an unknown struct keeps its type.
fn cooling_form(t: &Value) -> Option<String> {
    let ty = str_(at(t, "coolingEqualizationParams._Type_"))?;
    Some(
        match ty {
            "CoolingEqualizationRateAtTemperatureDifference" => "rateAtDifference",
            "CoolingEqualizationMultiplier" => "multiplier",
            other => other,
        }
        .to_string(),
    )
}

/// A record's `PhysType.temperature` block, when it is an object.
fn temperature_block(record: &GameRecord) -> Option<&Value> {
    let comp = component(record, "SEntityPhysicsControllerParams");
    at_c(comp, "PhysType.temperature").filter(|t| t.is_object())
}

/// `cooling`: the form of the cooling law and, for the multiplier form, its multiplier.
fn cooling_of(record: &GameRecord) -> Option<Cooling> {
    let t = temperature_block(record)?;
    Some(Cooling {
        form: cooling_form(t)?,
        multiplier: num(at(
            t,
            "coolingEqualizationParams.coolingEqualizationMultiplier",
        )),
    })
}

/// Item-level `heatGenByState`, whatever the cooling form.
fn item_heat_gen(record: &GameRecord) -> Vec<HeatGen> {
    temperature_block(record).map_or_else(Vec::new, |t| heat_gen_by_state(record, t))
}

/// `ItemResourceComponentParams.states[]` names by `_Pointer_`.
fn state_names(record: &GameRecord) -> HashMap<String, String> {
    as_list(at_c(
        component(record, "ItemResourceComponentParams"),
        "states",
    ))
    .filter_map(|s| {
        let p = ptr(s.get("_Pointer_"));
        (!p.is_empty()).then(|| (p, str_(s.get("name")).unwrap_or_default().to_string()))
    })
    .collect()
}

/// `stateHeatGenerationValues[]` with each state pointer resolved to the state's name.
fn heat_gen_by_state(record: &GameRecord, t: &Value) -> Vec<HeatGen> {
    let names = state_names(record);
    as_list(at(t, "itemResourceParams.stateHeatGenerationValues"))
        .filter_map(|h| {
            Some(HeatGen {
                state: names.get(&ptr(h.get("state"))).cloned(),
                resource: str_(h.get("resource")).map(str::to_string),
                value: num(h.get("baselineTemperatureChange"))?,
            })
        })
        .collect()
}

/// `itemResourceParams.enableOverheat` of a record's temperature block.
fn overheat_enabled_of(record: &GameRecord) -> Option<bool> {
    let comp = component(record, "SEntityPhysicsControllerParams");
    let t = at_c(comp, "PhysType.temperature").filter(|t| t.is_object())?;
    at(t, "itemResourceParams.enableOverheat").map(|v| js_truthy(Some(v)))
}

/// The struct type of every `misfires[]` entry by `_Pointer_`.
fn misfire_effect_types(params: &Map<String, Value>) -> HashMap<String, String> {
    as_list(params.get("misfires"))
        .filter_map(|m| {
            let p = ptr(m.get("_Pointer_"));
            (!p.is_empty()).then(|| {
                (
                    p,
                    str_(m.get("_Type_")).unwrap_or_default().to_string(),
                )
            })
        })
        .collect()
}

/// Effect types a `misfireArray` points at, and how many of its entries are null.
fn pointed_effects(array: Option<&Value>, types: &HashMap<String, String>) -> (Vec<String>, usize) {
    let mut effects = Vec::new();
    let mut nulls = 0;
    for x in array.and_then(Value::as_array).into_iter().flatten() {
        if x.is_null() {
            nulls += 1;
        } else if let Some(t) = types.get(&ptr(Some(x))) {
            effects.push(t.clone());
        }
    }
    (effects, nulls)
}

/// `misfireParams`: the full misfire chain, or `None` when the component is absent or an
/// empty shell (no condition, level or effect).
fn misfire_params_of(record: &GameRecord) -> Option<MisfireParams> {
    let params = component(record, "EntityComponentMisfireParams")?;
    let types = misfire_effect_types(params);
    let mut pointed: Vec<String> = Vec::new();
    let conditions: Vec<MisfireCondition> = as_list(params.get("triggerConditions"))
        .map(|c| {
            let n = |k: &str| num(c.get(k));
            let critical = c.get("criticalConditions").and_then(Value::as_array).map(|a| {
                a.iter()
                    .filter_map(|x| str_(Some(x)).map(str::to_string))
                    .collect()
            });
            let has_array = c.get("misfireArray").is_some_and(Value::is_array);
            let (effects, nulls) = pointed_effects(c.get("misfireArray"), &types);
            for x in c.get("misfireArray").and_then(Value::as_array).into_iter().flatten() {
                pointed.push(ptr(Some(x)));
            }
            MisfireCondition {
                ty: str_(c.get("_Type_")).unwrap_or_default().to_string(),
                degradation: n("degradation"),
                damage: n("damage"),
                heat: n("heat"),
                distortion: n("distortion"),
                critical_conditions: critical,
                functionality_min: n("functionalityMin"),
                min_time_for_trigger: n("minTimeForTrigger"),
                mean_time_for_condition: n("meanTimeForCondition"),
                effects: has_array.then_some(effects),
                null_effects: (nulls > 0).then_some(nulls),
            }
        })
        .collect();
    let levels: Vec<Vec<MisfirePick>> = as_list(params.get("misfireLevels"))
        .map(|level| {
            as_list(level.get("misfireProbabilityArray"))
                .map(|p| {
                    for x in p.get("misfireArray").and_then(Value::as_array).into_iter().flatten() {
                        pointed.push(ptr(Some(x)));
                    }
                    MisfirePick {
                        weight: num(p.get("weight")).unwrap_or(0.0),
                        effects: pointed_effects(p.get("misfireArray"), &types).0,
                    }
                })
                .collect()
        })
        .collect();
    let effects: Vec<MisfireEffect> = as_list(params.get("misfires"))
        .map(|m| {
            let p = ptr(m.get("_Pointer_"));
            MisfireEffect {
                ty: str_(m.get("_Type_")).unwrap_or_default().to_string(),
                referenced: !p.is_empty() && pointed.contains(&p),
                severity: str_(m.get("uiSeverity")).map(str::to_string),
                duration: num(m.get("duration")),
                regen_reduction_ratio: num(at_c(Some(m), "itemParams.regenReductionRatio")),
                health_reduction_ratio: num(at_c(Some(m), "itemParams.healthReductionRatio")),
            }
        })
        .collect();
    if conditions.is_empty() && levels.is_empty() && effects.is_empty() {
        return None;
    }
    Some(MisfireParams {
        window: Range {
            min: num(params.get("minWindowLength")),
            max: num(params.get("maxWindowLength")),
        },
        conditions,
        level_count: levels.len(),
        levels,
        effects,
    })
}

/// `DeathGasComposition[]` of an item's health component, gas joined to its record.
fn death_gas_of(record: &GameRecord, records: &RecordSet) -> Option<Vec<DeathGas>> {
    let health = component(record, "SHealthComponentParams");
    let out: Vec<DeathGas> = as_list(at_c(health, "DeathGasComposition"))
        .filter_map(|g| {
            let gas = g.get("Gas").filter(|x| !x.is_null());
            Some(DeathGas {
                gas: gas.and_then(|x| {
                    records
                        .follow(Some(x))
                        .map(short_of)
                        .or_else(|| ref_short_name(Some(x)).map(str::to_string))
                }),
                mass: num(g.get("Mass"))?,
            })
        })
        .collect();
    (!out.is_empty()).then_some(out)
}

/// `ItemResourceNetworkGlobal` → `network`.
pub fn parse_network(record: &GameRecord) -> Network {
    let v = &record.value;
    let n = |k: &str| num(at(v, k));
    let d = |k: &str| num(at(v, &format!("defaultPowerDistributionParams.{k}")));
    let dist = PowerDistribution {
        pools_fill_min: at(v, "defaultPowerDistributionParams.powerDistPoolsFillMin")
            .and_then(Value::as_bool),
        cooler_min: d("powerDistCoolerMin"),
        pools_proportion: d("powerDistPoolsProportion"),
        pool_default_weapons: d("poolDefaultWeapons"),
        pool_default_engines: d("poolDefaultEngines"),
        pool_default_shields: d("poolDefaultShields"),
    };
    let resources = at(v, "networkResources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(index, r)| {
            let r = r.as_object()?;
            let flag = |k: &str| r.get(k).and_then(Value::as_bool);
            Some(NetworkResource {
                index,
                name_key: str_(r.get("name")).map(|s| s.trim_start_matches('@').to_string()),
                container_resources: r
                    .get("containerResources")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|c| ref_short_name(Some(c)).map(str::to_string))
                    .collect(),
                is_shared: flag("isShared"),
                affects_item_functionality: flag("affectsItemFunctionality"),
                item_must_be_online: flag("itemMustBeOnline"),
            })
        })
        .collect();
    Network {
        max_power_to_coolant_ratio: n("maxPowerToCoolantRatio"),
        thruster_coolant_multiplier: n("thrusterCoolantMultiplier"),
        power_base_conversion_rate: n("powerBaseConversionRate"),
        misfire_repair_grace_period: n("misfireRepairGracePeriod"),
        power_modifiers: as_list(at(v, "powerParams.modifiers"))
            .filter_map(|m| num(m.get("additiveModifier")))
            .collect(),
        default_power_distribution: (dist != PowerDistribution::default()).then_some(dist),
        resources,
    }
}

/// A thruster's temperature block as one comparable set (count 1).
fn thermal_set(record: &GameRecord) -> Option<ThermalSet> {
    let t = temperature_block(record)?;
    let res = at(t, "itemResourceParams");
    let flag = |v: Option<&Value>| v.map(|v| js_truthy(Some(v)));
    let overheat = Overheat {
        warning: num(at_opt(res, "overheatWarningTemperature")),
        at: num(at_opt(res, "overheatTemperature")),
        recovery: num(at_opt(res, "overheatRecoveryTemperature")),
    };
    let misfire = Range {
        min: num(at(t, "misfireTemperatureRange.minimum")),
        max: num(at(t, "misfireTemperatureRange.maximum")),
    };
    Some(ThermalSet {
        count: 1,
        enabled: flag(at(t, "enable")),
        cooling_form: cooling_form(t),
        cooling_equalization_multiplier: num(at(
            t,
            "coolingEqualizationParams.coolingEqualizationMultiplier",
        )),
        cooling_equalization_rate: num(at(t, "coolingEqualizationParams.coolingEqualizationRate")),
        temperature_difference: num(at(t, "coolingEqualizationParams.temperatureDifference")),
        min_cooling_temperature: num(at_opt(res, "minCoolingTemperature")),
        overheat_enabled: flag(at_opt(res, "enableOverheat")),
        overheat: (overheat != Overheat::default()).then_some(overheat),
        misfire_temperature: (misfire != Range::default()).then_some(misfire),
        heat_gen_by_state: heat_gen_by_state(record, t),
        fire_hazard: flag(at(t, "fireHazard.enable")),
        ir_signature_enabled: flag(at(t, "signatureParams.enable")),
        use_parent_room_occupant: flag(at(t, "useParentRoomOccupant")),
    })
}

/// The whole raw temperature block as a comparable string: `_Pointer_` keys dropped, each
/// heat entry's `state` pointer replaced by the state's name, any other pointer reduced to a
/// marker. Two thrusters share a set only when every field of the block matches, published
/// or not.
fn thermal_key(record: &GameRecord, t: &Value) -> String {
    fn strip(v: &Value) -> Value {
        match v {
            Value::Object(m) => Value::Object(
                m.iter()
                    .filter(|(k, _)| k.as_str() != "_Pointer_")
                    .map(|(k, v)| (k.clone(), strip(v)))
                    .collect(),
            ),
            Value::Array(a) => Value::Array(a.iter().map(strip).collect()),
            Value::String(s) if s.starts_with("_PointsTo_:") => Value::String("_PointsTo_".into()),
            other => other.clone(),
        }
    }
    let names = state_names(record);
    let mut block = strip(t);
    if let Some(list) = block
        .pointer_mut("/itemResourceParams/stateHeatGenerationValues")
        .and_then(Value::as_array_mut)
    {
        let raw = as_list(at(t, "itemResourceParams.stateHeatGenerationValues"));
        for (entry, src) in list.iter_mut().zip(raw) {
            if let Some(m) = entry.as_object_mut() {
                let name = names.get(&ptr(src.get("state"))).cloned();
                m.insert("state".into(), name.map_or(Value::Null, Value::String));
            }
        }
    }
    block.to_string()
}

/// `thrusterDefaults`: the distinct temperature blocks of the ship thrusters, with counts.
/// Grouped on the whole raw block (`thermal_key`); most common first, ties in key order.
fn thruster_defaults<'a>(records: impl Iterator<Item = &'a GameRecord>) -> Option<ThrusterDefaults> {
    let mut sets: Vec<(String, ThermalSet)> = Vec::new();
    for record in records.filter(|r| component(r, "SCItemThrusterParams").is_some()) {
        let (Some(t), Some(set)) = (temperature_block(record), thermal_set(record)) else {
            continue;
        };
        let key = thermal_key(record, t);
        match sets.iter_mut().find(|(k, _)| *k == key) {
            Some((_, s)) => s.count += 1,
            None => sets.push((key, set)),
        }
    }
    if sets.is_empty() {
        return None;
    }
    sets.sort_by(|(ka, a), (kb, b)| b.count.cmp(&a.count).then_with(|| ka.cmp(kb)));
    let sets: Vec<ThermalSet> = sets.into_iter().map(|(_, s)| s).collect();
    Some(ThrusterDefaults {
        thrusters: sets.iter().map(|s| s.count).sum(),
        sets,
    })
}

fn igniter_of(record: &GameRecord) -> Option<Igniter> {
    let c = component(record, "EntityComponentFireIgniter")?;
    Some(Igniter {
        strength: num(c.get("strength")),
        radius: num(at_c(Some(c), "shape.radius")),
        falloff_exponent: num(at_c(Some(c), "shape.falloffExponent")),
    })
}

fn critical_explosion_of(record: &GameRecord) -> Option<CriticalExplosion> {
    let params = component(record, "EntityComponentMisfireParams")?;
    let e = as_list(params.get("misfires"))
        .find(|m| m.get("_Type_").and_then(Value::as_str) == Some("SHostExplosionEffect"))?;
    Some(CriticalExplosion {
        chance: num(e.get("explosionChance")),
        countdown: num(e.get("explosionCountdown")),
        health_cancel_ratio: num(e.get("healthCancelRatio")),
    })
}

/// `(EntityTemperature.enable, fireHazard.enable)` of a record's physics controller.
fn fire_flags(record: &GameRecord) -> (Option<bool>, Option<bool>) {
    let comp = component(record, "SEntityPhysicsControllerParams");
    let Some(t) = at_c(comp, "PhysType.temperature").filter(|t| t.is_object()) else {
        return (None, None);
    };
    (
        at(t, "enable").map(|v| js_truthy(Some(v))),
        at(t, "fireHazard.enable").map(|v| js_truthy(Some(v))),
    )
}

fn damage_multipliers(record: &GameRecord) -> Option<Map<String, Value>> {
    let table = at_c(
        component(record, "SHealthComponentParams"),
        "DamageResistances",
    )?
    .as_object()?;
    let mut out = Map::new();
    for (key, entry) in table {
        let word = key
            .strip_suffix("Resistance")
            .filter(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
        if let (Some(w), Some(x)) = (word, num(at(entry, "Multiplier"))) {
            out.insert(w.to_lowercase(), number(x));
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Where ship items live; only these become `items[]`.
const SHIP_ITEMS: &str = "entities/scitem/ships/";

/// Item types listed whatever their fire path, when they have health or a death explosion.
const FUEL_TANK_TYPES: &[&str] = &["FuelTank", "QuantumFuelTank", "ExternalFuelTank"];

/// Explosive item types and the component holding their `explosionParams`.
const EXPLOSIVES: &[(&str, &str)] = &[
    ("Missile", "SCItemMissileParams"),
    ("Bomb", "SCItemBombParams"),
    ("SpaceMine", "SCItemSpaceMineParams"),
];

/// `hitExplosion`: an explosive's detonation on hit, or `None` when it deals no damage.
fn hit_explosion(record: &GameRecord, ty: Option<&str>) -> Option<Explosion> {
    let (_, params) = EXPLOSIVES.iter().find(|(t, _)| Some(*t) == ty)?;
    parse_explosion(at_c(component(record, params), "explosionParams"))
}

pub fn parse_fire_item(record: &GameRecord, localization: &Localization) -> Option<FireItem> {
    let ty = str_(attach_def(record).get("Type"));
    let ignite = ignite_events(record);
    let health = component(record, "SHealthComponentParams");
    let death_explosion = death_explosion_of(health);
    let hit_explosion = hit_explosion(record, ty);
    let misfire = misfire_of(record);
    let misfire_params = misfire_params_of(record);
    let igniter = igniter_of(record);
    let (overheat, misfire_temperature, temperature) = temperature_of(record);
    let health_points = num(at_c(health, "Health"));
    let (temperature_enabled, fire_hazard) = fire_flags(record);
    let damageable_tank = ty.is_some_and(|t| FUEL_TANK_TYPES.contains(&t))
        && (health_points.is_some() || death_explosion.is_some());
    if ignite.is_empty()
        && !death_explosion.as_ref().is_some_and(Explosion::thermal)
        && misfire.is_none()
        && misfire_params.is_none()
        && hit_explosion.is_none()
        && igniter.is_none()
        && !damageable_tank
    {
        return None;
    }
    let identity = item_identity(record, localization);
    Some(FireItem {
        name: identity.name,
        is_template: identity.is_template,
        loc: identity.loc,
        record_name: record.name.clone(),
        id: record.id.clone(),
        ty: identity.ty,
        sub_type: identity.sub_type,
        size: identity.size,
        grade: identity.grade,
        manufacturer: identity.manufacturer,
        health: health_points,
        damage_multipliers: damage_multipliers(record),
        ignite: (!ignite.is_empty()).then_some(ignite),
        death_explosion,
        hit_explosion,
        misfire,
        overheat,
        misfire_temperature,
        temperature,
        igniter,
        critical_explosion: critical_explosion_of(record),
        fire_hazard,
        temperature_enabled,
        overheat_enabled: overheat_enabled_of(record),
        misfire_params,
        death_gas: None,
        cooling: cooling_of(record),
        heat_gen_by_state: item_heat_gen(record),
    })
}

/// A room class that can burn, with the air its atmosphere container starts with.
pub fn parse_fire_room(record: &GameRecord, records: &RecordSet) -> Option<FireRoom> {
    let area = component(record, "EntityComponentFireArea")?;
    let atmo = component(record, "SEntityComponentAtmosphereContainerParams");
    let state = records.follow(at_c(atmo, "state.stateTemplate"));
    let composition = records.follow(at_c(atmo, "atmosphericComposition.compositionRecord"));
    let air = RoomAir {
        pressure: state.and_then(|s| num(at(&s.value, "state.pressure"))),
        temperature: state.and_then(|s| num(at(&s.value, "state.temperature"))),
        humidity: state.and_then(|s| num(at(&s.value, "state.humidity"))),
        composition: composition.map(short_of),
        oxygen_share: composition.and_then(|c| {
            gas_shares(records, c)
                .into_iter()
                .find(|g| g.gas == "Oxygen")
                .map(|g| g.share)
        }),
    };
    Some(FireRoom {
        record_name: record.name.clone(),
        combustibility: num(area.get("combustibility")),
        repair_rate: num(area.get("repairRate")),
        cockpit: at_c(atmo, "lifeSupport.isCockpitAtmosphere").map(|v| js_truthy(Some(v))),
        thermal_correction_override: num(at_c(
            atmo,
            "lifeSupport.overrideThermalEnergyCorrectionRatePerCubicMetre",
        ))
        .filter(|x| *x != 0.0),
        air: (air != RoomAir::default()).then_some(air),
    })
}

/// A hand extinguisher: its spray action and the capacity of its magazine.
pub fn parse_extinguisher(record: &GameRecord, records: &RecordSet) -> Option<Extinguisher> {
    let a = find_struct(&record.value, "SWeaponActionFireExtinguisherParams")?;
    let n = |k: &str| num(a.get(k));
    let magazine_capacity = find_struct(&record.value, "SCItemWeaponComponentParams")
        .and_then(|w| records.follow(w.get("ammoContainerRecord")))
        .and_then(|m| find_struct(&m.value, "SAmmoContainerComponentParams"))
        .and_then(|c| num(c.get("maxAmmoCount")));
    let agent_per_second = n("ammoPerSecond");
    Some(Extinguisher {
        record_name: record.name.clone(),
        range: n("extinguishingRange"),
        cone_angle: n("coneAngle"),
        min_radius: n("minRadius"),
        max_radius: n("maxRadius"),
        strength: n("extinguishStrength"),
        max_range_strength: n("maxRangeExtinguishStrength"),
        strength_falloff_distance: n("extinguishStrengthFalloffDistance"),
        agent_per_second,
        detection_range: n("fireDetectionRange"),
        detection_temperature: n("aimFireDetectionTemperature"),
        magazine_capacity,
        spray_seconds: match (magazine_capacity, agent_per_second) {
            (Some(c), Some(r)) if r > 0.0 => Some(round_to(c / r, 1e2)),
            _ => None,
        },
    })
}

/// Whether a record sits under `folder` (lower-case path below the records root).
fn under(record: &GameRecord, folder: &str) -> bool {
    record.record_path.to_lowercase().contains(folder)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Summary {
    rules: usize,
    items: usize,
    with_ignite_roll: usize,
    with_thermal_death_explosion: usize,
    with_fire_misfire: usize,
    with_hit_explosion: usize,
    with_igniter: usize,
    with_critical_explosion: usize,
    rooms: usize,
    extinguishers: usize,
    /// Ship items that track temperature with the fire flag off, by `AttachDef.Type`.
    fire_hazard_off_by_type: Map<String, Value>,
    /// Cargo boxes (carryables of type `Cargo`) with temperature and the fire flag on.
    burnable_cargo: usize,
    /// Ammo with an `ignitionChanceOverride` other than -1.
    bullet_ignition_overrides: usize,
    by_type: Map<String, Value>,
    with_misfire_params: usize,
    with_death_gas: usize,
}

impl Domain for Fire {
    fn name(&self) -> &'static str {
        "game-fire"
    }
    fn schema_version(&self) -> u32 {
        1
    }

    fn description(&self) -> &'static str {
        "Fire-hazard rules (ignition by damage type, oxygen, spread, room heat) and what makes each ship item start a fire: ignite rolls on death, thermal death explosions, fire misfires, overheat and misfire temperatures; also fuel tanks, the hit detonation of missiles, bombs and mines, each item's igniter and fire flags, the power-plant countdown to the ship exploding, the room classes that can burn with their air, smoke gases and the hand extinguisher."
    }

    fn filters(&self) -> &'static [&'static str] {
        &[
            "**/roomsystem/firehazard/**",
            "**/roomsystem/gascompositiontemplates/**",
            "**/roomsystem/gasparams/**",
            "**/roomsystem/atmospherestatetemplates/**",
            "**/entities/roomsystem/**",
            "**/entities/scitem/ships/**",
            "**/entities/scitem/weapons/**",
            "**/entities/scitem/carryables/**",
            "**/ammoparams/**",
            "**/itemresourcenetwork/**",
        ]
    }

    fn needs_localization(&self) -> bool {
        true
    }

    fn parse(&self, ctx: &ParseContext<'_>) -> Result<Map<String, Value>, DomainError> {
        let rules = ctx
            .records
            .iter()
            .find(|r| r.ty == "FireHazardGlobalParams");
        let mut items: Vec<FireItem> = ctx
            .records
            .iter()
            .filter(|r| r.ty == "EntityClassDefinition" && under(r, SHIP_ITEMS))
            .filter_map(|r| {
                parse_fire_item(r, ctx.localization).map(|mut i| {
                    i.death_gas = death_gas_of(r, ctx.records);
                    i
                })
            })
            .collect();
        items.sort_by(|a, b| {
            locale_compare(a.ty.as_deref().unwrap_or(""), b.ty.as_deref().unwrap_or(""))
                .then_with(|| {
                    let d = a.size.unwrap_or(0.0) - b.size.unwrap_or(0.0);
                    d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| locale_compare(&a.record_name, &b.record_name))
        });
        let entities = || ctx.records.iter().filter(|r| r.ty == "EntityClassDefinition");
        let mut rooms: Vec<FireRoom> = entities()
            .filter(|r| under(r, "entities/roomsystem/"))
            .filter_map(|r| parse_fire_room(r, ctx.records))
            .collect();
        rooms.sort_by(|a, b| locale_compare(&a.record_name, &b.record_name));
        let mut extinguishers: Vec<Extinguisher> = entities()
            .filter(|r| under(r, "entities/scitem/weapons/"))
            .filter_map(|r| parse_extinguisher(r, ctx.records))
            .collect();
        extinguishers.sort_by(|a, b| locale_compare(&a.record_name, &b.record_name));
        let mut ignition_overrides: Vec<IgnitionOverride> = ctx
            .records
            .iter()
            .filter(|r| r.ty == "AmmoParams")
            .filter_map(|r| {
                let chance = num(at(&r.value, "projectileParams.ignitionChanceOverride"))?;
                (chance != -1.0).then(|| IgnitionOverride {
                    record_name: r.name.clone(),
                    chance,
                })
            })
            .collect();
        ignition_overrides.sort_by(|a, b| locale_compare(&a.record_name, &b.record_name));
        let mut fire_hazard_off_by_type = Map::new();
        for r in entities().filter(|r| under(r, SHIP_ITEMS)) {
            if fire_flags(r) == (Some(true), Some(false)) {
                let key = str_(attach_def(r).get("Type")).unwrap_or("unknown").to_string();
                let n = fire_hazard_off_by_type
                    .get(&key)
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                fire_hazard_off_by_type.insert(key, Value::from(n + 1));
            }
        }
        let burnable_cargo = entities()
            .filter(|r| under(r, "entities/scitem/carryables/"))
            .filter(|r| str_(attach_def(r).get("Type")) == Some("Cargo"))
            .filter(|r| fire_flags(r) == (Some(true), Some(true)))
            .count();
        let mut by_type = Map::new();
        for i in &items {
            let key = i.ty.clone().unwrap_or_else(|| "unknown".into());
            let n = by_type.get(&key).and_then(Value::as_u64).unwrap_or(0);
            by_type.insert(key, Value::from(n + 1));
        }
        let summary = Summary {
            rules: usize::from(rules.is_some()),
            items: items.len(),
            with_ignite_roll: items.iter().filter(|i| i.ignite.is_some()).count(),
            with_thermal_death_explosion: items
                .iter()
                .filter(|i| i.death_explosion.as_ref().is_some_and(Explosion::thermal))
                .count(),
            with_fire_misfire: items.iter().filter(|i| i.misfire.is_some()).count(),
            with_hit_explosion: items.iter().filter(|i| i.hit_explosion.is_some()).count(),
            with_igniter: items.iter().filter(|i| i.igniter.is_some()).count(),
            with_critical_explosion: items
                .iter()
                .filter(|i| i.critical_explosion.is_some())
                .count(),
            rooms: rooms.len(),
            extinguishers: extinguishers.len(),
            fire_hazard_off_by_type,
            burnable_cargo,
            bullet_ignition_overrides: ignition_overrides.len(),
            by_type,
            with_misfire_params: items.iter().filter(|i| i.misfire_params.is_some()).count(),
            with_death_gas: items.iter().filter(|i| i.death_gas.is_some()).count(),
        };
        let network = ctx
            .records
            .iter()
            .find(|r| r.ty == "ItemResourceNetworkGlobal")
            .map(parse_network);
        let thrusters = thruster_defaults(entities().filter(|r| under(r, SHIP_ITEMS)));
        let mut body = Map::new();
        if let Some(r) = rules {
            field(&mut body, "rules", &parse_fire_rules(r, ctx.records))?;
        }
        field(&mut body, "items", &items)?;
        if !rooms.is_empty() {
            field(&mut body, "rooms", &rooms)?;
        }
        if !extinguishers.is_empty() {
            field(&mut body, "extinguishers", &extinguishers)?;
        }
        if !ignition_overrides.is_empty() {
            field(&mut body, "ignitionOverrides", &ignition_overrides)?;
        }
        if let Some(n) = &network {
            field(&mut body, "network", n)?;
        }
        if let Some(t) = &thrusters {
            field(&mut body, "thrusterDefaults", t)?;
        }
        field(&mut body, "summary", &summary)?;
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::NoFiles;
    use crate::records::{RecordSet, normalize_record};
    use serde_json::json;

    fn parse(records: Vec<GameRecord>) -> Map<String, Value> {
        let set = RecordSet::new(records);
        let loc = Localization::new();
        DOMAIN
            .parse(&ParseContext::new(&set, &loc, &NoFiles))
            .unwrap()
    }

    fn rec(ty: &str, short: &str, value: Value) -> GameRecord {
        let mut v = value;
        v["_Type_"] = json!(ty);
        normalize_record(
            json!({"_RecordName_": format!("{ty}.{short}"), "_RecordId_": format!("id-{short}"), "_RecordValue_": v}),
            &format!("libs/foundry/records/entities/scitem/ships/{}", short.to_lowercase()),
        )
        .unwrap()
    }

    #[test]
    fn rules_keep_empty_groups_and_per_type_arrays() {
        let r = rec(
            "FireHazardGlobalParams",
            "Global",
            json!({"update": {"fixedFPS": 1},
                "ignition": {"explosionChanceMultiplier": [0, 0, 0, 0.25, 0, 0]},
                "roomConnector": {"igniteThreshold": 200}}),
        );
        let body = parse(vec![r]);
        assert_eq!(
            body["rules"],
            json!({"fixedFPS": 1.0,
                "explosionChanceMultiplier": {"physical": 0.0, "energy": 0.0, "distortion": 0.0,
                    "thermal": 0.25, "biochemical": 0.0, "stun": 0.0},
                "oxygenPressureRange": {}, "roomConnectorIgniteThreshold": 200.0,
                "damageToPlayers": {}, "extinguishing": {}})
        );
        assert_eq!(body["items"], json!([]));
        assert_eq!(body["summary"]["rules"], json!(1));
    }

    #[test]
    fn ignite_roll_misfire_and_temperatures() {
        let item = rec(
            "EntityClassDefinition",
            "SHLD_Test",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "Shield", "Size": 4,
                    "Localization": {"Name": "@item_NameSHLD_Test"}}},
                {"_Type_": "SHealthComponentParams", "Health": 43000,
                    "DamageResistances": {"PhysicalResistance": {"Multiplier": 0.9}},
                    "DeathExplosionParams": {"damage": {"DamagePhysical": 0, "DamageThermal": 0}}},
                {"_Type_": "SInteractionStateMachineParams", "StateTypes": [{
                    "StateModifiers": [{"stateRanges": [{"state": "_PointsTo_:S1", "max": 0.01}]}],
                    "States": [{"_Pointer_": "_PointsTo_:S1", "StateName": "Destroyed",
                        "EnterEventDispatchers": [{"_Type_": "FireHazardIgniteEvent",
                            "ignitionChance": 25, "ignitionRadius": 2}]}]}]},
                {"_Type_": "EntityComponentMisfireParams",
                    "misfires": [{"_Type_": "SFireMisfireEffect", "_Pointer_": "_PointsTo_:F"}],
                    "misfireLevels": [{"misfireProbabilityArray": [
                        {"weight": 1, "misfireArray": ["_PointsTo_:F"]}, {"weight": 2, "misfireArray": []}]}],
                    "triggerConditions": [{"heat": 0.5}], "minWindowLength": 3},
                {"_Type_": "SEntityPhysicsControllerParams", "PhysType": {"temperature": {
                    "enable": true,
                    "misfireTemperatureRange": {"minimum": 400, "maximum": 500},
                    "coolingEqualizationParams": {"coolingEqualizationRate": 0.2, "temperatureDifference": 50},
                    "itemResourceParams": {"enableOverheat": true, "overheatTemperature": 600,
                        "stateHeatGenerationValues": [{"baselineTemperatureChange": 1.23456}, {}]}}}}
            ]}),
        );
        let body = parse(vec![item]);
        let it = &body["items"][0];
        assert_eq!(it["nameKey"], json!("item_NameSHLD_Test"));
        assert_eq!(it["nameStatus"], json!("unresolved"));
        assert_eq!(
            it["ignite"],
            json!([{"state": "Destroyed", "belowHealthRatio": 0.01, "chance": 0.25, "radius": 2.0}])
        );
        assert!(it.get("deathExplosion").is_none());
        assert_eq!(
            it["misfire"],
            json!({"fireByLevel": [0.3333], "trigger": {"heat": 0.5}, "window": {"min": 3.0}})
        );
        assert_eq!(it["overheat"], json!({"at": 600.0}));
        assert_eq!(
            it["misfireTemperature"],
            json!({"min": 400.0, "max": 500.0})
        );
        assert_eq!(it["temperature"]["heatGen"], json!(1.2346));
        assert_eq!(it["damageMultipliers"], json!({"physical": 0.9}));
        assert_eq!(body["summary"]["byType"], json!({"Shield": 1}));
    }

    #[test]
    fn items_without_a_fire_path_are_left_out() {
        let plain = rec(
            "EntityClassDefinition",
            "PWR_Test",
            json!({"Components": [{"_Type_": "SHealthComponentParams", "Health": 10,
                "DeathExplosionParams": {"damage": {"DamagePhysical": 100}}}]}),
        );
        let hot = rec(
            "EntityClassDefinition",
            "PWR_Hot",
            json!({"Components": [{"_Type_": "SHealthComponentParams", "Health": 10,
                "DeathExplosionParams": {"damage": {"DamageThermal": 50}, "maxRadius": 5}}]}),
        );
        let body = parse(vec![plain, hot]);
        assert_eq!(body["items"].as_array().unwrap().len(), 1);
        assert_eq!(
            body["items"][0]["deathExplosion"],
            json!({"damage": {"thermal": 50}, "maxRadius": 5.0})
        );
    }
    #[test]
    fn fuel_tanks_are_listed_without_a_fire_path() {
        let tank = rec(
            "EntityClassDefinition",
            "MISC_FuelRefinery_L",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "FuelTank", "SubType": "Fuel"}},
                {"_Type_": "SHealthComponentParams", "Health": 10000,
                    "DamageResistances": {"PhysicalResistance": {"Multiplier": 1}},
                    "DeathExplosionParams": {"damage": {"DamagePhysical": 300}, "minRadius": 2.5, "maxRadius": 25}}]}),
        );
        let other = rec(
            "EntityClassDefinition",
            "PWR_Plain",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "PowerPlant"}},
                {"_Type_": "SHealthComponentParams", "Health": 10}]}),
        );
        // A ship's internal tank: no health component, so nothing to list.
        let internal = rec(
            "EntityClassDefinition",
            "HTNK_AEGS_Gladius",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "FuelTank", "SubType": "Fuel"}}]}),
        );
        let body = parse(vec![tank, other, internal]);
        let items = body["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["type"], json!("FuelTank"));
        assert_eq!(items[0]["health"], json!(10000.0));
        assert_eq!(
            items[0]["deathExplosion"],
            json!({"damage": {"physical": 300}, "minRadius": 2.5, "maxRadius": 25.0})
        );
        assert!(items[0].get("hitExplosion").is_none());
    }

    fn rec_at(ty: &str, short: &str, path: &str, value: Value) -> GameRecord {
        let mut v = value;
        v["_Type_"] = json!(ty);
        normalize_record(
            json!({"_RecordName_": format!("{ty}.{short}"), "_RecordId_": format!("id-{short}"), "_RecordValue_": v}),
            &format!("libs/foundry/records/{path}"),
        )
        .unwrap()
    }

    #[test]
    fn igniter_alone_lists_an_item_with_its_flags_and_ship_explosion() {
        let plant = rec(
            "EntityClassDefinition",
            "POWR_Test",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "PowerPlant", "Size": 1}},
                {"_Type_": "EntityComponentFireIgniter", "strength": 1,
                    "shape": {"radius": 1, "falloffExponent": 2}},
                {"_Type_": "EntityComponentMisfireParams", "misfires": [{"_Type_": "SHostExplosionEffect",
                    "explosionChance": 0.05, "explosionCountdown": 56, "healthCancelRatio": 0.2}]},
                {"_Type_": "SEntityPhysicsControllerParams", "PhysType": {"temperature": {
                    "enable": true, "fireHazard": {"enable": true}}}}]}),
        );
        let thruster = rec(
            "EntityClassDefinition",
            "THR_Test",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "MainThruster"}},
                {"_Type_": "SEntityPhysicsControllerParams", "PhysType": {"temperature": {
                    "enable": true, "fireHazard": {"enable": false}}}}]}),
        );
        let body = parse(vec![plant, thruster]);
        let items = body["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(
            items[0]["igniter"],
            json!({"strength": 1.0, "radius": 1.0, "falloffExponent": 2.0})
        );
        assert_eq!(
            items[0]["criticalExplosion"],
            json!({"chance": 0.05, "countdown": 56.0, "healthCancelRatio": 0.2})
        );
        assert_eq!(items[0]["fireHazard"], json!(true));
        assert_eq!(items[0]["temperatureEnabled"], json!(true));
        assert_eq!(
            body["summary"]["fireHazardOffByType"],
            json!({"MainThruster": 1})
        );
        assert_eq!(body["summary"]["withIgniter"], json!(1));
        assert_eq!(body["summary"]["withCriticalExplosion"], json!(1));
    }

    #[test]
    fn rooms_smoke_extinguisher_cargo_and_bullet_overrides() {
        let gas = |short: &str, file: &str, fog: f64| {
            rec_at("GasParams", short, &format!("roomsystem/gasparams/{file}"), json!({"fogDensity": fog}))
        };
        let r = |file: &str| format!("file://./../../libs/foundry/records/{file}.json");
        let rules = rec_at(
            "FireHazardGlobalParams",
            "Global",
            "roomsystem/firehazard/firehazardglobalparams",
            json!({"damageToHealth": {"curveAngle": 7.3},
                "smoke": {"dynamicPart": 100, "defaultSmokeComposition": r("roomsystem/gascompositiontemplates/smoke"),
                    "particulateMatter": r("roomsystem/gasparams/soot")}}),
        );
        let smoke = rec_at(
            "AtmosphericCompositionTemplate",
            "Smoke",
            "roomsystem/gascompositiontemplates/smoke",
            json!({"composition": {"gases": [{"gasParams": r("roomsystem/gasparams/co2"), "parts": 3}]}}),
        );
        let air = rec_at(
            "AtmosphericCompositionTemplate",
            "Earth",
            "roomsystem/gascompositiontemplates/earth",
            json!({"composition": {"gases": [
                {"gasParams": r("roomsystem/gasparams/n2"), "parts": 3},
                {"gasParams": r("roomsystem/gasparams/o2"), "parts": 1}]}}),
        );
        let state = rec_at(
            "AtmosphereStateTemplate",
            "Default",
            "roomsystem/atmospherestatetemplates/default",
            json!({"state": {"pressure": 1, "temperature": 294.15, "humidity": 0.5}}),
        );
        let room = rec_at(
            "EntityClassDefinition",
            "Room_RN_Cockpit",
            "entities/roomsystem/room_rn_cockpit",
            json!({"Components": [
                {"_Type_": "EntityComponentFireArea", "repairRate": 0, "combustibility": 1},
                {"_Type_": "SEntityComponentAtmosphereContainerParams",
                    "state": {"stateTemplate": r("roomsystem/atmospherestatetemplates/default")},
                    "atmosphericComposition": {"compositionRecord": r("roomsystem/gascompositiontemplates/earth")},
                    "lifeSupport": {"isCockpitAtmosphere": true,
                        "overrideThermalEnergyCorrectionRatePerCubicMetre": 100000}}]}),
        );
        let ext = rec_at(
            "EntityClassDefinition",
            "ext",
            "entities/scitem/weapons/fps_weapons/ext",
            json!({"Components": [{"_Type_": "SCItemWeaponComponentParams",
                "ammoContainerRecord": r("entities/scitem/weapons/magazines/ext_mag"),
                "fireActions": [{"_Type_": "SWeaponActionFireExtinguisherParams",
                    "extinguishingRange": 5, "extinguishStrength": 2, "ammoPerSecond": 25}]}]}),
        );
        let mag = rec_at(
            "EntityClassDefinition",
            "ext_mag",
            "entities/scitem/weapons/magazines/ext_mag",
            json!({"Components": [{"_Type_": "SAmmoContainerComponentParams", "maxAmmoCount": 3000}]}),
        );
        let hot = json!({"enable": true, "fireHazard": {"enable": true}});
        let crate_ = rec_at(
            "EntityClassDefinition",
            "box",
            "entities/scitem/carryables/tractorbeamonly/box",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "Cargo"}},
                {"_Type_": "SEntityPhysicsControllerParams", "PhysType": {"temperature": hot}},
                {"_Type_": "SHealthComponentParams", "Health": 5,
                    "DeathExplosionParams": {"damage": {"DamageThermal": 9}}}]}),
        );
        let plain = rec_at("AmmoParams", "plain", "ammoparams/plain",
            json!({"projectileParams": {"ignitionChanceOverride": -1}}));
        let flame = rec_at("AmmoParams", "flame", "ammoparams/flame",
            json!({"projectileParams": {"ignitionChanceOverride": 0.5}}));
        let body = parse(vec![
            rules, smoke, air, state, room, ext, mag, crate_, plain, flame,
            gas("CarbonDioxide", "co2", 0.0), gas("Nitrogen", "n2", 0.0),
            gas("Oxygen", "o2", 0.0), gas("Soot", "soot", 50.0),
        ]);
        assert_eq!(body["rules"]["damageToPlayers"], json!({"curveAngle": 7.3}));
        assert_eq!(
            body["rules"]["smoke"],
            json!({"dynamicPart": 100.0,
                "gases": [{"gas": "CarbonDioxide", "parts": 3.0, "share": 1.0}],
                "particulate": {"gas": "Soot", "fogDensity": 50.0}})
        );
        assert_eq!(
            body["rooms"],
            json!([{"recordName": "EntityClassDefinition.Room_RN_Cockpit", "combustibility": 1.0,
                "repairRate": 0.0, "cockpit": true, "thermalCorrectionOverride": 100000.0,
                "air": {"pressure": 1.0, "temperature": 294.15, "humidity": 0.5,
                    "composition": "Earth", "oxygenShare": 0.25}}])
        );
        assert_eq!(
            body["extinguishers"],
            json!([{"recordName": "EntityClassDefinition.ext", "range": 5.0, "strength": 2.0,
                "agentPerSecond": 25.0, "magazineCapacity": 3000.0, "spraySeconds": 120.0}])
        );
        // A burning crate is counted, never listed: items[] is ship items only.
        assert_eq!(body["items"], json!([]));
        assert_eq!(body["summary"]["burnableCargo"], json!(1));
        assert_eq!(
            body["ignitionOverrides"],
            json!([{"recordName": "AmmoParams.flame", "chance": 0.5}])
        );
        assert_eq!(body["summary"]["bulletIgnitionOverrides"], json!(1));
    }

    #[test]
    fn explosives_carry_their_hit_explosion() {
        let bomb = rec(
            "EntityClassDefinition",
            "BOMB_S03_FSKI_Thunderball",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "Bomb", "Size": 3}},
                {"_Type_": "SCItemBombParams", "explosionParams": {"minRadius": 40, "maxRadius": 40,
                    "damage": {"_Type_": "DamageInfo", "DamagePhysical": 12500, "DamageEnergy": 14500,
                        "DamageThermal": 0}}}]}),
        );
        // A missile type reading another type's component gets nothing.
        let dud = rec(
            "EntityClassDefinition",
            "MISL_Dud",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "Missile"}},
                {"_Type_": "SCItemBombParams", "explosionParams": {"damage": {"DamagePhysical": 5}}}]}),
        );
        let body = parse(vec![bomb, dud]);
        let items = body["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(
            items[0]["hitExplosion"],
            json!({"damage": {"physical": 12500, "energy": 14500}, "minRadius": 40.0, "maxRadius": 40.0})
        );
        assert_eq!(body["summary"]["withHitExplosion"], json!(1));
    }

    #[test]
    fn misfire_params_cover_every_chain_and_skip_empty_shells() {
        let plant = rec(
            "EntityClassDefinition",
            "POWR_Chain",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "PowerPlant"}},
                {"_Type_": "EntityComponentMisfireParams", "minWindowLength": 15, "maxWindowLength": 120,
                    "triggerConditions": [
                        {"_Type_": "SMisfireStatCondition", "degradation": 1, "damage": 0.9, "heat": 0.6, "distortion": 0.6},
                        {"_Type_": "SMisfireCriticalItemStateCondition", "criticalConditions": ["Damage"],
                            "misfireArray": ["_PointsTo_:ptr:2"]}],
                    "misfireLevels": [{"misfireProbabilityArray": []},
                        {"misfireProbabilityArray": [{"weight": 5, "misfireArray": ["_PointsTo_:ptr:3"]}]}],
                    "misfires": [
                        {"_Type_": "SLegacyMisfireEventParams", "uiSeverity": "Major", "duration": 5,
                            "itemParams": {"regenReductionRatio": 0.3, "healthReductionRatio": 0.6}},
                        {"_Pointer_": "ptr:2", "_Type_": "SHostExplosionEffect", "explosionChance": 0.05},
                        {"_Pointer_": "ptr:3", "_Type_": "SFireMisfireEffect"}]}]}),
        );
        let battery = rec(
            "EntityClassDefinition",
            "BATT_Null",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "Battery"}},
                {"_Type_": "EntityComponentMisfireParams", "minWindowLength": 15,
                    "triggerConditions": [{"_Type_": "SMisfireFunctionalityCondition", "functionalityMin": 0,
                        "minTimeForTrigger": 60, "meanTimeForCondition": 1, "misfireArray": [null, null]}],
                    "misfireLevels": [], "misfires": []}]}),
        );
        let relay = rec(
            "EntityClassDefinition",
            "RELAY_Shell",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "Relay"}},
                {"_Type_": "EntityComponentMisfireParams", "minWindowLength": 15,
                    "triggerConditions": [], "misfireLevels": [], "misfires": []}]}),
        );
        let body = parse(vec![plant, battery, relay]);
        let items = body["items"].as_array().unwrap();
        // The relay's component is an empty shell, so it is not listed.
        assert_eq!(items.len(), 2);
        let battery = &items[0];
        assert_eq!(
            battery["misfireParams"],
            json!({"window": {"min": 15.0},
                "conditions": [{"type": "SMisfireFunctionalityCondition", "functionalityMin": 0.0,
                    "minTimeForTrigger": 60.0, "meanTimeForCondition": 1.0, "effects": [], "nullEffects": 2}],
                "levelCount": 0})
        );
        assert!(battery.get("misfire").is_none());
        let plant = &items[1];
        assert_eq!(
            plant["misfireParams"],
            json!({"window": {"min": 15.0, "max": 120.0},
                "conditions": [
                    {"type": "SMisfireStatCondition", "degradation": 1.0, "damage": 0.9, "heat": 0.6, "distortion": 0.6},
                    {"type": "SMisfireCriticalItemStateCondition", "criticalConditions": ["Damage"],
                        "effects": ["SHostExplosionEffect"]}],
                "levelCount": 2,
                "levels": [[], [{"weight": 5.0, "effects": ["SFireMisfireEffect"]}]],
                "effects": [
                    {"type": "SLegacyMisfireEventParams", "referenced": false, "severity": "Major",
                        "duration": 5.0, "regenReductionRatio": 0.3, "healthReductionRatio": 0.6},
                    {"type": "SHostExplosionEffect", "referenced": true},
                    {"type": "SFireMisfireEffect", "referenced": true}]})
        );
        // The fire-only view keeps its meaning.
        assert_eq!(plant["misfire"]["fireByLevel"], json!([0.0, 1.0]));
        assert_eq!(body["summary"]["withMisfireParams"], json!(2));
    }

    #[test]
    fn heat_by_state_cooling_form_and_overheat_flag() {
        let plant = rec(
            "EntityClassDefinition",
            "POWR_Heat",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "PowerPlant"}},
                {"_Type_": "EntityComponentFireIgniter", "strength": 1},
                {"_Type_": "ItemResourceComponentParams", "states": [
                    {"_Pointer_": "ptr:1", "name": "Online"}, {"_Pointer_": "ptr:4", "name": "Travelling"}]},
                {"_Type_": "SEntityPhysicsControllerParams", "PhysType": {"temperature": {
                    "enable": true,
                    "coolingEqualizationParams": {"_Type_": "CoolingEqualizationRateAtTemperatureDifference",
                        "coolingEqualizationRate": 3.75, "temperatureDifference": 400},
                    "itemResourceParams": {"enableOverheat": false, "stateHeatGenerationValues": [
                        {"state": "_PointsTo_:ptr:1", "resource": "Power", "baselineTemperatureChange": 0.55},
                        {"state": "_PointsTo_:ptr:4", "resource": "Fuel", "baselineTemperatureChange": 0.7}]}}}}]}),
        );
        let body = parse(vec![plant]);
        let it = &body["items"][0];
        assert_eq!(it["overheatEnabled"], json!(false));
        assert!(it.get("overheat").is_none());
        assert_eq!(it["temperature"]["heatGen"], json!(0.7));
        // `temperature` keeps its published keys; form and per-state heat sit beside it.
        assert_eq!(
            it["temperature"],
            json!({"enabled": true, "coolingEqualizationRate": 3.75,
                "temperatureDifference": 400.0, "heatGen": 0.7})
        );
        assert_eq!(it["cooling"], json!({"form": "rateAtDifference"}));
        assert_eq!(
            it["heatGenByState"],
            json!([{"state": "Online", "resource": "Power", "value": 0.55},
                {"state": "Travelling", "resource": "Fuel", "value": 0.7}])
        );
    }

    #[test]
    fn multiplier_form_item_gets_cooling_and_heat_without_temperature() {
        let drive = rec(
            "EntityClassDefinition",
            "JDRV_Heat",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "JumpDrive"}},
                {"_Type_": "EntityComponentFireIgniter", "strength": 1},
                {"_Type_": "ItemResourceComponentParams", "states": [{"_Pointer_": "ptr:2", "name": "Idle"}]},
                {"_Type_": "SEntityPhysicsControllerParams", "PhysType": {"temperature": {
                    "enable": false,
                    "coolingEqualizationParams": {"_Type_": "CoolingEqualizationMultiplier",
                        "coolingEqualizationMultiplier": 1},
                    "itemResourceParams": {"stateHeatGenerationValues": [
                        {"state": "_PointsTo_:ptr:2", "resource": "Power", "baselineTemperatureChange": 0}]}}}}]}),
        );
        let body = parse(vec![drive]);
        let it = &body["items"][0];
        assert!(it.get("temperature").is_none());
        assert_eq!(it["cooling"], json!({"form": "multiplier", "multiplier": 1.0}));
        assert_eq!(
            it["heatGenByState"],
            json!([{"state": "Idle", "resource": "Power", "value": 0.0}])
        );
    }

    #[test]
    fn explosion_physics_delay_and_death_gas() {
        let r = |file: &str| format!("file://./../../libs/foundry/records/{file}.json");
        let plant = rec(
            "EntityClassDefinition",
            "POWR_Mauler",
            json!({"Components": [
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "PowerPlant"}},
                {"_Type_": "SHealthComponentParams", "Health": 10, "ExplosionDelayTime": 587,
                    "ExplosionRandomDelayRange": 0,
                    "DeathGasComposition": [{"Gas": r("roomsystem/gasparams/fineparticulatematter"), "Mass": 25},
                        {"Gas": null, "Mass": 0.5}],
                    "DeathExplosionParams": {"damage": {"DamageThermal": 100}, "minRadius": 0.5,
                        "minPhysRadius": 1, "maxPhysRadius": 1.5, "pressure": 200,
                        "friendlyFire": "Team", "hitType": "explosion"}}]}),
        );
        let soot = rec_at(
            "GasParams",
            "FineParticulateMatter",
            "roomsystem/gasparams/fineparticulatematter",
            json!({}),
        );
        let body = parse(vec![plant, soot]);
        let it = &body["items"][0];
        assert_eq!(
            it["deathExplosion"],
            json!({"damage": {"thermal": 100}, "minRadius": 0.5, "minPhysRadius": 1.0,
                "maxPhysRadius": 1.5, "pressure": 200.0, "friendlyFire": "Team", "hitType": "explosion",
                "delay": 587.0, "randomDelay": 0.0})
        );
        assert_eq!(
            it["deathGas"],
            json!([{"gas": "FineParticulateMatter", "mass": 25.0}, {"mass": 0.5}])
        );
        assert_eq!(body["summary"]["withDeathGas"], json!(1));
    }

    #[test]
    fn network_constants_and_thruster_defaults() {
        let res = |name: &str, shared: bool| {
            json!({"name": name, "containerResources": [{"_RecordName_": "ResourceType.Electricity"}],
                "isShared": shared, "affectsItemFunctionality": true, "itemMustBeOnline": true})
        };
        let global = rec_at(
            "ItemResourceNetworkGlobal",
            "ItemResourceNetworkGlobal",
            "itemresourcenetwork/itemresourcenetworkglobal",
            json!({"maxPowerToCoolantRatio": 2.5, "thrusterCoolantMultiplier": 1,
                "powerBaseConversionRate": 1, "misfireRepairGracePeriod": 1.5,
                "powerParams": {"modifiers": [{"additiveModifier": 0}, {"additiveModifier": 1}]},
                "defaultPowerDistributionParams": {"powerDistPoolsFillMin": true, "powerDistCoolerMin": 0.5},
                "networkResources": [res("@RN_resource_Power", false), {"name": "@LOC_EMPTY", "isShared": true}]}),
        );
        let thruster = |short: &str, overheat: f64| {
            rec(
                "EntityClassDefinition",
                short,
                json!({"Components": [
                    {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "MainThruster"}},
                    {"_Type_": "SCItemThrusterParams", "thrustCapacity": 1},
                    {"_Type_": "ItemResourceComponentParams", "states": [{"_Pointer_": "ptr:1", "name": "Online"}]},
                    {"_Type_": "SEntityPhysicsControllerParams", "PhysType": {"temperature": {
                        "enable": true, "fireHazard": {"enable": false}, "useParentRoomOccupant": false,
                        "signatureParams": {"enable": false},
                        "coolingEqualizationParams": {"_Type_": "CoolingEqualizationMultiplier",
                            "coolingEqualizationMultiplier": 1},
                        "misfireTemperatureRange": {"minimum": 370, "maximum": 525},
                        "itemResourceParams": {"enableOverheat": true, "minCoolingTemperature": 300,
                            "overheatTemperature": overheat, "overheatWarningTemperature": 370,
                            "overheatRecoveryTemperature": 350,
                            "stateHeatGenerationValues": [{"state": "_PointsTo_:ptr:1", "resource": "Fuel",
                                "baselineTemperatureChange": 1}]}}}}]}),
            )
        };
        let body = parse(vec![
            global,
            thruster("THR_A", 525.0),
            thruster("THR_B", 525.0),
            thruster("THR_C", 600.0),
        ]);
        assert_eq!(
            body["network"],
            json!({"maxPowerToCoolantRatio": 2.5, "thrusterCoolantMultiplier": 1.0,
                "powerBaseConversionRate": 1.0, "misfireRepairGracePeriod": 1.5,
                "powerModifiers": [0.0, 1.0],
                "defaultPowerDistribution": {"poolsFillMin": true, "coolerMin": 0.5},
                "resources": [
                    {"index": 0, "nameKey": "RN_resource_Power", "containerResources": ["Electricity"],
                        "isShared": false, "affectsItemFunctionality": true, "itemMustBeOnline": true},
                    {"index": 1, "nameKey": "LOC_EMPTY", "isShared": true}]})
        );
        let set = |count: usize, at: f64| {
            json!({"count": count, "enabled": true, "coolingForm": "multiplier",
                "coolingEqualizationMultiplier": 1.0, "minCoolingTemperature": 300.0,
                "overheatEnabled": true, "overheat": {"warning": 370.0, "at": at, "recovery": 350.0},
                "misfireTemperature": {"min": 370.0, "max": 525.0},
                "heatGenByState": [{"state": "Online", "resource": "Fuel", "value": 1.0}],
                "fireHazard": false, "irSignatureEnabled": false, "useParentRoomOccupant": false})
        };
        assert_eq!(
            body["thrusterDefaults"],
            json!({"thrusters": 3, "sets": [set(2, 525.0), set(1, 600.0)]})
        );
        // Thrusters have no fire path, so none is an item.
        assert_eq!(body["items"], json!([]));
    }

    #[test]
    fn thruster_sets_split_on_unpublished_fields_and_ties_are_ordered() {
        let thruster = |short: &str, initial: f64, multiplier: f64| {
            rec(
                "EntityClassDefinition",
                short,
                json!({"Components": [
                    {"_Type_": "SCItemThrusterParams", "thrustCapacity": 1},
                    {"_Type_": "ItemResourceComponentParams", "states": [{"_Pointer_": format!("ptr:{short}"), "name": "Online"}]},
                    {"_Type_": "SEntityPhysicsControllerParams", "PhysType": {"temperature": {
                        "enable": true, "initialTemperature": initial,
                        "coolingEqualizationParams": {"_Type_": "CoolingEqualizationMultiplier",
                            "coolingEqualizationMultiplier": multiplier},
                        "itemResourceParams": {"stateHeatGenerationValues": [
                            {"state": format!("_PointsTo_:ptr:{short}"), "resource": "Fuel",
                                "baselineTemperatureChange": 1}]}}}}]}),
            )
        };
        let order = |first: &str, second: &str| {
            let pick = |s: &str| match s {
                "A" => thruster("THR_A", -1.0, 3.0),
                _ => thruster("THR_B", -1.0, 2.0),
            };
            parse(vec![
                pick(first),
                pick(second),
                thruster("THR_C", -1.0, 1.0),
                thruster("THR_D", -1.0, 1.0),
                thruster("THR_E", 5.0, 1.0),
            ])
        };
        let body = order("A", "B");
        let sets = body["thrusterDefaults"]["sets"].as_array().unwrap();
        let view: Vec<_> = sets
            .iter()
            .map(|s| (s["count"].clone(), s["coolingEqualizationMultiplier"].clone()))
            .collect();
        // C and D differ only in their state pointers, which resolve to the same name: one
        // set. E differs from them only in the unpublished `initialTemperature`: its own set.
        assert_eq!(view.len(), 4);
        assert_eq!(view[0], (json!(2), json!(1.0)));
        assert_eq!(view.iter().filter(|v| v.1 == json!(1.0)).count(), 2);
        // The sets of count 1 come in key order, not record order.
        assert_eq!(body["thrusterDefaults"], order("B", "A")["thrusterDefaults"]);
        assert_eq!(body["thrusterDefaults"]["thrusters"], json!(5));
    }
}
