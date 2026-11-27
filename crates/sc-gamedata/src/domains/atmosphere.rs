//! Atmosphere: the room-system reference (`docs/datacore/rooms-atmosphere.md`, gaps 1 to 6).
//!
//! `gasRules` copies `GlobalGasParams` (the rates that move gas and heat between rooms and the
//! life-support correction costs). `gases`, `compositions` and `states` list every
//! `GasParams`, `AtmosphericCompositionTemplate` and `AtmosphereStateTemplate` by record short
//! name; `stateProperties` holds the single-property templates gas clouds point at.
//! `roomClasses` lists every entity class that is a room or holds an atmosphere, except
//! helmets (`roomType: Helmet`, or any such class under `entities/scitem/characters/`), which
//! collapse into `helmetRooms` (one row per distinct set). `connectors` lists
//! the distinct door and airlock connector parameter sets with the classes that use each.
//! `actorThresholds` copies the environmental stats of the player PU status record (bands,
//! damage ramps, linked stats), the breathing parameters of the stamina record, and a profile
//! per status record naming which of those stats it lacks or defines differently.
//!
//! Values are copied as the records give them; units are not converted. `game-fire` keeps its
//! own `rooms[]` for the burnable rooms; this dataset is the fuller reference.

use crate::domain::{Domain, DomainError, ParseContext, field};
use crate::entity::component;
use crate::helpers_items::{locale_compare, number, round_to};
use crate::localization::{Localization, loc_key_str, localize_str};
use crate::records::{GameRecord, RecordSet, at, num, ref_path, str_};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::HashMap;

pub static DOMAIN: Atmosphere = Atmosphere;

pub struct Atmosphere;

/// Inferences a reader must know; see the dataset doc for the evidence.
pub const ASSUMPTIONS: &[&str] = &[
    "Units are as the records give them; none is named in the records. Pressure reads as atmospheres, room temperature as kelvin, humidity as a 0..1 fraction, actor temperatures as degrees Celsius (all inferred, docs/datacore/rooms-atmosphere.md#units).",
    "compositions[].gases[].share is parts / sum(parts) of that composition, rounded to 6 places. Whether parts are by mass or by volume is not established.",
    "connectors[].apertureAreaSqmEstimate is the product of the two largest defaultAreaBounds axes, on the inference that the thinnest axis is the depth through the wall. No axis is fixed as depth: y is not the thinnest on about a fifth of the connector classes (hangar doors, lifts), and orientationMode AutoDetectWidest on 692 of 694 classes reads as the engine picking the opening plane from the bounds.",
    "actorThresholds damage figures are copied as given; that they are per second is inferred from StatusEffectDamageOverTime, not stated.",
];

/// Actor stats the room system drives, in the order published.
const ENV_STATS: &[&str] = &[
    "Pressure",
    "GasSaturationO2",
    "GasSaturationCO2",
    "GasSaturationCO",
    "BodyTemperature",
    "SuitTemperature",
    "BodyRadiation",
    "SuitRadiation",
];

/// The player's PU status record: the reference for `actorThresholds`.
const PLAYER_STATUS: &str = "actorstatuscomponent/playerstatuspu";

/// The player's stamina record: the source of `actorThresholds.breathing` and `hudWarnings`.
const PLAYER_STAMINA: &str = "actorstaminacomponent/actorstaminacomponent.playerstamina";

/// Worn items: a room here is a helmet room even when the class lacks `roomType: Helmet`.
const CHARACTER_ITEMS: &str = "entities/scitem/characters/";

/// The entity components this domain reads; [`Domain::prune`] keeps only these.
const ROOM_COMPONENTS: &[&str] = &[
    "SEntityComponentRoomParams",
    "SEntityComponentAtmosphereContainerParams",
    "SEntityComponentRoomConnectorParams",
];

// ---------------------------------------------------------------------------------------
// Rules

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApparentTemperature {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heat_index_blend_threshold: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heat_index_hard_threshold: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind_chill_blend_threshold: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind_chill_hard_threshold: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_pressure_for_scaling: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_temperature_for_pressure_scaling: Option<f64>,
}

/// `GlobalGasParams`, under the names the system note proposes.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GasRules {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_rate_per_atm_sqm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_transfer_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mix_rate_per_sqm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mix_pressure_threshold: Option<f64>,
    #[serde(rename = "addRatePerM3", skip_serializing_if = "Option::is_none")]
    pub add_rate_per_m3: Option<f64>,
    #[serde(rename = "removeRatePerM3Matching", skip_serializing_if = "Option::is_none")]
    pub remove_rate_per_m3_matching: Option<f64>,
    #[serde(rename = "removeRatePerM3Foreign", skip_serializing_if = "Option::is_none")]
    pub remove_rate_per_m3_foreign: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_per_kg: Option<f64>,
    #[serde(rename = "thermalRatePerM3", skip_serializing_if = "Option::is_none")]
    pub thermal_rate_per_m3: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_per_joule: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub humidity_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_per_humidity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apparent_temperature: Option<ApparentTemperature>,
}

pub fn parse_gas_rules(record: &GameRecord) -> GasRules {
    let v = &record.value;
    let n = |k: &str| num(at(v, k));
    let a = ApparentTemperature {
        heat_index_blend_threshold: n("apparentTemperatureParams.heatIndexBlendThreshold"),
        heat_index_hard_threshold: n("apparentTemperatureParams.heatIndexHardThreshold"),
        wind_chill_blend_threshold: n("apparentTemperatureParams.windChillBlendThreshold"),
        wind_chill_hard_threshold: n("apparentTemperatureParams.windChillHardThreshold"),
        max_pressure_for_scaling: n("apparentTemperatureParams.maxPressureForScaling"),
        default_temperature_for_pressure_scaling: n(
            "apparentTemperatureParams.defaultTemperatureForPressureScaling",
        ),
    };
    GasRules {
        transfer_rate_per_atm_sqm: n("transferRatePerAtmosphereSquareMetre"),
        minimum_transfer_rate: n("minimumTransferRate"),
        mix_rate_per_sqm: n("mixRatePerSquareMetre"),
        mix_pressure_threshold: n("mixAbsPressureDifferenceThreshold"),
        add_rate_per_m3: n("massAdditionRatePerCubicMetre_MatchingGases"),
        remove_rate_per_m3_matching: n("massSubtractionRatePerCubicMetre_MatchingGases"),
        remove_rate_per_m3_foreign: n("massSubtractionRatePerCubicMetre_ForeignGases"),
        cost_per_kg: n("resourceCostPerKilogramCorrected"),
        thermal_rate_per_m3: n("thermalEnergyCorrectionRatePerCubicMetre"),
        cost_per_joule: n("resourceCostPerJoule"),
        humidity_rate: n("humidityCorrectionRate"),
        cost_per_humidity: n("resourceCostPerHumidity"),
        apparent_temperature: (a != ApparentTemperature::default()).then_some(a),
    }
}

// ---------------------------------------------------------------------------------------
// Gases, compositions, states

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rgb {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

fn rgb(value: Option<&Value>) -> Option<Rgb> {
    let v = value?;
    Some(Rgb {
        r: num(v.get("r"))?,
        g: num(v.get("g"))?,
        b: num(v.get("b"))?,
    })
}

/// `GasParams`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gas {
    /// String-table key of the display symbol, without its `@`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chemical_symbol_key: Option<String>,
    /// The symbol text, when the string table has it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chemical_symbol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fog_density: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fog_color: Option<Rgb>,
}

pub fn parse_gas(record: &GameRecord, localization: &Localization) -> Gas {
    let v = &record.value;
    let symbol = str_(v.get("chemicalSymbol"));
    Gas {
        chemical_symbol_key: symbol
            .and_then(|s| loc_key_str(localization, s))
            .map(str::to_string),
        chemical_symbol: symbol
            .and_then(|s| localize_str(localization, s))
            .filter(|s| !s.starts_with('@'))
            .map(str::to_string),
        fog_density: num(v.get("fogDensity")),
        fog_color: rgb(v.get("fogColor")),
    }
}

/// One gas of a composition.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GasPart {
    /// Short name of the `GasParams` record (the key in `gases`).
    pub gas: String,
    pub parts: f64,
    /// `parts / sum(parts)` of the composition.
    pub share: f64,
}

/// A record's name without its type prefix.
fn short_of(record: &GameRecord) -> String {
    record
        .name
        .split_once('.')
        .map_or(record.name.as_str(), |(_, rest)| rest)
        .to_string()
}

/// Short name of the record a reference points at; the file stem when the record is not loaded
/// (the stem matches no map key, and [`dangling_refs`] warns about it).
fn ref_short(records: &RecordSet, value: Option<&Value>) -> Option<String> {
    if let Some(r) = records.follow(value) {
        return Some(short_of(r));
    }
    let path = ref_path(value)?;
    Some(path.rsplit('/').next().unwrap_or(&path).to_string())
}

/// The gases of an `SAtmosphericCompositionParams`, with each one's share.
pub fn gas_parts(records: &RecordSet, composition: Option<&Value>) -> Vec<GasPart> {
    let entries: Vec<(String, f64)> = composition
        .and_then(|c| c.get("gases"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|g| Some((ref_short(records, g.get("gasParams"))?, num(g.get("parts"))?)))
        .collect();
    let total: f64 = entries.iter().map(|(_, p)| p).sum();
    entries
        .into_iter()
        .map(|(gas, parts)| GasPart {
            gas,
            parts,
            share: if total > 0.0 {
                round_to(parts / total, 1e6)
            } else {
                0.0
            },
        })
        .collect()
}

/// The folder of a template below its template directory (`system/stanton`), if any.
fn group_of(record: &GameRecord, dir: &str) -> Option<String> {
    let path = record.record_path.to_lowercase();
    let rest = &path[path.find(dir)? + dir.len()..];
    let (folder, _) = rest.rsplit_once('/')?;
    (!folder.is_empty()).then(|| folder.to_string())
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Composition {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_parts: Option<f64>,
    pub gases: Vec<GasPart>,
}

pub fn parse_composition(record: &GameRecord, records: &RecordSet) -> Composition {
    let gases = gas_parts(records, record.value.get("composition"));
    let total: f64 = gases.iter().map(|g| g.parts).sum();
    Composition {
        group: group_of(record, "gascompositiontemplates/"),
        total_parts: (total > 0.0).then(|| round_to(total, 1e6)),
        gases,
    }
}

/// Pressure, temperature and humidity with how each combines with the enclosing room.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StateValues {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressure: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub humidity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressure_mod: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature_mod: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub humidity_mod: Option<String>,
}

fn state_values(v: Option<&Value>) -> StateValues {
    let n = |k: &str| num(v.and_then(|v| v.get(k)));
    let s = |k: &str| str_(v.and_then(|v| v.get(k))).map(str::to_string);
    StateValues {
        group: None,
        pressure: n("pressure"),
        temperature: n("temperature"),
        humidity: n("humidity"),
        pressure_mod: s("pressureMod"),
        temperature_mod: s("temperatureMod"),
        humidity_mod: s("humidityMod"),
    }
}

/// An `AtmosphereStateTemplate` (its `state`) or a single-property template (its one value).
pub fn parse_state(record: &GameRecord) -> StateValues {
    let inner = if record.ty == "AtmosphereStateTemplate" {
        record.value.get("state")
    } else {
        Some(&record.value)
    };
    StateValues {
        group: group_of(record, "atmospherestatetemplates/"),
        ..state_values(inner)
    }
}

// ---------------------------------------------------------------------------------------
// Rooms

/// `AtmosphereLifeSupportParams`, field names as in the record.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LifeSupport {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maintaining_resource_state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storing_resource_state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purging_resource_state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cockpit_atmosphere: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_requires_resources: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_thermal_energy_correction_rate_per_cubic_metre: Option<f64>,
}

/// The three single-property templates of an `AtmosphereStateMultiRef`, by short name.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct StateRefs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressure: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub humidity: Option<String>,
}

/// The room and atmosphere side of an entity class.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Room {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_physical: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atmosphere_type: Option<String>,
    /// `AtmosphereStateRef`: short name of the state template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// `AtmosphereStateMultiRef`: one template per property (`stateProperties`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_properties: Option<StateRefs>,
    /// `AtmosphereState`: the state written on the class itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_inline: Option<StateValues>,
    /// `SAtmosphericCompositionTemplateRef`: short name of the composition template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<String>,
    /// `SAtmosphericCompositionInherit`: the gas mix of the enclosing room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition_inherit: Option<bool>,
    /// `SAtmosphericCompositionParams`: the gases written on the class; empty means none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition_inline: Option<Vec<GasPart>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub life_support: Option<LifeSupport>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomClass {
    pub class_name: String,
    #[serde(flatten)]
    pub room: Room,
}

/// The helmets sharing one room set.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HelmetRoomSet {
    pub count: usize,
    /// The first class of the set by name.
    pub example: String,
    #[serde(flatten)]
    pub room: Room,
}

/// The room of an entity class, or `None` when it has neither room nor atmosphere component.
pub fn parse_room(record: &GameRecord, records: &RecordSet) -> Option<Room> {
    let params = component(record, "SEntityComponentRoomParams");
    let atmo = component(record, "SEntityComponentAtmosphereContainerParams");
    if params.is_none() && atmo.is_none() {
        return None;
    }
    let p = |k: &str| params.and_then(|c| c.get(k));
    let a = |k: &str| atmo.and_then(|c| c.get(k));
    let mut room = Room {
        room_type: str_(p("roomType")).map(str::to_string),
        is_physical: p("isPhysical").and_then(Value::as_bool),
        atmosphere_type: str_(a("atmosphereType")).map(str::to_string),
        ..Room::default()
    };
    if let Some(state) = a("state").filter(|s| s.is_object()) {
        match str_(state.get("_Type_")) {
            Some("AtmosphereStateRef") => {
                room.state = ref_short(records, state.get("stateTemplate"));
            }
            Some("AtmosphereStateMultiRef") => {
                let refs = StateRefs {
                    pressure: ref_short(records, state.get("pressureTemplate")),
                    temperature: ref_short(records, state.get("temperatureTemplate")),
                    humidity: ref_short(records, state.get("humidityTemplate")),
                };
                room.state_properties = (refs != StateRefs::default()).then_some(refs);
            }
            _ => room.state_inline = Some(state_values(Some(state))),
        }
    }
    if let Some(comp) = a("atmosphericComposition").filter(|s| s.is_object()) {
        match str_(comp.get("_Type_")) {
            Some("SAtmosphericCompositionTemplateRef") => {
                room.composition = ref_short(records, comp.get("compositionRecord"));
            }
            Some("SAtmosphericCompositionInherit") => room.composition_inherit = Some(true),
            _ => room.composition_inline = Some(gas_parts(records, Some(comp))),
        }
    }
    if let Some(ls) = a("lifeSupport").filter(|s| s.is_object()) {
        let s = |k: &str| str_(ls.get(k)).map(str::to_string);
        room.life_support = Some(LifeSupport {
            maintaining_resource_state: s("maintainingResourceState"),
            storing_resource_state: s("storingResourceState"),
            purging_resource_state: s("purgingResourceState"),
            is_cockpit_atmosphere: ls.get("isCockpitAtmosphere").and_then(Value::as_bool),
            disable_requires_resources: ls.get("disableRequiresResources").and_then(Value::as_bool),
            override_thermal_energy_correction_rate_per_cubic_metre: num(
                ls.get("overrideThermalEnergyCorrectionRatePerCubicMetre"),
            ),
        });
    }
    Some(room)
}

// ---------------------------------------------------------------------------------------
// Connectors

/// One distinct `SEntityComponentRoomConnectorParams` set and the classes that carry it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorSet {
    /// `[x, y, z]` in metres.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_area_bounds: Option<[f64; 3]>,
    /// Product of the two largest bounds axes (estimate, see `_assumptions`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aperture_area_sqm_estimate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aperture_animate_time: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orientation_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_connector_bridging: Option<bool>,
    /// Only when it differs across sets; otherwise in `connectorRules`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_sound_proofing: Option<f64>,
    pub count: usize,
    pub classes: Vec<String>,
}

/// Connector fields that hold one value on every connector.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorRules {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_sound_proofing: Option<f64>,
}

/// The opening area of a connector box, taking its thinnest axis as the depth through the wall.
pub fn aperture_area_estimate(bounds: [f64; 3]) -> f64 {
    let mut axes = bounds;
    axes.sort_by(f64::total_cmp);
    round_to(axes[1] * axes[2], 1e4)
}

fn connector_of(record: &GameRecord) -> Option<ConnectorSet> {
    let c = component(record, "SEntityComponentRoomConnectorParams")?;
    let b = c.get("defaultAreaBounds");
    let axis = |k: &str| num(b.and_then(|b| b.get(k)));
    let bounds = match (axis("x"), axis("y"), axis("z")) {
        (Some(x), Some(y), Some(z)) => Some([x, y, z]),
        _ => None,
    };
    Some(ConnectorSet {
        default_area_bounds: bounds,
        aperture_area_sqm_estimate: bounds.map(aperture_area_estimate),
        aperture_animate_time: num(c.get("apertureAnimateTime")),
        orientation_mode: str_(c.get("orientationMode")).map(str::to_string),
        enable_connector_bridging: c.get("enableConnectorBridging").and_then(Value::as_bool),
        audio_sound_proofing: num(c.get("audioSoundProofing")),
        count: 0,
        classes: Vec::new(),
    })
}

/// Group connector holders into distinct sets, hoisting a constant `audioSoundProofing`.
pub fn connector_sets<'a>(
    records: impl Iterator<Item = &'a GameRecord>,
) -> (Vec<ConnectorSet>, ConnectorRules) {
    let mut sets: Vec<ConnectorSet> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for r in records {
        let Some(set) = connector_of(r) else {
            continue;
        };
        let key = serde_json::to_string(&set).unwrap_or_default();
        let i = *index.entry(key).or_insert_with(|| {
            sets.push(set);
            sets.len() - 1
        });
        sets[i].classes.push(short_of(r));
        sets[i].count += 1;
    }
    let mut rules = ConnectorRules::default();
    let first = sets.first().and_then(|s| s.audio_sound_proofing);
    if first.is_some() && sets.iter().all(|s| s.audio_sound_proofing == first) {
        rules.audio_sound_proofing = first;
        for s in &mut sets {
            s.audio_sound_proofing = None;
        }
    }
    for s in &mut sets {
        s.classes.sort_by(|a, b| locale_compare(a, b));
    }
    sets.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| locale_compare(&a.classes[0], &b.classes[0]))
    });
    (sets, rules)
}

// ---------------------------------------------------------------------------------------
// Actor thresholds

/// The scalar fields of a struct, with `_Type_` dropped.
fn scalars(v: Option<&Value>) -> Map<String, Value> {
    let mut out = Map::new();
    for (k, x) in v.and_then(Value::as_object).into_iter().flatten() {
        if k.starts_with('_') {
            continue;
        }
        match x {
            Value::Number(_) | Value::Bool(_) | Value::String(_) => {
                out.insert(k.clone(), x.clone());
            }
            _ => {}
        }
    }
    out
}

/// A struct's `_Type_` without `prefix`.
fn kind_of(v: Option<&Value>, prefix: &str) -> Option<String> {
    let t = str_(v?.get("_Type_"))?;
    Some(t.strip_prefix(prefix).unwrap_or(t).to_string())
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusEffect {
    pub effect: String,
    /// The band of the stat in which this effect is active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// The value struct's type without `StatusEffect` (`DamageOverTime`, `ValueLinear`, ...).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The value struct's scalar fields, named as in the record.
    #[serde(flatten)]
    pub value: Map<String, Value>,
    /// `damagedParts`: body-part record short names.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub damaged_parts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatStatus {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<StatusEffect>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkedStat {
    pub stat: String,
    /// `ruleForPassingValue` type without `LinkedStatRule`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    /// `valueToPass` type without `LinkedStatPass`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pass: Option<String>,
    /// The scalar fields of both structs, named as in the record.
    #[serde(flatten)]
    pub values: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatThreshold {
    pub stat: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<StatStatus>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub linked_stats: Vec<LinkedStat>,
}

fn objects(v: Option<&Value>) -> impl Iterator<Item = &Value> {
    v.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|x| x.is_object())
}

fn parse_stat(stat: &Value) -> Option<StatThreshold> {
    let n = |k: &str| num(stat.get(k));
    let statuses = objects(at(stat, "effectSetup.actorStatuses"))
        .map(|s| StatStatus {
            status: str_(s.get("actorStatusType")).unwrap_or_default().to_string(),
            min: num(at(s, "statusTrigger.triggerMinThreshold")),
            max: num(at(s, "statusTrigger.triggerMaxThreshold")),
            effects: objects(s.get("statusEffectTriggers"))
                .map(|t| {
                    let value = t.get("value").filter(|v| v.is_object());
                    StatusEffect {
                        effect: str_(t.get("statusEffectType")).unwrap_or_default().to_string(),
                        min: num(t.get("triggerMinThreshold")),
                        max: num(t.get("triggerMaxThreshold")),
                        kind: kind_of(value, "StatusEffect"),
                        value: scalars(value),
                        damaged_parts: value
                            .and_then(|v| v.get("damagedParts"))
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .filter_map(|p| ref_path(Some(p)))
                            .map(|p| p.rsplit('/').next().unwrap_or(&p).to_string())
                            .collect(),
                    }
                })
                .collect(),
        })
        .collect();
    let linked_stats = objects(stat.get("linkedStats"))
        .map(|l| {
            let rule = at(l, "linkedStatSetup.ruleForPassingValue");
            let pass = at(l, "linkedStatSetup.valueToPass");
            let mut values = scalars(rule);
            values.extend(scalars(pass));
            LinkedStat {
                stat: str_(l.get("linkedStat")).unwrap_or_default().to_string(),
                rule: kind_of(rule, "LinkedStatRule"),
                pass: kind_of(pass, "LinkedStatPass"),
                values,
            }
        })
        .collect();
    Some(StatThreshold {
        stat: str_(stat.get("statType"))?.to_string(),
        initial: n("initialValue"),
        min: n("minimumStatValue"),
        max: n("maximumStatValue"),
        statuses,
        linked_stats,
    })
}

/// The environmental stats of a status record, by stat type.
fn env_stats(record: &GameRecord) -> Vec<(&str, &Value)> {
    let mut out: Vec<(&str, &Value)> = objects(record.value.get("actorStats"))
        .filter_map(|s| {
            let t = str_(s.get("statType"))?;
            ENV_STATS.contains(&t).then_some((t, s))
        })
        .collect();
    out.sort_by_key(|(t, _)| ENV_STATS.iter().position(|x| x == t));
    out
}

/// What one status record has of the player's environmental stats.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusProfile {
    pub record: String,
    /// Environmental stats the record defines.
    pub stats: Vec<String>,
    /// Stats of the player record it does not define.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lacks: Vec<String>,
    /// Stats it defines differently from the player record.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub differs: Vec<String>,
}

/// One breathing entry of the stamina record, field names as in the record.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Breathing {
    /// `oxygenGasParams` or `breathableGasesParams`.
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_to_inhale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_to_exhale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_mas_ratio: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_conversion_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_pressure_max_effect: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_status_to_affect: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_low_quality_percentage: Option<f64>,
}

fn breathing_of(records: &RecordSet, source: &str, v: &Value) -> Breathing {
    let n = |k: &str| num(v.get(k));
    Breathing {
        source: source.to_string(),
        gas_to_inhale: ref_short(records, v.get("gasToInhale")),
        gas_to_exhale: ref_short(records, v.get("gasToExhale")),
        gas_mas_ratio: n("gasMasRatio"),
        gas_conversion_rate: n("gasConversionRate"),
        gas_pressure_max_effect: n("gasPressureMaxEffect"),
        actor_status_to_affect: str_(v.get("actorStatusToAffect")).map(str::to_string),
        gas_low_quality_percentage: n("gasLowQualityPercentage"),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActorThresholds {
    /// Short name of the status record the stats come from.
    pub record: String,
    pub stats: Vec<StatThreshold>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub breathing: Vec<Breathing>,
    /// `hudFeedbackParams` of the stamina record, numeric lists only.
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub hud_warnings: Map<String, Value>,
    pub profiles: Vec<StatusProfile>,
}

pub fn parse_actor_thresholds(
    player: &GameRecord,
    status_records: &[&GameRecord],
    stamina: Option<&GameRecord>,
    records: &RecordSet,
) -> ActorThresholds {
    let reference = env_stats(player);
    let stats = reference.iter().filter_map(|(_, s)| parse_stat(s)).collect();
    let mut profiles: Vec<StatusProfile> = status_records
        .iter()
        .map(|r| {
            let own = env_stats(r);
            let has = |t: &str| own.iter().find(|(x, _)| *x == t).map(|(_, v)| *v);
            StatusProfile {
                record: short_of(r),
                stats: own.iter().map(|(t, _)| (*t).to_string()).collect(),
                lacks: reference
                    .iter()
                    .filter(|(t, _)| has(t).is_none())
                    .map(|(t, _)| (*t).to_string())
                    .collect(),
                differs: reference
                    .iter()
                    .filter(|(t, v)| has(t).is_some_and(|o| o != *v))
                    .map(|(t, _)| (*t).to_string())
                    .collect(),
            }
        })
        .collect();
    profiles.sort_by(|a, b| locale_compare(&a.record, &b.record));
    let mut breathing = Vec::new();
    let mut hud_warnings = Map::new();
    if let Some(s) = stamina {
        if let Some(o) = s.value.get("oxygenGasParams").filter(|v| v.is_object()) {
            breathing.push(breathing_of(records, "oxygenGasParams", o));
        }
        for g in objects(s.value.get("breathableGasesParams")) {
            breathing.push(breathing_of(records, "breathableGasesParams", g));
        }
        for (k, v) in s
            .value
            .get("hudFeedbackParams")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            let list: Vec<Value> = v
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|x| num(Some(x)).map(number))
                .collect();
            if !list.is_empty() {
                hud_warnings.insert(k.clone(), Value::Array(list));
            }
        }
    }
    ActorThresholds {
        record: short_of(player),
        stats,
        breathing,
        hud_warnings,
        profiles,
    }
}

// ---------------------------------------------------------------------------------------
// Domain

fn under(record: &GameRecord, folder: &str) -> bool {
    record.record_path.to_lowercase().contains(folder)
}

/// One warning per published reference that names no key of the map it points into: the
/// referenced record was not loaded, so [`ref_short`] fell back to its file stem.
pub fn dangling_refs(body: &Map<String, Value>) -> Vec<String> {
    let mut out = Vec::new();
    let mut check = |at: String, map: &str, key: Option<&Value>| {
        let Some(key) = key.and_then(Value::as_str) else {
            return;
        };
        if body.get(map).and_then(|m| m.get(key)).is_none() {
            out.push(format!(
                "game-atmosphere: {at} = \"{key}\" is not a {map} key (record not loaded; file stem published)"
            ));
        }
    };
    let rows = |k: &str| body.get(k).and_then(Value::as_array).into_iter().flatten();
    for list in ["roomClasses", "helmetRooms"] {
        for row in rows(list) {
            let name = row
                .get("className")
                .or_else(|| row.get("example"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            check(format!("{list}[{name}].state"), "states", row.get("state"));
            for p in ["pressure", "temperature", "humidity"] {
                check(
                    format!("{list}[{name}].stateProperties.{p}"),
                    "stateProperties",
                    row.get("stateProperties").and_then(|s| s.get(p)),
                );
            }
            check(
                format!("{list}[{name}].composition"),
                "compositions",
                row.get("composition"),
            );
            for g in objects(row.get("compositionInline")) {
                check(
                    format!("{list}[{name}].compositionInline"),
                    "gases",
                    g.get("gas"),
                );
            }
        }
    }
    for (name, c) in body
        .get("compositions")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        for g in objects(c.get("gases")) {
            check(format!("compositions.{name}.gases"), "gases", g.get("gas"));
        }
    }
    for b in objects(body.get("actorThresholds").and_then(|a| a.get("breathing"))) {
        for k in ["gasToInhale", "gasToExhale"] {
            check(format!("actorThresholds.breathing.{k}"), "gases", b.get(k));
        }
    }
    out
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Summary {
    gas_rules: usize,
    gases: usize,
    compositions: usize,
    states: usize,
    state_properties: usize,
    room_classes: usize,
    helmet_rooms: usize,
    helmet_room_sets: usize,
    connector_classes: usize,
    connector_sets: usize,
    status_records: usize,
    room_classes_by_type: Map<String, Value>,
}

impl Domain for Atmosphere {
    fn name(&self) -> &'static str {
        "game-atmosphere"
    }
    fn schema_version(&self) -> u32 {
        1
    }

    fn description(&self) -> &'static str {
        "Room-system reference: the global gas and heat rates, every gas, gas composition and atmosphere state template, the room entity classes with their state, gas mix and life support, the helmet rooms, the distinct door and airlock connector sets, and the actor thresholds for pressure, oxygen, body temperature and radiation with the breathing parameters and which status records lack which stats."
    }

    fn filters(&self) -> &'static [&'static str] {
        &[
            "**/roomsystem/globalgasparams.*",
            "**/roomsystem/gasparams/**",
            "**/roomsystem/gascompositiontemplates/**",
            "**/roomsystem/atmospherestatetemplates/**",
            "**/entities/roomsystem/**",
            "**/entities/environment/**",
            "**/entities/objectcontainers/**",
            "**/entities/rastar/**",
            "**/entities/area/**",
            "**/entities/scitem/airlocks/**",
            "**/entities/scitem/doors/**",
            "**/entities/scitem/characters/**",
            "**/actorstatuscomponent/**",
            "**/actorstaminacomponent/**",
        ]
    }

    fn needs_localization(&self) -> bool {
        true
    }

    fn prune(&self, record: &mut GameRecord) {
        if record.ty != "EntityClassDefinition" {
            return;
        }
        if let Some(list) = record
            .value
            .get_mut("Components")
            .and_then(Value::as_array_mut)
        {
            list.retain(|c| {
                c.get("_Type_")
                    .and_then(Value::as_str)
                    .is_some_and(|t| ROOM_COMPONENTS.contains(&t))
            });
        }
    }

    fn parse(&self, ctx: &ParseContext<'_>) -> Result<Map<String, Value>, DomainError> {
        let records = ctx.records;
        let by_name = |ty: &str| {
            let mut list: Vec<&GameRecord> = records.iter().filter(|r| r.ty == ty).collect();
            list.sort_by(|a, b| locale_compare(&short_of(a), &short_of(b)));
            list
        };
        let rules = records.iter().find(|r| r.ty == "GlobalGasParams");

        let mut gases = Map::new();
        for r in by_name("GasParams") {
            gases.insert(short_of(r), json!(parse_gas(r, ctx.localization)));
        }
        let mut compositions = Map::new();
        for r in by_name("AtmosphericCompositionTemplate") {
            compositions.insert(short_of(r), json!(parse_composition(r, records)));
        }
        let mut states = Map::new();
        for r in by_name("AtmosphereStateTemplate") {
            states.insert(short_of(r), json!(parse_state(r)));
        }
        let mut state_properties = Map::new();
        let mut singles: Vec<&GameRecord> = records
            .iter()
            .filter(|r| {
                matches!(
                    r.ty.as_str(),
                    "AtmosphereStatePressureTemplate"
                        | "AtmosphereStateTemperatureTemplate"
                        | "AtmosphereStateHumidityTemplate"
                )
            })
            .collect();
        singles.sort_by(|a, b| locale_compare(&short_of(a), &short_of(b)));
        for r in singles {
            state_properties.insert(short_of(r), json!(parse_state(r)));
        }

        let mut entities: Vec<&GameRecord> = records
            .iter()
            .filter(|r| r.ty == "EntityClassDefinition")
            .collect();
        entities.sort_by(|a, b| locale_compare(&short_of(a), &short_of(b)));
        let mut room_classes: Vec<RoomClass> = Vec::new();
        let mut helmets: Vec<HelmetRoomSet> = Vec::new();
        let mut helmet_count = 0;
        for r in &entities {
            let Some(room) = parse_room(r, records) else {
                continue;
            };
            if room.room_type.as_deref() == Some("Helmet") || under(r, CHARACTER_ITEMS) {
                helmet_count += 1;
                match helmets.iter_mut().find(|h| h.room == room) {
                    Some(h) => h.count += 1,
                    None => helmets.push(HelmetRoomSet {
                        count: 1,
                        example: short_of(r),
                        room,
                    }),
                }
            } else {
                room_classes.push(RoomClass {
                    class_name: short_of(r),
                    room,
                });
            }
        }
        helmets.sort_by(|a, b| {
            b.count
                .cmp(&a.count)
                .then_with(|| locale_compare(&a.example, &b.example))
        });
        // Every loaded entity class: `connector_of` skips one without the component.
        let connector_classes = entities
            .iter()
            .filter(|r| component(r, "SEntityComponentRoomConnectorParams").is_some())
            .count();
        let (connectors, connector_rules) = connector_sets(entities.iter().copied());

        let status_records: Vec<&GameRecord> = by_name("ActorStatusComponent");
        let player = status_records
            .iter()
            .copied()
            .find(|r| r.record_path.to_lowercase().ends_with(PLAYER_STATUS));
        let stamina = records.iter().find(|r| {
            r.ty == "ActorStaminaComponent" && r.record_path.to_lowercase().ends_with(PLAYER_STAMINA)
        });
        let actor_thresholds =
            player.map(|p| parse_actor_thresholds(p, &status_records, stamina, records));
        if player.is_none() && !status_records.is_empty() {
            ctx.warn("game-atmosphere: no actorstatuscomponent/playerstatuspu record; actorThresholds left out");
        }
        if player.is_some() && stamina.is_none() {
            ctx.warn(format!(
                "game-atmosphere: no {PLAYER_STAMINA} record; actorThresholds.breathing and hudWarnings left out"
            ));
        }

        let mut room_classes_by_type = Map::new();
        for c in &room_classes {
            let key = c.room.room_type.clone().unwrap_or_else(|| "none".into());
            let n = room_classes_by_type
                .get(&key)
                .and_then(Value::as_u64)
                .unwrap_or(0);
            room_classes_by_type.insert(key, Value::from(n + 1));
        }
        let summary = Summary {
            gas_rules: usize::from(rules.is_some()),
            gases: gases.len(),
            compositions: compositions.len(),
            states: states.len(),
            state_properties: state_properties.len(),
            room_classes: room_classes.len(),
            helmet_rooms: helmet_count,
            helmet_room_sets: helmets.len(),
            connector_classes,
            connector_sets: connectors.len(),
            status_records: status_records.len(),
            room_classes_by_type,
        };

        let mut body = Map::new();
        body.insert("_assumptions".into(), json!(ASSUMPTIONS));
        if let Some(r) = rules {
            field(&mut body, "gasRules", &parse_gas_rules(r))?;
        }
        body.insert("gases".into(), Value::Object(gases));
        body.insert("compositions".into(), Value::Object(compositions));
        body.insert("states".into(), Value::Object(states));
        if !state_properties.is_empty() {
            body.insert("stateProperties".into(), Value::Object(state_properties));
        }
        field(&mut body, "roomClasses", &room_classes)?;
        if !helmets.is_empty() {
            field(&mut body, "helmetRooms", &helmets)?;
        }
        if connector_rules != ConnectorRules::default() {
            field(&mut body, "connectorRules", &connector_rules)?;
        }
        field(&mut body, "connectors", &connectors)?;
        if let Some(a) = &actor_thresholds {
            field(&mut body, "actorThresholds", a)?;
        }
        field(&mut body, "summary", &summary)?;
        for message in dangling_refs(&body) {
            ctx.warn(message);
        }
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::NoFiles;
    use crate::records::normalize_record;

    fn parse_with(records: Vec<GameRecord>, loc: &Localization) -> Map<String, Value> {
        let set = RecordSet::new(records);
        DOMAIN
            .parse(&ParseContext::new(&set, loc, &NoFiles))
            .unwrap()
    }

    fn parse(records: Vec<GameRecord>) -> Map<String, Value> {
        parse_with(records, &Localization::new())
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

    fn r(path: &str) -> String {
        format!("file://./../../libs/foundry/records/{path}.json")
    }

    fn gas(short: &str, file: &str) -> GameRecord {
        rec(
            "GasParams",
            short,
            &format!("roomsystem/gasparams/{file}"),
            json!({"chemicalSymbol": format!("@ui_chemsymbol_{short}"), "fogDensity": 0.0,
                "fogColor": {"_Type_": "RGB", "r": 0.0, "g": 0.0, "b": 0.0}}),
        )
    }

    #[test]
    fn gas_rules_copy_every_scalar_and_apparent_temperature() {
        let g = rec(
            "GlobalGasParams",
            "GlobalGasParams",
            "roomsystem/globalgasparams.globalgasparams",
            json!({"transferRatePerAtmosphereSquareMetre": 20.0, "minimumTransferRate": 10.0,
                "mixRatePerSquareMetre": 50.0, "mixAbsPressureDifferenceThreshold": 0.05,
                "massAdditionRatePerCubicMetre_MatchingGases": 0.25,
                "massSubtractionRatePerCubicMetre_MatchingGases": 0.05,
                "massSubtractionRatePerCubicMetre_ForeignGases": 0.04,
                "resourceCostPerKilogramCorrected": 10.0,
                "thermalEnergyCorrectionRatePerCubicMetre": 3000.0, "resourceCostPerJoule": 0.001,
                "humidityCorrectionRate": 0.05, "resourceCostPerHumidity": 0.01,
                "apparentTemperatureParams": {"_Type_": "ApparentTemperatureParams",
                    "heatIndexBlendThreshold": 60.0, "windChillHardThreshold": -90.0,
                    "maxPressureForScaling": 1.0, "defaultTemperatureForPressureScaling": 0.0}}),
        );
        let body = parse(vec![g]);
        assert_eq!(
            body["gasRules"],
            json!({"transferRatePerAtmSqm": 20.0, "minimumTransferRate": 10.0,
                "mixRatePerSqm": 50.0, "mixPressureThreshold": 0.05, "addRatePerM3": 0.25,
                "removeRatePerM3Matching": 0.05, "removeRatePerM3Foreign": 0.04,
                "costPerKg": 10.0, "thermalRatePerM3": 3000.0, "costPerJoule": 0.001,
                "humidityRate": 0.05, "costPerHumidity": 0.01,
                "apparentTemperature": {"heatIndexBlendThreshold": 60.0,
                    "windChillHardThreshold": -90.0, "maxPressureForScaling": 1.0,
                    "defaultTemperatureForPressureScaling": 0.0}})
        );
        assert_eq!(body["summary"]["gasRules"], json!(1));
        assert_eq!(body["_assumptions"].as_array().unwrap().len(), ASSUMPTIONS.len());
    }

    #[test]
    fn gases_resolve_their_symbol_and_keep_fog() {
        let mut loc = Localization::new();
        loc.set("ui_chemsymbol_Oxygen", "O2");
        let soot = rec(
            "GasParams",
            "FineParticulateMatter",
            "roomsystem/gasparams/fineparticulatematter",
            json!({"chemicalSymbol": "@ui_chemsymbol_FPM", "fogDensity": 50.0,
                "fogColor": {"r": 0.1, "g": 0.2, "b": 0.3}}),
        );
        let body = parse_with(vec![gas("Oxygen", "gasparams.oxygen"), soot], &loc);
        assert_eq!(
            body["gases"]["Oxygen"],
            json!({"chemicalSymbolKey": "ui_chemsymbol_Oxygen", "chemicalSymbol": "O2",
                "fogDensity": 0.0, "fogColor": {"r": 0.0, "g": 0.0, "b": 0.0}})
        );
        // An unresolved key keeps the key and drops the text.
        assert_eq!(
            body["gases"]["FineParticulateMatter"],
            json!({"chemicalSymbolKey": "ui_chemsymbol_FPM", "fogDensity": 50.0,
                "fogColor": {"r": 0.1, "g": 0.2, "b": 0.3}})
        );
        let keys: Vec<_> = body["gases"].as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys, ["FineParticulateMatter", "Oxygen"]);
    }

    #[test]
    fn compositions_keep_parts_and_normalise_shares() {
        let earth = rec(
            "AtmosphericCompositionTemplate",
            "EarthAtmosphere",
            "roomsystem/gascompositiontemplates/atmosphericcompositiontemplate.earthatmosphere",
            json!({"composition": {"gases": [
                {"gasParams": r("roomsystem/gasparams/gasparams.nitrogen"), "parts": 7809.0},
                {"gasParams": r("roomsystem/gasparams/gasparams.oxygen"), "parts": 2095.0},
                {"gasParams": r("roomsystem/gasparams/gasparams.argon"), "parts": 97.0}]}}),
        );
        let planet = rec(
            "AtmosphericCompositionTemplate",
            "Stanton1",
            "roomsystem/gascompositiontemplates/system/stanton/stanton1",
            json!({"composition": {"gases": [
                {"gasParams": r("roomsystem/gasparams/gasparams.oxygen"), "parts": 1.0}]}}),
        );
        let vacuum = rec(
            "AtmosphericCompositionTemplate",
            "VacuumAtmosphere",
            "roomsystem/gascompositiontemplates/vacuumatmosphere",
            json!({"composition": {"gases": []}}),
        );
        let body = parse(vec![
            gas("Nitrogen", "gasparams.nitrogen"),
            gas("Oxygen", "gasparams.oxygen"),
            earth,
            planet,
            vacuum,
        ]);
        // The argon record is not loaded: the file stem stands in.
        assert_eq!(
            body["compositions"]["EarthAtmosphere"],
            json!({"totalParts": 10001.0, "gases": [
                {"gas": "Nitrogen", "parts": 7809.0, "share": 0.780822},
                {"gas": "Oxygen", "parts": 2095.0, "share": 0.209479},
                {"gas": "gasparams.argon", "parts": 97.0, "share": 0.009699}]})
        );
        assert_eq!(
            body["compositions"]["Stanton1"],
            json!({"group": "system/stanton", "totalParts": 1.0,
                "gases": [{"gas": "Oxygen", "parts": 1.0, "share": 1.0}]})
        );
        assert_eq!(body["compositions"]["VacuumAtmosphere"], json!({"gases": []}));
    }

    #[test]
    fn states_and_single_property_templates() {
        let default = rec(
            "AtmosphereStateTemplate",
            "Default",
            "roomsystem/atmospherestatetemplates/default",
            json!({"state": {"pressureMod": "Override", "pressure": 1.0,
                "temperatureMod": "Override", "temperature": 294.15,
                "humidityMod": "Override", "humidity": 0.5}}),
        );
        let p = rec(
            "AtmosphereStatePressureTemplate",
            "GasCloud_Pressure",
            "roomsystem/atmospherestatetemplates/gascloudproperties/gascloud_pressure",
            json!({"pressure": 0.003}),
        );
        let body = parse(vec![default, p]);
        assert_eq!(
            body["states"]["Default"],
            json!({"pressure": 1.0, "temperature": 294.15, "humidity": 0.5,
                "pressureMod": "Override", "temperatureMod": "Override", "humidityMod": "Override"})
        );
        assert_eq!(
            body["stateProperties"]["GasCloud_Pressure"],
            json!({"group": "gascloudproperties", "pressure": 0.003})
        );
        assert_eq!(body["summary"]["states"], json!(1));
        assert_eq!(body["summary"]["stateProperties"], json!(1));
    }

    #[test]
    fn room_classes_read_every_state_and_composition_shape() {
        let state = rec(
            "AtmosphereStateTemplate",
            "Default",
            "roomsystem/atmospherestatetemplates/default",
            json!({"state": {"pressure": 1.0}}),
        );
        let earth = rec(
            "AtmosphericCompositionTemplate",
            "EarthAtmosphere",
            "roomsystem/gascompositiontemplates/atmosphericcompositiontemplate.earthatmosphere",
            json!({"composition": {"gases": []}}),
        );
        let cockpit = rec(
            "EntityClassDefinition",
            "Room_RN_Cockpit",
            "entities/roomsystem/room_rn_cockpit",
            json!({"Components": [
                {"_Type_": "SEntityComponentRoomParams", "roomType": "Area", "isPhysical": true,
                    "minimumVolumeStrength": 0.0},
                {"_Type_": "SEntityComponentAtmosphereContainerParams", "atmosphereType": "Dynamic",
                    "state": {"_Type_": "AtmosphereStateRef",
                        "stateTemplate": r("roomsystem/atmospherestatetemplates/default")},
                    "atmosphericComposition": {"_Type_": "SAtmosphericCompositionTemplateRef",
                        "compositionRecord": r("roomsystem/gascompositiontemplates/atmosphericcompositiontemplate.earthatmosphere")},
                    "lifeSupport": {"_Type_": "AtmosphereLifeSupportParams",
                        "maintainingResourceState": "Maintaining", "storingResourceState": "Storing",
                        "purgingResourceState": "Purging", "isCockpitAtmosphere": true,
                        "disableRequiresResources": true,
                        "overrideThermalEnergyCorrectionRatePerCubicMetre": 100000.0}},
                {"_Type_": "SomethingElse", "x": 1}]}),
        );
        let modifier = rec(
            "EntityClassDefinition",
            "RoomModifier",
            "entities/roomsystem/roommodifier",
            json!({"Components": [
                {"_Type_": "SEntityComponentRoomParams", "roomType": "Area", "isPhysical": true},
                {"_Type_": "SEntityComponentAtmosphereContainerParams", "atmosphereType": "Static",
                    "state": {"_Type_": "AtmosphereState", "pressureMod": "Inherit", "pressure": 1.0},
                    "atmosphericComposition": {"_Type_": "SAtmosphericCompositionInherit"},
                    "lifeSupport": null}]}),
        );
        let cloud = rec(
            "EntityClassDefinition",
            "GasCloudVDB",
            "entities/environment/gascloudvdb",
            json!({"Components": [
                {"_Type_": "SEntityComponentRoomParams", "roomType": "GasCloud", "isPhysical": true},
                {"_Type_": "SEntityComponentAtmosphereContainerParams", "atmosphereType": "Static",
                    "state": {"_Type_": "AtmosphereStateMultiRef",
                        "pressureTemplate": r("roomsystem/atmospherestatetemplates/gascloudproperties/gascloud_pressure"),
                        "temperatureTemplate": r("roomsystem/atmospherestatetemplates/gascloudproperties/gascloud_temperature_medium"),
                        "humidityTemplate": null},
                    "atmosphericComposition": {"_Type_": "SAtmosphericCompositionTemplateRef",
                        "compositionRecord": null}}]}),
        );
        let airlock = rec(
            "EntityClassDefinition",
            "LT_A_Airlock",
            "entities/scitem/airlocks/lt_a_airlock",
            json!({"Components": [
                {"_Type_": "SEntityComponentRoomParams", "roomType": "Area", "isPhysical": true},
                {"_Type_": "SEntityComponentAtmosphereContainerParams", "atmosphereType": "Static",
                    "atmosphericComposition": {"_Type_": "SAtmosphericCompositionParams", "gases": []}}]}),
        );
        let plain = rec(
            "EntityClassDefinition",
            "Chair",
            "entities/scitem/doors/chair",
            json!({"Components": [{"_Type_": "SomethingElse"}]}),
        );
        let body = parse(vec![state, earth, cockpit, modifier, cloud, airlock, plain]);
        let rooms = body["roomClasses"].as_array().unwrap();
        assert_eq!(rooms.len(), 4);
        assert_eq!(
            rooms[0],
            json!({"className": "GasCloudVDB", "roomType": "GasCloud", "isPhysical": true,
                "atmosphereType": "Static",
                "stateProperties": {"pressure": "gascloud_pressure", "temperature": "gascloud_temperature_medium"}})
        );
        assert_eq!(
            rooms[1],
            json!({"className": "LT_A_Airlock", "roomType": "Area", "isPhysical": true,
                "atmosphereType": "Static", "compositionInline": []})
        );
        assert_eq!(
            rooms[2],
            json!({"className": "Room_RN_Cockpit", "roomType": "Area", "isPhysical": true,
                "atmosphereType": "Dynamic", "state": "Default", "composition": "EarthAtmosphere",
                "lifeSupport": {"maintainingResourceState": "Maintaining",
                    "storingResourceState": "Storing", "purgingResourceState": "Purging",
                    "isCockpitAtmosphere": true, "disableRequiresResources": true,
                    "overrideThermalEnergyCorrectionRatePerCubicMetre": 100000.0}})
        );
        assert_eq!(
            rooms[3],
            json!({"className": "RoomModifier", "roomType": "Area", "isPhysical": true,
                "atmosphereType": "Static",
                "stateInline": {"pressure": 1.0, "pressureMod": "Inherit"},
                "compositionInherit": true})
        );
        assert_eq!(
            body["summary"]["roomClassesByType"],
            json!({"GasCloud": 1, "Area": 3})
        );
    }

    #[test]
    fn helmets_collapse_into_sets() {
        let helmet = |short: &str, parts: f64| {
            rec(
                "EntityClassDefinition",
                short,
                &format!("entities/scitem/characters/human/starwear/helmet/{}", short.to_lowercase()),
                json!({"Components": [
                    {"_Type_": "SEntityComponentRoomParams", "roomType": "Helmet", "isPhysical": true},
                    {"_Type_": "SEntityComponentAtmosphereContainerParams", "atmosphereType": "Static",
                        "atmosphericComposition": {"_Type_": "SAtmosphericCompositionParams", "gases": [
                            {"gasParams": r("roomsystem/gasparams/gasparams.oxygen"), "parts": parts}]}}]}),
            )
        };
        // A worn item with an atmosphere but no room component still counts as a helmet.
        let bare = rec(
            "EntityClassDefinition",
            "Helm_D",
            "entities/scitem/characters/human/starwear/helmet/helm_d",
            json!({"Components": [{"_Type_": "SEntityComponentAtmosphereContainerParams",
                "atmosphereType": "Static"}]}),
        );
        let body = parse(vec![
            gas("Oxygen", "gasparams.oxygen"),
            helmet("Helm_B", 1.0),
            helmet("Helm_A", 1.0),
            helmet("Helm_C", 2.0),
            bare,
        ]);
        assert_eq!(body["roomClasses"], json!([]));
        let sets = body["helmetRooms"].as_array().unwrap();
        assert_eq!(sets.len(), 3);
        assert_eq!(
            sets[2],
            json!({"count": 1, "example": "Helm_D", "atmosphereType": "Static"})
        );
        assert_eq!(sets[0]["count"], json!(2));
        assert_eq!(sets[0]["example"], json!("Helm_A"));
        assert_eq!(
            sets[0]["compositionInline"],
            json!([{"gas": "Oxygen", "parts": 1.0, "share": 1.0}])
        );
        assert_eq!(sets[1]["example"], json!("Helm_C"));
        assert_eq!(body["summary"]["helmetRooms"], json!(4));
        assert_eq!(body["summary"]["helmetRoomSets"], json!(3));
    }

    #[test]
    fn connectors_group_into_sets_and_hoist_constants() {
        let door = |short: &str, x: f64, t: f64| {
            rec(
                "EntityClassDefinition",
                short,
                &format!("entities/scitem/doors/{}", short.to_lowercase()),
                json!({"Components": [{"_Type_": "SEntityComponentRoomConnectorParams",
                    "defaultAreaBounds": {"_Type_": "Vec3", "x": x, "y": 1.0, "z": 2.5},
                    "boundsOffset": {"x": 0.0, "y": 0.5, "z": 1.0},
                    "orientationMode": "AutoDetectWidest", "enableConnectorBridging": true,
                    "apertureAnimateTime": t, "audioSoundProofing": -20.0}]}),
            )
        };
        let body = parse(vec![
            door("Door_B", 2.25, 0.85),
            door("Door_A", 2.25, 0.85),
            door("Ramp", 4.0, 4.0),
        ]);
        assert_eq!(body["connectorRules"], json!({"audioSoundProofing": -20.0}));
        assert_eq!(
            body["connectors"],
            json!([
                {"defaultAreaBounds": [2.25, 1.0, 2.5], "apertureAreaSqmEstimate": 5.625,
                    "apertureAnimateTime": 0.85, "orientationMode": "AutoDetectWidest",
                    "enableConnectorBridging": true, "count": 2, "classes": ["Door_A", "Door_B"]},
                {"defaultAreaBounds": [4.0, 1.0, 2.5], "apertureAreaSqmEstimate": 10.0,
                    "apertureAnimateTime": 4.0, "orientationMode": "AutoDetectWidest",
                    "enableConnectorBridging": true, "count": 1, "classes": ["Ramp"]}])
        );
        assert_eq!(body["summary"]["connectorClasses"], json!(3));
        assert_eq!(body["summary"]["connectorSets"], json!(2));
    }

    #[test]
    fn connector_sound_proofing_stays_per_set_when_it_varies() {
        let door = |short: &str, s: f64| {
            rec(
                "EntityClassDefinition",
                short,
                &format!("entities/scitem/doors/{}", short.to_lowercase()),
                json!({"Components": [{"_Type_": "SEntityComponentRoomConnectorParams",
                    "apertureAnimateTime": 0.85, "audioSoundProofing": s}]}),
            )
        };
        let body = parse(vec![door("A", -20.0), door("B", -10.0)]);
        assert!(body.get("connectorRules").is_none());
        assert_eq!(body["connectors"][0]["audioSoundProofing"], json!(-20.0));
        assert_eq!(body["connectors"][1]["audioSoundProofing"], json!(-10.0));
    }

    fn pressure_stat(max: f64) -> Value {
        json!({"_Type_": "ActorStatData", "statType": "Pressure", "initialValue": 1.0,
            "minimumStatValue": 0.0, "maximumStatValue": max,
            "effectSetup": {"actorStatuses": [{"actorStatusType": "Depressurization",
                "statusTrigger": {"triggerMinThreshold": 0.0, "triggerMaxThreshold": 0.15},
                "statusEffectTriggers": [{"statusEffectType": "DepressurizationDamage",
                    "triggerMinThreshold": 0.0, "triggerMaxThreshold": 0.15,
                    "value": {"_Type_": "StatusEffectDamageOverTime", "effectMin": 0.15,
                        "effectMax": 0.0, "ignoresMultiplier": true, "damagedParts": [],
                        "damageAtMin": 0.0, "damageAtMax": 4.0}}]}]}})
    }

    #[test]
    fn actor_thresholds_bands_ramps_links_breathing_and_profiles() {
        let temp = json!({"statType": "BodyTemperature", "initialValue": 36.5,
            "minimumStatValue": 0.0, "maximumStatValue": 100.0,
            "effectSetup": {"actorStatuses": [{"actorStatusType": "Hypothermia",
                "statusTrigger": {"triggerMinThreshold": 0.0, "triggerMaxThreshold": 35.0},
                "statusEffectTriggers": [{"statusEffectType": "HypothermiaDamage",
                    "triggerMinThreshold": 0.0, "triggerMaxThreshold": 31.0,
                    "value": {"_Type_": "StatusEffectDamageToDeathOverTime", "effectMin": 31.0,
                        "effectMax": 24.0, "ignoresMultiplier": false,
                        "damagedParts": [r("actorhealthcomponent/bodymapping/bodypart/leftarm")],
                        "damageCurveMultiplier": 1.5}}]}]}});
        let rad = json!({"statType": "BodyRadiation", "initialValue": 0.0,
            "minimumStatValue": 0.0, "maximumStatValue": 10000.0,
            "linkedStats": [{"linkedStat": "WearHead", "linkedStatSetup": {
                "ruleForPassingValue": {"_Type_": "LinkedStatRulePassCrossingAboveThreshold", "threshold": 1000.0},
                "valueToPass": {"_Type_": "LinkedStatPassIncreaseToValue", "targetValue": 100.0}}}]});
        let health = json!({"statType": "HealthPool", "initialValue": 100.0});
        let player = rec(
            "ActorStatusComponent",
            "PlayerStatusPU",
            "actorstatuscomponent/playerstatuspu",
            json!({"actorStats": [health, rad, pressure_stat(100.0), temp]}),
        );
        let ai = rec(
            "ActorStatusComponent",
            "PlayerStatusAI",
            "actorstatuscomponent/playerstatusai",
            json!({"actorStats": [pressure_stat(100.0), rad]}),
        );
        let vanduul = rec(
            "ActorStatusComponent",
            "PlayerStatusAI_Vanduul",
            "actorstatuscomponent/playerstatusai_vanduul",
            json!({"actorStats": [pressure_stat(150.0)]}),
        );
        let global = rec(
            "ActorStatusGlobalParams",
            "Global",
            "actorstatuscomponent/globalactorstatusparams",
            json!({}),
        );
        let stamina = rec(
            "ActorStaminaComponent",
            "PlayerStamina",
            "actorstaminacomponent/actorstaminacomponent.playerstamina",
            json!({"oxygenGasParams": {"_Type_": "BreathableOxygenParams",
                    "gasToInhale": r("roomsystem/gasparams/gasparams.oxygen"),
                    "gasToExhale": r("roomsystem/gasparams/gasparams.carbondioxide"),
                    "gasMasRatio": 1.0, "gasConversionRate": 0.05, "gasPressureMaxEffect": 0.2,
                    "actorStatusToAffect": "GasSaturationO2", "gasLowQualityPercentage": 50.0},
                "breathableGasesParams": [{"_Type_": "BreathableGasParams",
                    "gasToInhale": r("roomsystem/gasparams/carbonmonoxide"),
                    "gasToExhale": r("roomsystem/gasparams/carbonmonoxide"),
                    "gasMasRatio": 0.0, "gasConversionRate": 1.0, "gasPressureMaxEffect": 0.03,
                    "actorStatusToAffect": "GasSaturationCO"}],
                "hudFeedbackParams": {"_Type_": "HudFeedbackParams", "staminaWarning": [0.15],
                    "atmospherePressureWarning": [0.23, 0.15]}}),
        );
        let body = parse(vec![
            gas("Oxygen", "gasparams.oxygen"),
            player,
            ai,
            vanduul,
            global,
            stamina,
        ]);
        let a = &body["actorThresholds"];
        assert_eq!(a["record"], json!("PlayerStatusPU"));
        let stats = a["stats"].as_array().unwrap();
        // Env stats only, in ENV_STATS order.
        let names: Vec<_> = stats.iter().map(|s| s["stat"].clone()).collect();
        assert_eq!(names, [json!("Pressure"), json!("BodyTemperature"), json!("BodyRadiation")]);
        assert_eq!(
            stats[0],
            json!({"stat": "Pressure", "initial": 1.0, "min": 0.0, "max": 100.0,
                "statuses": [{"status": "Depressurization", "min": 0.0, "max": 0.15,
                    "effects": [{"effect": "DepressurizationDamage", "min": 0.0, "max": 0.15,
                        "kind": "DamageOverTime", "effectMin": 0.15, "effectMax": 0.0,
                        "ignoresMultiplier": true, "damageAtMin": 0.0, "damageAtMax": 4.0}]}]})
        );
        assert_eq!(
            stats[1]["statuses"][0]["effects"][0],
            json!({"effect": "HypothermiaDamage", "min": 0.0, "max": 31.0,
                "kind": "DamageToDeathOverTime", "effectMin": 31.0, "effectMax": 24.0,
                "ignoresMultiplier": false, "damageCurveMultiplier": 1.5,
                "damagedParts": ["leftarm"]})
        );
        assert_eq!(
            stats[2]["linkedStats"],
            json!([{"stat": "WearHead", "rule": "PassCrossingAboveThreshold",
                "pass": "IncreaseToValue", "threshold": 1000.0, "targetValue": 100.0}])
        );
        assert_eq!(
            a["breathing"],
            json!([
                {"source": "oxygenGasParams", "gasToInhale": "Oxygen",
                    "gasToExhale": "gasparams.carbondioxide", "gasMasRatio": 1.0,
                    "gasConversionRate": 0.05, "gasPressureMaxEffect": 0.2,
                    "actorStatusToAffect": "GasSaturationO2", "gasLowQualityPercentage": 50.0},
                {"source": "breathableGasesParams", "gasToInhale": "carbonmonoxide",
                    "gasToExhale": "carbonmonoxide", "gasMasRatio": 0.0,
                    "gasConversionRate": 1.0, "gasPressureMaxEffect": 0.03,
                    "actorStatusToAffect": "GasSaturationCO"}])
        );
        assert_eq!(
            a["hudWarnings"],
            json!({"staminaWarning": [0.15], "atmospherePressureWarning": [0.23, 0.15]})
        );
        assert_eq!(
            a["profiles"],
            json!([
                {"record": "PlayerStatusAI", "stats": ["Pressure", "BodyRadiation"],
                    "lacks": ["BodyTemperature"]},
                {"record": "PlayerStatusAI_Vanduul", "stats": ["Pressure"],
                    "lacks": ["BodyTemperature", "BodyRadiation"], "differs": ["Pressure"]},
                {"record": "PlayerStatusPU", "stats": ["Pressure", "BodyTemperature", "BodyRadiation"]}])
        );
        assert_eq!(body["summary"]["statusRecords"], json!(3));
    }

    fn parse_warnings(records: Vec<GameRecord>) -> (Map<String, Value>, Vec<String>) {
        let set = RecordSet::new(records);
        let loc = Localization::new();
        let ctx = ParseContext::new(&set, &loc, &NoFiles);
        let body = DOMAIN.parse(&ctx).unwrap();
        (body, ctx.take_warnings())
    }

    fn connector(short: &str, path: &str, x: f64, y: f64, z: f64) -> GameRecord {
        rec(
            "EntityClassDefinition",
            short,
            path,
            json!({"Components": [{"_Type_": "SEntityComponentRoomConnectorParams",
                "defaultAreaBounds": {"_Type_": "Vec3", "x": x, "y": y, "z": z},
                "orientationMode": "AutoDetectWidest", "apertureAnimateTime": 0.85}]}),
        )
    }

    #[test]
    fn aperture_estimate_takes_the_thinnest_axis_as_depth() {
        // y thinnest (the common door), z thinnest (hangar door), x thinnest (lift side).
        assert_eq!(aperture_area_estimate([2.25, 1.0, 2.5]), 5.625);
        assert_eq!(aperture_area_estimate([300.0, 192.0, 2.0]), 57600.0);
        assert_eq!(aperture_area_estimate([0.25, 9.0, 6.0]), 54.0);
        assert_eq!(aperture_area_estimate([13.7, 22.1, 0.5]), 302.77);
        let body = parse(vec![connector(
            "Hangar_door_top_xl_a",
            "entities/scitem/doors/hangar_door_top_xl_a",
            300.0,
            192.0,
            2.0,
        )]);
        assert_eq!(
            body["connectors"][0]["defaultAreaBounds"],
            json!([300.0, 192.0, 2.0])
        );
        assert_eq!(
            body["connectors"][0]["apertureAreaSqmEstimate"],
            json!(57600.0)
        );
    }

    #[test]
    fn connectors_are_read_from_every_loaded_folder() {
        let body = parse(vec![
            connector("Door_A", "entities/scitem/doors/door_a", 2.25, 1.0, 2.5),
            connector("Vent_A", "entities/environment/vent_a", 2.25, 1.0, 2.5),
        ]);
        assert_eq!(body["connectors"][0]["classes"], json!(["Door_A", "Vent_A"]));
        assert_eq!(body["summary"]["connectorClasses"], json!(2));
    }

    #[test]
    fn helmet_rule_follows_the_path_whatever_the_room_type() {
        let worn = rec(
            "EntityClassDefinition",
            "Suit_Area",
            "entities/scitem/characters/human/armor/suit_area",
            json!({"Components": [
                {"_Type_": "SEntityComponentRoomParams", "roomType": "Area", "isPhysical": true}]}),
        );
        let body = parse(vec![worn]);
        assert_eq!(body["roomClasses"], json!([]));
        assert_eq!(
            body["helmetRooms"],
            json!([{"count": 1, "example": "Suit_Area", "roomType": "Area", "isPhysical": true}])
        );
    }

    #[test]
    fn stamina_record_is_picked_by_path_and_missing_one_warns() {
        let player = || {
            rec(
                "ActorStatusComponent",
                "PlayerStatusPU",
                "actorstatuscomponent/playerstatuspu",
                json!({"actorStats": [pressure_stat(100.0)]}),
            )
        };
        let stamina = |short: &str, file: &str, ratio: f64| {
            rec(
                "ActorStaminaComponent",
                short,
                &format!("actorstaminacomponent/{file}"),
                json!({"oxygenGasParams": {"_Type_": "BreathableOxygenParams", "gasMasRatio": ratio}}),
            )
        };
        let (body, warnings) = parse_warnings(vec![
            player(),
            stamina("OtherStamina", "actorstaminacomponent.otherstamina", 9.0),
            stamina("PlayerStamina", "actorstaminacomponent.playerstamina", 1.0),
        ]);
        assert_eq!(
            body["actorThresholds"]["breathing"],
            json!([{"source": "oxygenGasParams", "gasMasRatio": 1.0}])
        );
        assert!(warnings.is_empty(), "{warnings:?}");
        let (body, warnings) = parse_warnings(vec![
            player(),
            stamina("OtherStamina", "actorstaminacomponent.otherstamina", 9.0),
        ]);
        assert!(body["actorThresholds"].get("breathing").is_none());
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("playerstamina"), "{warnings:?}");
    }

    #[test]
    fn dangling_references_warn() {
        let cloud = rec(
            "EntityClassDefinition",
            "GasCloudVDB",
            "entities/environment/gascloudvdb",
            json!({"Components": [
                {"_Type_": "SEntityComponentAtmosphereContainerParams", "atmosphereType": "Static",
                    "state": {"_Type_": "AtmosphereStateMultiRef",
                        "pressureTemplate": r("roomsystem/atmospherestatetemplates/gascloudproperties/gascloud_pressure")},
                    "atmosphericComposition": {"_Type_": "SAtmosphericCompositionParams", "gases": [
                        {"gasParams": r("roomsystem/gasparams/gasparams.oxygen"), "parts": 1.0},
                        {"gasParams": r("roomsystem/gasparams/gasparams.argon"), "parts": 1.0}]}}]}),
        );
        let (body, warnings) = parse_warnings(vec![gas("Oxygen", "gasparams.oxygen"), cloud]);
        // The stems are still published, so the reference is not lost.
        assert_eq!(
            body["roomClasses"][0]["stateProperties"],
            json!({"pressure": "gascloud_pressure"})
        );
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(warnings[0].contains("stateProperties.pressure = \"gascloud_pressure\""));
        assert!(warnings[1].contains("compositionInline = \"gasparams.argon\""));
    }

    #[test]
    fn prune_keeps_only_room_components() {
        let mut r = rec(
            "EntityClassDefinition",
            "Door",
            "entities/scitem/doors/door",
            json!({"Components": [{"_Type_": "SEntityComponentRoomConnectorParams"},
                {"_Type_": "SCItemDoorParams"}]}),
        );
        DOMAIN.prune(&mut r);
        assert_eq!(
            r.value["Components"],
            json!([{"_Type_": "SEntityComponentRoomConnectorParams"}])
        );
    }
}
