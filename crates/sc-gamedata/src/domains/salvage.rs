//! Salvage: the global numbers behind hull scraping, structural salvage and the multitool
//! repair beam (port of `sc-gamedata/src/domains/salvage.ts`).
//!
//! Per-tool stats (scraper heads, modifiers) live on the items and are in
//! `game-ship-components`. These two records hold the shared constants; most of their bulk
//! is highlight colours and VFX tags, which are left out.
//!
//! `vehicles` lists the record names of the vehicles whose stock loadout carries a salvage
//! head (the same rule as `game-ships` `loadout.salvageHeads` and `capabilities.salvage`);
//! sc-telemetry's `salvage_classes` reads it.
//!
//! `tools` are the items with a salvage/repair beam fire action (the Cambio SRT, the
//! multitool attachment, ship salvage heads), with their Repair and Salvage mode numbers and
//! the canister their stock loadout names; `canisters` are the RMC containers; and
//! `repairServices` the `AreaServices` repair entries (the one carriers offer to ships
//! landed on them, the station one) with their commodity-to-hit-points figure. `game-ships` `repair.canistersEstimate` is built from `tools` (see
//! [`repair_tools`] and [`REPAIR_ASSUMPTION`]).

use crate::collate::locale_compare;
use crate::domain::{Domain, DomainError, ParseContext, field};
use crate::domains::ships::{carries_salvage_head, index_ship_items, is_vehicle_path};
use crate::entity::component;
use crate::localization::{Localization, localize};
use crate::records::{GameRecord, RecordSet, array, at, num, ref_short_name, str_};
use serde::Serialize;
use serde_json::{Map, Value};

pub static DOMAIN: Salvage = Salvage;

pub struct Salvage;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StructuralSalvage {
    /// Scale on the force that fractures a hull into salvageable pieces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vehicle_fracture_force_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_idle_field_strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_min_engaged_field_strength: Option<f64>,
    /// Seconds for a disintegrated piece to dissolve.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disintegrate_dissolve_time: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairBeam {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hits_per_second: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hit_duration: Option<f64>,
    /// Hull thickness in metres that repair material fills.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hull_thickness_meters: Option<f64>,
    /// Repair material units per unit of beam ammo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ammo_to_material_factor: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material_resource: Option<String>,
}

pub fn parse_structural_salvage(record: &GameRecord) -> StructuralSalvage {
    let v = &record.value;
    StructuralSalvage {
        vehicle_fracture_force_scale: num(v.get("vehicleFractureForceScale")),
        source_idle_field_strength: num(at(v, "structuralVFX.sourceIdleFieldStrengthValue")),
        source_min_engaged_field_strength: num(at(
            v,
            "structuralVFX.sourceMinEngagedFieldStrengthValue",
        )),
        disintegrate_dissolve_time: num(at(v, "structuralVFX.targetDisintegrateDissolveTime")),
    }
}

pub fn parse_repair_beam(record: &GameRecord) -> RepairBeam {
    let v = &record.value;
    RepairBeam {
        hits_per_second: num(v.get("hitsPerSecond")),
        hit_duration: num(v.get("hitDuration")),
        hull_thickness_meters: num(at(v, "materialParams.hullThicknessMeters")),
        ammo_to_material_factor: num(at(v, "materialParams.ammoToMaterialFactor")),
        material_resource: ref_short_name(at(v, "materialParams.RMCResourceType"))
            .map(str::to_string),
    }
}

/// What `game-ships` `repair.canistersEstimate` assumes; stamped in both datasets'
/// `_assumptions`.
pub const REPAIR_ASSUMPTION: &str = "repair.canistersEstimate (game-ships) / tools[].repair.healthToAmmoRatio: canisters of RMC a tool's Repair mode needs to restore every hull part of the vehicle from 0 to full, repair.hullHealth x healthToAmmoRatio / canisterCapacity; tools with the same canister and ratio as an earlier one (skins) are left out. Assumes healthToAmmoRatio is canister ammo spent per hit point (by the field's name; the records do not state the direction, and it is not yet checked in game), that every hull part counts at its full damageMax, and that items (components, thrusters, armour) cost nothing extra. Hull scraping and filling by the damage map (hullThicknessMeters, maxDamageMapRepairRate) needs the hull surface area, which the records do not hold, and is not in the estimate. No aUEC price or RMC SCU figure is derived.";

/// One `SWeaponActionFireSalvageRepairParams` fire action of a tool.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BeamMode {
    /// See [`REPAIR_ASSUMPTION`] for how the estimate reads it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_to_ammo_ratio: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_health_repair_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_damage_map_repair_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material_efficiency: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repaired_material_ratio: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_vehicle_damage_ratio: Option<f64>,
    /// The `maxRepairRatio` Vec4's `x` (all four are equal on every tool read so far).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_repair_ratio: Option<f64>,
}

/// An item with a salvage/repair beam.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairTool {
    /// Record short name.
    pub item: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The canister (an entry of `canisters`) the tool's stock loadout names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canister: Option<String>,
    /// That canister's `maxAmmoCount`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canister_capacity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repair: Option<BeamMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salvage: Option<BeamMode>,
}

/// An RMC canister: a magazine whose ammo container is of type `Salvage`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Canister {
    pub item: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `maxAmmoCount`: the ammo units a full canister holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial: Option<f64>,
}

/// What `game-ships` `repair.shipServiceEstimate` assumes.
pub const SERVICE_ASSUMPTION: &str = "repair.shipServiceEstimate (game-ships) / repairServices[].commodityToHitPoints: units of the service's commodity (RMC) a carrier's landing repair service spends to restore every hull part of the vehicle from 0 to full, repair.hullHealth / commodityToHitPoints, using the first RepairShipServiceDef (the one the ShipServicesProviderParams of carriers such as the Idris and Liberator name). Assumes commodityToHitPoints is hit points restored per unit of commodity (by the field's name), that every hull part counts at its full damageMax and items cost nothing extra. The unit of the commodity (SCU, cSCU, resource units) is not stated in the records, nor where the carrier draws it from; not checked in game. No aUEC price is derived.";

/// A repair entry of an `AreaServices` record.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairService {
    /// The `AreaServices` record's short name.
    pub area: String,
    /// The entry's struct type: `RepairShipServiceDef` (carriers), `RepairService`.
    #[serde(rename = "type")]
    pub ty: String,
    /// As recorded. By the name, hit points per unit of the commodity; the unit is not stated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commodity_to_hit_points: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commodity_to_degradation_lifetime: Option<f64>,
    /// Short name of the `ResourceType` the service spends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commodity: Option<String>,
    /// Seconds, by the name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_delay_time: Option<f64>,
}

/// The repair entries of the `AreaServices` records, by area name.
pub fn repair_services(records: &RecordSet) -> Vec<RepairService> {
    let mut out: Vec<RepairService> = records
        .of_type("AreaServices")
        .flat_map(|r| {
            array(r.value.get("service")).iter().filter_map(|s| {
                s.get("commodityToHitPoints")?;
                Some(RepairService {
                    area: r.short_name.clone(),
                    ty: str_(s.get("_Type_")).unwrap_or_default().to_string(),
                    commodity_to_hit_points: num(s.get("commodityToHitPoints")),
                    commodity_to_degradation_lifetime: num(s.get("commodityToDegradationLifetime")),
                    commodity: ref_short_name(s.get("repairCommodity")).map(str::to_string),
                    service_delay_time: num(s.get("serviceDelayTime")),
                })
            })
        })
        .collect();
    out.sort_by(|a, b| locale_compare(&a.area, &b.area));
    out
}

/// Glob for the records [`repair_services`] reads.
pub const AREA_SERVICES_FILTER: &str = "**/areaservices/**";

const BEAM_ACTION: &str = "SWeaponActionFireSalvageRepairParams";

fn beam_actions<'a>(value: &'a Value, out: &mut Vec<&'a Map<String, Value>>) {
    match value {
        Value::Object(o) => {
            if str_(o.get("_Type_")) == Some(BEAM_ACTION) {
                out.push(o);
            }
            o.values().for_each(|v| beam_actions(v, out));
        }
        Value::Array(a) => a.iter().for_each(|v| beam_actions(v, out)),
        _ => {}
    }
}

fn beam_mode(action: &Map<String, Value>) -> BeamMode {
    let n = |k: &str| num(action.get(k));
    BeamMode {
        health_to_ammo_ratio: n("healthToAmmoRatio"),
        max_health_repair_rate: n("maxHealthRepairRate"),
        max_damage_map_repair_rate: n("maxDamageMapRepairRate"),
        material_efficiency: n("materialEfficiency"),
        repaired_material_ratio: n("repairedMaterialRatio"),
        max_vehicle_damage_ratio: n("maxVehicleDamageRatio"),
        max_repair_ratio: num(action.get("maxRepairRatio").and_then(|v| v.get("x"))),
    }
}

fn item_name(record: &GameRecord, localization: &Localization) -> Option<String> {
    let attachable = component(record, "SAttachableComponentParams")?;
    let name = localize(localization, at(attachable.get("AttachDef")?, "Localization.Name"))?;
    (!crate::localization::is_placeholder_name(Some(name))).then(|| name.to_string())
}

/// The RMC canisters among the records, by record name.
pub fn canisters(records: &RecordSet, localization: &Localization) -> Vec<Canister> {
    let mut out: Vec<Canister> = records
        .of_type("EntityClassDefinition")
        .filter(|r| r.record_path.to_lowercase().contains("/magazines/"))
        .filter_map(|r| {
            let c = component(r, "SAmmoContainerComponentParams")?;
            (str_(c.get("ammoContainerType")) == Some("Salvage")).then(|| Canister {
                item: r.short_name.clone(),
                name: item_name(r, localization),
                capacity: num(c.get("maxAmmoCount")),
                initial: num(c.get("initialAmmoCount")),
            })
        })
        .collect();
    out.sort_by(|a, b| locale_compare(&a.item, &b.item));
    out
}

/// Every item with a salvage/repair beam action, by record name; templates left out. A
/// tool's canister is the first of `canisters` (they are in name order) that its stock
/// loadout names.
pub fn repair_tools(records: &RecordSet, localization: &Localization) -> Vec<RepairTool> {
    let canisters = canisters(records, localization);
    let mut out: Vec<RepairTool> = records
        .of_type("EntityClassDefinition")
        .filter(|r| !r.short_name.to_lowercase().contains("template"))
        .filter_map(|r| {
            let mut actions = Vec::new();
            beam_actions(&r.value, &mut actions);
            let mode = |m: &str| {
                actions
                    .iter()
                    .find(|a| str_(a.get("salvageRepairMode")) == Some(m))
                    .map(|a| beam_mode(a))
            };
            let (repair, salvage) = (mode("Repair"), mode("Salvage"));
            if repair.is_none() && salvage.is_none() {
                return None;
            }
            let loadout = component(r, "SEntityComponentDefaultLoadoutParams")
                .map(|l| Value::Object(l.clone()).to_string().to_lowercase())
                .unwrap_or_default();
            let canister = canisters.iter().find(|c| {
                let item = c.item.to_lowercase();
                loadout.contains(&format!("\"{item}\""))
                    || loadout.contains(&format!("/{item}.json"))
            });
            Some(RepairTool {
                item: r.short_name.clone(),
                name: item_name(r, localization),
                canister: canister.map(|c| c.item.clone()),
                canister_capacity: canister.and_then(|c| c.capacity),
                repair,
                salvage,
            })
        })
        .collect();
    out.sort_by(|a, b| locale_compare(&a.item, &b.item));
    out
}

/// Globs for the records [`repair_tools`] reads beyond the ship items.
pub const REPAIR_TOOL_FILTERS: [&str; 2] = [
    "**/entities/scitem/weapons/fps_weapons/*salvage_repair*",
    "**/entities/scitem/weapons/magazines/*salvage_repair*",
];

/// Record names of the vehicles whose stock loadout carries a salvage head, sorted.
pub fn salvage_vehicles(records: &RecordSet) -> Vec<String> {
    let items = index_ship_items(records);
    let mut out: Vec<String> = records
        .iter()
        .filter(|r| is_vehicle_path(&r.record_path))
        .filter(|r| component(r, "VehicleComponentParams").is_some())
        .filter(|r| carries_salvage_head(r, &items))
        .map(|r| r.name.clone())
        .collect();
    out.sort_by(|a, b| locale_compare(a, b));
    out.dedup();
    out
}

impl Domain for Salvage {
    fn name(&self) -> &'static str {
        "game-salvage"
    }
    fn schema_version(&self) -> u32 {
        1
    }

    fn description(&self) -> &'static str {
        "Global salvage constants: structural fracture and the repair beam."
    }

    fn filters(&self) -> &'static [&'static str] {
        &[
            "**/vehiclesalvageglobalparams/**",
            "**/sglobalsalvagerepairbeamparams/**",
            "**/entities/spaceships/**",
            "**/entities/groundvehicles/**",
            "**/entities/scitem/ships/**",
            REPAIR_TOOL_FILTERS[0],
            REPAIR_TOOL_FILTERS[1],
            AREA_SERVICES_FILTER,
        ]
    }

    fn needs_localization(&self) -> bool {
        true
    }

    /// Entities only need what [`salvage_vehicles`] and [`repair_tools`] read: the item type
    /// and name, on vehicles the identity struct and stock loadout, and on tools and
    /// canisters the weapon and ammo container.
    fn prune(&self, record: &mut GameRecord) {
        if record.ty == "EntityClassDefinition" {
            crate::entity::prune_entity(
                &mut record.value,
                &[],
                &[
                    ("SAttachableComponentParams", Some(&["AttachDef"])),
                    ("VehicleComponentParams", Some(&[])),
                    ("SEntityComponentDefaultLoadoutParams", None),
                    ("SCItemWeaponComponentParams", None),
                    ("SAmmoContainerComponentParams", None),
                ],
            );
        }
    }

    fn parse(&self, ctx: &ParseContext<'_>) -> Result<Map<String, Value>, DomainError> {
        let structural = ctx
            .records
            .iter()
            .find(|r| r.ty == "VehicleSalvageGlobalParams");
        let beam = ctx
            .records
            .iter()
            .find(|r| r.ty == "SGlobalSalvageRepairBeamParams");
        let mut body = Map::new();
        if let Some(s) = structural {
            field(&mut body, "structural", &parse_structural_salvage(s))?;
        }
        if let Some(b) = beam {
            field(&mut body, "repairBeam", &parse_repair_beam(b))?;
        }
        let tools = repair_tools(ctx.records, ctx.localization);
        if !tools.is_empty() {
            field(&mut body, "tools", &tools)?;
        }
        let canisters = canisters(ctx.records, ctx.localization);
        if !canisters.is_empty() {
            field(&mut body, "canisters", &canisters)?;
        }
        let services = repair_services(ctx.records);
        if !services.is_empty() {
            field(&mut body, "repairServices", &services)?;
        }
        let mut assumptions = Vec::new();
        if tools.iter().any(|t| t.repair.is_some()) {
            assumptions.push(REPAIR_ASSUMPTION);
        }
        if !services.is_empty() {
            assumptions.push(SERVICE_ASSUMPTION);
        }
        if !assumptions.is_empty() {
            body.insert("_assumptions".into(), serde_json::json!(assumptions));
        }
        let vehicles = salvage_vehicles(ctx.records);
        field(&mut body, "vehicles", &vehicles)?;
        let count = usize::from(structural.is_some()) + usize::from(beam.is_some());
        body.insert(
            "summary".into(),
            serde_json::json!({ "records": count, "vehicles": vehicles.len() }),
        );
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

    fn rec(name: &str, ty: &str, value: Value) -> GameRecord {
        let mut v = value;
        v["_Type_"] = json!(ty);
        normalize_record(
            json!({"_RecordName_": name, "_RecordId_": "id", "_RecordValue_": v}),
            "libs/foundry/records/x",
        )
        .unwrap()
    }

    #[test]
    fn parses_both_records_in_ts_shape() {
        let set = RecordSet::new(vec![
            rec(
                "SGlobalSalvageRepairBeamParams.Default",
                "SGlobalSalvageRepairBeamParams",
                json!({"hitsPerSecond": 10, "hitDuration": 0.3,
                       "materialParams": {"hullThicknessMeters": 0.009, "ammoToMaterialFactor": 100,
                                          "RMCResourceType": {"_RecordName_": "ResourceType.RMC"}}}),
            ),
            rec(
                "VehicleSalvageGlobalParams.Default",
                "VehicleSalvageGlobalParams",
                json!({"vehicleFractureForceScale": 0.25,
                       "structuralVFX": {"sourceIdleFieldStrengthValue": 0.1,
                                         "targetDisintegrateDissolveTime": 1}}),
            ),
        ]);
        let loc = Localization::new();
        let body = DOMAIN
            .parse(&ParseContext::new(&set, &loc, &NoFiles))
            .unwrap();
        assert_eq!(
            Value::Object(body),
            json!({
                "structural": {"vehicleFractureForceScale": 0.25, "sourceIdleFieldStrength": 0.1,
                               "disintegrateDissolveTime": 1.0},
                "repairBeam": {"hitsPerSecond": 10.0, "hitDuration": 0.3, "hullThicknessMeters": 0.009,
                               "ammoToMaterialFactor": 100.0, "materialResource": "RMC"},
                "vehicles": [],
                "summary": {"records": 2, "vehicles": 0}
            })
        );
    }

    fn entity(name: &str, path: &str, components: Value) -> GameRecord {
        normalize_record(
            json!({"_RecordName_": format!("EntityClassDefinition.{name}"), "_RecordId_": "id",
                   "_RecordValue_": {"_Type_": "EntityClassDefinition", "Components": components}}),
            path,
        )
        .unwrap()
    }

    #[test]
    fn tools_read_both_modes_and_their_canister() {
        let action = |mode: &str, ratio: f64| {
            json!({"_Type_": "SWeaponActionFireSalvageRepairParams", "salvageRepairMode": mode,
                   "healthToAmmoRatio": ratio, "maxHealthRepairRate": 160,
                   "maxRepairRatio": {"_Type_": "Vec4", "x": 1.0, "y": 1.0, "z": 1.0, "w": 1.0}})
        };
        let canister = |name: &str, initial: u32| {
            entity(
                name,
                "libs/foundry/records/entities/scitem/weapons/magazines/x",
                json!([{"_Type_": "SAmmoContainerComponentParams", "ammoContainerType": "Salvage",
                        "maxAmmoCount": 750, "initialAmmoCount": initial}]),
            )
        };
        let set = RecordSet::new(vec![
            entity(
                "tool_01",
                "libs/foundry/records/entities/scitem/weapons/fps_weapons/x",
                json!([
                    {"_Type_": "SCItemWeaponComponentParams",
                     "fireActions": [action("Repair", 0.1), action("Salvage", 5.8)]},
                    {"_Type_": "SEntityComponentDefaultLoadoutParams",
                     "loadout": {"entries": [{"entityClassName": "can_01_filled"}]}}
                ]),
            ),
            entity(
                "tool_template",
                "libs/foundry/records/entities/scitem/weapons/fps_weapons/x",
                json!([{"_Type_": "SCItemWeaponComponentParams", "fireActions": [action("Repair", 9.0)]}]),
            ),
            canister("can_01", 0),
            canister("can_01_filled", 750),
        ]);
        let loc = Localization::new();
        let tools = repair_tools(&set, &loc);
        assert_eq!(
            serde_json::to_value(&tools).unwrap(),
            json!([{"item": "tool_01", "canister": "can_01_filled", "canisterCapacity": 750.0,
                    "repair": {"healthToAmmoRatio": 0.1, "maxHealthRepairRate": 160.0, "maxRepairRatio": 1.0},
                    "salvage": {"healthToAmmoRatio": 5.8, "maxHealthRepairRate": 160.0, "maxRepairRatio": 1.0}}])
        );
        assert_eq!(canisters(&set, &loc).len(), 2);
    }

    #[test]
    fn repair_services_read_the_area_entries() {
        let set = RecordSet::new(vec![rec(
            "AreaServices.CryAstro_VehicleServices",
            "AreaServices",
            json!({"service": [
                {"_Type_": "RepairShipServiceDef", "serviceDelayTime": 4.0, "commodityToHitPoints": 2250,
                 "commodityToDegradationLifetime": 2250,
                 "repairCommodity": {"_RecordName_": "ResourceType.RMC"}},
                {"_Type_": "RestockShipServiceDef", "serviceDelayTime": 4.0}]}),
        )]);
        assert_eq!(
            serde_json::to_value(repair_services(&set)).unwrap(),
            json!([{"area": "CryAstro_VehicleServices", "type": "RepairShipServiceDef",
                    "commodityToHitPoints": 2250.0, "commodityToDegradationLifetime": 2250.0,
                    "commodity": "RMC", "serviceDelayTime": 4.0}])
        );
    }

    #[test]
    fn missing_records_are_omitted() {
        let set = RecordSet::new(vec![]);
        let loc = Localization::new();
        let body = DOMAIN
            .parse(&ParseContext::new(&set, &loc, &NoFiles))
            .unwrap();
        assert_eq!(
            Value::Object(body),
            json!({"vehicles": [], "summary": {"records": 0, "vehicles": 0}})
        );
    }
}
