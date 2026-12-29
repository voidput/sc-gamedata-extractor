//! Ships and ground vehicles (port of `sc-gamedata/src/domains/ships.ts`).
//!
//! A vehicle is an `EntityClassDefinition` carrying `VehicleComponentParams`, which holds
//! the identity fields: name, career, role, crew size, manufacturer and bounding box.
//! Career and role are localization keys (`@vehicle_focus_combat`), so the string table is
//! required.
//!
//! The stock loadout is `SEntityComponentDefaultLoadoutParams`: a tree of item ports, each
//! naming the item that ships in it (by class name or file reference) and, for mounts and
//! racks, the items nested inside. Items are sorted by what they are, read off the
//! resolved item's `AttachDef.Type`, not by what the port is called. Resolving needs the
//! ship item records and, for guns, their ammo.
//!
//! `totals` sums the loadout into the figures a patch is most likely to move: stock DPS,
//! shield pool, power output, fuel, cargo and thrust. `totals.byStateEstimate` sums the
//! stock components' resource-network draw and signatures per power state, and
//! `fireParts` names the stock parts listed in `game-fire` (see [`ASSUMPTIONS`]).
//!
//! `capabilities` flags what the stock loadout and role let a vehicle do (mine, salvage,
//! refuel, ...), by sc-telemetry's `derive_caps` rules (`sctelemetry/shipcaps.py`).
//!
//! Hull health on `SHealthComponentParams` reads 1.0 (normalised); the real figures are
//! the `<Part damageMax>` values of the vehicle XML definition, read into `hullDefinitions`
//! with `hull.health` (the top vital part) and `hull.vitalHealthMin` per vehicle (see
//! [`ASSUMPTIONS`]). The same XML gives each gun's `stations[]` their `controllableTags`
//! and `defaultWeaponGroup`, and `loadout.seats`. Flight numbers come from the stock flight
//! controller's `IFCSParams`.
//!
//! Since the DataCore pass (`docs/datacore/damage-health.md`, `quantum-flight.md`):
//! `damageModel` copies the vehicle's damage settings, `shieldEmitter` the stock shield
//! controller's emitter, `armor.poolResistances` the armour item's own health-pool
//! multipliers, `flight` gains the per-axis scales, decay rates and `boost`, and the
//! top-level `rules.gameModes` carries each game mode's ship-destruction switches.
//!
//! Known difference from the golden `game-ships.json` (LIVE 4.10.200.58746): the golden
//! has 54 extra vehicles (`AEGS_Hammerhead*` without `_GS`, `RSI_Constellation_Andromeda*`,
//! `_Aquila*`, `_Phoenix*`, `_Taurus*` variants, `RSI_Aurora_*_PU_AI_*`) and the
//! `byManufacturer`/`byRole`/`summary` counts that follow from them. Those records are not
//! in the 4.10.200 DataCore: they are stale files from a 2026-11-01 extraction of an
//! earlier build left in sc-gamedata's `extracted-data/` (its extraction does not clear
//! the directory, and `loadRecords` reads every file there). Not replicated. With those
//! 54 removed from the golden, every vehicle (order included) and every count is
//! identical.
//!
//! The parts of `weapons.ts`/`ammo.ts` this reads (gun DPS, missile damage) live in
//! [`crate::helpers_ships::weapons`]; `components.ts` is [`crate::domains::components`].

use crate::collate::locale_compare;
use crate::domain::{Domain, DomainError, ParseContext, field};
use crate::domains::components::{Component, index_containers, parse_component};
use crate::domains::fire::parse_fire_item;
use crate::entity::{component, referenced_name, vec};
use crate::helpers_ships::atmospheric::AtmosphericRules;
use crate::helpers_ships::item_common::{
    ResourceProfile, attach_def, health_resistances, item_identity, resource_states,
};
use crate::helpers_ships::weapons::{
    MissileSummary, WeaponContext, WeaponSummary, index_ammo, parse_bomb, parse_missile,
    parse_weapon, total_damage,
};
use crate::helpers_ships::{at_map, number, round_to};
use crate::localization::{LocRefs, Localization, is_placeholder_name, loc_refs, localize};
use crate::output::js_key_order;
use crate::records::{GameRecord, RecordSet, array, at, num, str_};
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

pub static DOMAIN: Ships = Ships;

/// What `totals.byStateEstimate` and `fireParts` rest on that the records do not state.
pub const ASSUMPTIONS: &[&str] = &[
    "totals.byStateEstimate: per power state, the sum over the stock loadout's components (items in game-ship-components) of the resource-network Power and Coolant consumption (powerDraw, coolantDraw) and the EM / IR nominalSignature (em, ir). Every stock part is assumed to be in that state at once: Online is every part in its Online state (its first state when it has no Online, e.g. Idle); another key (Travelling, Transiting, ...) switches the parts that record that state to it and keeps the rest as in Online, and is left out when its sums equal Online's. How the game combines the parts (power allocation, signature falloff) is not stated.",
    "fireParts: the stock radars, power plants, coolers, shields, quantum and jump drives, life support, batteries, fuel and quantum fuel tanks, missiles and bombs that game-fire lists with a health pool (MCsim build_fire.py's slots).",
    crate::domains::salvage::REPAIR_ASSUMPTION,
    crate::domains::salvage::SERVICE_ASSUMPTION,
    "flight.boost.durationEstimate: seconds a full boost capacitor lasts, afterburnerNew.capacitorMax / capacitorAfterburnerIdleCost. Assumes the idle cost is the whole drain (capacitorAfterburnerLinearCost and AngularCost are 0 on nearly every controller and are not added), that the capacitor does not regenerate while boosting, and that boosting stops at an empty capacitor rather than at afterburnerCapacitorThresholdRatio.",
    "hull.health / hull.vitalHealthMin / hullDefinitions: from the vehicle XML definition, not DataCore. A part is vital when one of its damage behaviours is a Group naming the Destroy damages group (damageRatioMin 1 on every one found). That a vital part reaching its damageMax destroys the vehicle is an inference from that XML; the game-mode ship destruction thresholds (rules.gameModes) are not applied. health is the first vital part with no vital ancestor, in document order; vitalHealthMin the weakest vital part.",
    "loadout.weapons[].stations[].control: pilot | manned | remote | ai, read off the nearest Turret / TurretBase item above the gun (TurretBase = manned; Turret with SCItemTurretRemoteParams = remote; a Turret without it, a gimbalMount tag, a port named for the pilot or no turret at all = pilot; an _AI_Turret item = ai). A rule of thumb from item records: the vehicle XML words for the port (stations[].controllableTags, defaultWeaponGroup) and the seats that share them (loadout.seats) are published beside it as written. Point-defence guns are not in the loadout entries read here, so none appears.",
];

/// The top-level `GameMode` records (not their subfolders), for `rules.gameModes`.
pub const GAME_MODE_FILTER: &str = "**/gamemode/*";

pub struct Ships;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Vehicle {
    pub name: String,
    pub record_name: String,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `nameKey`, `descriptionKey`, `nameStatus`.
    #[serde(flatten)]
    pub loc: LocRefs,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manufacturer: Option<String>,
    /// `Spaceship`, `Gravlev`, `Ground` and similar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub movement_class: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub career: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crew_size: Option<f64>,
    /// The game's own size class, 1 to 6.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_gravlev: Option<bool>,
    /// Metres, as x/y/z.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bounding_box: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hull: Option<Hull>,
    /// `VehicleComponentParams` damage settings: penetration multipliers, explosion reach,
    /// armour modifiers by item type and the AI engineering switches.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage_model: Option<DamageModel>,
    /// Radar cross section, metres squared per axis.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cross_section: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loadout: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub totals: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flight: Option<Flight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub armor: Option<Map<String, Value>>,
    /// The stock shield controller's `SCItemShieldEmitterParams`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shield_emitter: Option<ShieldEmitter>,
    /// Power pips the ship can route to each item type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_pools: Option<Map<String, Value>>,
    /// `DynamicPowerPool` entries: item type to the record's `maxItemCount` (-1 as recorded).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_power_pools: Option<Map<String, Value>>,
    /// The `engineeringBuff` item's multipliers on every gun's capacitor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weapon_capacitor_buff: Option<Map<String, Value>>,
    /// Stock loadout items listed in `game-fire` with health (see [`ASSUMPTIONS`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fire_parts: Option<Vec<String>>,
    /// `SEntityInsuranceProperties.shipInsuranceParams`: the claim timers and expedite fee.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance: Option<Insurance>,
    /// The hull's hit-point pool and what a repair tool needs to restore it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repair: Option<Repair>,
    /// `ShipServicesProviderParams`: the services this vehicle gives ships landed on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub services: Option<ServiceProvider>,
    /// `CargoControllerParams` and `cargoEntrySize`, as recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cargo_handling: Option<CargoHandling>,
    pub capabilities: Capabilities,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_template: Option<bool>,
}

/// How a vehicle's cargo is loaded, as recorded.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CargoHandling {
    /// `cargoRequiresDocking`: true on the Hull C records.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_docking: Option<bool>,
    /// `cargoDeckLoaded`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deck_loaded: Option<bool>,
    /// `loadBatchAmount`, with the record's own unit key (`microSCU` or `standardCargoUnits`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load_batch: Option<Map<String, Value>>,
    /// `unloadBatchAmount`, as `loadBatch`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unload_batch: Option<Map<String, Value>>,
    /// `VehicleComponentParams.cargoEntrySize` (x/y), when it is not zero. No unit is stated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_size: Option<Map<String, Value>>,
}

/// The vehicle's `CargoControllerParams` component and its `cargoEntrySize`.
pub fn parse_cargo_handling(record: &GameRecord) -> Option<CargoHandling> {
    let controller = component(record, "CargoControllerParams");
    let entry_size = component(record, "VehicleComponentParams")
        .and_then(|p| vec(p.get("cargoEntrySize")))
        .filter(|e| e.values().any(|v| v.as_f64().is_some_and(|x| x != 0.0)));
    if controller.is_none() && entry_size.is_none() {
        return None;
    }
    let flag = |k: &str| controller.and_then(|c| c.get(k)).and_then(Value::as_bool);
    let amount = |k: &str| controller.and_then(|c| vec(c.get(k)));
    Some(CargoHandling {
        requires_docking: flag("cargoRequiresDocking"),
        deck_loaded: flag("cargoDeckLoaded"),
        load_batch: amount("loadBatchAmount"),
        unload_batch: amount("unloadBatchAmount"),
        entry_size,
    })
}

/// One `LandingPadSize` record: the largest ship and ground vehicle a pad of that class takes.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LandingPadSize {
    /// The record's short name (`Tiny` to `XLarge`).
    pub name: String,
    pub record_name: String,
    /// The record's own `id` (1 to 6), not its GUID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<f64>,
    /// Metres, as x/y/z.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ship_size: Option<Map<String, Value>>,
    /// Metres, as x/y/z; all zero where the class takes no ground vehicle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ground_vehicle_size: Option<Map<String, Value>>,
}

/// Every `LandingPadSize` record, by its `id`.
pub fn parse_landing_pad_sizes(records: &RecordSet) -> Vec<LandingPadSize> {
    let mut sizes: Vec<LandingPadSize> = records
        .of_type("LandingPadSize")
        .map(|r| LandingPadSize {
            name: r.short_name.clone(),
            record_name: r.name.clone(),
            id: num(r.value.get("id")),
            ship_size: vec(r.value.get("shipSize")),
            ground_vehicle_size: vec(r.value.get("groundVehicleSize")),
        })
        .collect();
    sizes.sort_by(|a, b| {
        a.id.partial_cmp(&b.id)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.name.cmp(&b.name))
    });
    sizes
}

/// A vehicle's insurance claim figures, as recorded.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Insurance {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_wait_time_minutes: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mandatory_wait_time_minutes: Option<f64>,
    /// aUEC, by the field's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_expediting_fee: Option<f64>,
}

/// `shipInsuranceParams` of the record's `SEntityInsuranceProperties` static data.
pub fn parse_insurance(record: &GameRecord) -> Option<Insurance> {
    let params = array(record.value.get("StaticEntityClassData"))
        .iter()
        .find(|s| str_(s.get("_Type_")) == Some("SEntityInsuranceProperties"))?
        .get("shipInsuranceParams")?;
    let n = |k: &str| num(params.get(k));
    let out = Insurance {
        base_wait_time_minutes: n("baseWaitTimeMinutes"),
        mandatory_wait_time_minutes: n("mandatoryWaitTimeMinutes"),
        base_expediting_fee: n("baseExpeditingFee"),
    };
    (out.base_wait_time_minutes.is_some()
        || out.mandatory_wait_time_minutes.is_some()
        || out.base_expediting_fee.is_some())
    .then_some(out)
}

/// A carrier's `ShipServicesProviderParams`, as recorded.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceProvider {
    /// Short name of the `AreaServices` record (`game-salvage` `repairServices[].area`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub services_class: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repair_available: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_zone_servicing: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_hostile: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub using_require_being_landed: Option<bool>,
}

/// The vehicle's `ShipServicesProviderParams` component. `servicesClass` is the referenced
/// record's name when the set holds it, else the reference's file stem.
pub fn parse_services(record: &GameRecord, records: Option<&RecordSet>) -> Option<ServiceProvider> {
    let c = component(record, "ShipServicesProviderParams")?;
    let flag = |k: &str| c.get(k).and_then(Value::as_bool);
    let reference = c.get("servicesClass");
    let services_class = records
        .and_then(|r| r.follow(reference))
        .map(|r| r.short_name.clone())
        .or_else(|| {
            let path = str_(reference).or_else(|| str_(reference?.get("_RecordPath_")))?;
            let stem = path.rsplit(['/', '\\']).next()?;
            Some(stem.strip_suffix(".json").unwrap_or(stem).to_string())
        });
    Some(ServiceProvider {
        services_class,
        repair_available: flag("repairAvailable"),
        use_zone_servicing: flag("useZoneServicing"),
        allow_hostile: flag("allowHostile"),
        using_require_being_landed: flag("usingRequireBeingLanded"),
    })
}

/// What a carrier's landing repair service spends on the whole hull (see [`ASSUMPTIONS`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceEstimate {
    /// `game-salvage` `repairServices[].area`.
    pub service: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commodity: Option<String>,
    /// `hullHealth / commodityToHitPoints`, two decimals; the unit is not stated.
    pub units: f64,
}

/// What a full hull repair has to restore, from the vehicle's `hullDefinitions` parts.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Repair {
    /// Sum of every hull part's health.
    pub hull_health: f64,
    /// How many hull parts that sums.
    pub parts: usize,
    /// Canisters per repair tool (`game-salvage` `tools[].item`); see [`ASSUMPTIONS`].
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub canisters_estimate: Map<String, Value>,
    /// Commodity a carrier's repair service spends on this hull; see [`ASSUMPTIONS`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ship_service_estimate: Option<ServiceEstimate>,
}

/// [`Repair`] of a parts list: the health sum and, for each tool with a Repair mode and a
/// canister, `hullHealth * healthToAmmoRatio / canisterCapacity`, to two decimals. Tools
/// come in name order; one with the canister and ratio of an earlier tool is skipped.
pub fn hull_repair(
    parts: &[HullPart],
    tools: &[crate::domains::salvage::RepairTool],
    services: &[crate::domains::salvage::RepairService],
) -> Option<Repair> {
    let hull_health: f64 = parts.iter().map(|p| p.health).sum();
    if hull_health <= 0.0 {
        return None;
    }
    let mut canisters_estimate = Map::new();
    let mut seen: Vec<(&str, f64)> = Vec::new();
    for tool in tools {
        let ratio = tool.repair.as_ref().and_then(|r| r.health_to_ammo_ratio);
        if let (Some(ratio), Some(capacity)) = (ratio, tool.canister_capacity.filter(|c| *c > 0.0))
        {
            // A skin of a tool already counted: same canister, same ratio.
            let key = (tool.canister.as_deref().unwrap_or_default(), ratio);
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            canisters_estimate.insert(
                tool.item.clone(),
                number(round_to(hull_health * ratio / capacity, 100.0)),
            );
        }
    }
    let ship_service_estimate = services
        .iter()
        .filter(|s| s.ty == "RepairShipServiceDef")
        .find_map(|s| {
            let per_unit = s.commodity_to_hit_points.filter(|c| *c > 0.0)?;
            Some(ServiceEstimate {
                service: s.area.clone(),
                commodity: s.commodity.clone(),
                units: round_to(hull_health / per_unit, 100.0),
            })
        });
    Some(Repair {
        hull_health,
        parts: parts.len(),
        canisters_estimate,
        ship_service_estimate,
    })
}

/// What the stock loadout and role let a vehicle do. Keys and rules are sc-telemetry's
/// `derive_caps`; `cargoKnown: false` marks a vehicle with no cargo data at all (no cargo
/// grid in the stock loadout, no cargo SCU), where `cargo: false` means unknown, not none.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Capabilities {
    pub mining: bool,
    pub salvage: bool,
    pub refuel: bool,
    pub tractor: bool,
    pub guns: bool,
    pub scan: bool,
    pub quantum: bool,
    pub qed: bool,
    pub emp: bool,
    pub missiles: bool,
    pub cargo: bool,
    /// `totals.cargoScu` to 2 dp when positive, else null.
    pub cargo_scu: Option<f64>,
    #[serde(rename = "cargoKnown", skip_serializing_if = "Option::is_none")]
    pub cargo_known: Option<bool>,
}

/// `_present`: a bool is itself, a number is > 0, a list or object is non-empty.
fn present(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x > 0.0),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
        _ => false,
    }
}

/// `derive_caps` over a vehicle's role, stock loadout and totals. `salvage` is the role or a
/// stock salvage head (`loadout.salvageHeads`), the same vehicles `game-salvage` lists.
pub fn derive_capabilities(
    role: Option<&str>,
    loadout: Option<&Map<String, Value>>,
    totals: Option<&Map<String, Value>>,
) -> Capabilities {
    let role = role.unwrap_or_default().to_lowercase();
    let slot = |k: &str| loadout.and_then(|l| l.get(k));
    let has_type = |t: &str| {
        array(slot("weapons"))
            .iter()
            .any(|w| w.get("type").and_then(Value::as_str) == Some(t))
    };
    let cargo_scu = totals
        .and_then(|t| t.get("cargoScu"))
        .and_then(Value::as_f64)
        .filter(|x| *x > 0.0)
        .map(round2);
    let cargo = cargo_scu.is_some() || present(slot("cargoGrids"));
    Capabilities {
        mining: has_type("WeaponMining") || role.contains("mining"),
        salvage: role.contains("salvage") || present(slot("salvageHeads")),
        refuel: role.contains("refuel"),
        tractor: has_type("TractorBeam"),
        guns: has_type("WeaponGun") || present(slot("turrets")),
        scan: present(slot("radars")),
        quantum: present(slot("quantumDrives")),
        qed: present(slot("quantumEnforcement")),
        emp: has_type("EMP"),
        missiles: present(slot("missileRacks")),
        cargo,
        cargo_scu,
        cargo_known: (!cargo).then_some(false),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hull {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage_normalization: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resistances: Option<Map<String, Value>>,
    /// Health of the main vital part: the first part, in document order, that destroys the
    /// vehicle and has no vital ancestor (the body on most ships). See [`hull_health`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<f64>,
    /// The lowest health among the vital parts: several ships die from a part weaker than
    /// the body (a nose, a tail). Equal to `health` when there is one vital part.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vital_health_min: Option<f64>,
    /// Key into the top-level `hullDefinitions`: the vehicle XML definition, plus
    /// `#modification` when the record names one. Variants that share a definition share
    /// the parts list, so it is published once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<String>,
}

/// `(health, vitalHealthMin)` of a parts list: the first vital part with no vital ancestor,
/// and the weakest vital part. `None` when no part is vital.
pub fn hull_health(parts: &[HullPart]) -> Option<(f64, f64)> {
    let vital_ancestor = |p: &HullPart| {
        let mut up = p.parent.as_deref();
        let mut hops = 0;
        while let Some(name) = up {
            let Some(parent) = parts.iter().find(|x| x.name == name) else {
                break;
            };
            if parent.vital {
                return true;
            }
            up = parent.parent.as_deref();
            hops += 1;
            if hops > parts.len() {
                break;
            }
        }
        false
    };
    let main = parts.iter().find(|p| p.vital && !vital_ancestor(p))?;
    let min = parts
        .iter()
        .filter(|p| p.vital)
        .map(|p| p.health)
        .fold(f64::INFINITY, f64::min);
    Some((main.health, min))
}

/// What the vehicle XML says about who runs an item port: its `<ControllerDef
/// controllableTags>` (a label shared by a seat and the ports it controls), the port's
/// `defaultWeaponGroup`, and whether the controller has a `<UserDef>` (a seat a person uses).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PortControl {
    pub port: String,
    pub tags: Option<String>,
    pub weapon_group: Option<String>,
    pub user: bool,
}

/// `xmlPortControl`: every item port of a vehicle XML definition that carries
/// `controllableTags` or `defaultWeaponGroup`, in document order. `skipPart` subtrees and
/// the `Modifications` block are left out, as for the port flags.
pub fn xml_port_control(root: &crate::cryxml::XmlNode) -> Vec<PortControl> {
    use crate::cryxml::XmlNode;
    fn walk(node: &XmlNode, out: &mut Vec<PortControl>) {
        if node.tag == "Modifications" {
            return;
        }
        if node.tag == "Part" {
            if node.attr("skipPart") == Some("1") {
                return;
            }
            if let (Some(name), Some(port)) = (
                node.attr("name").filter(|n| !n.is_empty()),
                node.children.iter().find(|c| c.tag == "ItemPort"),
            ) {
                let def = port.children.iter().find(|c| c.tag == "ControllerDef");
                let text = |v: Option<&str>| {
                    v.map(str::trim)
                        .filter(|v| !v.is_empty())
                        .map(str::to_string)
                };
                let entry = PortControl {
                    port: name.to_string(),
                    tags: text(def.and_then(|d| d.attr("controllableTags"))),
                    weapon_group: text(port.attr("defaultWeaponGroup")),
                    user: def.is_some_and(|d| d.children.iter().any(|c| c.tag == "UserDef")),
                };
                if entry.tags.is_some() || entry.weapon_group.is_some() {
                    out.push(entry);
                }
            }
        }
        for c in &node.children {
            walk(c, out);
        }
    }
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

/// A `<Part damageMax>` of the vehicle XML definition (an entry of a `hullDefinitions` list).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HullPart {
    pub name: String,
    pub health: f64,
    /// The nearest ancestor part that has health.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// `detachRatio` as written in the XML. What it scales is not stated there; by the name,
    /// the damage ratio at which the part breaks off (inference).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detach_ratio: Option<f64>,
    /// A `Group` damage behaviour naming the `Destroy` damages group: the vehicle dies with it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub vital: bool,
}

/// `hullParts`: the parts of a vehicle XML definition that carry `damageMax`, depth first.
/// A part is vital when one of its damage behaviours is a `Group` naming the `Destroy`
/// damages group (`<DamageBehavior class="Group" damageRatioMin="1"><Group name="Destroy"/>`).
/// `skipPart="1"` subtrees and the `Modifications` block are left out, as for the item ports.
pub fn xml_hull_parts(root: &crate::cryxml::XmlNode) -> Vec<HullPart> {
    use crate::cryxml::XmlNode;
    fn vital(part: &XmlNode) -> bool {
        part.children
            .iter()
            .filter(|c| c.tag == "DamageBehaviors")
            .flat_map(|c| c.children.iter())
            .filter(|b| b.tag == "DamageBehavior" && b.attr("class") == Some("Group"))
            .flat_map(|b| b.children.iter())
            .any(|g| {
                g.tag == "Group"
                    && g.attr("name")
                        .is_some_and(|n| n.eq_ignore_ascii_case("Destroy"))
            })
    }
    fn walk(node: &XmlNode, parent: Option<&str>, out: &mut Vec<HullPart>) {
        if node.tag == "Modifications" {
            return;
        }
        let mut here = parent;
        if node.tag == "Part" {
            if node.attr("skipPart") == Some("1") {
                return;
            }
            let health = node
                .attr("damageMax")
                .and_then(|v| v.trim().parse::<f64>().ok());
            if let (Some(name), Some(health)) = (
                node.attr("name").filter(|n| !n.is_empty()),
                health.filter(|h| *h > 0.0),
            ) {
                out.push(HullPart {
                    name: name.to_string(),
                    health,
                    parent: parent.map(str::to_string),
                    detach_ratio: node.attr("detachRatio").and_then(|v| v.trim().parse().ok()),
                    vital: vital(node),
                });
                here = Some(name);
            }
        }
        for c in &node.children {
            walk(c, here, out);
        }
    }
    let mut out = Vec::new();
    walk(root, None, &mut out);
    out
}

/// `gunStation`: where a stock gun sits and who fires it. `port` is the vehicle hardpoint at
/// the top of the gun's loadout chain. `control` is read off the nearest turret above the
/// gun (the first ancestor that is a `Turret` / `TurretBase` with `SCItemTurretParams` and not a `gimbalMount`), by
/// MCsim's rules (`scripts/build_data.py`): a `TurretBase` is a manned turret; a `Turret`
/// with `SCItemTurretRemoteParams` is a gunner's remote turret; one without, a
/// `gimbalMount`, a port named for the pilot and a gun with no turret above it are the
/// pilot's; `_AI_Turret` items fire on their own. Point-defence guns are not in the stock
/// loadout entries this walks, so no station is ever point defence.
/// `controllableTags` / `defaultWeaponGroup` are the vehicle XML's own words for the top
/// port, published as written and not folded into `control`.
fn gun_station(
    entries: &[Entry],
    index: usize,
    vehicle: &GameRecord,
    ctx: &VehicleContext<'_>,
) -> Map<String, Value> {
    let mut top = index;
    let mut turret_at: Option<usize> = None;
    // A gimbal mount is itself a `Turret` item with turret params: it is the gun's mount,
    // not the turret someone sits in, so the search goes past it.
    let is_turret = |i: usize| {
        ctx.items
            .get(&entries[i].item.to_lowercase())
            .is_some_and(|r| {
                let def = attach_def(r);
                matches!(str_(def.get("Type")), Some("Turret" | "TurretBase"))
                    && component(r, "SCItemTurretParams").is_some()
                    && !str_(def.get("Tags"))
                        .unwrap_or("")
                        .split_whitespace()
                        .any(|t| t == "gimbalMount")
            })
    };
    while let Some(p) = entries[top].parent {
        top = p;
        if turret_at.is_none() && is_turret(top) {
            turret_at = Some(top);
        }
    }
    let root_port = entries[top].port.to_lowercase();
    let control = match turret_at {
        None => "pilot",
        Some(t) => {
            let entry = &entries[t];
            let record = ctx.items.get(&entry.item.to_lowercase()).copied();
            let def = record.map(attach_def);
            let text = |k: &str| def.and_then(|d| str_(d.get(k))).unwrap_or("");
            let ty = text("Type");
            let remote = record
                .and_then(|r| component(r, "SCItemTurretParams"))
                .and_then(|t| t.get("remoteTurret"))
                .is_some_and(Value::is_object);
            let named_pilot = |hp: &str| hp.ends_with("_pilot") || hp.contains("turret_pilot");
            if entry.item.to_lowercase().contains("_ai_turret") {
                "ai"
            } else if named_pilot(&entry.port.to_lowercase())
                || named_pilot(&root_port)
                || (ty == "Turret" && !remote)
            {
                "pilot"
            } else if ty == "TurretBase" {
                "manned"
            } else {
                "remote"
            }
        }
    };
    let xml = ctx
        .xml_control
        .get(&vehicle.short_name.to_lowercase())
        .and_then(|ports| ports.iter().find(|p| p.port.to_lowercase() == root_port));
    obj(vec![
        ("port", Some(s(&entries[top].port))),
        ("control", Some(s(control))),
        (
            "turret",
            turret_at
                .filter(|_| control != "pilot")
                .map(|t| s(&entries[t].item)),
        ),
        (
            "controllableTags",
            xml.and_then(|p| p.tags.as_deref()).map(s),
        ),
        (
            "defaultWeaponGroup",
            xml.and_then(|p| p.weapon_group.as_deref()).map(s),
        ),
    ])
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostCapacitor {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regen_per_second: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regen_delay: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Flight {
    /// Item record of the flight controller the numbers came from.
    pub controller: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scm_speed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_speed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boost_speed_forward: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boost_speed_backward: Option<f64>,
    /// How far the boosted speed limits sit above `scm_speed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed_wall: Option<SpeedWall>,
    /// Degrees per second.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pitch: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yaw: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roll: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boost_capacitor: Option<BoostCapacitor>,
    /// G-load that stuns the pilot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stun_threshold_gs: Option<f64>,
    /// Per-axis scales on linear and angular acceleration (`IFCSParams` top level), x/y/z
    /// as recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positive_linear_scale: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub negative_linear_scale: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positive_angular_scale: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub negative_angular_scale: Option<Map<String, Value>>,
    /// `speedProfile.*LinearTimeToFullSpeed`: seconds to full speed per axis.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positive_linear_time_to_full_speed: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub negative_linear_time_to_full_speed: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linear_accel_decay: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angular_accel_decay: Option<f64>,
    /// `afterburnerNew` beyond the capacitor figures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boost: Option<Boost>,
}

/// `flight.speedWall`: the boosted speed limits against `scmSpeed`, arithmetic on three
/// record fields. `headroom*` is the limit minus `scmSpeed` (negative when boosting
/// backward is capped below it), `ratio*` the limit over `scmSpeed` (3 dp).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeedWall {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headroom_forward: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headroom_backward: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ratio_forward: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ratio_backward: Option<f64>,
}

impl SpeedWall {
    /// `None` without a positive `scm` or without either boosted limit.
    fn of(scm: Option<f64>, forward: Option<f64>, backward: Option<f64>) -> Option<Self> {
        let scm = scm.filter(|s| *s > 0.0)?;
        if forward.is_none() && backward.is_none() {
            return None;
        }
        let round3 = |v: f64| (v * 1000.0).round() / 1000.0;
        Some(SpeedWall {
            headroom_forward: forward.map(|f| round2(f - scm)),
            headroom_backward: backward.map(|b| round2(b - scm)),
            ratio_forward: forward.map(|f| round3(f / scm)),
            ratio_backward: backward.map(|b| round3(b / scm)),
        })
    }
}

/// `IFCSParams.afterburnerNew` fields besides `boostCapacitor`. Vectors are x/y/z as
/// recorded.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Boost {
    /// `capacitorAfterburnerIdleCost`: capacitor drained per second while boosting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_cost: Option<f64>,
    /// `capacitorAfterburnerLinearCost` / `AngularCost`: extra drain by input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linear_cost: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angular_cost: Option<f64>,
    /// `afterburnerCapacitorThresholdRatio`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold_ratio: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accel_multiplier_positive: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accel_multiplier_negative: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lin_speed_multiplier_positive: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lin_speed_multiplier_negative: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ang_accel_multiplier: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ang_velocity_multiplier: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ramp_up_time: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ramp_down_time: Option<f64>,
    /// `capacitorMax / capacitorAfterburnerIdleCost`, seconds (see [`ASSUMPTIONS`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_estimate: Option<f64>,
}

/// One `SVehicleArmourModifier`: a modifier for a set of item types.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ArmourModifier {
    pub types: Vec<String>,
    pub modifier: f64,
}

/// `VehicleComponentParams` damage settings, copied.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DamageModel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_penetration_damage_multiplier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuse_penetration_damage_multiplier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub critical_part_explosion_chance: Option<f64>,
    /// Item types an explosion may damage; left out when the record's list is empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types_to_hit_with_explosions: Option<Vec<String>>,
    /// `vehicleArmourModifiers`; left out when the record has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub armour_modifiers: Option<Vec<ArmourModifier>>,
    /// `aiEngineeringOptions`, its booleans as recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_engineering_options: Option<Map<String, Value>>,
}

/// `SCItemShieldEmitterParams` of the stock `ShieldController`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShieldEmitter {
    /// The controller item.
    pub item: String,
    /// `Bubble` or `Quadrant`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_reallocation: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reconfiguration_cooldown: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_electrical_charge_damage_rate: Option<f64>,
}

/// `ResourceNetworkParams` ship-destruction fields of one game mode.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameModeRules {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ship_destruction_health_threshold: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ship_destruction_buffer_multiplier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_experimental_armor_penetration: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ship_pass_destroyed_part_damage_to_component: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ship_pass_destroyed_part_damage_to_child: Option<bool>,
}

/// `parseDamageModel`: the damage settings on a vehicle's `VehicleComponentParams`.
pub fn parse_damage_model(record: &GameRecord) -> Option<DamageModel> {
    let p = component(record, "VehicleComponentParams")?;
    let strings = |v: Option<&Value>| {
        let list: Vec<String> = array(v)
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        (!list.is_empty()).then_some(list)
    };
    let modifiers: Vec<ArmourModifier> = array(p.get("vehicleArmourModifiers"))
        .iter()
        .filter_map(|m| {
            Some(ArmourModifier {
                types: strings(m.get("types")).unwrap_or_default(),
                modifier: num(m.get("modifier"))?,
            })
        })
        .collect();
    let ai: Map<String, Value> = p
        .get("aiEngineeringOptions")
        .and_then(Value::as_object)
        .map(|o| {
            o.iter()
                .filter(|(k, v)| k.as_str() != "_Type_" && v.is_boolean())
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect()
        })
        .unwrap_or_default();
    let model = DamageModel {
        component_penetration_damage_multiplier: num(p.get("componentPenetrationDamageMultiplier")),
        fuse_penetration_damage_multiplier: num(p.get("fusePenetrationDamageMultiplier")),
        critical_part_explosion_chance: num(p.get("criticalPartExplosionChance")),
        types_to_hit_with_explosions: strings(p.get("typesToHitWithExplosions")),
        armour_modifiers: (!modifiers.is_empty()).then_some(modifiers),
        ai_engineering_options: (!ai.is_empty()).then_some(ai),
    };
    let empty = model.component_penetration_damage_multiplier.is_none()
        && model.fuse_penetration_damage_multiplier.is_none()
        && model.critical_part_explosion_chance.is_none()
        && model.types_to_hit_with_explosions.is_none()
        && model.armour_modifiers.is_none()
        && model.ai_engineering_options.is_none();
    (!empty).then_some(model)
}

/// The emitter of the first `ShieldController` in a vehicle's stock loadout.
pub fn parse_shield_emitter(
    record: &GameRecord,
    items: &HashMap<String, &GameRecord>,
) -> Option<ShieldEmitter> {
    loadout_entries(record).iter().find_map(|e| {
        let item = items.get(&e.item.to_lowercase())?;
        if str_(attach_def(item).get("Type")) != Some("ShieldController") {
            return None;
        }
        let p = component(item, "SCItemShieldEmitterParams")?;
        Some(ShieldEmitter {
            item: item.short_name.clone(),
            face_type: str_(p.get("FaceType")).map(str::to_string),
            max_reallocation: num(p.get("MaxReallocation")),
            reconfiguration_cooldown: num(p.get("ReconfigurationCooldown")),
            max_electrical_charge_damage_rate: num(p.get("MaxElectricalChargeDamageRate")),
        })
    })
}

/// `rules.gameModes`: each `GameMode` record's `params.resourceNetworkParams` ship-destruction
/// fields, keyed by the record's short name, in record-name order.
pub fn parse_game_mode_rules(records: &RecordSet) -> Map<String, Value> {
    let mut modes: Vec<(&str, GameModeRules)> = records
        .of_type("GameMode")
        .filter_map(|r| {
            let p = at(&r.value, "params.resourceNetworkParams").filter(|v| v.is_object())?;
            let b = |k: &str| p.get(k).and_then(Value::as_bool);
            Some((
                r.short_name.as_str(),
                GameModeRules {
                    ship_destruction_health_threshold: num(p.get("shipDestructionHealthThreshold")),
                    ship_destruction_buffer_multiplier: num(
                        p.get("shipDestructionBufferMultiplier")
                    ),
                    enable_experimental_armor_penetration: b("enableExperimentalArmorPenetration"),
                    ship_pass_destroyed_part_damage_to_component: b(
                        "shipPassDestroyedPartDamageToComponent",
                    ),
                    ship_pass_destroyed_part_damage_to_child: b(
                        "shipPassDestroyedPartDamageToChild",
                    ),
                },
            ))
        })
        .collect();
    modes.sort_by(|a, b| a.0.cmp(b.0));
    modes
        .into_iter()
        .filter_map(|(k, v)| serde_json::to_value(v).ok().map(|v| (k.to_string(), v)))
        .collect()
}

/// The records a loadout resolves against (`VehicleContext`).
pub struct VehicleContext<'a> {
    pub localization: &'a Localization,
    /// Ship item records by lower-case short name.
    pub items: HashMap<String, &'a GameRecord>,
    pub components: HashMap<String, Component>,
    pub weapons: HashMap<String, WeaponSummary>,
    pub missiles: HashMap<String, MissileSummary>,
    pub bombs: HashMap<String, MissileSummary>,
    /// Resource-network states of the items that are components, when they have any.
    pub states: HashMap<String, Vec<(String, ResourceProfile)>>,
    /// Items `game-fire` lists with a health pool.
    pub fire_parts: HashSet<String>,
    /// Item ports of each vehicle's XML definition (vehicle lower-case short name, then
    /// lower-case port name) with their flag words. Empty without the archive files.
    pub xml_ports: HashMap<String, HashMap<String, Vec<String>>>,
    /// `hullDefinitions` key of each vehicle (lower-case short name): its XML definition,
    /// plus `#modification`.
    pub xml_hull: HashMap<String, String>,
    /// Parts with health per `hullDefinitions` key.
    pub hull_definitions: std::collections::BTreeMap<String, Vec<HullPart>>,
    /// `game-salvage` `tools`, for `repair.canistersEstimate`.
    pub repair_tools: Vec<crate::domains::salvage::RepairTool>,
    /// `game-salvage` `repairServices`, for `repair.shipServiceEstimate`.
    pub repair_services: Vec<crate::domains::salvage::RepairService>,
    /// Every record, to follow `servicesClass`.
    pub records: &'a RecordSet,
    /// Item ports with control tags per vehicle (lower-case short name), in document order.
    pub xml_control: HashMap<String, Vec<PortControl>>,
}

/// `tidyClassifier`: `@vehicle_focus_combat` -> `combat`.
fn tidy_classifier(value: Option<&str>) -> Option<String> {
    let value = value.filter(|v| !v.is_empty())?;
    if !value.starts_with('@') {
        return Some(value.to_string());
    }
    // `.replace(/^@vehicle_(focus|class)_/i, "").replace(/^@/, "")`
    let lower = value.to_ascii_lowercase();
    let mut tail = value;
    for prefix in ["@vehicle_focus_", "@vehicle_class_"] {
        if lower.starts_with(prefix) {
            tail = &value[prefix.len()..];
            break;
        }
    }
    let tail = tail.strip_prefix('@').unwrap_or(tail);
    (!tail.is_empty()).then(|| tail.to_string())
}

fn parse_hull(record: &GameRecord) -> Option<Hull> {
    let vehicle = component(record, "VehicleComponentParams");
    let health = component(record, "SHealthComponentParams");
    let hull = Hull {
        damage_normalization: num(
            vehicle.and_then(|v| v.get("vehicleHullDamageNormalizationValue"))
        ),
        resistances: health_resistances(health.and_then(|h| h.get("DamageResistances"))),
        health: None,
        vital_health_min: None,
        definition: None,
    };
    (hull.damage_normalization.is_some() || hull.resistances.is_some()).then_some(hull)
}

/// One flattened loadout entry; `parent` indexes the same list.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub port: String,
    pub item: String,
    pub parent: Option<usize>,
}

/// `loadoutEntries`: flatten the loadout tree, depth first, keeping each entry's parent.
pub fn loadout_entries(record: &GameRecord) -> Vec<Entry> {
    fn walk(loadout: Option<&Value>, parent: Option<usize>, out: &mut Vec<Entry>) {
        let Some(entries) = loadout
            .and_then(|l| at(l, "entries"))
            .and_then(Value::as_array)
        else {
            return;
        };
        for e in entries.iter().filter(|e| e.is_object()) {
            let item = str_(e.get("entityClassName"))
                .or_else(|| referenced_name(e.get("entityClassReference")))
                .filter(|s| !s.is_empty());
            let port = str_(e.get("itemPortName"));
            let (Some(item), Some(port)) = (item, port) else {
                continue;
            };
            out.push(Entry {
                port: port.to_string(),
                item: item.to_string(),
                parent,
            });
            let me = out.len() - 1;
            walk(e.get("loadout"), Some(me), out);
        }
    }
    let mut out = Vec::new();
    walk(
        component(record, "SEntityComponentDefaultLoadoutParams").and_then(|c| c.get("loadout")),
        None,
        &mut out,
    );
    out
}

/// [`loadout_entries`], plus the ordnance a rack brings itself. A missile or bomb rack
/// mounted with no nested loadout is filled from its own ports' `defaultItem`
/// (`SItemPortDefaultItemDef.entityClass`), as the game spawns it. The Eclipse is one: it
/// mounts `MRCK_S09_AEGS_Eclipse` with `loadout: null`, and the rack's three ports default
/// to the Argos IX. `items`: lower-case short name -> ship item record.
pub fn stock_loadout_entries(
    record: &GameRecord,
    items: &HashMap<String, &GameRecord>,
) -> Vec<Entry> {
    let mut out = loadout_entries(record);
    for i in 0..out.len() {
        if out.iter().any(|c| c.parent == Some(i)) {
            continue;
        }
        let Some(rack) = items.get(&out[i].item.to_lowercase()) else {
            continue;
        };
        if !matches!(
            str_(attach_def(rack).get("Type")),
            Some("MissileLauncher" | "BombLauncher")
        ) {
            continue;
        }
        let Some(ports) = component(rack, "SItemPortContainerComponentParams")
            .and_then(|c| c.get("Ports"))
            .and_then(Value::as_array)
        else {
            continue;
        };
        for p in ports {
            let item = referenced_name(p.get("defaultItem").and_then(|d| d.get("entityClass")));
            if let (Some(item), Some(port)) = (item.filter(|s| !s.is_empty()), str_(p.get("Name")))
            {
                out.push(Entry {
                    port: port.to_string(),
                    item: item.to_string(),
                    parent: Some(i),
                });
            }
        }
    }
    out
}

/// `round(value, 2)`.
fn round2(x: f64) -> f64 {
    round_to(x, 100.0)
}

/// `sum`: rounded total of the present values, `None` when there are none.
fn sum(values: impl IntoIterator<Item = Option<f64>>) -> Option<f64> {
    let present: Vec<f64> = values.into_iter().flatten().collect();
    (!present.is_empty()).then(|| round2(present.iter().fold(0.0, |a, b| a + b)))
}

/// An object from `(key, value)` pairs in literal order, `None` values left out.
fn obj(fields: Vec<(&str, Option<Value>)>) -> Map<String, Value> {
    fields
        .into_iter()
        .filter_map(|(k, v)| v.map(|v| (k.to_string(), v)))
        .collect()
}

fn s(x: &str) -> Value {
    Value::String(x.to_string())
}

/// The words of an item port's flags (`"invisible uneditable"`), as written (a leading
/// `$` is kept).
pub fn flag_words(flags: Option<&str>) -> Vec<String> {
    flags
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

/// The flag words of the `SItemPortDef` named `port` anywhere in a record (an item's own
/// ports, or a vehicle entity's), matched without regard to case.
pub fn record_port_flags(record: &GameRecord, port: &str) -> Option<Vec<String>> {
    fn find(v: &Value, port: &str) -> Option<Vec<String>> {
        match v {
            Value::Object(m) => {
                if m.get("_Type_").and_then(Value::as_str) == Some("SItemPortDef")
                    && str_(m.get("Name")).is_some_and(|n| n.eq_ignore_ascii_case(port))
                {
                    return Some(flag_words(m.get("Flags").and_then(Value::as_str)));
                }
                m.values().find_map(|x| find(x, port))
            }
            Value::Array(a) => a.iter().find_map(|x| find(x, port)),
            _ => None,
        }
    }
    find(
        &Value::Object(component(record, "SItemPortContainerComponentParams")?.clone()),
        port,
    )
}

/// `countDuplicates`: identical entries (compared without `count`, `ports` and `stations`)
/// collapse into one, whose `count` key is appended at the end, as the JS assignment does.
/// The merged entry's `ports` (and a gun's `stations`) list every port it stands for, in
/// loadout order.
pub fn count_duplicates(items: &[Value]) -> Vec<Value> {
    let identity = |v: &Value| {
        let mut v = v.clone();
        if let Value::Object(m) = &mut v {
            m.shift_remove("count");
            m.shift_remove("ports");
            m.shift_remove("stations");
        }
        serde_json::to_string(&v).unwrap_or_default()
    };
    let mut out: Vec<Value> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    for item in items {
        let id = identity(item);
        match keys.iter().position(|k| *k == id) {
            Some(i) => {
                if let Value::Object(m) = &mut out[i] {
                    for list in ["ports", "stations"] {
                        if let (Some(Value::Array(have)), Some(more)) =
                            (m.get_mut(list), item.get(list).and_then(Value::as_array))
                        {
                            have.extend(more.iter().cloned());
                        }
                    }
                    let n = m.get("count").and_then(Value::as_f64).unwrap_or(1.0) + 1.0;
                    m.insert("count".into(), number(n));
                }
            }
            None => {
                out.push(item.clone());
                keys.push(id);
            }
        }
    }
    out
}

const GUN_TYPES: [&str; 5] = [
    "WeaponGun",
    "WeaponMining",
    "TractorBeam",
    "EMP",
    "WeaponDefensive",
];

/// `parseFlight`: IFCS speeds and rates off a flight controller.
pub fn parse_flight(controller: &GameRecord) -> Option<Flight> {
    let ifcs = component(controller, "IFCSParams")?;
    // `maxAngularVelocity` is the live figure; `speedProfile.angularVelocity` reads a
    // 60/200/60 placeholder on most hulls, so it is only a fallback (`??`).
    let angular = ifcs
        .get("maxAngularVelocity")
        .filter(|v| !v.is_null())
        .or_else(|| at_map(ifcs, "speedProfile.angularVelocity"));
    let boost = ifcs.get("afterburnerNew");
    let b = |k: &str| num(boost.and_then(|b| at(b, k)));
    let capacitor = BoostCapacitor {
        max: b("capacitorMax"),
        regen_per_second: b("capacitorRegenPerSec"),
        regen_delay: b("capacitorRegenDelayAfterUse"),
    };
    let has_capacitor = capacitor.max.is_some()
        || capacitor.regen_per_second.is_some()
        || capacitor.regen_delay.is_some();
    let a = |k: &str| num(angular.and_then(|a| at(a, k)));
    let scm_speed = num(ifcs.get("scmSpeed"));
    let boost_speed_forward = num(ifcs.get("boostSpeedForward"));
    let boost_speed_backward = num(ifcs.get("boostSpeedBackward"));
    Some(Flight {
        controller: controller.short_name.clone(),
        scm_speed,
        max_speed: num(ifcs.get("maxSpeed")),
        boost_speed_forward,
        boost_speed_backward,
        speed_wall: SpeedWall::of(scm_speed, boost_speed_forward, boost_speed_backward),
        // IFCS axes: x is pitch, y is roll, z is yaw.
        pitch: a("x"),
        yaw: a("z"),
        roll: a("y"),
        boost_capacitor: has_capacitor.then_some(capacitor.clone()),
        stun_threshold_gs: num(at_map(ifcs, "ifcsCoreParams.stunThresholdGs")),
        positive_linear_scale: vec(ifcs.get("positiveLinearScale")),
        negative_linear_scale: vec(ifcs.get("negativeLinearScale")),
        positive_angular_scale: vec(ifcs.get("positiveAngularScale")),
        negative_angular_scale: vec(ifcs.get("negativeAngularScale")),
        positive_linear_time_to_full_speed: vec(at_map(
            ifcs,
            "speedProfile.positiveLinearTimeToFullSpeed",
        )),
        negative_linear_time_to_full_speed: vec(at_map(
            ifcs,
            "speedProfile.negativeLinearTimeToFullSpeed",
        )),
        linear_accel_decay: num(ifcs.get("linearAccelDecay")),
        angular_accel_decay: num(ifcs.get("angularAccelDecay")),
        boost: parse_boost(boost, capacitor.max),
    })
}

/// `flightControllers[name].model`: the rest of `IFCSParams` as recorded, per controller
/// because many vehicles share one. The limiter types, the core timings, the second rate
/// and acceleration set (`speedProfile`, `accelerationData`, `jerkProfile`) and the other
/// boost block (`afterburner`, as `boostLegacy`). `vehicles[].flight` holds the rest.
pub fn flight_rest(controller: &GameRecord) -> Option<Map<String, Value>> {
    let ifcs = component(controller, "IFCSParams")?;
    let mut out = Map::new();
    let mut put = |key: &str, value: Option<Value>| {
        if let Some(v) = value {
            out.insert(key.to_string(), v);
        }
    };
    let text = |k: &str| str_(ifcs.get(k)).map(|s| Value::String(s.to_string()));
    let core = |k: &str| {
        at_map(ifcs, &format!("ifcsCoreParams.{k}"))
            .filter(|v| v.is_number())
            .cloned()
    };
    put("linearLimiterType", text("linearLimiterType"));
    put("pitchYawLimiterType", text("pitchYawLimiterType"));
    put("bootWaitTime", core("bootWaitTime"));
    put("spoolUpTime", core("spoolUpTime"));
    put(
        "speedProfile",
        copy_fields(
            ifcs.get("speedProfile"),
            &[
                "angularVelocity",
                "linearVelocityLimiter",
                "angularVelocityLimiter",
            ],
        )
        .map(Value::Object),
    );
    put(
        "accelerationData",
        copy_fields(
            ifcs.get("accelerationData"),
            &[
                "linearAccelerationLimiterDefault",
                "positiveLinearScale",
                "negativeLinearScale",
                "linearThrustPowerAssignmentModifier",
                "angularAccelerationLimiter",
                "positiveAngularScale",
                "negativeAngularScale",
                "angularThrustPowerAssignmentModifier",
            ],
        )
        .map(Value::Object),
    );
    put(
        "jerkProfile",
        copy_fields(
            ifcs.get("jerkProfile"),
            &[
                "linJerkTime",
                "linAccelerationDecay",
                "angJerkTime",
                "angAccelerationDecay",
            ],
        )
        .map(Value::Object),
    );
    put(
        "boostLegacy",
        parse_boost_legacy(ifcs.get("afterburner")).map(Value::Object),
    );
    (!out.is_empty()).then_some(out)
}

/// `fields` of a record struct as recorded, in that order: numbers and strings copied,
/// a Vec3 as `{x, y, z}`, a `BezierCurve` as its `points` (`[{x, y}, ...]`). Fields that
/// are missing, null or of another shape are left out; `None` when nothing is left.
fn copy_fields(block: Option<&Value>, fields: &[&str]) -> Option<Map<String, Value>> {
    let block = block?.as_object()?;
    let mut out = Map::new();
    for field in fields {
        let copied = match block.get(*field) {
            Some(v @ (Value::Number(_) | Value::String(_))) => Some(v.clone()),
            Some(Value::Object(o)) => match o.get("points") {
                Some(points) => Some(Value::Array(
                    array(Some(points))
                        .iter()
                        .filter_map(|p| vec(Some(p)).map(Value::Object))
                        .collect(),
                )),
                None => vec(block.get(*field)).map(Value::Object),
            },
            _ => None,
        };
        if let Some(v) = copied {
            out.insert((*field).to_string(), v);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// `flight.boostLegacy`: the `afterburner` block (the one `flight.boost` does not read),
/// with the same keys as `flight.boost` and its capacitor figures under `capacitor`. No
/// duration estimate.
fn parse_boost_legacy(block: Option<&Value>) -> Option<Map<String, Value>> {
    let ab = block.filter(|b| b.is_object())?;
    let mut out = match serde_json::to_value(parse_boost(Some(ab), None)?) {
        Ok(Value::Object(o)) => o,
        _ => Map::new(),
    };
    let n = |k: &str| num(ab.get(k));
    let capacitor = BoostCapacitor {
        max: n("capacitorMax"),
        regen_per_second: n("capacitorRegenPerSec"),
        regen_delay: n("capacitorRegenDelayAfterUse"),
    };
    if let Ok(Value::Object(c)) = serde_json::to_value(&capacitor)
        && !c.is_empty()
    {
        out.insert("capacitor".into(), Value::Object(c));
    }
    (!out.is_empty()).then_some(out)
}

/// `flight.boost`: `afterburnerNew` beyond the capacitor, with the boost duration estimate.
fn parse_boost(boost: Option<&Value>, capacitor_max: Option<f64>) -> Option<Boost> {
    let ab = boost.filter(|b| b.is_object())?;
    let n = |k: &str| num(ab.get(k));
    let v = |k: &str| vec(ab.get(k));
    let idle_cost = n("capacitorAfterburnerIdleCost");
    let out = Boost {
        idle_cost,
        linear_cost: n("capacitorAfterburnerLinearCost"),
        angular_cost: n("capacitorAfterburnerAngularCost"),
        threshold_ratio: n("afterburnerCapacitorThresholdRatio"),
        accel_multiplier_positive: v("afterburnAccelMultiplierPositive"),
        accel_multiplier_negative: v("afterburnAccelMultiplierNegative"),
        lin_speed_multiplier_positive: v("afterburnLinSpeedMultiplierPositive"),
        lin_speed_multiplier_negative: v("afterburnLinSpeedMultiplierNegative"),
        ang_accel_multiplier: v("afterburnAngAccelMultiplier"),
        ang_velocity_multiplier: v("afterburnAngVelocityMultiplier"),
        ramp_up_time: n("afterburnerRampUpTime"),
        ramp_down_time: n("afterburnerRampDownTime"),
        duration_estimate: match (capacitor_max, idle_cost) {
            (Some(max), Some(cost)) if cost > 0.0 => Some(round2(max / cost)),
            _ => None,
        },
    };
    let any = serde_json::to_value(&out)
        .ok()
        .and_then(|v| v.as_object().map(|o| !o.is_empty()))
        .unwrap_or(false);
    any.then_some(out)
}

fn parse_armor(component: Option<&Component>) -> Option<Map<String, Value>> {
    let c = component?;
    let detail = |k: &str| c.detail.as_ref().and_then(|d| d.get(k)).cloned();
    // `recordName.replace(/^[^.]+\./, "")`
    let item = match c.record_name.find('.') {
        Some(i) if i > 0 => &c.record_name[i + 1..],
        _ => c.record_name.as_str(),
    };
    Some(obj(vec![
        ("item", Some(s(item))),
        ("health", c.health.map(number)),
        ("deflection", detail("deflection")),
        ("damageMultiplier", detail("damageMultiplier")),
        (
            "signals",
            (!c.stats.is_empty()).then(|| Value::Object(c.stats.clone())),
        ),
        (
            "poolResistances",
            c.durability
                .as_ref()
                .and_then(|d| d.get("resistances"))
                .cloned(),
        ),
    ]))
}

/// `parsePowerPools`: power pips by item type, positive pools only.
pub fn parse_power_pools(record: &GameRecord) -> Option<Map<String, Value>> {
    let pools = component(record, "SItemPortContainerComponentParams")
        .and_then(|c| at_map(c, "resourceNetworkPowerPools.itemPools"))?
        .as_array()?;
    let mut out = Map::new();
    for pool in pools {
        let ty = str_(at(pool, "itemType"));
        let size = num(at(pool, "poolSize"));
        if let (Some(ty), Some(size)) = (ty, size)
            && size > 0.0
        {
            out.insert(ty.to_string(), number(size));
        }
    }
    (!out.is_empty()).then_some(out)
}

/// `DynamicPowerPool` entries: item type to `maxItemCount`, as recorded.
pub fn parse_dynamic_power_pools(record: &GameRecord) -> Option<Map<String, Value>> {
    let pools = component(record, "SItemPortContainerComponentParams")
        .and_then(|c| at_map(c, "resourceNetworkPowerPools.itemPools"))?
        .as_array()?;
    let mut out = Map::new();
    for pool in pools {
        let ty = str_(at(pool, "itemType"));
        let max = num(at(pool, "maxItemCount"));
        if let (Some(ty), Some(max)) = (ty, max) {
            out.insert(ty.to_string(), number(max));
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The `SRegenConsumerModifier` of the item in the vehicle's `engineeringBuff` port:
/// `{powerRatio, ammoLoad, regen}`. None without one, or when every multiplier is 1.
pub fn parse_weapon_capacitor_buff(
    record: &GameRecord,
    items: &HashMap<String, &GameRecord>,
) -> Option<Map<String, Value>> {
    fn find(v: &Value) -> Option<&Value> {
        match v {
            Value::Object(m) => m
                .get("regenModifier")
                .filter(|r| r.is_object())
                .or_else(|| m.values().find_map(find)),
            Value::Array(a) => a.iter().find_map(find),
            _ => None,
        }
    }
    let ports = component(record, "SItemPortContainerComponentParams")?
        .get("Ports")?
        .as_array()?;
    let item = ports
        .iter()
        .find(|p| str_(p.get("Name")).is_some_and(|n| n.eq_ignore_ascii_case("engineeringBuff")))
        .and_then(|p| referenced_name(at(p, "defaultItem.entityClass")))?;
    let modifiers = component(
        items.get(&item.to_lowercase())?,
        "EntityComponentAttachableModifierParams",
    )?;
    let modifier = modifiers.get("modifiers").and_then(find)?;
    let mut out = Map::new();
    for (key, field) in [
        ("powerRatio", "powerRatioMultiplier"),
        ("ammoLoad", "maxAmmoLoadMultiplier"),
        ("regen", "maxRegenPerSecMultiplier"),
    ] {
        out.insert(key.to_string(), number(num(modifier.get(field))?));
    }
    out.values().any(|v| v.as_f64() != Some(1.0)).then_some(out)
}

/// Whether a vehicle's stock loadout carries a salvage head, by the rules [`parse_loadout`]
/// files one under `salvageHeads`.
pub fn carries_salvage_head(record: &GameRecord, items: &HashMap<String, &GameRecord>) -> bool {
    let entries = loadout_entries(record);
    let ty = |item: &str| {
        items
            .get(&item.to_lowercase())
            .and_then(|r| str_(attach_def(r).get("Type")))
    };
    entries.iter().any(|e| {
        ty(&e.item) == Some("SalvageHead")
            && !e
                .parent
                .and_then(|p| ty(&entries[p].item))
                .is_some_and(|t| GUN_TYPES.contains(&t))
    })
}

/// Loadout lists `fireParts` reads, in MCsim `build_fire.py`'s order (bombs added).
const FIRE_SLOTS: [&str; 12] = [
    "radars",
    "powerPlants",
    "coolers",
    "shields",
    "quantumDrives",
    "jumpDrives",
    "lifeSupport",
    "batteries",
    "fuelTanks",
    "quantumFuelTanks",
    "missiles",
    "bombs",
];

/// A part's state profile by name, else its default (`Online`, else its first state).
fn state_or_default<'a>(
    states: &'a [(String, ResourceProfile)],
    name: &str,
) -> Option<&'a ResourceProfile> {
    let default = || {
        states
            .iter()
            .find(|(n, _)| n == "Online")
            .or_else(|| states.first())
            .map(|(_, p)| p)
    };
    if name == "Online" {
        return default();
    }
    states
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, p)| p)
        .or_else(default)
}

/// `totals.byStateEstimate`: draw and signatures of the stock components per power state.
fn by_state(parts: &[&[(String, ResourceProfile)]]) -> Option<Map<String, Value>> {
    let mut names: Vec<&str> = vec!["Online"];
    for states in parts {
        let default = state_or_default(states, "Online");
        for (n, p) in states.iter() {
            if !names.contains(&n.as_str()) && !default.is_some_and(|d| std::ptr::eq(d, p)) {
                names.push(n);
            }
        }
    }
    let mut out = Map::new();
    for name in names {
        let picked: Vec<&ResourceProfile> = parts
            .iter()
            .filter_map(|states| state_or_default(states, name))
            .collect();
        let total = |get: fn(&ResourceProfile) -> Option<f64>| {
            sum(picked.iter().copied().map(get)).map(number)
        };
        let row = obj(vec![
            ("powerDraw", total(|p| p.consumed("Power"))),
            ("coolantDraw", total(|p| p.consumed("Coolant"))),
            ("em", total(|p| p.em)),
            ("ir", total(|p| p.ir)),
        ]);
        // Another state that sums to the same figures as Online says nothing new.
        let same_as_online =
            name != "Online" && out.get("Online") == Some(&Value::Object(row.clone()));
        if !row.is_empty() && !same_as_online {
            out.insert(name.to_string(), Value::Object(row));
        }
    }
    (!out.is_empty()).then_some(out)
}

/// What [`parse_loadout`] resolves.
#[derive(Debug, Default)]
pub struct Resolved {
    pub loadout: Option<Map<String, Value>>,
    pub totals: Option<Map<String, Value>>,
    pub flight: Option<Flight>,
    pub armor: Option<Map<String, Value>>,
    pub fire_parts: Option<Vec<String>>,
}

fn push(loadout: &mut Map<String, Value>, key: &str, item: Map<String, Value>) {
    if let Value::Array(a) = loadout
        .entry(key.to_string())
        .or_insert_with(|| Value::Array(Vec::new()))
    {
        a.push(Value::Object(item));
    }
}

fn retro_port(port: &str) -> bool {
    port.to_lowercase().contains("retro")
}

fn f(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}

/// `parseLoadout`.
pub fn parse_loadout(record: &GameRecord, ctx: &VehicleContext<'_>) -> Resolved {
    let mut loadout = Map::new();
    let mut flight: Option<Flight> = None;
    let (mut main, mut retro, mut maneuver) = (0u32, 0u32, 0u32);
    let mut countermeasures = Map::new();
    let mut turrets = 0u32;
    let mut racks = 0u32;
    let mut powered: Vec<&[(String, ResourceProfile)]> = Vec::new();

    let entries = stock_loadout_entries(record, &ctx.items);
    for (index, entry) in entries.iter().enumerate() {
        let Some(item_record) = ctx.items.get(&entry.item.to_lowercase()).copied() else {
            continue;
        };
        // AI variants fix a gun straight to the hardpoint and keep a stale child entry
        // naming the same gun under it. A gun holds attachments, not guns.
        let parent = entry.parent.map(|p| &entries[p]);
        let parent_record = parent.and_then(|p| ctx.items.get(&p.item.to_lowercase()));
        if let Some(pr) = parent_record
            && GUN_TYPES.contains(&str_(attach_def(pr).get("Type")).unwrap_or(""))
        {
            continue;
        }
        let def = attach_def(item_record);
        let ty = str_(def.get("Type"));
        let sub_type = str_(def.get("SubType"));
        let key = item_record.short_name.to_lowercase();
        let comp = ctx.components.get(&key);
        if let Some(states) = ctx.states.get(&key) {
            powered.push(states);
        }
        let base_name = comp
            .filter(|c| c.is_template.is_none())
            .map(|c| c.name.clone());
        let base_size = comp.and_then(|c| c.size).or_else(|| num(def.get("Size")));
        // The port this entry sits in: on the parent item's record for a nested entry,
        // else on the vehicle entity, else in the vehicle's XML definition.
        let flags = match parent {
            Some(_) => parent_record.and_then(|pr| record_port_flags(pr, &entry.port)),
            None => record_port_flags(record, &entry.port).or_else(|| {
                ctx.xml_ports
                    .get(&record.short_name.to_lowercase())
                    .and_then(|ports| ports.get(&entry.port.to_lowercase()))
                    .cloned()
            }),
        };
        let port = Value::Object(obj(vec![
            ("name", Some(s(&entry.port))),
            (
                "flags",
                flags.map(|f| Value::Array(f.into_iter().map(Value::String).collect())),
            ),
        ]));
        let base = |extra: Vec<(&str, Option<Value>)>| {
            let mut fields = vec![
                ("item", Some(s(&item_record.short_name))),
                ("name", base_name.clone().map(Value::String)),
                ("size", base_size.map(number)),
            ];
            for (k, v) in extra {
                match fields.iter_mut().find(|(fk, _)| *fk == k) {
                    Some(slot) => slot.1 = v,
                    None => fields.push((k, v)),
                }
            }
            fields.push(("ports", Some(Value::Array(vec![port.clone()]))));
            obj(fields)
        };
        let parent_item = parent.map(|p| s(&p.item));

        match ty {
            Some("Shield") => push(&mut loadout, "shields", base(vec![])),
            Some("PowerPlant") => push(&mut loadout, "powerPlants", base(vec![])),
            Some("Cooler") => push(&mut loadout, "coolers", base(vec![])),
            Some("QuantumDrive") => push(&mut loadout, "quantumDrives", base(vec![])),
            Some("QuantumInterdictionGenerator") => {
                push(&mut loadout, "quantumEnforcement", base(vec![]));
            }
            Some("JumpDrive") => push(&mut loadout, "jumpDrives", base(vec![])),
            Some("Radar") => push(&mut loadout, "radars", base(vec![])),
            Some("Armor") => {
                loadout.insert("armor".into(), Value::Object(base(vec![])));
            }
            Some("FlightController") => {
                if flight.is_none() {
                    flight = parse_flight(item_record);
                }
            }
            Some("LifeSupportGenerator") => push(&mut loadout, "lifeSupport", base(vec![])),
            Some("FuelTank" | "ExternalFuelTank") => {
                push(&mut loadout, "fuelTanks", base(vec![]));
            }
            Some("QuantumFuelTank") => push(&mut loadout, "quantumFuelTanks", base(vec![])),
            Some("FuelIntake") => push(&mut loadout, "fuelIntakes", base(vec![])),
            Some("CargoGrid") => {
                // The grid's container, copied from its component entry so a consumer
                // needs no join: sizes in metres, `cells` in 1.25 m cells when whole.
                let detail = |k: &str| {
                    comp.and_then(|c| c.detail.as_ref())
                        .and_then(|d| d.get(k))
                        .cloned()
                };
                push(
                    &mut loadout,
                    "cargoGrids",
                    base(vec![
                        ("container", detail("container")),
                        ("dimensions", detail("interiorDimensions")),
                        ("cells", detail("cells")),
                        ("scu", comp.and_then(|c| c.stat("scu")).map(number)),
                        ("minPermittedItemSize", detail("minPermittedItemSize")),
                        ("maxPermittedItemSize", detail("maxPermittedItemSize")),
                        ("isExternalContainer", detail("isExternalContainer")),
                        // Also set for a grid item with no container component at all
                        // (the Hull A cargo plate), which has no component entry.
                        (
                            "noContainer",
                            detail("container").is_none().then_some(Value::Bool(true)),
                        ),
                    ]),
                );
            }
            Some(t @ ("MainThruster" | "ManneuverThruster")) => {
                if sub_type == Some("Retro") || retro_port(&entry.port) {
                    retro += 1;
                } else if t == "MainThruster" {
                    main += 1;
                } else {
                    maneuver += 1;
                }
            }
            Some("Turret" | "TurretBase" | "UtilityTurret") => turrets += 1,
            Some("MissileLauncher" | "GroundVehicleMissileLauncher" | "BombLauncher") => {
                racks += 1;
            }
            Some("Missile") => {
                let missile = ctx.missiles.get(&key);
                let name = missile
                    .map(|m| m.name.clone())
                    .or_else(|| base_name.clone());
                let size = missile.and_then(|m| m.size).or(base_size);
                push(
                    &mut loadout,
                    "missiles",
                    base(vec![
                        ("name", name.map(Value::String)),
                        ("size", size.map(number)),
                        ("rack", parent_item),
                        (
                            "damage",
                            total_damage(missile.and_then(|m| m.damage.as_ref())).map(number),
                        ),
                    ]),
                );
            }
            Some("Bomb") => {
                let bomb = ctx.bombs.get(&key);
                let name = bomb.map(|m| m.name.clone()).or_else(|| base_name.clone());
                let size = bomb.and_then(|m| m.size).or(base_size);
                push(
                    &mut loadout,
                    "bombs",
                    base(vec![
                        ("name", name.map(Value::String)),
                        ("size", size.map(number)),
                        ("rack", parent_item),
                        (
                            "damage",
                            total_damage(bomb.and_then(|m| m.damage.as_ref())).map(number),
                        ),
                    ]),
                );
            }
            Some("Battery") => push(&mut loadout, "batteries", base(vec![])),
            Some(t @ ("SalvageHead" | "SalvageModifier" | "SalvageInternalStorage")) => {
                let identity = item_identity(item_record, ctx.localization);
                let name = base_name
                    .clone()
                    .or_else(|| identity.is_template.is_none().then_some(identity.name));
                let (list, extra) = match t {
                    "SalvageHead" => ("salvageHeads", ("mount", parent_item)),
                    "SalvageModifier" => ("salvageModifiers", ("head", parent_item)),
                    _ => (
                        "salvageStorage",
                        (
                            "scu",
                            num(component(item_record, "ResourceContainer")
                                .and_then(|c| at_map(c, "capacity.standardCargoUnits")))
                            .map(number),
                        ),
                    ),
                };
                push(
                    &mut loadout,
                    list,
                    base(vec![("name", name.map(Value::String)), extra]),
                );
            }
            Some("WeaponDefensive") => {
                let ammo = comp
                    .and_then(|c| c.detail.as_ref())
                    .and_then(|d| str_(d.get("ammo")));
                let kind = ammo.and_then(|a| a.rsplit('_').next());
                let capacity = comp.and_then(|c| c.stat("maxAmmoCount"));
                if let (Some(kind), Some(capacity)) = (kind.filter(|k| !k.is_empty()), capacity) {
                    let prev = countermeasures
                        .get(kind)
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0);
                    countermeasures.insert(kind.to_string(), number(prev + capacity));
                }
                push(
                    &mut loadout,
                    "countermeasures",
                    base(vec![
                        ("ammo", ammo.map(s)),
                        ("capacity", capacity.map(number)),
                    ]),
                );
            }
            Some(t) if GUN_TYPES.contains(&t) => {
                let weapon = ctx.weapons.get(&key);
                let name = weapon.map(|w| w.name.clone()).or_else(|| base_name.clone());
                let size = weapon.and_then(|w| w.size).or(base_size);
                push(
                    &mut loadout,
                    "weapons",
                    base(vec![
                        ("name", name.map(Value::String)),
                        ("size", size.map(number)),
                        ("type", Some(s(t))),
                        ("mount", parent_item),
                        ("dps", weapon.and_then(|w| w.dps).map(number)),
                        (
                            "stations",
                            Some(Value::Array(vec![Value::Object(gun_station(
                                &entries, index, record, ctx,
                            ))])),
                        ),
                    ]),
                );
            }
            _ => {}
        }
    }

    // `for (const key of Object.keys(loadout))`: collapse every list.
    let keys: Vec<String> = js_key_order(&loadout).into_iter().cloned().collect();
    for k in keys {
        if let Some(Value::Array(list)) = loadout.get(&k) {
            let collapsed = count_duplicates(list);
            loadout.insert(k, Value::Array(collapsed));
        }
    }

    if main + retro + maneuver > 0 {
        let n = |c: u32| (c > 0).then(|| Value::from(c));
        loadout.insert(
            "thrusters".into(),
            Value::Object(obj(vec![
                ("main", n(main)),
                ("retro", n(retro)),
                ("maneuver", n(maneuver)),
            ])),
        );
    }
    if turrets > 0 {
        loadout.insert("turrets".into(), Value::from(turrets));
    }
    if racks > 0 {
        loadout.insert("missileRacks".into(), Value::from(racks));
    }
    if loadout.is_empty() {
        return Resolved {
            flight,
            ..Resolved::default()
        };
    }
    // Seats of the vehicle XML: item ports whose controller a person uses, with the control
    // tag they share with the ports they run (see `stations[].controllableTags`).
    let seats: Vec<Value> = ctx
        .xml_control
        .get(&record.short_name.to_lowercase())
        .into_iter()
        .flatten()
        .filter(|p| p.user)
        .filter_map(|p| {
            Some(Value::Object(obj(vec![
                ("port", Some(s(&p.port))),
                ("controllableTags", Some(s(p.tags.as_deref()?))),
            ])))
        })
        .collect();
    if !seats.is_empty() {
        loadout.insert("seats".into(), Value::Array(seats));
    }

    let list = |k: &str| -> &[Value] { array(loadout.get(k)) };
    let times = |value: Option<f64>, count: Option<f64>| value.map(|v| v * count.unwrap_or(1.0));
    let stat = |k: &str, field: &str| {
        sum(list(k).iter().map(|i| {
            let item = i.get("item").and_then(Value::as_str).unwrap_or_default();
            times(
                ctx.components
                    .get(&item.to_lowercase())
                    .and_then(|c| c.stat(field)),
                f(i, "count"),
            )
        }))
    };
    let count_of = |k: &str| {
        loadout.get(k).and_then(Value::as_array).map(|items| {
            items
                .iter()
                .map(|i| f(i, "count").unwrap_or(1.0))
                .fold(0.0, |a, b| a + b)
        })
    };
    let thrust = |role: &str| {
        sum(entries.iter().map(|e| {
            let c = ctx.components.get(&e.item.to_lowercase())?;
            if c.category != "thrusters" {
                return None;
            }
            let is_retro = c.sub_type.as_deref() == Some("Retro") || retro_port(&e.port);
            let is_main = c.ty.as_deref() == Some("MainThruster");
            let matches = match role {
                "Retro" => is_retro,
                "Main" => is_main && !is_retro,
                _ => !is_main && !is_retro,
            };
            if matches {
                c.stat("thrustCapacity")
            } else {
                None
            }
        }))
    };
    let armor_item = loadout
        .get("armor")
        .and_then(|a| a.get("item"))
        .and_then(Value::as_str)
        .map(str::to_lowercase);
    let armor_component = armor_item.as_ref().and_then(|k| ctx.components.get(k));

    let totals = obj(vec![
        (
            "weaponDps",
            sum(list("weapons")
                .iter()
                .map(|w| times(f(w, "dps"), f(w, "count"))))
            .map(number),
        ),
        ("weapons", count_of("weapons").map(number)),
        ("missiles", count_of("missiles").map(number)),
        (
            "missileDamage",
            sum(list("missiles")
                .iter()
                .map(|m| times(f(m, "damage"), f(m, "count"))))
            .map(number),
        ),
        (
            "shieldHealth",
            stat("shields", "MaxShieldHealth").map(number),
        ),
        ("shieldRegen", stat("shields", "MaxShieldRegen").map(number)),
        (
            "armorHealth",
            armor_component.and_then(|c| c.health).map(number),
        ),
        (
            "powerOutput",
            stat("powerPlants", "powerOutput").map(number),
        ),
        ("fuel", stat("fuelTanks", "standardCargoUnits").map(number)),
        (
            "quantumFuel",
            stat("quantumFuelTanks", "standardCargoUnits").map(number),
        ),
        ("cargoScu", stat("cargoGrids", "scu").map(number)),
        ("thrustMain", thrust("Main").map(number)),
        ("thrustRetro", thrust("Retro").map(number)),
        ("thrustManeuver", thrust("Maneuver").map(number)),
        (
            "countermeasures",
            (!countermeasures.is_empty()).then(|| Value::Object(countermeasures.clone())),
        ),
        ("bombs", count_of("bombs").map(number)),
        (
            "bombDamage",
            sum(list("bombs")
                .iter()
                .map(|m| times(f(m, "damage"), f(m, "count"))))
            .map(number),
        ),
        ("salvage", {
            let row = obj(vec![
                ("heads", count_of("salvageHeads").map(number)),
                ("modifiers", count_of("salvageModifiers").map(number)),
                (
                    "storageScu",
                    sum(list("salvageStorage")
                        .iter()
                        .map(|s| times(f(s, "scu"), f(s, "count"))))
                    .map(number),
                ),
            ]);
            (!row.is_empty()).then_some(Value::Object(row))
        }),
        ("byStateEstimate", by_state(&powered).map(Value::Object)),
    ]);

    let mut fire_parts: Vec<String> = Vec::new();
    for slot in FIRE_SLOTS {
        for i in list(slot) {
            let Some(item) = i.get("item").and_then(Value::as_str) else {
                continue;
            };
            if ctx.fire_parts.contains(&item.to_lowercase())
                && !fire_parts.iter().any(|p| p == item)
            {
                fire_parts.push(item.to_string());
            }
        }
    }

    let armor = if armor_item.is_some() {
        parse_armor(armor_component)
    } else {
        None
    };
    Resolved {
        loadout: Some(loadout),
        totals: Some(totals),
        flight,
        armor,
        fire_parts: (!fire_parts.is_empty()).then_some(fire_parts),
    }
}

/// `parseVehicle`; the loadout is resolved only with a context.
pub fn parse_vehicle(
    record: &GameRecord,
    localization: &Localization,
    ctx: Option<&VehicleContext<'_>>,
) -> Option<Vehicle> {
    let params = component(record, "VehicleComponentParams")?;
    let raw_name = str_(params.get("vehicleName"));
    let display_name = raw_name.and_then(|n| crate::localization::localize_str(localization, n));
    let description = localize(localization, params.get("vehicleDescription"));
    // Career and role resolve through the string table when present, and fall back to the
    // key's own tail when the table has no entry for them.
    let career = localize(localization, params.get("vehicleCareer"));
    let role = localize(localization, params.get("vehicleRole"));
    let resolved = ctx.map_or_else(Resolved::default, |c| parse_loadout(record, c));
    let placeholder = is_placeholder_name(display_name);
    let classify = |value: Option<&str>, key: &str| {
        if is_placeholder_name(value) {
            tidy_classifier(str_(params.get(key)))
        } else {
            value.map(str::to_string)
        }
    };
    let role = classify(role, "vehicleRole");
    let capabilities = derive_capabilities(
        role.as_deref(),
        resolved.loadout.as_ref(),
        resolved.totals.as_ref(),
    );

    Some(Vehicle {
        name: if placeholder {
            record.short_name.clone()
        } else {
            display_name.unwrap_or_default().to_string()
        },
        record_name: record.name.clone(),
        id: record.id.clone(),
        display_name: (!placeholder).then(|| display_name.unwrap_or_default().to_string()),
        description: (!is_placeholder_name(description))
            .then(|| description.unwrap_or_default().to_string()),
        loc: loc_refs(
            localization,
            params.get("vehicleName"),
            params.get("vehicleDescription"),
        ),
        manufacturer: referenced_name(params.get("manufacturer")).map(str::to_string),
        movement_class: str_(params.get("movementClass")).map(str::to_string),
        career: classify(career, "vehicleCareer"),
        role,
        crew_size: num(params.get("crewSize")),
        size: num(attach_def(record).get("Size")),
        is_gravlev: (params.get("isGravlevVehicle") == Some(&Value::Bool(true))).then_some(true),
        bounding_box: vec(params.get("maxBoundingBoxSize")),
        hull: {
            let mut hull = parse_hull(record);
            if let Some((key, parts)) = ctx.and_then(|c| {
                let key = c.xml_hull.get(&record.short_name.to_lowercase())?;
                Some((key, c.hull_definitions.get(key)?))
            }) {
                let h = hull.get_or_insert(Hull {
                    damage_normalization: None,
                    resistances: None,
                    health: None,
                    vital_health_min: None,
                    definition: None,
                });
                if let Some((health, min)) = hull_health(parts) {
                    h.health = Some(health);
                    h.vital_health_min = Some(min);
                }
                h.definition = Some(key.clone());
            }
            hull
        },
        damage_model: parse_damage_model(record),
        insurance: parse_insurance(record),
        repair: ctx.and_then(|c| {
            let key = c.xml_hull.get(&record.short_name.to_lowercase())?;
            hull_repair(
                c.hull_definitions.get(key)?,
                &c.repair_tools,
                &c.repair_services,
            )
        }),
        services: parse_services(record, ctx.map(|c| c.records)),
        cargo_handling: parse_cargo_handling(record),
        cross_section: vec(component(record, "SSCSignatureSystemParams")
            .and_then(|c| at_map(c, "radarProperties.crossSectionParams.crossSection"))),
        loadout: resolved.loadout,
        totals: resolved.totals,
        flight: resolved.flight,
        armor: resolved.armor,
        shield_emitter: ctx.and_then(|c| parse_shield_emitter(record, &c.items)),
        power_pools: parse_power_pools(record),
        dynamic_power_pools: parse_dynamic_power_pools(record),
        weapon_capacitor_buff: ctx.and_then(|c| parse_weapon_capacitor_buff(record, &c.items)),
        fire_parts: resolved.fire_parts,
        capabilities,
        is_template: placeholder.then_some(true),
    })
}

/// `buildVehicleContext`: every ship item, component, gun and missile a loadout can name.
pub fn build_vehicle_context<'a>(
    records: &'a RecordSet,
    localization: &'a Localization,
    entities: &'a HashMap<String, &'a GameRecord>,
) -> VehicleContext<'a> {
    let items = index_ship_items(records);
    let containers = index_containers(records);
    let weapon_ctx = WeaponContext {
        localization,
        ammo: index_ammo(records),
        entities,
    };
    let mut components = HashMap::new();
    let mut weapons = HashMap::new();
    let mut missiles = HashMap::new();
    let mut bombs = HashMap::new();
    let mut states = HashMap::new();
    let mut fire_parts = HashSet::new();
    for (key, record) in &items {
        if let Some(c) = parse_component(record, localization, Some(&containers)) {
            components.insert(key.clone(), c);
            let s = resource_states(record);
            if !s.is_empty() {
                states.insert(key.clone(), s);
            }
        }
        if parse_fire_item(record, localization).is_some_and(|f| f.health.is_some_and(|h| h != 0.0))
        {
            fire_parts.insert(key.clone());
        }
        if !record
            .record_path
            .to_lowercase()
            .contains("/scitem/ships/weapons/")
        {
            continue;
        }
        if let Some(m) = parse_missile(record, localization) {
            missiles.insert(key.clone(), m);
            continue;
        }
        if let Some(b) = parse_bomb(record, localization) {
            bombs.insert(key.clone(), b);
            continue;
        }
        if let Some(w) = parse_weapon(record, &weapon_ctx) {
            weapons.insert(key.clone(), w);
        }
    }
    VehicleContext {
        localization,
        items,
        components,
        weapons,
        missiles,
        bombs,
        states,
        fire_parts,
        xml_ports: HashMap::new(),
        xml_hull: HashMap::new(),
        hull_definitions: std::collections::BTreeMap::new(),
        repair_tools: crate::domains::salvage::repair_tools(records, localization),
        repair_services: crate::domains::salvage::repair_services(records),
        records,
        xml_control: HashMap::new(),
    }
}

/// Ship item records (under `/entities/scitem/ships/`) by lower-case short name.
pub fn index_ship_items(records: &RecordSet) -> HashMap<String, &GameRecord> {
    let mut items: HashMap<String, &GameRecord> = HashMap::new();
    for r in records.of_type("EntityClassDefinition") {
        if r.record_path
            .to_lowercase()
            .contains("/entities/scitem/ships/")
        {
            items.insert(r.short_name.to_lowercase(), r);
        }
    }
    items
}

/// Every `EntityClassDefinition` by lower-case short name (a later duplicate wins).
pub fn index_entities(records: &RecordSet) -> HashMap<String, &GameRecord> {
    records
        .of_type("EntityClassDefinition")
        .map(|r| (r.short_name.to_lowercase(), r))
        .collect()
}

pub fn is_vehicle_path(path: &str) -> bool {
    // `/\/entities\/(spaceships|groundvehicles)\//i`
    let lower = path.to_lowercase();
    lower.contains("/entities/spaceships/") || lower.contains("/entities/groundvehicles/")
}

/// `Object.fromEntries(Object.entries(counts).sort((a, b) => b[1] - a[1]))`.
fn by_count_desc(counts: &Map<String, Value>) -> Map<String, Value> {
    let mut entries: Vec<(&String, f64)> = js_key_order(counts)
        .into_iter()
        .map(|k| (k, counts[k].as_f64().unwrap_or(0.0)))
        .collect();
    entries.sort_by(|a, b| {
        (b.1 - a.1)
            .partial_cmp(&0.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    entries
        .into_iter()
        .map(|(k, n)| (k.clone(), number(n)))
        .collect()
}

fn bump(counts: &mut Map<String, Value>, key: &str) {
    let n = counts.get(key).and_then(Value::as_f64).unwrap_or(0.0) + 1.0;
    counts.insert(key.to_string(), number(n));
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Summary {
    vehicles: usize,
    named: usize,
    templates: usize,
    with_loadout: usize,
}

impl Domain for Ships {
    fn name(&self) -> &'static str {
        "game-ships"
    }
    fn schema_version(&self) -> u32 {
        1
    }

    fn description(&self) -> &'static str {
        "Ships and ground vehicles with manufacturer, role, crew, dimensions, hull resistances, stock loadout and its totals."
    }

    fn filters(&self) -> &'static [&'static str] {
        &[
            "**/entities/spaceships/**",
            "**/entities/groundvehicles/**",
            "**/entities/scitem/ships/**",
            "**/ammoparams/**",
            "**/inventorycontainers/**",
            "**/landingpadsize/**",
            crate::domains::manufacturers::MANUFACTURER_FILTER,
            GAME_MODE_FILTER,
            crate::domains::salvage::REPAIR_TOOL_FILTERS[0],
            crate::domains::salvage::REPAIR_TOOL_FILTERS[1],
            crate::domains::salvage::AREA_SERVICES_FILTER,
        ]
    }

    /// The vehicle definitions, for the item ports the entity records do not define.
    fn files(&self) -> &'static [&'static str] {
        crate::domains::paints::GLOBS
    }

    fn needs_localization(&self) -> bool {
        true
    }

    fn parse(&self, ctx: &ParseContext<'_>) -> Result<Map<String, Value>, DomainError> {
        let entities = index_entities(ctx.records);
        let mut context = build_vehicle_context(ctx.records, ctx.localization, &entities);
        let mut defs = crate::domains::paints::Definitions::new(ctx.files);
        for r in ctx
            .records
            .iter()
            .filter(|r| is_vehicle_path(&r.record_path))
        {
            let params = component(r, "VehicleComponentParams");
            let attr = |k: &str| {
                params
                    .and_then(|p| str_(p.get(k)))
                    .filter(|v| !v.is_empty())
            };
            if let Some((root, _)) =
                attr("vehicleDefinition").and_then(|d| defs.root(d, attr("modification")))
            {
                context.xml_ports.insert(
                    r.short_name.to_lowercase(),
                    crate::domains::paints::xml_port_flags(&root),
                );
                let parts = xml_hull_parts(&root);
                if !parts.is_empty() {
                    let file = attr("vehicleDefinition").unwrap_or_default();
                    let stem = file.rsplit(['/', '\\']).next().unwrap_or(file);
                    let stem = stem.strip_suffix(".xml").unwrap_or(stem);
                    let key = match attr("modification") {
                        Some(m) => format!("{stem}#{m}"),
                        None => stem.to_string(),
                    };
                    context
                        .xml_hull
                        .insert(r.short_name.to_lowercase(), key.clone());
                    context.hull_definitions.entry(key).or_insert(parts);
                }
                context
                    .xml_control
                    .insert(r.short_name.to_lowercase(), xml_port_control(&root));
            }
        }
        let mut vehicles: Vec<Vehicle> = ctx
            .records
            .iter()
            .filter(|r| is_vehicle_path(&r.record_path))
            .filter_map(|r| parse_vehicle(r, ctx.localization, Some(&context)))
            .collect();
        vehicles.sort_by(|a, b| locale_compare(&a.name, &b.name));

        // Atmospheric flight: what most controllers share goes to the rules; a controller
        // keeps its surfaces and its differences, once, under its name (`flight.controller`
        // of the vehicles that use it). Controllers in name order, so a tie is stable.
        let mut controllers: Vec<&GameRecord> =
            index_ship_items(ctx.records).into_values().collect();
        controllers.sort_by(|a, b| a.short_name.cmp(&b.short_name));
        let atmospheric = AtmosphericRules::build(controllers.iter().copied());
        let mut flight_controllers = Map::new();
        for controller in &controllers {
            let mut entry = Map::new();
            if let Some(surfaces) = atmospheric.surfaces(controller) {
                entry.insert("aeroSurfaces".into(), serde_json::json!(surfaces));
            }
            if let Some(differences) = atmospheric.differences(controller) {
                entry.insert("atmospheric".into(), Value::Object(differences));
            }
            if let Some(model) = flight_rest(controller) {
                entry.insert("model".into(), Value::Object(model));
            }
            if !entry.is_empty() {
                flight_controllers.insert(controller.short_name.clone(), Value::Object(entry));
            }
        }

        let named: Vec<&Vehicle> = vehicles
            .iter()
            .filter(|v| v.is_template.is_none())
            .collect();
        let mut by_manufacturer = Map::new();
        let mut by_role = Map::new();
        for v in &named {
            if let Some(m) = v.manufacturer.as_deref().filter(|m| !m.is_empty()) {
                bump(&mut by_manufacturer, m);
            }
            if let Some(r) = v.role.as_deref().filter(|r| !r.is_empty()) {
                bump(&mut by_role, r);
            }
        }

        let summary = Summary {
            vehicles: vehicles.len(),
            named: named.len(),
            templates: vehicles.len() - named.len(),
            with_loadout: vehicles.iter().filter(|v| v.loadout.is_some()).count(),
        };
        let mut body = Map::new();
        body.insert("_assumptions".into(), serde_json::json!(ASSUMPTIONS));
        field(&mut body, "vehicles", &vehicles)?;
        if !context.hull_definitions.is_empty() {
            field(&mut body, "hullDefinitions", &context.hull_definitions)?;
        }
        let pad_sizes = parse_landing_pad_sizes(ctx.records);
        if !pad_sizes.is_empty() {
            field(&mut body, "landingPadSizes", &pad_sizes)?;
        }
        let makers = crate::domains::manufacturers::names_by_code(ctx.records, ctx.localization);
        crate::domains::manufacturers::add_manufacturer_names(body.get_mut("vehicles"), &makers);
        body.insert(
            "byManufacturer".into(),
            Value::Object(by_count_desc(&by_manufacturer)),
        );
        body.insert("byRole".into(), Value::Object(by_count_desc(&by_role)));
        field(&mut body, "summary", &summary)?;
        let mut rules = Map::new();
        let game_modes = parse_game_mode_rules(ctx.records);
        if !game_modes.is_empty() {
            rules.insert("gameModes".into(), Value::Object(game_modes));
        }
        if let Some(block) = atmospheric.block() {
            rules.insert("atmosphericFlight".into(), Value::Object(block));
        }
        if !rules.is_empty() {
            body.insert("rules".into(), Value::Object(rules));
        }
        if !flight_controllers.is_empty() {
            body.insert(
                "flightControllers".into(),
                Value::Object(flight_controllers),
            );
        }
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    // Cases from sc-gamedata src/domains/ships.test.ts.
    use super::*;
    use crate::localization::parse_global_ini;
    use crate::records::normalize_record;
    use serde_json::json;

    fn localization() -> Localization {
        parse_global_ini(
            "vehicle_NameAEGS_Gladius=Aegis Gladius\nitem_NameAllStop=AllStop\nitem_NameRegulus=Regulus\nitem_NamePanther=CF-337 Panther Repeater\nitem_NameArrester=Arrester III Missile",
        )
    }

    fn record(short: &str, path: &str, components: Value) -> GameRecord {
        normalize_record(
            json!({"_RecordName_": format!("EntityClassDefinition.{short}"), "_RecordId_": format!("id-{short}"),
                "_RecordValue_": {"_Type_": "EntityClassDefinition", "Components": components}}),
            path,
        )
        .unwrap()
    }

    fn ship_item(
        short: &str,
        dir: &str,
        ty: &str,
        name_key: &str,
        extra: Vec<Value>,
    ) -> GameRecord {
        let mut list = vec![
            json!({"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": ty,
            "SubType": "UNDEFINED", "Size": 1, "Localization": {"Name": name_key}}}),
        ];
        list.extend(extra);
        record(
            short,
            &format!(
                "libs/foundry/records/entities/scitem/ships/{dir}/{}",
                short.to_lowercase()
            ),
            Value::Array(list),
        )
    }

    fn entry(port: &str, item: &str, children: Option<Vec<Value>>) -> Value {
        let file = item.ends_with(".json");
        json!({"itemPortName": port,
            "entityClassName": if file { "" } else { item },
            "entityClassReference": if file { json!(format!("file://./x/{item}")) } else { Value::Null },
            "loadout": children.map_or(Value::Null, |c| json!({"entries": c}))})
    }

    fn gladius() -> GameRecord {
        record(
            "AEGS_Gladius",
            "libs/foundry/records/entities/spaceships/aegs_gladius",
            json!([
                {"_Type_": "VehicleComponentParams", "vehicleName": "@vehicle_NameAEGS_Gladius", "crewSize": 1,
                    "vehicleHullDamageNormalizationValue": 2134, "manufacturer": "file://./x/scitemmanufacturer.aegs.json"},
                {"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "NOITEM_Vehicle", "Size": 2}},
                {"_Type_": "SHealthComponentParams", "Health": 1, "DamageResistances": {
                    "PhysicalResistance": {"Multiplier": 1}, "EnergyResistance": {"Multiplier": 0.8}}},
                {"_Type_": "SSCSignatureSystemParams", "radarProperties": {"crossSectionParams": {
                    "crossSection": {"_Type_": "Vec3", "x": 6923, "y": 1731, "z": 8654}}}},
                {"_Type_": "SEntityComponentDefaultLoadoutParams", "loadout": {"entries": [
                    entry("hardpoint_seat_pilot", "AEGS_Gladius_SCItem_Seat_Pilot", None),
                    entry("hardpoint_power_plant", "POWR_AEGS_S01_Regulus_SCItem", None),
                    entry("hardpoint_shield_generator_left", "SHLD_GODI_S01_AllStop_SCItem", None),
                    entry("hardpoint_shield_generator_right", "SHLD_GODI_S01_AllStop_SCItem", None),
                    entry("hardpoint_gun_nose", "mount_gimbal_s3.json", Some(vec![entry("hardpoint_class_2", "klwe_laserrepeater_s3.json", None)])),
                    entry("hardpoint_gun_left_wing", "mount_gimbal_s3.json", Some(vec![entry("hardpoint_class_2", "klwe_laserrepeater_s3.json", None)])),
                    // Fixed gun with the stale self-reference AI variants carry.
                    entry("hardpoint_gun_right_wing", "KLWE_LaserRepeater_S3", Some(vec![entry("hardpoint_class_2", "klwe_laserrepeater_s3.json", None)])),
                    entry("hardpoint_missilerack_left", "MRCK_S03_BEHR_Single_S03", Some(vec![entry("missile_01_attach", "MISL_S03_CS_FSKI_Arrester", None)])),
                    entry("hardpoint_thruster_main_left", "AEGS_Gladius_Thruster_Main", None),
                    entry("hardpoint_thruster_retro_left", "AEGS_Gladius_Thruster_Retro", None),
                    entry("hardpoint_unknown", "Something_Not_Extracted", None),
                    entry("hardpoint_paint", "", None)
                ]}}
            ]),
        )
    }

    /// A loadout with every entry's `ports` removed, for the cases that predate it.
    fn without_ports(v: &Value) -> Value {
        match v {
            Value::Object(m) => Value::Object(
                m.iter()
                    .filter(|(k, _)| *k != "ports")
                    .map(|(k, x)| (k.clone(), without_ports(x)))
                    .collect(),
            ),
            Value::Array(a) => Value::Array(a.iter().map(without_ports).collect()),
            other => other.clone(),
        }
    }

    #[test]
    fn loadout_entries_carry_their_ports_and_flags() {
        // Top-level port defined on the vehicle entity, one in the XML only, one nowhere;
        // a nested port defined on the parent item; duplicates merge their ports.
        let port = |name: &str, flags: &str| json!({"_Type_": "SItemPortDef", "Name": name, "Flags": flags});
        let ship = record(
            "TEST_Ship",
            "libs/foundry/records/entities/spaceships/test_ship",
            json!([
                {"_Type_": "VehicleComponentParams", "vehicleName": "@x"},
                {"_Type_": "SItemPortContainerComponentParams",
                    "Ports": [port("hardpoint_power_plant", "uneditable "), port("Hardpoint_QD", "")]},
                {"_Type_": "SEntityComponentDefaultLoadoutParams", "loadout": {"entries": [
                    {"itemPortName": "hardpoint_power_plant", "entityClassName": "POWR_T"},
                    {"itemPortName": "hardpoint_radar", "entityClassName": "RADR_T"},
                    {"itemPortName": "hardpoint_cooler_a", "entityClassName": "COOL_T"},
                    {"itemPortName": "hardpoint_cooler_b", "entityClassName": "COOL_T"},
                    {"itemPortName": "hardpoint_qd", "entityClassName": "QDRV_T", "loadout": {"entries": [
                        {"itemPortName": "hardpoint_jump_drive", "entityClassName": "JDRV_T"}]}}
                ]}}
            ]),
        );
        let item = |short: &str, ty: &str, extra: Vec<Value>| {
            ship_item(short, &short.to_lowercase(), ty, "@x", extra)
        };
        let qd = item(
            "QDRV_T",
            "QuantumDrive",
            vec![json!({"_Type_": "SItemPortContainerComponentParams",
            "Ports": [port("hardpoint_jump_drive", "$uneditable invisible")]})],
        );
        let set = RecordSet::new(vec![
            ship.clone(),
            item("POWR_T", "PowerPlant", vec![]),
            item("RADR_T", "Radar", vec![]),
            item("COOL_T", "Cooler", vec![]),
            qd,
            item("JDRV_T", "JumpDrive", vec![]),
        ]);
        let loc = Localization::new();
        let entities = index_entities(&set);
        let mut ctx = build_vehicle_context(&set, &loc, &entities);
        ctx.xml_ports.insert(
            "test_ship".into(),
            HashMap::from([(
                "hardpoint_radar".to_string(),
                vec!["invisible".to_string(), "editable".to_string()],
            )]),
        );
        let l = Value::Object(parse_loadout(&ship, &ctx).loadout.unwrap());
        assert_eq!(
            l["powerPlants"][0]["ports"],
            json!([{"name": "hardpoint_power_plant", "flags": ["uneditable"]}])
        );
        assert_eq!(
            l["radars"][0]["ports"],
            json!([{"name": "hardpoint_radar", "flags": ["invisible", "editable"]}])
        );
        assert_eq!(l["coolers"][0]["count"], json!(2.0));
        assert_eq!(
            l["coolers"][0]["ports"],
            json!([{"name": "hardpoint_cooler_a"}, {"name": "hardpoint_cooler_b"}])
        );
        assert_eq!(
            l["quantumDrives"][0]["ports"],
            json!([{"name": "hardpoint_qd", "flags": []}])
        );
        assert_eq!(
            l["jumpDrives"][0]["ports"],
            json!([{"name": "hardpoint_jump_drive", "flags": ["$uneditable", "invisible"]}])
        );
    }

    #[test]
    fn hull_parts_from_the_vehicle_xml() {
        let root = crate::xml::parse_xml(
            r#"<Vehicle><Parts>
              <Part name="Body" class="AnimatedJoint" damageMax="2350" detachRatio="1">
                <Parts>
                  <Part name="WingLeft" damageMax="600" detachRatio="0.5"><Parts><Part name="Tip" damageMax="50"/></Parts></Part>
                  <Part name="hardpoint_gun" class="ItemPort"><Parts><Part name="Flap" damageMax="40"/></Parts></Part>
                  <Part name="Hidden" damageMax="10" skipPart="1"/>
                </Parts>
                <DamageBehaviors><DamageBehavior class="Group" damageRatioMin="1"><Group name="Destroy"/></DamageBehavior></DamageBehaviors>
              </Part></Parts>
              <Modifications><Modification name="x"><Parts><Part name="Ghost" damageMax="9"/></Parts></Modification></Modifications>
            </Vehicle>"#,
        )
        .unwrap();
        let parts = xml_hull_parts(&root);
        assert_eq!(
            serde_json::to_value(&parts).unwrap(),
            json!([
                {"name": "Body", "health": 2350.0, "detachRatio": 1.0, "vital": true},
                {"name": "WingLeft", "health": 600.0, "parent": "Body", "detachRatio": 0.5},
                {"name": "Tip", "health": 50.0, "parent": "WingLeft"},
                {"name": "Flap", "health": 40.0, "parent": "Body"}
            ])
        );
    }

    #[test]
    fn insurance_and_hull_repair() {
        let record = crate::records::normalize_record(
            json!({"_RecordName_": "EntityClassDefinition.X", "_RecordId_": "id", "_RecordValue_": {
                "_Type_": "EntityClassDefinition",
                "StaticEntityClassData": [{"_Type_": "SEntityInsuranceProperties", "shipInsuranceParams": {
                    "baseWaitTimeMinutes": 5.83, "mandatoryWaitTimeMinutes": 1.94, "baseExpeditingFee": 2335}}]}}),
            "libs/foundry/records/entities/spaceships/x",
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(parse_insurance(&record)).unwrap(),
            json!({"baseWaitTimeMinutes": 5.83, "mandatoryWaitTimeMinutes": 1.94, "baseExpeditingFee": 2335.0})
        );

        use crate::domains::salvage::{BeamMode, RepairTool};
        let part = |health: f64| HullPart {
            name: "p".into(),
            health,
            parent: None,
            detach_ratio: None,
            vital: false,
        };
        let tool = |item: &str, ratio: Option<f64>| RepairTool {
            item: item.into(),
            name: None,
            canister: Some("can".into()),
            canister_capacity: Some(750.0),
            repair: ratio.map(|r| BeamMode {
                health_to_ammo_ratio: Some(r),
                max_health_repair_rate: None,
                max_damage_map_repair_rate: None,
                material_efficiency: None,
                repaired_material_ratio: None,
                max_vehicle_damage_ratio: None,
                max_repair_ratio: None,
            }),
            salvage: None,
        };
        let tools = [
            tool("a", Some(0.1)),
            tool("a_skin", Some(0.1)),
            tool("head", None),
        ];
        let service = |ty: &str, per_unit: f64| crate::domains::salvage::RepairService {
            area: format!("area_{ty}"),
            ty: ty.into(),
            commodity_to_hit_points: Some(per_unit),
            commodity_to_degradation_lifetime: None,
            commodity: Some("RMC".into()),
            service_delay_time: None,
        };
        let services = [
            service("RepairService", 10.0),
            service("RepairShipServiceDef", 2250.0),
        ];
        assert_eq!(
            serde_json::to_value(hull_repair(&[part(6000.0), part(110.0)], &tools, &services))
                .unwrap(),
            json!({"hullHealth": 6110.0, "parts": 2, "canistersEstimate": {"a": 0.81},
                   "shipServiceEstimate": {"service": "area_RepairShipServiceDef", "commodity": "RMC", "units": 2.72}})
        );
        assert!(hull_repair(&[], &tools, &services).is_none());

        let carrier = crate::records::normalize_record(
            json!({"_RecordName_": "EntityClassDefinition.C", "_RecordId_": "id", "_RecordValue_": {
                "_Type_": "EntityClassDefinition", "Components": [{
                    "_Type_": "ShipServicesProviderParams", "repairAvailable": true, "useZoneServicing": true,
                    "allowHostile": false, "usingRequireBeingLanded": true,
                    "servicesClass": "file://./../libs/foundry/records/areaservices/cryastro_vehicleservices.json"}]}}),
            "libs/foundry/records/entities/spaceships/c",
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(parse_services(&carrier, None)).unwrap(),
            json!({"servicesClass": "cryastro_vehicleservices", "repairAvailable": true, "useZoneServicing": true,
                   "allowHostile": false, "usingRequireBeingLanded": true})
        );
        assert!(parse_services(&record, None).is_none());
    }

    #[test]
    fn hull_health_picks_the_top_vital_part_and_the_weakest() {
        let part = |name: &str, health: f64, parent: Option<&str>, vital: bool| HullPart {
            name: name.into(),
            health,
            parent: parent.map(str::to_string),
            detach_ratio: None,
            vital,
        };
        // nose first in the file and vital, but under the vital body: the body is the main part
        let nested = [
            part("body", 7000.0, None, true),
            part("nose", 7800.0, Some("body"), true),
            part("wing", 900.0, Some("body"), false),
        ];
        assert_eq!(hull_health(&nested), Some((7000.0, 7000.0)));
        // two vital parts side by side: the first is the main one, the weaker one is the minimum
        let siblings = [
            part("geo_nose", 3000.0, None, true),
            part("geo_tail", 1000.0, None, true),
        ];
        assert_eq!(hull_health(&siblings), Some((3000.0, 1000.0)));
        assert_eq!(hull_health(&[part("wing", 900.0, None, false)]), None);
    }

    #[test]
    fn port_control_from_the_vehicle_xml() {
        let root = crate::xml::parse_xml(
            r#"<Vehicle><Parts>
              <Part name="hardpoint_seat_pilot" class="ItemPort"><ItemPort><ControllerDef controllableTags="pilotSeat"><UserDef/><UsableDef/></ControllerDef></ItemPort></Part>
              <Part name="hardpoint_weapon_left" class="ItemPort"><ItemPort defaultWeaponGroup="1"><ControllerDef controllableTags="pilotSeat"/></ItemPort></Part>
              <Part name="hardpoint_turret_remote" class="ItemPort"><ItemPort defaultWeaponGroup=""><ControllerDef controllableTags="remote_turret"/></ItemPort></Part>
              <Part name="hardpoint_radar" class="ItemPort"><ItemPort><ControllerDef><UsableDef/></ControllerDef></ItemPort></Part>
            </Parts></Vehicle>"#,
        )
        .unwrap();
        let got = xml_port_control(&root);
        assert_eq!(got.len(), 3);
        assert_eq!(
            got[0],
            PortControl {
                port: "hardpoint_seat_pilot".into(),
                tags: Some("pilotSeat".into()),
                weapon_group: None,
                user: true
            }
        );
        assert_eq!(
            got[1],
            PortControl {
                port: "hardpoint_weapon_left".into(),
                tags: Some("pilotSeat".into()),
                weapon_group: Some("1".into()),
                user: false
            }
        );
        assert_eq!(got[2].weapon_group, None);
    }

    fn records() -> RecordSet {
        let ammo = normalize_record(
            json!({"_RecordName_": "AmmoParams.klwe_laserrepeater_s3_ammo", "_RecordId_": "ammo",
                "_RecordValue_": {"_Type_": "AmmoParams", "speed": 1000, "lifetime": 2,
                    "projectileParams": {"damage": {"_Type_": "DamageInfo", "DamageEnergy": 50}}}}),
            "libs/foundry/records/ammoparams/vehicle/ammoparams.klwe_laserrepeater_s3_ammo",
        )
        .unwrap();
        RecordSet::new(vec![
            gladius(),
            ship_item(
                "KLWE_LaserRepeater_S3",
                "weapons",
                "WeaponGun",
                "@item_NamePanther",
                vec![
                    json!({"_Type_": "SCItemWeaponComponentParams", "fireActions": [{"_Type_": "SWeaponActionFireSingleParams",
                    "name": "Fire", "fireRate": 600, "launchParams": {"pelletCount": 1}}]}),
                    json!({"_Type_": "SAmmoContainerComponentParams", "maxAmmoCount": 0,
                    "ammoParamsRecord": "file://./x/ammoparams.klwe_laserrepeater_s3_ammo.json"}),
                ],
            ),
            ship_item(
                "Mount_Gimbal_S3",
                "weapon_mounts/gimbal",
                "Turret",
                "@item_NameMount",
                vec![],
            ),
            ship_item(
                "SHLD_GODI_S01_AllStop_SCItem",
                "shieldgenerator",
                "Shield",
                "@item_NameAllStop",
                vec![
                    json!({"_Type_": "SCItemShieldGeneratorParams", "MaxShieldHealth": 3168, "MaxShieldRegen": 602}),
                ],
            ),
            ship_item(
                "POWR_AEGS_S01_Regulus_SCItem",
                "powerplant",
                "PowerPlant",
                "@item_NameRegulus",
                vec![
                    json!({"_Type_": "ItemResourceComponentParams", "states": [{"name": "Online", "deltas": [
                    {"generation": {"resource": "Power", "resourceAmountPerSecond": {"units": 16}}}]}]}),
                ],
            ),
            ship_item(
                "MRCK_S03_BEHR_Single_S03",
                "missile_racks",
                "MissileLauncher",
                "@item_NameRack",
                vec![],
            ),
            ship_item(
                "MISL_S03_CS_FSKI_Arrester",
                "weapons",
                "Missile",
                "@item_NameArrester",
                vec![
                    json!({"_Type_": "SCItemMissileParams", "explosionParams": {"damage": {"_Type_": "DamageInfo", "DamagePhysical": 3200}}}),
                ],
            ),
            ship_item(
                "AEGS_Gladius_Thruster_Main",
                "thrusters",
                "MainThruster",
                "@x",
                vec![json!({"_Type_": "SCItemThrusterParams", "thrustCapacity": 2324002})],
            ),
            ship_item(
                "AEGS_Gladius_Thruster_Retro",
                "thrusters",
                "ManneuverThruster",
                "@x",
                vec![json!({"_Type_": "SCItemThrusterParams", "thrustCapacity": 500000})],
            ),
            ship_item(
                "AEGS_Gladius_SCItem_Seat_Pilot",
                "seat",
                "Seat",
                "@x",
                vec![],
            ),
            ammo,
        ])
    }

    #[test]
    fn loadout_entries_flatten_the_tree_and_keep_parents() {
        let g = gladius();
        let entries = loadout_entries(&g);
        let panther: Vec<&Entry> = entries
            .iter()
            .filter(|e| e.item == "klwe_laserrepeater_s3")
            .collect();
        assert_eq!(panther.len(), 3);
        assert_eq!(entries[panther[0].parent.unwrap()].item, "mount_gimbal_s3");
        assert!(!entries.iter().any(|e| e.port == "hardpoint_paint"));
    }

    #[test]
    fn an_empty_rack_is_filled_from_its_ports_default_items() {
        let port = |name: &str, default: &str| {
            json!({"_Type_": "SItemPortDef", "Name": name,
            "defaultItem": {"_Type_": "SItemPortDefaultItemDef", "entityClass": format!("file://./x/{default}.json")}})
        };
        let rack = ship_item(
            "MRCK_S09_Test",
            "missile_racks",
            "MissileLauncher",
            "@x",
            vec![
                json!({"_Type_": "SItemPortContainerComponentParams", "Ports": [
                port("missile_01_attach", "misl_s09_test"), port("missile_02_attach", "misl_s09_test")]}),
            ],
        );
        let gun = ship_item(
            "Gun_Test",
            "weapons",
            "WeaponGun",
            "@x",
            vec![
                json!({"_Type_": "SItemPortContainerComponentParams", "Ports": [port("magazine", "mag_test")]}),
            ],
        );
        let ship = record(
            "Test_Ship",
            "libs/foundry/records/entities/spaceships/test_ship",
            json!([
                {"_Type_": "SEntityComponentDefaultLoadoutParams", "loadout": {"entries": [
                    entry("hardpoint_torpedorack", "mrck_s09_test.json", None),
                    entry("hardpoint_gun", "Gun_Test", None),
                    entry("hardpoint_rack_loaded", "MRCK_S09_Test", Some(vec![entry("missile_01_attach", "Other_Missile", None)])),
                ]}}
            ]),
        );
        let items: HashMap<String, &GameRecord> = [
            ("mrck_s09_test".to_string(), &rack),
            ("gun_test".to_string(), &gun),
        ]
        .into_iter()
        .collect();
        let got: Vec<(String, String, Option<usize>)> = stock_loadout_entries(&ship, &items)
            .into_iter()
            .map(|e| (e.port, e.item, e.parent))
            .collect();
        let own = |p: &str, i: &str, parent: Option<usize>| (p.to_string(), i.to_string(), parent);
        // Only the empty rack is filled: not a gun's ports, not a rack the vehicle already loads.
        assert_eq!(
            got,
            vec![
                own("hardpoint_torpedorack", "mrck_s09_test", None),
                own("hardpoint_gun", "Gun_Test", None),
                own("hardpoint_rack_loaded", "MRCK_S09_Test", None),
                own("missile_01_attach", "Other_Missile", Some(2)),
                own("missile_01_attach", "misl_s09_test", Some(0)),
                own("missile_02_attach", "misl_s09_test", Some(0)),
            ]
        );
    }

    #[test]
    fn count_duplicates_collapses_identical_items() {
        let out = count_duplicates(&[
            json!({"item": "A"}),
            json!({"item": "B"}),
            json!({"item": "A"}),
            json!({"item": "A", "size": 2}),
        ]);
        assert_eq!(
            out,
            vec![
                json!({"item": "A", "count": 2.0}),
                json!({"item": "B"}),
                json!({"item": "A", "size": 2})
            ]
        );
    }

    #[test]
    fn vehicle_with_a_loadout() {
        let set = records();
        let loc = localization();
        let entities = index_entities(&set);
        let ctx = build_vehicle_context(&set, &loc, &entities);
        let g = gladius();
        let v = parse_vehicle(&g, &loc, Some(&ctx)).unwrap();
        assert_eq!(v.size, Some(2.0));
        assert_eq!(
            serde_json::to_value(&v.hull).unwrap(),
            json!({"damageNormalization": 2134.0, "resistances": {"energy": 0.8}})
        );
        assert_eq!(
            v.cross_section.clone().map(Value::Object),
            Some(json!({"x": 6923, "y": 1731, "z": 8654}))
        );
        let with_ports = Value::Object(v.loadout.clone().unwrap());
        let l = without_ports(&with_ports);
        assert_eq!(
            l["powerPlants"],
            json!([{"item": "POWR_AEGS_S01_Regulus_SCItem", "name": "Regulus", "size": 1.0}])
        );
        assert_eq!(
            l["shields"],
            json!([{"item": "SHLD_GODI_S01_AllStop_SCItem", "name": "AllStop", "size": 1.0, "count": 2.0}])
        );
        assert_eq!(
            l["weapons"],
            json!([
                {"item": "KLWE_LaserRepeater_S3", "name": "CF-337 Panther Repeater", "size": 1.0, "type": "WeaponGun",
                    "mount": "mount_gimbal_s3", "dps": 500.0, "count": 2.0,
                    "stations": [{"port": "hardpoint_gun_nose", "control": "pilot"}, {"port": "hardpoint_gun_left_wing", "control": "pilot"}]},
                {"item": "KLWE_LaserRepeater_S3", "name": "CF-337 Panther Repeater", "size": 1.0, "type": "WeaponGun", "dps": 500.0,
                    "stations": [{"port": "hardpoint_gun_right_wing", "control": "pilot"}]}
            ])
        );
        assert_eq!(
            l["missiles"],
            json!([{"item": "MISL_S03_CS_FSKI_Arrester", "name": "Arrester III Missile", "size": 1.0,
                "rack": "MRCK_S03_BEHR_Single_S03", "damage": 3200.0}])
        );
        assert_eq!(l["thrusters"], json!({"main": 1, "retro": 1}));
        assert_eq!(l["missileRacks"], 1);
        let text = l.to_string();
        assert!(!text.contains("Seat_Pilot") && !text.contains("Something_Not_Extracted"));
        assert_eq!(
            Value::Object(v.totals.clone().unwrap()),
            json!({"weaponDps": 1500.0, "weapons": 3.0, "missiles": 1.0, "missileDamage": 3200.0,
                "shieldHealth": 6336.0, "shieldRegen": 1204.0, "powerOutput": 16.0,
                "thrustMain": 2324002.0, "thrustRetro": 500000.0})
        );
        let bare = parse_vehicle(&g, &loc, None).unwrap();
        assert!(bare.loadout.is_none() && bare.totals.is_none());
        assert_eq!(bare.name, "Aegis Gladius");
        assert_eq!(bare.manufacturer.as_deref(), Some("aegs"));
    }

    #[test]
    fn flight_from_ifcs() {
        let controller = |ifcs: Value| {
            let mut p = ifcs;
            p["_Type_"] = json!("IFCSParams");
            record(
                "Controller_Flight_ORIG_100i",
                "libs/foundry/records/entities/scitem/ships/controller/controller_flight_orig_100i",
                json!([{"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "FlightController"}}, p]),
            )
        };
        let f = parse_flight(&controller(json!({"scmSpeed": 223, "maxSpeed": 1230, "boostSpeedForward": 610,
            "boostSpeedBackward": 290, "maxAngularVelocity": {"x": 60, "y": 155, "z": 52},
            "speedProfile": {"angularVelocity": {"x": 60, "y": 200, "z": 60}},
            "afterburnerNew": {"capacitorMax": 20, "capacitorRegenPerSec": 0.75, "capacitorRegenDelayAfterUse": 0.2},
            "ifcsCoreParams": {"stunThresholdGs": 50}})))
        .unwrap();
        assert_eq!(
            serde_json::to_value(&f).unwrap(),
            json!({"controller": "Controller_Flight_ORIG_100i", "scmSpeed": 223.0, "maxSpeed": 1230.0,
                "boostSpeedForward": 610.0, "boostSpeedBackward": 290.0,
                "speedWall": {"headroomForward": 387.0, "headroomBackward": 67.0, "ratioForward": 2.735,
                    "ratioBackward": 1.3},
                "pitch": 60.0, "yaw": 52.0, "roll": 155.0,
                "boostCapacitor": {"max": 20.0, "regenPerSecond": 0.75, "regenDelay": 0.2}, "stunThresholdGs": 50.0})
        );
        assert!(parse_flight(&record("X", "x", json!([]))).is_none());
        // The rest of the record: copied as written, absent blocks left out.
        let rest = Value::Object(
            flight_rest(&controller(json!({
                "linearLimiterType": "NormalizedUniformWithMaxRadius", "pitchYawLimiterType": "Ellipsoid",
                "ifcsCoreParams": {"bootWaitTime": 4, "spoolUpTime": 3, "stunThresholdGs": 50},
                "speedProfile": {"_Type_": "SIFCSSpeedProfile",
                    "angularVelocity": {"_Type_": "Vec3", "x": 77, "y": 200, "z": 55},
                    "linearVelocityLimiter": "NormalizedUniformWithMaxRadiusForwardOnly",
                    "angularVelocityLimiter": "Ellipsoid", "proximityAssist": {"activationTime": 1.5}},
                "accelerationData": {"positiveLinearScale": {"_Type_": "Vec3", "x": 1, "y": 1, "z": 1},
                    "angularAccelerationLimiter": "PerAxis",
                    "linearThrustPowerAssignmentModifier": {"_Type_": "BezierCurve", "useLUT": false,
                        "points": [{"_Type_": "Vec2", "x": 0, "y": 0.9}, {"_Type_": "Vec2", "x": 1, "y": 1}]}},
                "jerkProfile": {"linJerkTime": {"x": 0.2, "y": 0.2, "z": 0.2}, "linAccelerationDecay": 3,
                    "angAccelerationDecay": 9, "unknown": null},
                "afterburner": {"capacitorMax": 20, "capacitorAfterburnerIdleCost": 1, "capacitorRegenPerSec": 0.75,
                    "afterburnAngVelocityMultiplier": {"x": 1.2, "y": 1.2, "z": 1.2}, "afterburnerRampUpTime": 0.6}
            })))
            .unwrap(),
        );
        assert_eq!(rest["linearLimiterType"], "NormalizedUniformWithMaxRadius");
        assert_eq!(rest["pitchYawLimiterType"], "Ellipsoid");
        assert_eq!(
            (rest["bootWaitTime"].clone(), rest["spoolUpTime"].clone()),
            (json!(4), json!(3))
        );
        assert_eq!(
            rest["speedProfile"],
            json!({"angularVelocity": {"x": 77, "y": 200, "z": 55},
                "linearVelocityLimiter": "NormalizedUniformWithMaxRadiusForwardOnly",
                "angularVelocityLimiter": "Ellipsoid"})
        );
        assert_eq!(
            rest["accelerationData"],
            json!({"positiveLinearScale": {"x": 1, "y": 1, "z": 1},
                "linearThrustPowerAssignmentModifier": [{"x": 0, "y": 0.9}, {"x": 1, "y": 1}],
                "angularAccelerationLimiter": "PerAxis"})
        );
        assert_eq!(
            rest["jerkProfile"],
            json!({"linJerkTime": {"x": 0.2, "y": 0.2, "z": 0.2}, "linAccelerationDecay": 3,
                "angAccelerationDecay": 9})
        );
        // The other boost block: flight.boost's keys, its capacitor beside them, no estimate.
        assert_eq!(
            rest["boostLegacy"],
            json!({"idleCost": 1.0, "angVelocityMultiplier": {"x": 1.2, "y": 1.2, "z": 1.2}, "rampUpTime": 0.6,
                "capacitor": {"max": 20.0, "regenPerSecond": 0.75}})
        );
        assert!(flight_rest(&record("X", "x", json!([]))).is_none());
        assert!(flight_rest(&controller(json!({"scmSpeed": 100}))).is_none());
        // No wall without a positive scmSpeed or without a boosted limit; a backward limit
        // under scmSpeed is negative headroom.
        assert!(SpeedWall::of(None, Some(500.0), Some(200.0)).is_none());
        assert!(SpeedWall::of(Some(0.0), Some(500.0), None).is_none());
        assert!(SpeedWall::of(Some(200.0), None, None).is_none());
        let w = SpeedWall::of(Some(200.0), None, Some(150.0)).unwrap();
        assert_eq!(
            (w.headroom_backward, w.ratio_backward),
            (Some(-50.0), Some(0.75))
        );
        assert!(w.headroom_forward.is_none() && w.ratio_forward.is_none());
    }

    #[test]
    fn power_pools_keep_positive_pools() {
        let ship = record(
            "S",
            "libs/foundry/records/entities/spaceships/s",
            json!([{"_Type_": "SItemPortContainerComponentParams", "resourceNetworkPowerPools": {
                "itemPools": [{"itemType": "WeaponGun", "poolSize": 4}, {"itemType": "Shield", "maxItemCount": 2}, null]}}]),
        );
        assert_eq!(
            parse_power_pools(&ship).map(Value::Object),
            Some(json!({"WeaponGun": 4.0}))
        );
        assert_eq!(
            parse_dynamic_power_pools(&ship).map(Value::Object),
            Some(json!({"Shield": 2.0}))
        );
    }

    #[test]
    fn engineering_buff_scales_the_gun_capacitors() {
        let buff = |ammo: f64| {
            record(
                "Engineering_Buff_T",
                "libs/foundry/records/entities/scitem/ships/utility/engineering/engineering_buff_t",
                json!([{"_Type_": "EntityComponentAttachableModifierParams", "modifiers": [{"modifiers": [
                    {"weaponModifier": {"weaponStats": {"regenModifier": {"powerRatioMultiplier": 1.0,
                        "maxAmmoLoadMultiplier": ammo, "maxRegenPerSecMultiplier": 1.0}}}}]}]}]),
            )
        };
        let ship = record(
            "S",
            "libs/foundry/records/entities/spaceships/s",
            json!([{"_Type_": "SItemPortContainerComponentParams", "Ports": [{"Name": "engineeringBuff",
                "defaultItem": {"entityClass": "file://./x/engineering_buff_t.json"}}]}]),
        );
        let parse = |item: &GameRecord| {
            parse_weapon_capacitor_buff(
                &ship,
                &HashMap::from([("engineering_buff_t".to_string(), item)]),
            )
            .map(Value::Object)
        };
        assert_eq!(
            parse(&buff(2.7)),
            Some(json!({"powerRatio": 1.0, "ammoLoad": 2.7, "regen": 1.0}))
        );
        assert_eq!(parse(&buff(1.0)), None);
    }

    fn hyun() -> GameRecord {
        record(
            "GAMA_Hyun",
            "libs/foundry/records/entities/spaceships/gama_hyun",
            json!([
                {"_Type_": "VehicleComponentParams", "vehicleName": "@vehicle_NameHyun", "vehicleRole": "Generalist"},
                {"_Type_": "SEntityComponentDefaultLoadoutParams", "loadout": {"entries": [
                    entry("hardpoint_power_plant", "POWR_Test", None),
                    entry("hardpoint_salvage_arm_left", "Hyun_Salvage_Arm", Some(vec![
                        entry("hardpoint_salvage_head_left", "salvage_head_standard.json", Some(vec![
                            entry("hardpoint_salvage_subItem01", "Salvage_Modifier_Scraper_Medium", None)]))])),
                    entry("hardpoint_salvage_arm_right", "Hyun_Salvage_Arm", Some(vec![
                        entry("hardpoint_salvage_head_right", "salvage_head_standard.json", Some(vec![
                            entry("hardpoint_salvage_subItem01", "Salvage_Modifier_Scraper_Medium", None)]))])),
                    entry("hardpoint_internal_storage", "salvageinternalstorage_gama_hyun.json", None),
                    entry("hardpoint_bomb_system", "BMBRCK_Test", Some(vec![
                        entry("missile_01_attach", "bomb_s05_fski.json", None),
                        entry("missile_02_attach", "bomb_s05_fski.json", None)]))
                ]}}
            ]),
        )
    }

    fn hyun_records() -> RecordSet {
        let state = |name: &str, power: f64, em: f64| {
            json!({"name": name, "deltas": [
            {"consumption": {"resource": "Power", "resourceAmountPerSecond": {"units": power}}},
            {"consumption": {"resource": "Coolant", "resourceAmountPerSecond": {"units": 1}}}],
            "signatureParams": {"EMSignature": {"nominalSignature": em}, "IRSignature": {"nominalSignature": 10}}})
        };
        RecordSet::new(vec![
            hyun(),
            ship_item(
                "POWR_Test",
                "powerplant",
                "PowerPlant",
                "@x",
                vec![
                    json!({"_Type_": "ItemResourceComponentParams", "states": [state("Online", 2.0, 500.0), state("Travelling", 5.0, 500.0), state("Boost", 2.0, 500.0)]}),
                    json!({"_Type_": "SHealthComponentParams", "Health": 100, "DeathExplosionParams": {"damage": {"_Type_": "DamageInfo", "DamageThermal": 5}}}),
                ],
            ),
            ship_item(
                "Hyun_Salvage_Arm",
                "utility/salvage",
                "UtilityTurret",
                "@x",
                vec![],
            ),
            ship_item(
                "Salvage_Head_Standard",
                "utility/salvage/salvagehead",
                "SalvageHead",
                "@item_NameBaler",
                vec![],
            ),
            ship_item(
                "Salvage_Modifier_Scraper_Medium",
                "utility/salvage/salvagemodifiers",
                "SalvageModifier",
                "@x",
                vec![],
            ),
            ship_item(
                "SalvageInternalStorage_GAMA_Hyun",
                "salvagemunching",
                "SalvageInternalStorage",
                "@x",
                vec![
                    json!({"_Type_": "ResourceContainer", "capacity": {"_Type_": "SStandardCargoUnit", "standardCargoUnits": 40}}),
                ],
            ),
            ship_item("BMBRCK_Test", "missile_racks", "BombLauncher", "@x", vec![]),
            ship_item(
                "BOMB_S05_FSKI",
                "weapons/missiles",
                "Bomb",
                "@item_NameBomb",
                vec![
                    json!({"_Type_": "SCItemBombParams", "explosionParams": {"damage": {"_Type_": "DamageInfo", "DamagePhysical": 22346, "DamageEnergy": 24356}}}),
                    json!({"_Type_": "SHealthComponentParams", "Health": 10}),
                ],
            ),
        ])
    }

    #[test]
    fn salvage_bombs_power_states_and_fire_parts() {
        let set = hyun_records();
        let loc =
            parse_global_ini("item_NameBaler=Baler Salvage Head\nitem_NameBomb=Stormburst Bomb");
        let entities = index_entities(&set);
        let ctx = build_vehicle_context(&set, &loc, &entities);
        let v = parse_vehicle(&hyun(), &loc, Some(&ctx)).unwrap();
        let with_ports = Value::Object(v.loadout.clone().unwrap());
        let l = without_ports(&with_ports);
        assert_eq!(
            l["salvageHeads"],
            json!([{"item": "Salvage_Head_Standard", "name": "Baler Salvage Head", "size": 1.0,
                "mount": "Hyun_Salvage_Arm", "count": 2.0}])
        );
        assert_eq!(
            l["salvageModifiers"],
            json!([{"item": "Salvage_Modifier_Scraper_Medium", "size": 1.0, "head": "salvage_head_standard", "count": 2.0}])
        );
        assert_eq!(
            l["salvageStorage"],
            json!([{"item": "SalvageInternalStorage_GAMA_Hyun", "size": 1.0, "scu": 40.0}])
        );
        assert_eq!(
            l["bombs"],
            json!([{"item": "BOMB_S05_FSKI", "name": "Stormburst Bomb", "size": 1.0, "rack": "BMBRCK_Test",
                "damage": 46702.0, "count": 2.0}])
        );
        assert!(l.get("missiles").is_none() && l.get("weapons").is_none());
        assert_eq!(l["missileRacks"], 1);
        let t = Value::Object(v.totals.clone().unwrap());
        assert_eq!(t["bombs"], 2.0);
        assert_eq!(t["bombDamage"], 93404.0);
        assert_eq!(
            t["salvage"],
            json!({"heads": 2.0, "modifiers": 2.0, "storageScu": 40.0})
        );
        // Boost sums to Online's figures, so only Travelling is listed beside it.
        assert_eq!(
            t["byStateEstimate"],
            json!({"Online": {"powerDraw": 2.0, "coolantDraw": 1.0, "em": 500.0, "ir": 10.0},
                "Travelling": {"powerDraw": 5.0, "coolantDraw": 1.0, "em": 500.0, "ir": 10.0}})
        );
        assert_eq!(
            v.fire_parts,
            Some(vec!["POWR_Test".to_string(), "BOMB_S05_FSKI".to_string()])
        );
        assert!(
            v.capabilities.salvage,
            "a salvage head sets salvage whatever the role"
        );
        assert!(carries_salvage_head(&hyun(), &index_ship_items(&set)));
        assert!(!carries_salvage_head(
            &gladius(),
            &index_ship_items(&records())
        ));
    }

    #[test]
    fn fuel_intakes_list_in_the_loadout_and_count_in_by_state() {
        let ship = |entries: Vec<Value>| {
            record(
                "S",
                "libs/foundry/records/entities/spaceships/s",
                json!([{"_Type_": "VehicleComponentParams", "vehicleName": "@x"},
                    {"_Type_": "SEntityComponentDefaultLoadoutParams", "loadout": {"entries": entries}}]),
            )
        };
        let power = |units: f64| {
            json!({"_Type_": "ItemResourceComponentParams", "states": [{"name": "Online", "deltas": [
                {"consumption": {"resource": "Power", "resourceAmountPerSecond": {"units": units}}}]}]})
        };
        let with_intake = ship(vec![
            entry("hardpoint_power_plant", "POWR_T", None),
            entry("hardpoint_fuel_intake", "INTK_T", None),
        ]);
        let set = RecordSet::new(vec![
            with_intake.clone(),
            ship_item("POWR_T", "powerplant", "PowerPlant", "@x", vec![power(2.0)]),
            ship_item(
                "INTK_T",
                "fuel_intakes",
                "FuelIntake",
                "@x",
                vec![
                    json!({"_Type_": "SCItemFuelIntakeParams", "fuelPushRate": 11.0, "minimumRate": 0.2}),
                    power(3.0),
                ],
            ),
        ]);
        let loc = parse_global_ini("");
        let entities = index_entities(&set);
        let ctx = build_vehicle_context(&set, &loc, &entities);
        let v = parse_vehicle(&with_intake, &loc, Some(&ctx)).unwrap();
        let with_ports = Value::Object(v.loadout.clone().unwrap());
        let l = without_ports(&with_ports);
        assert_eq!(l["fuelIntakes"], json!([{"item": "INTK_T", "size": 1.0}]));
        assert!(l.get("fuelTanks").is_none());
        // No intake record has resource states today; one that does counts like any part.
        let t = Value::Object(v.totals.clone().unwrap());
        assert_eq!(t["byStateEstimate"], json!({"Online": {"powerDraw": 5.0}}));
        assert!(v.fire_parts.is_none());
    }

    #[test]
    fn classifiers_keep_the_meaningful_tail() {
        assert_eq!(
            tidy_classifier(Some("@vehicle_focus_combat")).as_deref(),
            Some("combat")
        );
        assert_eq!(
            tidy_classifier(Some("@Vehicle_Class_LightFighter")).as_deref(),
            Some("LightFighter")
        );
        assert_eq!(tidy_classifier(Some("@other")).as_deref(), Some("other"));
        assert_eq!(tidy_classifier(Some("Plain")).as_deref(), Some("Plain"));
        assert_eq!(tidy_classifier(Some("@")), None);
        assert_eq!(tidy_classifier(None), None);
    }

    #[test]
    fn capabilities_follow_derive_caps() {
        let loadout = json!({"weapons": [{"type": "WeaponMining"}, {"type": "TractorBeam"}],
            "radars": [{"item": "r"}], "quantumDrives": [], "turrets": 2, "missileRacks": 0,
            "cargoGrids": [{"item": "g"}]});
        let totals = json!({"cargoScu": 32.456});
        let caps = derive_capabilities(
            Some("Light Salvage / Mining"),
            loadout.as_object(),
            totals.as_object(),
        );
        assert_eq!(
            serde_json::to_value(&caps).unwrap(),
            json!({"mining": true, "salvage": true, "refuel": false, "tractor": true, "guns": true,
                "scan": true, "quantum": false, "qed": false, "emp": false, "missiles": false,
                "cargo": true, "cargo_scu": 32.46})
        );
        let none =
            serde_json::to_value(derive_capabilities(Some("Heavy Refueling"), None, None)).unwrap();
        assert_eq!(none["refuel"], json!(true));
        assert_eq!(none["cargo_scu"], Value::Null);
        assert_eq!(none["cargoKnown"], json!(false));
        // A grid without SCU still has cargo, of unknown size.
        let grid = json!({"cargoGrids": [{"item": "g"}]});
        let caps = derive_capabilities(None, grid.as_object(), None);
        assert!(caps.cargo && caps.cargo_scu.is_none() && caps.cargo_known.is_none());
    }

    #[test]
    fn flight_axes_decay_and_boost() {
        let v3 = |x: f64, y: f64, z: f64| json!({"_Type_": "Vec3", "x": x, "y": y, "z": z});
        let c = record(
            "Controller_Flight_AEGS_Gladius",
            "libs/foundry/records/entities/scitem/ships/controller/controller_flight_aegs_gladius",
            json!([{"_Type_": "IFCSParams", "scmSpeed": 226,
                "positiveLinearScale": v3(1.0, 1.0, 1.036), "negativeLinearScale": v3(1.0, 1.0, 0.518),
                "positiveAngularScale": v3(0.1615, 0.0958, 0.306), "negativeAngularScale": v3(0.176, 0.0958, 0.306),
                "speedProfile": {"positiveLinearTimeToFullSpeed": v3(1.85, 1.64, 1.85),
                    "negativeLinearTimeToFullSpeed": v3(1.85, 1.5, 1.85)},
                "linearAccelDecay": 6.0, "angularAccelDecay": 12.0,
                "afterburnerNew": {"capacitorMax": 20.0, "capacitorAfterburnerIdleCost": 1.0,
                    "capacitorAfterburnerLinearCost": 0.0, "capacitorAfterburnerAngularCost": 0.0,
                    "afterburnerCapacitorThresholdRatio": 0.25,
                    "afterburnAccelMultiplierPositive": v3(1.3, 1.55, 1.3),
                    "afterburnAccelMultiplierNegative": v3(1.3, 1.2, 1.3),
                    "afterburnLinSpeedMultiplierPositive": v3(1.2, 1.35, 1.2),
                    "afterburnLinSpeedMultiplierNegative": v3(1.2, 1.0, 1.2),
                    "afterburnAngAccelMultiplier": v3(1.15, 1.0, 1.15),
                    "afterburnAngVelocityMultiplier": v3(1.15, 1.0, 1.15),
                    "afterburnerRampUpTime": 0.6, "afterburnerRampDownTime": 0.3}}]),
        );
        let f = serde_json::to_value(parse_flight(&c).unwrap()).unwrap();
        assert_eq!(
            f["boostCapacitor"],
            json!({"max": 20.0}),
            "existing capacitor keys unchanged"
        );
        assert_eq!(
            f["positiveLinearScale"],
            json!({"x": 1.0, "y": 1.0, "z": 1.036})
        );
        assert_eq!(
            f["negativeAngularScale"],
            json!({"x": 0.176, "y": 0.0958, "z": 0.306})
        );
        assert_eq!(
            f["negativeLinearTimeToFullSpeed"],
            json!({"x": 1.85, "y": 1.5, "z": 1.85})
        );
        assert_eq!(
            (
                f["linearAccelDecay"].clone(),
                f["angularAccelDecay"].clone()
            ),
            (json!(6.0), json!(12.0))
        );
        assert_eq!(
            f["boost"],
            json!({"idleCost": 1.0, "linearCost": 0.0, "angularCost": 0.0, "thresholdRatio": 0.25,
                "accelMultiplierPositive": {"x": 1.3, "y": 1.55, "z": 1.3},
                "accelMultiplierNegative": {"x": 1.3, "y": 1.2, "z": 1.3},
                "linSpeedMultiplierPositive": {"x": 1.2, "y": 1.35, "z": 1.2},
                "linSpeedMultiplierNegative": {"x": 1.2, "y": 1.0, "z": 1.2},
                "angAccelMultiplier": {"x": 1.15, "y": 1.0, "z": 1.15},
                "angVelocityMultiplier": {"x": 1.15, "y": 1.0, "z": 1.15},
                "rampUpTime": 0.6, "rampDownTime": 0.3, "durationEstimate": 20.0})
        );
        let bare = record(
            "C",
            "libs/foundry/records/entities/scitem/ships/controller/c",
            json!([{"_Type_": "IFCSParams", "scmSpeed": 100, "afterburnerNew": {"capacitorAfterburnerIdleCost": 0}}]),
        );
        let b = serde_json::to_value(parse_flight(&bare).unwrap()).unwrap();
        assert_eq!(
            b["boost"],
            json!({"idleCost": 0.0}),
            "no estimate without a positive cost"
        );
        assert!(b.get("positiveLinearScale").is_none());
    }

    #[test]
    fn damage_model_from_vehicle_params() {
        let ship = record(
            "AEGS_Gladius",
            "libs/foundry/records/entities/spaceships/aegs_gladius",
            json!([{"_Type_": "VehicleComponentParams", "componentPenetrationDamageMultiplier": 0.4,
                "fusePenetrationDamageMultiplier": 0.0, "criticalPartExplosionChance": 0.0,
                "typesToHitWithExplosions": ["WeaponGun", "Door"],
                "vehicleArmourModifiers": [
                    {"_Type_": "SVehicleArmourModifier", "types": ["Shield", "Radar"], "modifier": 0.0},
                    {"_Type_": "SVehicleArmourModifier", "types": ["Turret"], "modifier": 0.2}],
                "aiEngineeringOptions": {"_Type_": "SAIEngineeringOptions", "penetrationCanDamagePowerPlants": true,
                    "powerPlantsCanExplodeOnDeath": false}}]),
        );
        assert_eq!(
            serde_json::to_value(parse_damage_model(&ship)).unwrap(),
            json!({"componentPenetrationDamageMultiplier": 0.4, "fusePenetrationDamageMultiplier": 0.0,
                "criticalPartExplosionChance": 0.0, "typesToHitWithExplosions": ["WeaponGun", "Door"],
                "armourModifiers": [{"types": ["Shield", "Radar"], "modifier": 0.0}, {"types": ["Turret"], "modifier": 0.2}],
                "aiEngineeringOptions": {"penetrationCanDamagePowerPlants": true, "powerPlantsCanExplodeOnDeath": false}})
        );
        // A ground vehicle: empty lists are left out.
        let tank = record(
            "T",
            "libs/foundry/records/entities/groundvehicles/t",
            json!([{"_Type_": "VehicleComponentParams", "fusePenetrationDamageMultiplier": 2.727273,
                "typesToHitWithExplosions": [], "vehicleArmourModifiers": []}]),
        );
        assert_eq!(
            serde_json::to_value(parse_damage_model(&tank)).unwrap(),
            json!({"fusePenetrationDamageMultiplier": 2.727273})
        );
        assert!(parse_damage_model(&record("X", "x", json!([]))).is_none());
    }

    #[test]
    fn shield_emitter_from_the_stock_controller_and_armour_pool() {
        let ship = record(
            "TEST_Ship",
            "libs/foundry/records/entities/spaceships/test_ship",
            json!([
                {"_Type_": "VehicleComponentParams", "vehicleName": "@x"},
                {"_Type_": "SEntityComponentDefaultLoadoutParams", "loadout": {"entries": [
                    entry("hardpoint_armor", "ARMR_Test", None),
                    entry("hardpoint_controller_shield", "Controller_Shield_Test", None)]}}
            ]),
        );
        let set = RecordSet::new(vec![
            ship.clone(),
            ship_item(
                "Controller_Shield_Test",
                "controller",
                "ShieldController",
                "@x",
                vec![
                    json!({"_Type_": "SCItemShieldEmitterParams", "FaceType": "Quadrant", "MaxReallocation": 1.0,
                    "ReconfigurationCooldown": 2.5, "MaxElectricalChargeDamageRate": 100.0}),
                ],
            ),
            ship_item(
                "ARMR_Test",
                "armor",
                "Armor",
                "@x",
                vec![
                    json!({"_Type_": "SCItemVehicleArmorParams", "damageMultiplier": {"DamagePhysical": 0.75}}),
                    json!({"_Type_": "SHealthComponentParams", "Health": 3900, "DamageResistances": {
                    "PhysicalResistance": {"Multiplier": 0.81}, "EnergyResistance": {"Multiplier": 1.21},
                    "StunResistance": {"Multiplier": 1}}}),
                ],
            ),
        ]);
        let loc = Localization::new();
        let entities = index_entities(&set);
        let ctx = build_vehicle_context(&set, &loc, &entities);
        let v = parse_vehicle(&ship, &loc, Some(&ctx)).unwrap();
        assert_eq!(
            serde_json::to_value(&v.shield_emitter).unwrap(),
            json!({"item": "Controller_Shield_Test", "faceType": "Quadrant", "maxReallocation": 1.0,
                "reconfigurationCooldown": 2.5, "maxElectricalChargeDamageRate": 100.0})
        );
        let armor = Value::Object(v.armor.clone().unwrap());
        assert_eq!(armor["damageMultiplier"], json!({"physical": 0.75}));
        assert_eq!(
            armor["poolResistances"],
            json!({"physical": 0.81, "energy": 1.21})
        );
        assert!(
            !Value::Object(v.loadout.unwrap())
                .to_string()
                .contains("Controller_Shield"),
            "the controller stays out of the loadout"
        );
        assert!(
            parse_vehicle(&ship, &loc, None)
                .unwrap()
                .shield_emitter
                .is_none()
        );
    }

    #[test]
    fn game_mode_rules_by_mode() {
        let mode = |short: &str, threshold: f64| {
            normalize_record(
                json!({"_RecordName_": format!("GameMode.{short}"), "_RecordId_": short,
                    "_RecordValue_": {"_Type_": "GameMode", "params": {"resourceNetworkParams": {
                        "_Type_": "ResourceNetworkParams", "enableItemResourceNetwork": true,
                        "enableExperimentalArmorPenetration": true, "shipPassDestroyedPartDamageToComponent": false,
                        "shipPassDestroyedPartDamageToChild": true, "shipDestructionBufferMultiplier": 10.0,
                        "shipDestructionHealthThreshold": threshold}}}}),
                &format!("libs/foundry/records/gamemode/{}", short.to_lowercase()),
            )
            .unwrap()
        };
        let set = RecordSet::new(vec![mode("SC_Default", 1.22), mode("None", 0.5)]);
        assert_eq!(
            Value::Object(parse_game_mode_rules(&set)),
            json!({"None": {"shipDestructionHealthThreshold": 0.5, "shipDestructionBufferMultiplier": 10.0,
                    "enableExperimentalArmorPenetration": true, "shipPassDestroyedPartDamageToComponent": false,
                    "shipPassDestroyedPartDamageToChild": true},
                "SC_Default": {"shipDestructionHealthThreshold": 1.22, "shipDestructionBufferMultiplier": 10.0,
                    "enableExperimentalArmorPenetration": true, "shipPassDestroyedPartDamageToComponent": false,
                    "shipPassDestroyedPartDamageToChild": true}})
        );
        assert!(Ships.filters().contains(&GAME_MODE_FILTER));
    }

    #[test]
    fn vehicle_capabilities_from_its_loadout() {
        let set = records();
        let loc = localization();
        let entities = index_entities(&set);
        let ctx = build_vehicle_context(&set, &loc, &entities);
        let v = parse_vehicle(&gladius(), &loc, Some(&ctx)).unwrap();
        let caps = &v.capabilities;
        assert!(caps.guns && caps.missiles && !caps.mining && !caps.cargo);
        assert_eq!(caps.cargo_known, Some(false));
    }
}
