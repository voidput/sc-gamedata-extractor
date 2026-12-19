//! Crafting blueprints (port of `sc-gamedata/src/domains/blueprints.ts`).
//!
//! A `CraftingBlueprintRecord` holds one or more tiers, and each tier's recipe has a cost
//! tree: `CraftingCost_Resource` (a refined resource, in SCU), `CraftingCost_Item` (a
//! physical item, a count) and `CraftingCost_Select` ("choose `count` of these
//! `options`", options may be Selects again). The tree is flattened to leaves while
//! keeping the choice structure.
//!
//! `blueprintName` is a placeholder on nearly every record, so the display name comes
//! from the item the blueprint produces (`itemIdentity`, here
//! [`crate::helpers_gameplay::item_display_name`]).
//!
//! Blueprints are earned from missions: a contract's results may include
//! `BlueprintRewards` pointing at a `BlueprintPoolRecord` of weighted blueprints. The
//! contract is the nearest enclosing object with a `debugName`, its handler the
//! generator group above it.

use crate::collate::compare_names;
use crate::domain::{Domain, DomainError, ParseContext, field};
use crate::helpers_gameplay::{add_count, by_count_desc, file_ref_stem, item_display_name, ref_short};
use crate::localization::{Localization, is_placeholder_name, loc_key, localize};
use crate::output::js_key_order;
use crate::records::{GameRecord, at, num, ref_path, ref_path_str, str_};
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::HashMap;

pub static DOMAIN: Blueprints = Blueprints;

pub struct Blueprints;

/// How a modifier's ranges read: the record's range type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ModifierKind {
    /// `CraftingGameplayPropertyModifierValueRange_Linear`: a factor on the stat.
    Factor,
    /// `CraftingGameplayPropertyModifierValueRange_LinearIntegerAdditive`: added to the stat.
    Additive,
}

/// One `valueRanges[]` entry. `atStart` / `atEnd` are `modifierAtStart` / `modifierAtEnd`
/// (factor) or `additiveModifierAtStart` / `additiveModifierAtEnd` (additive), copied.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModifierRange {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_quality: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_quality: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_start: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_end: Option<f64>,
}

/// A `CraftingGameplayPropertyModifierCommon` on a cost node's
/// `CraftingCostContext_ResultGameplayPropertyModifiers`: what the quality fed into this node
/// does to one crafted property.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Modifier {
    /// The `gameplayPropertyRecord` file stem: the key of `properties[]`.
    pub property: String,
    /// From the range type; absent when no range is readable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<ModifierKind>,
    pub ranges: Vec<ModifierRange>,
    /// The record holds `valueRanges: [null]` (or any `null` entry): no range to read.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ranges_null: bool,
}

/// One cost node. `kind` is written first, then the TS literal's fields, then the fields
/// read from the node's `context[]`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Cost {
    Resource {
        resource: String,
        /// Standard cargo units.
        #[serde(skip_serializing_if = "Option::is_none")]
        scu: Option<f64>,
        #[serde(rename = "minQuality", skip_serializing_if = "Option::is_none")]
        min_quality: Option<f64>,
        /// `CraftingCostContext_QuantityMultiplier.multiplier`.
        #[serde(rename = "quantityMultiplier", skip_serializing_if = "Option::is_none")]
        quantity_multiplier: Option<f64>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        modifiers: Vec<Modifier>,
    },
    Item {
        item: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        quantity: Option<f64>,
        #[serde(rename = "minQuality", skip_serializing_if = "Option::is_none")]
        min_quality: Option<f64>,
        #[serde(rename = "quantityMultiplier", skip_serializing_if = "Option::is_none")]
        quantity_multiplier: Option<f64>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        modifiers: Vec<Modifier>,
    },
    Choice {
        /// How many of `options` must be supplied.
        #[serde(skip_serializing_if = "Option::is_none")]
        count: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        label: Option<String>,
        /// `nameInfo.debugName` ("SHELL"), whatever the label resolves to.
        #[serde(skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
        /// The string-table key of `nameInfo.displayName`, unless it is a placeholder key.
        #[serde(rename = "labelKey", skip_serializing_if = "Option::is_none")]
        label_key: Option<String>,
        #[serde(rename = "quantityMultiplier", skip_serializing_if = "Option::is_none")]
        quantity_multiplier: Option<f64>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        modifiers: Vec<Modifier>,
        options: Vec<Cost>,
    },
}

impl Cost {
    /// The modifiers written on this node (not its options).
    pub fn modifiers(&self) -> &[Modifier] {
        match self {
            Cost::Resource { modifiers, .. } | Cost::Item { modifiers, .. } | Cost::Choice { modifiers, .. } => {
                modifiers
            }
        }
    }
}

/// Every modifier in a cost tree, depth first in record order.
fn each_modifier<'a>(costs: &'a [Cost], out: &mut Vec<&'a Modifier>) {
    for cost in costs {
        out.extend(cost.modifiers());
        if let Cost::Choice { options, .. } = cost {
            each_modifier(options, out);
        }
    }
}

/// A `CraftingGameplayPropertyDef` (`crafting/craftedproperties/`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftedProperty {
    /// The record's file stem, as `modifiers[].property` names it.
    pub property: String,
    pub record_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_key: Option<String>,
    /// The unit key's string: a printf-style format (`%+.2f %%`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_format: Option<String>,
    /// `displayTransformation` as a chain (a `_Sequence` is flattened): the type name without
    /// `CraftingDisplayTransformation_`, then the transformation's scalar fields.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub display: Vec<Map<String, Value>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub name_overrides: Vec<NameOverride>,
    /// Modifiers across `blueprints[]` naming this property.
    pub used: usize,
}

/// A `CraftingPropertyNameOverride`: the name the property reads under for some item types.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NameOverride {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_key: Option<String>,
    pub item_types: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlueprintTier {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub craft_time_seconds: Option<f64>,
    pub costs: Vec<Cost>,
}

/// A mission that can award a blueprint.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlueprintReward {
    /// The mission's title, or its debug name when it has none.
    pub mission: String,
    pub contract: String,
    /// Generator handler the contract belongs to, e.g. `TheCollector_Small_Items`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generator: Option<String>,
    pub pool: String,
    /// Chance the pool is awarded on completion.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chance: Option<f64>,
    /// This blueprint's weight within the pool, and the pool's total.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool_weight: Option<f64>,
}

/// One blueprint. `displayName` and `rewardedBy` are assigned after the TS literal is
/// built, so they come last.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Blueprint {
    pub name: String,
    pub record_name: String,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// What the blueprint produces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub produces: Option<String>,
    /// The root cost node's `CraftingCostContext_ResultCompositionInclusion.option`, when it
    /// is not `Include`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<String>,
    pub tiers: Vec<BlueprintTier>,
    /// The produced item's display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rewarded_by: Option<Vec<BlueprintReward>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct PoolEntry {
    blueprint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    weight: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct RewardPool {
    name: String,
    blueprints: Vec<PoolEntry>,
}

/// A pool a mission awards.
#[derive(Debug, Clone, PartialEq, Serialize)]
struct MissionPool {
    /// `rewardPools[].name`.
    pool: String,
    /// Chance the pool is awarded on completion.
    #[serde(skip_serializing_if = "Option::is_none")]
    chance: Option<f64>,
}

/// A contract that awards blueprints: the reverse of `blueprints[].rewardedBy`.
#[derive(Debug, Clone, PartialEq, Serialize)]
struct MissionRewards {
    /// The mission's title, or its debug name when it has none.
    mission: String,
    contract: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    generator: Option<String>,
    rewards: Vec<MissionPool>,
}

/// One row per generator and contract, each pool once (the last chance read wins, as in
/// `rewardedBy`), sorted by mission, contract, generator. Pools that are not in
/// `rewardPools` are left out, and a contract left without one is too.
fn mission_rewards(found: &[FoundReward], pool_name: impl Fn(&str) -> Option<String>) -> Vec<MissionRewards> {
    let mut rows: Vec<MissionRewards> = Vec::new();
    let mut index: HashMap<(Option<String>, String), usize> = HashMap::new();
    for reward in found {
        let Some(pool) = pool_name(&reward.pool) else {
            continue;
        };
        let i = *index
            .entry((reward.generator.clone(), reward.contract.clone()))
            .or_insert_with(|| {
                rows.push(MissionRewards {
                    mission: reward.mission.clone(),
                    contract: reward.contract.clone(),
                    generator: reward.generator.clone(),
                    rewards: Vec::new(),
                });
                rows.len() - 1
            });
        match rows[i].rewards.iter_mut().find(|r| r.pool == pool) {
            Some(slot) => slot.chance = reward.chance,
            None => rows[i].rewards.push(MissionPool {
                pool,
                chance: reward.chance,
            }),
        }
    }
    rows.sort_by(|a, b| {
        compare_names(&a.mission, &b.mission)
            .then_with(|| compare_names(&a.contract, &b.contract))
            .then_with(|| a.generator.cmp(&b.generator))
    });
    rows
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Summary {
    blueprints: usize,
    distinct_resources: usize,
    categories: usize,
    named: usize,
    rewarded: usize,
    reward_pools: usize,
    /// Rows of `missions[]`.
    missions: usize,
    /// Blueprints with at least one modifier on a cost node.
    with_modifiers: usize,
    modifiers: usize,
    /// Modifiers with no readable range (`ranges: []`).
    modifiers_without_ranges: usize,
    /// Distinct `modifiers[].property`.
    properties_used: usize,
}

/// A BlueprintRewards found in the contract generators (`collectBlueprintRewards`).
#[derive(Debug, Clone, PartialEq)]
pub struct FoundReward {
    pub pool: String,
    pub chance: Option<f64>,
    pub contract: String,
    pub mission: String,
    pub generator: Option<String>,
}

/// JavaScript truthiness of a JSON value.
fn truthy(value: Option<&Value>) -> Option<&Value> {
    value.filter(|v| match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    })
}

/// `num(x) || undefined`.
fn non_zero(value: Option<&Value>) -> Option<f64> {
    num(value).filter(|x| *x != 0.0)
}

/// The cost-node context types this domain reads. Any other is ignored here and fails the
/// real-data guard in `tests/live.rs`.
pub const COST_CONTEXT_TYPES: [&str; 3] = [
    "CraftingCostContext_ResultGameplayPropertyModifiers",
    "CraftingCostContext_ResultCompositionInclusion",
    "CraftingCostContext_QuantityMultiplier",
];

const RANGE_FACTOR: &str = "CraftingGameplayPropertyModifierValueRange_Linear";
const RANGE_ADDITIVE: &str = "CraftingGameplayPropertyModifierValueRange_LinearIntegerAdditive";

/// One `valueRanges[]` entry with its kind; `None` for `null` or an unknown range type.
fn parse_range(value: &Value) -> Option<(ModifierKind, ModifierRange)> {
    let obj = value.as_object()?;
    let (kind, start, end) = match obj.get("_Type_").and_then(Value::as_str)? {
        RANGE_FACTOR => (ModifierKind::Factor, "modifierAtStart", "modifierAtEnd"),
        RANGE_ADDITIVE => (
            ModifierKind::Additive,
            "additiveModifierAtStart",
            "additiveModifierAtEnd",
        ),
        _ => return None,
    };
    Some((
        kind,
        ModifierRange {
            start_quality: num(obj.get("startQuality")),
            end_quality: num(obj.get("endQuality")),
            at_start: num(obj.get(start)),
            at_end: num(obj.get(end)),
        },
    ))
}

/// A `CraftingGameplayPropertyModifierCommon`; `None` without a property reference.
pub fn parse_modifier(value: &Value) -> Option<Modifier> {
    let property = file_ref_stem(value.get("gameplayPropertyRecord")).filter(|p| !p.is_empty())?;
    let entries = value.get("valueRanges").and_then(Value::as_array);
    let mut kind = None;
    let mut ranges = Vec::new();
    for (k, range) in entries.into_iter().flatten().filter_map(parse_range) {
        // No record mixes the two types (guarded in tests/live.rs); the first one names it.
        kind.get_or_insert(k);
        ranges.push(range);
    }
    Some(Modifier {
        property: property.to_string(),
        kind,
        ranges,
        ranges_null: entries.is_some_and(|e| e.iter().any(Value::is_null)),
    })
}

/// What a cost node's `context[]` says. `null` entries are skipped.
#[derive(Default)]
struct NodeContext {
    modifiers: Vec<Modifier>,
    quantity_multiplier: Option<f64>,
    composition: Option<String>,
}

fn parse_context(obj: &Map<String, Value>) -> NodeContext {
    let mut out = NodeContext::default();
    for entry in obj.get("context").and_then(Value::as_array).into_iter().flatten() {
        match entry.get("_Type_").and_then(Value::as_str) {
            Some("CraftingCostContext_ResultGameplayPropertyModifiers") => out.modifiers.extend(
                entry
                    .get("gameplayPropertyModifiers")
                    .and_then(|l| l.get("gameplayPropertyModifiers"))
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(parse_modifier),
            ),
            Some("CraftingCostContext_QuantityMultiplier") => {
                out.quantity_multiplier = num(entry.get("multiplier"));
            }
            Some("CraftingCostContext_ResultCompositionInclusion") => {
                out.composition = str_(entry.get("option")).map(str::to_string);
            }
            _ => {}
        }
    }
    out
}

pub fn parse_cost(node: Option<&Value>, localization: &Localization) -> Option<Cost> {
    let obj = node?.as_object()?;
    match obj.get("_Type_").and_then(Value::as_str)? {
        "CraftingCost_Resource" => {
            let resource = ref_short(obj.get("resource")).filter(|r| !r.is_empty())?;
            let context = parse_context(obj);
            Some(Cost::Resource {
                resource: resource.to_string(),
                scu: num(obj.get("quantity").and_then(|q| q.get("standardCargoUnits"))),
                min_quality: non_zero(obj.get("minQuality")),
                quantity_multiplier: context.quantity_multiplier,
                modifiers: context.modifiers,
            })
        }
        "CraftingCost_Item" => {
            let item = file_ref_stem(obj.get("entityClass")).filter(|i| !i.is_empty())?;
            let context = parse_context(obj);
            Some(Cost::Item {
                item: item.to_string(),
                quantity: num(obj.get("quantity")),
                min_quality: non_zero(obj.get("minQuality")),
                quantity_multiplier: context.quantity_multiplier,
                modifiers: context.modifiers,
            })
        }
        "CraftingCost_Select" => {
            let options: Vec<Cost> = obj
                .get("options")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|o| parse_cost(Some(o), localization))
                .collect();
            if options.is_empty() {
                return None;
            }
            let name_info = obj.get("nameInfo");
            let display = name_info.and_then(|n| at(n, "displayName"));
            let label = localize(localization, display);
            let debug = str_(name_info.and_then(|n| at(n, "debugName")));
            let context = parse_context(obj);
            Some(Cost::Choice {
                count: num(obj.get("count")),
                // displayName is usually a placeholder; debugName ("ASPECTS") is real.
                label: if is_placeholder_name(label) { debug } else { label }.map(str::to_string),
                slot: debug.filter(|d| !d.is_empty()).map(str::to_string),
                label_key: loc_key(localization, display)
                    .filter(|k| !k.to_lowercase().contains("placeholder"))
                    .map(str::to_string),
                quantity_multiplier: context.quantity_multiplier,
                modifiers: context.modifiers,
                options,
            })
        }
        _ => None,
    }
}

/// Total seconds from the game's partitioned time struct, to 2 decimals; `None` for zero.
pub fn time_seconds(value: Option<&Value>) -> Option<f64> {
    let t = value?.as_object()?;
    let part = |k: &str| num(t.get(k)).unwrap_or(0.0);
    let total = part("days") * 86400.0 + part("hours") * 3600.0 + part("minutes") * 60.0 + part("seconds");
    // `Math.round` on a positive number: half up, as `f64::round` does there.
    (total > 0.0).then(|| (total * 100.0).round() / 100.0)
}

/// The `stringParamOverrides` Title of a contract, localized, when it is a real name.
fn title_of(contract: &Map<String, Value>, localization: &Localization) -> Option<String> {
    let params = contract
        .get("paramOverrides")
        .and_then(|p| p.get("stringParamOverrides"))
        .and_then(Value::as_array)?;
    let title = params
        .iter()
        .find(|p| p.get("param").and_then(Value::as_str) == Some("Title"))?
        .get("value");
    localize(localization, title)
        .filter(|t| !is_placeholder_name(Some(t)))
        .map(str::to_string)
}

fn walk<'a>(
    value: &'a Value,
    named: &mut Vec<&'a Map<String, Value>>,
    localization: &Localization,
    found: &mut Vec<FoundReward>,
) {
    match value {
        Value::Array(entries) => {
            for entry in entries {
                walk(entry, named, localization, found);
            }
        }
        Value::Object(obj) => {
            let pushed = obj.get("debugName").is_some_and(Value::is_string);
            if pushed {
                named.push(obj);
            }
            if obj.get("_Type_").and_then(Value::as_str) == Some("BlueprintRewards")
                && let Some(contract) = named.last()
                && let Some(pool) = ref_path(obj.get("blueprintPool")).filter(|p| !p.is_empty())
            {
                let debug_name = |o: &Map<String, Value>| {
                    o.get("debugName")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string()
                };
                let contract_name = debug_name(contract);
                found.push(FoundReward {
                    pool,
                    chance: num(obj.get("chance")),
                    mission: title_of(contract, localization).unwrap_or_else(|| contract_name.clone()),
                    contract: contract_name,
                    generator: (named.len() > 1).then(|| debug_name(named[named.len() - 2])),
                });
            }
            for key in js_key_order(obj) {
                walk(&obj[key], named, localization, found);
            }
            if pushed {
                named.pop();
            }
        }
        _ => {}
    }
}

/// Every BlueprintRewards in the contract records (record path containing `/contracts/`),
/// with the contract it sits on.
pub fn collect_blueprint_rewards(records: &[GameRecord], localization: &Localization) -> Vec<FoundReward> {
    let mut found = Vec::new();
    for record in records {
        if record.record_path.contains("/contracts/") {
            walk(&record.value, &mut Vec::new(), localization, &mut found);
        }
    }
    found
}

pub fn parse_blueprint(record: &GameRecord, localization: &Localization) -> Option<Blueprint> {
    let blueprint = truthy(record.value.get("blueprint"))?;

    let mut tiers = Vec::new();
    let mut composition = None;
    for tier in blueprint.get("tiers").and_then(Value::as_array).into_iter().flatten() {
        let Some(costs) = truthy(at(tier, "recipe.costs")) else {
            continue;
        };
        // The inclusion context sits on the root node only (every record has one tier).
        if composition.is_none() {
            composition = costs
                .get("mandatoryCost")
                .and_then(Value::as_object)
                .and_then(|root| parse_context(root).composition)
                .filter(|c| c != "Include");
        }
        let mandatory = parse_cost(costs.get("mandatoryCost"), localization);
        tiers.push(BlueprintTier {
            craft_time_seconds: time_seconds(costs.get("craftTime")),
            // A single Select at the root is the recipe itself; unwrap it so the tier reads
            // as a list of requirements rather than one nested choice.
            costs: match mandatory {
                Some(Cost::Choice {
                    count: None,
                    options,
                    ..
                }) => options,
                Some(cost) => vec![cost],
                None => Vec::new(),
            },
        });
    }

    // Dismantle records share the type but craft nothing; they have no tiers.
    if tiers.is_empty() {
        return None;
    }

    let display_name = localize(localization, blueprint.get("blueprintName"));
    let produces = file_ref_stem(at(blueprint, "processSpecificData.entityClass")).map(str::to_string);
    let name = if is_placeholder_name(display_name) {
        produces.clone().unwrap_or_else(|| record.short_name.clone())
    } else {
        display_name.unwrap_or_default().to_string()
    };
    Some(Blueprint {
        name,
        record_name: record.name.clone(),
        id: record.id.clone(),
        category: ref_short(blueprint.get("category")).map(str::to_string),
        produces,
        composition,
        tiers,
        display_name: None,
        rewarded_by: None,
    })
}

/// `displayTransformation` as a flat chain; `_Sequence` contributes its `transformations`.
fn display_chain(value: Option<&Value>, out: &mut Vec<Map<String, Value>>) {
    let Some(obj) = value.and_then(Value::as_object) else {
        return;
    };
    let ty = obj.get("_Type_").and_then(Value::as_str).unwrap_or_default();
    if ty == "CraftingDisplayTransformation_Sequence" {
        for t in obj.get("transformations").and_then(Value::as_array).into_iter().flatten() {
            display_chain(Some(t), out);
        }
        return;
    }
    let mut step = Map::new();
    step.insert(
        "type".into(),
        Value::String(ty.strip_prefix("CraftingDisplayTransformation_").unwrap_or(ty).to_string()),
    );
    for key in js_key_order(obj) {
        let v = &obj[key];
        if key != "_Type_" && (v.is_number() || v.is_string() || v.is_boolean()) {
            step.insert(key.clone(), v.clone());
        }
    }
    out.push(step);
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

/// A `CraftingGameplayPropertyDef`; `used` is filled in by the caller.
pub fn parse_property(record: &GameRecord, localization: &Localization) -> CraftedProperty {
    let v = &record.value;
    let file = record.record_path.rsplit('/').next().unwrap_or_default();
    let property = file.strip_suffix(".json").unwrap_or(file).to_string();
    let owned = |s: Option<&str>| s.map(str::to_string);
    let mut display = Vec::new();
    display_chain(v.get("displayTransformation"), &mut display);
    let name_overrides = v
        .get("nameOverrides")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|o| o.is_object())
        .map(|o| NameOverride {
            name: owned(localize(localization, o.get("propertyName"))),
            name_key: owned(loc_key(localization, o.get("propertyName"))),
            item_types: strings(at(o, "condition.matchItemTypes")),
        })
        .collect();
    CraftedProperty {
        property,
        record_name: record.name.clone(),
        name: owned(localize(localization, v.get("propertyName"))),
        name_key: owned(loc_key(localization, v.get("propertyName"))),
        unit_key: owned(loc_key(localization, v.get("unitFormat"))),
        unit_format: owned(localize(localization, v.get("unitFormat"))),
        display,
        name_overrides,
        used: 0,
    }
}

struct Pool<'a> {
    record: &'a GameRecord,
    entries: Vec<(String, Option<f64>)>,
}

/// Blueprint pools by record path (a JS `Map`: a repeated path keeps its first position and
/// takes the last value), with each entry's blueprint path and weight.
fn parse_pools(records: &[GameRecord]) -> (Vec<(String, Pool<'_>)>, HashMap<String, usize>) {
    let mut pools: Vec<(String, Pool<'_>)> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for record in records.iter().filter(|r| r.ty == "BlueprintPoolRecord") {
        let entries: Vec<(String, Option<f64>)> = record
            .value
            .get("blueprintRewards")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|e| e.is_object())
            .map(|e| {
                (
                    ref_path(e.get("blueprintRecord")).unwrap_or_default(),
                    num(e.get("weight")),
                )
            })
            .filter(|(p, _)| !p.is_empty())
            .collect();
        let Some(path) = ref_path_str(&record.record_path).filter(|p| !p.is_empty()) else {
            continue;
        };
        let pool = Pool { record, entries };
        match index.get(&path) {
            Some(&i) => pools[i].1 = pool,
            None => {
                index.insert(path.clone(), pools.len());
                pools.push((path, pool));
            }
        }
    }
    (pools, index)
}

fn count_resources(costs: &[Cost], tally: &mut Map<String, Value>) {
    for cost in costs {
        match cost {
            Cost::Resource { resource, .. } => add_count(tally, resource, 1.0),
            Cost::Choice { options, .. } => count_resources(options, tally),
            Cost::Item { .. } => {}
        }
    }
}

impl Domain for Blueprints {
    fn name(&self) -> &'static str {
        "game-blueprints"
    }
    fn schema_version(&self) -> u32 {
        1
    }

    fn description(&self) -> &'static str {
        "Crafting blueprints with their recipe costs, craft times, item names and the missions that award them."
    }

    fn filters(&self) -> &'static [&'static str] {
        &[
            "**/crafting/**",
            "**/contracts/contractgenerator/**",
            "**/contracts/contractscenarios/**",
            // What blueprints produce, for display names.
            "**/entities/scitem/ships/**",
            "**/entities/scitem/weapons/**",
            "**/entities/scitem/characters/human/**",
            "**/entities/scitem/carryables/**",
        ]
    }

    fn needs_localization(&self) -> bool {
        true
    }

    /// Item records are only looked up for the product's display name (`AttachDef`); keep
    /// just that (6.5 GB whole on LIVE). Contract records are walked whole.
    fn prune(&self, record: &mut GameRecord) {
        if record.ty == "EntityClassDefinition"
            && record.record_path.contains("/entities/scitem/")
            && !record.record_path.contains("/contracts/")
        {
            crate::entity::prune_entity(
                &mut record.value,
                &[],
                &[("SAttachableComponentParams", Some(&["AttachDef"]))],
            );
        }
    }

    fn parse(&self, ctx: &ParseContext<'_>) -> Result<Map<String, Value>, DomainError> {
        let records = ctx.records.all();
        let (pools, pool_index) = parse_pools(records);

        // Blueprint path -> the missions that can award it.
        let mut rewards: HashMap<String, Vec<BlueprintReward>> = HashMap::new();
        let found = collect_blueprint_rewards(records, ctx.localization);
        let missions = mission_rewards(&found, |path| {
            pool_index.get(path).map(|&i| pools[i].1.record.short_name.clone())
        });
        for reward in found {
            let Some(&i) = pool_index.get(&reward.pool) else {
                continue;
            };
            let pool = &pools[i].1;
            let pool_weight: f64 = pool.entries.iter().map(|(_, w)| w.unwrap_or(0.0)).sum();
            for (path, weight) in &pool.entries {
                rewards.entry(path.clone()).or_default().push(BlueprintReward {
                    mission: reward.mission.clone(),
                    contract: reward.contract.clone(),
                    generator: reward.generator.clone(),
                    pool: pool.record.short_name.clone(),
                    chance: reward.chance,
                    weight: *weight,
                    pool_weight: (pool_weight != 0.0).then_some(pool_weight),
                });
            }
        }

        let mut blueprints = Vec::new();
        for record in records.iter().filter(|r| r.ty == "CraftingBlueprintRecord") {
            let Some(mut blueprint) = parse_blueprint(record, ctx.localization) else {
                continue;
            };
            let product_path =
                ref_path(at(&record.value, "blueprint.processSpecificData.entityClass")).unwrap_or_default();
            if let Some(name) = ctx
                .records
                .by_record_path(&product_path)
                .and_then(|p| item_display_name(p, ctx.localization))
            {
                if blueprint.produces.as_deref() == Some(blueprint.name.as_str()) {
                    blueprint.name = name.clone();
                }
                blueprint.display_name = Some(name);
            }
            let own_path = ref_path_str(&record.record_path).unwrap_or_default();
            if let Some(awarded) = rewards.get(&own_path) {
                // One row per contract and pool; repeated pool entries are the same reward.
                // A JS Map: first position, last value.
                let mut unique: Vec<(String, BlueprintReward)> = Vec::new();
                for a in awarded {
                    let key = format!("{}|{}", a.contract, a.pool);
                    match unique.iter_mut().find(|(k, _)| *k == key) {
                        Some(slot) => slot.1 = a.clone(),
                        None => unique.push((key, a.clone())),
                    }
                }
                let mut list: Vec<BlueprintReward> = unique.into_iter().map(|(_, a)| a).collect();
                list.sort_by(|a, b| compare_names(&a.mission, &b.mission));
                blueprint.rewarded_by = Some(list);
            }
            blueprints.push(blueprint);
        }
        blueprints.sort_by(|a, b| compare_names(&a.name, &b.name));

        let mut reward_pools: Vec<RewardPool> = pools
            .iter()
            .map(|(_, pool)| RewardPool {
                name: pool.record.short_name.clone(),
                blueprints: pool
                    .entries
                    .iter()
                    .map(|(path, weight)| PoolEntry {
                        blueprint: ctx.records.by_record_path(path).map_or_else(
                            || path.rsplit('/').next().unwrap_or_default().to_string(),
                            |r| r.short_name.clone(),
                        ),
                        weight: *weight,
                    })
                    .collect(),
            })
            .collect();
        reward_pools.sort_by(|a, b| compare_names(&a.name, &b.name));

        // Which resources appear across recipes, and in how many.
        let mut resource_use = Map::new();
        for blueprint in &blueprints {
            for tier in &blueprint.tiers {
                count_resources(&tier.costs, &mut resource_use);
            }
        }

        let mut by_category = Map::new();
        for blueprint in &blueprints {
            if let Some(category) = blueprint.category.as_deref().filter(|c| !c.is_empty()) {
                add_count(&mut by_category, category, 1.0);
            }
        }

        // Crafted properties, with how many modifiers name each.
        let mut with_modifiers = 0;
        let mut modifiers: Vec<&Modifier> = Vec::new();
        for blueprint in &blueprints {
            let before = modifiers.len();
            for tier in &blueprint.tiers {
                each_modifier(&tier.costs, &mut modifiers);
            }
            if modifiers.len() > before {
                with_modifiers += 1;
            }
        }
        let mut used: HashMap<&str, usize> = HashMap::new();
        for m in &modifiers {
            *used.entry(m.property.as_str()).or_default() += 1;
        }
        let mut properties: Vec<CraftedProperty> = records
            .iter()
            .filter(|r| r.ty == "CraftingGameplayPropertyDef")
            .map(|r| {
                let mut p = parse_property(r, ctx.localization);
                p.used = used.get(p.property.as_str()).copied().unwrap_or(0);
                p
            })
            .collect();
        properties.sort_by(|a, b| a.property.cmp(&b.property));

        let summary = Summary {
            blueprints: blueprints.len(),
            distinct_resources: resource_use.len(),
            categories: by_category.len(),
            named: blueprints
                .iter()
                .filter(|b| b.display_name.as_deref().is_some_and(|n| !n.is_empty()))
                .count(),
            rewarded: blueprints.iter().filter(|b| b.rewarded_by.is_some()).count(),
            reward_pools: reward_pools.len(),
            missions: missions.len(),
            with_modifiers,
            modifiers: modifiers.len(),
            modifiers_without_ranges: modifiers.iter().filter(|m| m.ranges.is_empty()).count(),
            properties_used: used.len(),
        };

        let mut body = Map::new();
        field(&mut body, "properties", &properties)?;
        field(&mut body, "blueprints", &blueprints)?;
        field(&mut body, "rewardPools", &reward_pools)?;
        field(&mut body, "missions", &missions)?;
        body.insert("resourceUse".into(), Value::Object(by_count_desc(&resource_use)));
        body.insert("byCategory".into(), Value::Object(by_category));
        field(&mut body, "summary", &summary)?;
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mission_rewards_is_one_row_per_contract_with_each_pool_once() {
        let f = |pool: &str, chance, contract: &str, mission: &str, generator: Option<&str>| FoundReward {
            pool: pool.into(),
            chance,
            contract: contract.into(),
            mission: mission.into(),
            generator: generator.map(str::to_string),
        };
        let found = [
            f("p/b", Some(0.25), "C2", "Zeta", Some("G")),
            f("p/a", Some(1.0), "C1", "Alpha", Some("G")),
            f("p/b", Some(0.5), "C1", "Alpha", Some("G")),
            f("p/a", Some(0.75), "C1", "Alpha", Some("G")),
            f("p/gone", Some(1.0), "C3", "Only an unknown pool", None),
            f("p/a", None, "C1", "Alpha", Some("Other")),
        ];
        let rows = mission_rewards(&found, |path| {
            (path != "p/gone").then(|| path.trim_start_matches("p/").to_uppercase())
        });
        assert_eq!(
            serde_json::to_value(&rows).unwrap(),
            json!([
                {"mission": "Alpha", "contract": "C1", "generator": "G",
                 "rewards": [{"pool": "A", "chance": 0.75}, {"pool": "B", "chance": 0.5}]},
                {"mission": "Alpha", "contract": "C1", "generator": "Other", "rewards": [{"pool": "A"}]},
                {"mission": "Zeta", "contract": "C2", "generator": "G", "rewards": [{"pool": "B", "chance": 0.25}]},
            ])
        );
    }
    use crate::localization::parse_global_ini;
    use crate::records::{RecordSet, normalize_record};
    use serde_json::json;

    fn empty() -> Localization {
        Localization::new()
    }

    fn cost(v: Value) -> Option<Cost> {
        parse_cost(Some(&v), &empty())
    }

    // Cases from sc-gamedata src/domains/blueprints.test.ts.
    #[test]
    fn time_seconds_totals_the_partitioned_struct() {
        let t = |v: Value| time_seconds(Some(&v));
        assert_eq!(t(json!({"days": 0, "hours": 0, "minutes": 1, "seconds": 35})), Some(95.0));
        assert_eq!(t(json!({"days": 1, "hours": 2, "minutes": 0, "seconds": 0})), Some(93600.0));
        assert_eq!(t(json!({"days": 0, "hours": 0, "minutes": 0, "seconds": 0})), None);
        assert_eq!(t(json!(null)), None);
        assert_eq!(t(json!({"seconds": 1.005})), Some(1.0));
        assert_eq!(t(json!({"seconds": 2.125})), Some(2.13));
    }

    #[test]
    fn reads_a_resource_cost_with_its_scu_quantity() {
        assert_eq!(
            cost(json!({"_Type_": "CraftingCost_Resource", "resource": {"_RecordName_": "ResourceType.Taranite"},
                        "quantity": {"standardCargoUnits": 0.06}, "minQuality": 0})),
            Some(Cost::Resource {
                resource: "Taranite".into(),
                scu: Some(0.06),
                min_quality: None,
                quantity_multiplier: None,
                modifiers: Vec::new(),
            })
        );
        assert_eq!(cost(json!({"_Type_": "CraftingCost_Resource"})), None);
    }

    #[test]
    fn reads_an_item_cost_as_a_count() {
        let c = cost(json!({"_Type_": "CraftingCost_Item", "entityClass": "file://./x/janalite.json", "quantity": 2}));
        assert_eq!(
            serde_json::to_value(c).unwrap(),
            json!({"kind": "item", "item": "janalite", "quantity": 2.0})
        );
    }

    #[test]
    fn keeps_the_choice_structure() {
        let c = cost(json!({
            "_Type_": "CraftingCost_Select", "count": 2,
            "nameInfo": {"debugName": "ASPECTS", "displayName": "@LOC_PLACEHOLDER"},
            "options": [
                {"_Type_": "CraftingCost_Resource", "resource": {"_RecordName_": "ResourceType.Aslarite"}, "quantity": {"standardCargoUnits": 0.02}},
                {"_Type_": "CraftingCost_Resource", "resource": {"_RecordName_": "ResourceType.Ouratite"}, "quantity": {"standardCargoUnits": 0.03}}
            ]
        }))
        .unwrap();
        let v = serde_json::to_value(&c).unwrap();
        assert_eq!(v["kind"], "choice");
        assert_eq!(v["count"], json!(2.0));
        assert_eq!(v["label"], "ASPECTS");
        assert_eq!(v["options"].as_array().unwrap().len(), 2);
        let keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
        // A placeholder displayName key gives no labelKey.
        assert_eq!(keys, vec!["kind", "count", "label", "slot", "options"]);
    }

    #[test]
    fn falls_back_to_debug_name_when_the_display_name_is_a_placeholder() {
        let c = cost(json!({
            "_Type_": "CraftingCost_Select", "count": 1,
            "nameInfo": {"debugName": "ARMOURED CARAPACE", "displayName": "<= PLACEHOLDER =>"},
            "options": [{"_Type_": "CraftingCost_Resource", "resource": {"_RecordName_": "ResourceType.Ouratite"}}]
        }));
        assert!(matches!(c, Some(Cost::Choice { label: Some(l), .. }) if l == "ARMOURED CARAPACE"));
    }

    #[test]
    fn drops_empty_choices_and_non_cost_nodes() {
        assert_eq!(cost(json!({"_Type_": "CraftingCost_Select", "count": 1, "options": []})), None);
        assert_eq!(
            cost(json!({"_Type_": "CraftingCostContext_ResultCompositionInclusion"})),
            None
        );
    }

    fn blueprint_record(short_name: &str, tiers: Value) -> GameRecord {
        normalize_record(
            json!({"_RecordName_": format!("CraftingBlueprintRecord.{short_name}"), "_RecordId_": format!("id-{short_name}"),
                   "_RecordValue_": {"_Type_": "CraftingBlueprintRecord", "blueprint": {
                       "blueprintName": "@LOC_PLACEHOLDER",
                       "category": {"_RecordName_": "BlueprintCategoryRecord.VehicleComponentS0"},
                       "processSpecificData": {"entityClass": "file://./x/mining_module_stampede.json"},
                       "tiers": tiers}}}),
            &format!("libs/foundry/records/crafting/blueprints/{short_name}"),
        )
        .unwrap()
    }

    fn tier() -> Value {
        json!({"recipe": {"costs": {"craftTime": {"minutes": 1, "seconds": 35}, "mandatoryCost": {
            "_Type_": "CraftingCost_Select", "count": 1,
            "options": [{"_Type_": "CraftingCost_Resource", "resource": {"_RecordName_": "ResourceType.Aslarite"}, "quantity": {"standardCargoUnits": 0.02}}]
        }}}})
    }

    fn parse(records: Vec<GameRecord>, loc: &Localization) -> Map<String, Value> {
        let set = RecordSet::new(records);
        crate::fixtures::parse_checked(&DOMAIN, &set, loc)
    }

    #[test]
    fn names_a_blueprint_after_what_it_produces_when_the_name_is_a_placeholder() {
        let body = parse(vec![blueprint_record("BP_CRAFT_Stampede", json!([tier()]))], &empty());
        assert_eq!(body["blueprints"][0]["name"], "mining_module_stampede");
        assert_eq!(body["blueprints"][0]["category"], "VehicleComponentS0");
        assert_eq!(body["blueprints"][0]["tiers"][0]["craftTimeSeconds"], json!(95.0));
    }

    #[test]
    fn counts_resource_use_across_recipes_including_inside_choices() {
        let body = parse(
            vec![
                blueprint_record("A", json!([tier()])),
                blueprint_record("B", json!([tier()])),
            ],
            &empty(),
        );
        assert_eq!(body["resourceUse"]["Aslarite"], json!(2.0));
        assert_eq!(body["byCategory"]["VehicleComponentS0"], json!(2.0));
        let keys: Vec<_> = body.keys().cloned().collect();
        assert_eq!(
            keys,
            vec![
                "properties",
                "blueprints",
                "rewardPools",
                "missions",
                "resourceUse",
                "byCategory",
                "summary"
            ]
        );
    }

    #[test]
    fn skips_dismantle_records_which_have_no_tiers() {
        let body = parse(vec![blueprint_record("GlobalGenericDismantle", json!([]))], &empty());
        assert_eq!(body["blueprints"], json!([]));
    }

    // Cases from sc-gamedata src/domains/links.test.ts ("blueprint rewards").
    fn rec(ty: &str, path: &str, value: Value, short_name: Option<&str>) -> GameRecord {
        let name = short_name.unwrap_or_else(|| path.rsplit('/').next().unwrap());
        let mut v = json!({"_Type_": ty});
        if let (Some(o), Some(extra)) = (v.as_object_mut(), value.as_object()) {
            o.extend(extra.clone());
        }
        normalize_record(
            json!({"_RecordName_": format!("{ty}.{name}"), "_RecordId_": format!("id-{name}"), "_RecordValue_": v}),
            &format!("libs/foundry/records/{path}"),
        )
        .unwrap()
    }

    fn file_ref(path: &str) -> Value {
        json!(format!("file://./../../../../libs/foundry/records/{path}.json"))
    }

    fn generator() -> GameRecord {
        rec(
            "ContractGenerator",
            "contracts/contractgenerator/thecollector",
            json!({"generators": [{"debugName": "TheCollector_Small_Items", "contracts": [{
                "_Type_": "Contract", "debugName": "TheCollector_vglFlightsuit",
                "paramOverrides": {"stringParamOverrides": [{"param": "Title", "value": "@title"}]},
                "contractResults": {"contractResults": [
                    {"_Type_": "BlueprintRewards", "chance": 1, "blueprintPool": file_ref("crafting/blueprintrewards/pool_suit")}
                ]}
            }]}]}),
            None,
        )
    }

    #[test]
    fn finds_rewards_with_the_contract_and_generator_above_them() {
        let loc = parse_global_ini("title=Flight Suit Recipe");
        assert_eq!(
            collect_blueprint_rewards(&[generator()], &loc),
            vec![FoundReward {
                pool: "crafting/blueprintrewards/pool_suit".into(),
                chance: Some(1.0),
                contract: "TheCollector_vglFlightsuit".into(),
                mission: "Flight Suit Recipe".into(),
                generator: Some("TheCollector_Small_Items".into()),
            }]
        );
    }

    #[test]
    fn names_a_blueprint_after_its_product_and_lists_the_missions_that_award_it() {
        let loc = parse_global_ini("suit=VGL Flightsuit\ntitle=Flight Suit Recipe");
        let body = parse(
            vec![
                generator(),
                rec(
                    "BlueprintPoolRecord",
                    "crafting/blueprintrewards/pool_suit",
                    json!({"blueprintRewards": [
                        {"weight": 1, "blueprintRecord": file_ref("crafting/blueprints/bp_suit")},
                        {"weight": 3, "blueprintRecord": file_ref("crafting/blueprints/bp_other")}
                    ]}),
                    Some("BP_REWARDS_Suit"),
                ),
                rec(
                    "CraftingBlueprintRecord",
                    "crafting/blueprints/bp_suit",
                    json!({"blueprint": {
                        "blueprintName": "@LOC_PLACEHOLDER",
                        "processSpecificData": {"entityClass": file_ref("entities/scitem/characters/human/armor/vgl_flightsuit")},
                        "tiers": [{"recipe": {"costs": {"craftTime": {"seconds": 90}, "mandatoryCost": {"_Type_": "CraftingCost_Resource"}}}}]
                    }}),
                    None,
                ),
                rec(
                    "EntityClassDefinition",
                    "entities/scitem/characters/human/armor/vgl_flightsuit",
                    json!({"Components": [{"_Type_": "SAttachableComponentParams", "AttachDef": {"Type": "Char_Armor_Undersuit", "Localization": {"Name": "@suit"}}}]}),
                    None,
                ),
            ],
            &loc,
        );
        let b = &body["blueprints"][0];
        assert_eq!(b["name"], "VGL Flightsuit");
        assert_eq!(b["displayName"], "VGL Flightsuit");
        assert_eq!(b["tiers"], json!([{"craftTimeSeconds": 90.0, "costs": []}]));
        assert_eq!(
            b["rewardedBy"],
            json!([{"mission": "Flight Suit Recipe", "contract": "TheCollector_vglFlightsuit", "generator": "TheCollector_Small_Items",
                    "pool": "BP_REWARDS_Suit", "chance": 1.0, "weight": 1.0, "poolWeight": 4.0}])
        );
        assert_eq!(
            body["rewardPools"],
            json!([{"name": "BP_REWARDS_Suit", "blueprints": [{"blueprint": "bp_suit", "weight": 1.0}, {"blueprint": "bp_other", "weight": 3.0}]}])
        );
        let keys: Vec<&str> = b.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            vec!["name", "recordName", "id", "produces", "tiers", "displayName", "rewardedBy"]
        );
        assert_eq!(body["summary"]["named"], 1);
        assert_eq!(body["summary"]["rewarded"], 1);
    }

    // Crafting data, phase 1: modifiers, slot keys, properties.

    const PROPS: &str = "file://./../../../../../../../../libs/foundry/records/crafting/craftedproperties";

    fn modifiers_ctx(mods: Value) -> Value {
        json!({"_Type_": "CraftingCostContext_ResultGameplayPropertyModifiers", "gameplayPropertyModifiers": {
            "_Type_": "CraftingGameplayPropertyModifiers_List", "gameplayPropertyModifiers": mods}})
    }

    fn linear(property: &str, ranges: &[(f64, f64, f64, f64)]) -> Value {
        let ranges: Vec<Value> = ranges
            .iter()
            .map(|(s, e, a, b)| json!({"_Type_": "CraftingGameplayPropertyModifierValueRange_Linear",
                "startQuality": s, "endQuality": e, "modifierAtStart": a, "modifierAtEnd": b}))
            .collect();
        json!({"_Type_": "CraftingGameplayPropertyModifierCommon",
               "gameplayPropertyRecord": format!("{PROPS}/{property}.json"), "valueRanges": ranges})
    }

    fn slot(debug: &str, key: &str, context: Value, leaf: Value) -> Value {
        json!({"_Type_": "CraftingCost_Select", "context": context,
               "nameInfo": {"_Type_": "CraftingNameInfo", "debugName": debug, "displayName": format!("@{key}")},
               "count": 1, "options": [leaf]})
    }

    fn resource_leaf(resource: &str, scu: f64, context: Value) -> Value {
        json!({"_Type_": "CraftingCost_Resource", "context": context,
               "resource": {"_RecordName_": format!("ResourceType.{resource}")},
               "quantity": {"_Type_": "SStandardCargoUnit", "standardCargoUnits": scu}, "minQuality": 1})
    }

    fn root(slots: Value, option: &str) -> Value {
        json!({"_Type_": "CraftingCost_Select",
               "context": [{"_Type_": "CraftingCostContext_ResultCompositionInclusion", "option": option}],
               "nameInfo": {"_Type_": "CraftingNameInfo", "debugName": "ASPECTS", "displayName": "@LOC_PLACEHOLDER"},
               "count": slots.as_array().map_or(0, Vec::len), "options": slots})
    }

    fn crafting_record(short_name: &str, product: &str, minutes: u32, mandatory: Value) -> GameRecord {
        rec(
            "CraftingBlueprintRecord",
            &format!("crafting/blueprints/crafting/{}", short_name.to_lowercase()),
            json!({"blueprint": {"_Type_": "CraftingBlueprint",
                "category": {"_RecordName_": "BlueprintCategoryRecord.VehicleComponentS3"},
                "blueprintName": "@LOC_PLACEHOLDER",
                "processSpecificData": {"_Type_": "CraftingProcess_Creation", "entityClass": format!("file://./x/{product}.json")},
                "tiers": [{"_Type_": "CraftingBlueprintTier", "recipe": {"_Type_": "CraftingRecipe", "processSpecificData": null,
                    "costs": {"_Type_": "CraftingRecipeCosts",
                        "craftTime": {"_Type_": "TimeValue_Partitioned", "days": 0, "hours": 0, "minutes": minutes, "seconds": 0.0},
                        "mandatoryCost": mandatory, "optionalCosts": []},
                    "results": null}, "research": null}]}}),
            Some(short_name),
        )
    }

    /// Trimmed from LIVE 4.10.201.48085 `bp_craft_shld_behr_s03_5ca_scitem.json`.
    fn shield() -> GameRecord {
        let health = linear(
            "gpp_health_maxhealth",
            &[(0.0, 500.0, 0.8, 1.0), (501.0, 1000.0, 1.0, 1.2)],
        );
        let shield = linear(
            "gpp_shield_maxhealth",
            &[(0.0, 500.0, 0.9, 1.0), (501.0, 1000.0, 1.0, 1.1)],
        );
        crafting_record(
            "BP_CRAFT_SHLD_BEHR_S03_5CA_SCItem",
            "shld_behr_s03_5ca_scitem",
            13,
            root(
                json!([
                    slot("SHELL", "crafting_ui_slotname_shell", json!([modifiers_ctx(json!([health]))]),
                         resource_leaf("Iron", 1.2, json!([]))),
                    slot("FIELD ARRAY", "crafting_ui_slotname_fieldarray", json!([modifiers_ctx(json!([shield.clone()]))]),
                         resource_leaf("Corundum", 1.9, json!([]))),
                    slot("FREQUENCY CONTROLLER", "crafting_ui_slotname_frequencycontroller",
                         json!([modifiers_ctx(json!([shield]))]),
                         json!({"_Type_": "CraftingCost_Item", "context": [],
                                "entityClass": "file://./../../../../../../../../libs/foundry/records/entities/scitem/carryables/1h/harvestable_mineral_1h_glacosite.json",
                                "quantity": 170, "minQuality": 1})),
                ]),
                "Include",
            ),
        )
    }

    fn property_record(file: &str, value: Value) -> GameRecord {
        let mut v = json!({"_Type_": "CraftingGameplayPropertyDef"});
        v.as_object_mut().unwrap().extend(value.as_object().unwrap().clone());
        normalize_record(
            json!({"_RecordName_": format!("CraftingGameplayPropertyDef.{}", file.to_uppercase()),
                   "_RecordId_": format!("id-{file}"), "_RecordValue_": v}),
            &format!("libs/foundry/records/crafting/craftedproperties/{file}"),
        )
        .unwrap()
    }

    #[test]
    fn shield_slots_carry_their_modifiers_and_slot_keys() {
        let loc = parse_global_ini("crafting_ui_slotname_shell=Shell\ncrafting_ui_slotname_fieldarray=Field Array");
        let body = parse(vec![shield()], &loc);
        let b = &body["blueprints"][0];
        // Existing fields unchanged.
        assert_eq!(b["tiers"][0]["craftTimeSeconds"], json!(780.0));
        assert!(b.get("composition").is_none(), "Include is not written");
        let aspects = &b["tiers"][0]["costs"][0];
        assert_eq!(aspects["label"], "ASPECTS");
        assert_eq!(aspects["slot"], "ASPECTS");
        assert!(aspects.get("labelKey").is_none());
        assert!(aspects.get("modifiers").is_none());
        let slots = aspects["options"].as_array().unwrap();
        assert_eq!(
            slots[0],
            json!({"kind": "choice", "count": 1.0, "label": "Shell", "slot": "SHELL", "labelKey": "crafting_ui_slotname_shell",
                   "modifiers": [{"property": "gpp_health_maxhealth", "kind": "factor", "ranges": [
                       {"startQuality": 0.0, "endQuality": 500.0, "atStart": 0.8, "atEnd": 1.0},
                       {"startQuality": 501.0, "endQuality": 1000.0, "atStart": 1.0, "atEnd": 1.2}]}],
                   "options": [{"kind": "resource", "resource": "Iron", "scu": 1.2, "minQuality": 1.0}]})
        );
        for (i, name) in [(1, "FIELD ARRAY"), (2, "FREQUENCY CONTROLLER")] {
            assert_eq!(slots[i]["slot"], name);
            assert_eq!(
                slots[i]["modifiers"],
                json!([{"property": "gpp_shield_maxhealth", "kind": "factor", "ranges": [
                    {"startQuality": 0.0, "endQuality": 500.0, "atStart": 0.9, "atEnd": 1.0},
                    {"startQuality": 501.0, "endQuality": 1000.0, "atStart": 1.0, "atEnd": 1.1}]}])
            );
        }
        // The frequency controller's label key does not resolve: label falls back, key stays.
        assert_eq!(slots[2]["label"], "FREQUENCY CONTROLLER");
        assert_eq!(slots[2]["labelKey"], "crafting_ui_slotname_frequencycontroller");
        assert_eq!(
            slots[2]["options"],
            json!([{"kind": "item", "item": "harvestable_mineral_1h_glacosite", "quantity": 170.0, "minQuality": 1.0}])
        );
        let keys: Vec<&str> = slots[0].as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, ["kind", "count", "label", "slot", "labelKey", "modifiers", "options"]);
        let s = &body["summary"];
        assert_eq!(s["withModifiers"], 1);
        assert_eq!(s["modifiers"], 3);
        assert_eq!(s["modifiersWithoutRanges"], 0);
        assert_eq!(s["propertiesUsed"], 2);
    }

    /// Trimmed from LIVE `bp_craft_powr_acom_s01_lumacore_scitem.json`, `VOLTAGE REGULATOR`.
    #[test]
    fn power_plant_pips_are_additive_step_bands() {
        let bands: Vec<Value> = [(0, 249, -2), (250, 499, -1), (500, 699, 0), (700, 899, 1), (900, 1000, 2)]
            .iter()
            .map(|(s, e, a)| json!({"_Type_": "CraftingGameplayPropertyModifierValueRange_LinearIntegerAdditive",
                "startQuality": s, "endQuality": e, "additiveModifierAtStart": a, "additiveModifierAtEnd": a}))
            .collect();
        let pips = json!({"_Type_": "CraftingGameplayPropertyModifierCommon",
            "gameplayPropertyRecord": format!("{PROPS}/gpp_itemresource_powergeneration.json"), "valueRanges": bands});
        let record = crafting_record(
            "BP_CRAFT_POWR_ACOM_S01_LumaCore_SCItem",
            "powr_acom_s01_lumacore_scitem",
            5,
            root(
                json!([slot("VOLTAGE REGULATOR", "crafting_ui_slotname_voltageregulator",
                    json!([modifiers_ctx(json!([pips]))]), resource_leaf("Laranite", 0.14, json!([])))]),
                "Include",
            ),
        );
        let body = parse(vec![record], &empty());
        let m = &body["blueprints"][0]["tiers"][0]["costs"][0]["options"][0]["modifiers"][0];
        assert_eq!(m["property"], "gpp_itemresource_powergeneration");
        assert_eq!(m["kind"], "additive");
        let ranges = m["ranges"].as_array().unwrap();
        let steps: Vec<(f64, f64, f64, f64)> = ranges
            .iter()
            .map(|r| {
                let f = |k: &str| r[k].as_f64().unwrap();
                (f("startQuality"), f("endQuality"), f("atStart"), f("atEnd"))
            })
            .collect();
        assert_eq!(
            steps,
            [
                (0.0, 249.0, -2.0, -2.0),
                (250.0, 499.0, -1.0, -1.0),
                (500.0, 699.0, 0.0, 0.0),
                (700.0, 899.0, 1.0, 1.0),
                (900.0, 1000.0, 2.0, 2.0)
            ]
        );
    }

    /// `valueRanges: [null]` (LIVE `bp_craft_vgl_utility_light_legs_01_04_01`, `CASING`) and a
    /// `null` in `context[]` (32 FPSArmours leaves on LIVE).
    #[test]
    fn a_null_range_is_written_as_empty_ranges_and_a_null_context_is_skipped() {
        let null_range = json!({"_Type_": "CraftingGameplayPropertyModifierCommon",
            "gameplayPropertyRecord": format!("{PROPS}/gpp_armor_damagemitigation.json"), "valueRanges": [null]});
        let c = cost(slot(
            "CASING",
            "crafting_ui_slotname_casing",
            json!([modifiers_ctx(json!([null_range]))]),
            resource_leaf("Laranite", 0.03, json!([null])),
        ))
        .unwrap();
        let v = serde_json::to_value(&c).unwrap();
        assert_eq!(
            v["modifiers"],
            json!([{"property": "gpp_armor_damagemitigation", "ranges": [], "rangesNull": true}])
        );
        assert_eq!(
            v["options"],
            json!([{"kind": "resource", "resource": "Laranite", "scu": 0.03, "minQuality": 1.0}])
        );
        // A null context on the slot itself does not drop the node either.
        let c = cost(slot("CASING", "k", json!([null]), resource_leaf("Iron", 1.0, json!([])))).unwrap();
        assert!(matches!(c, Cost::Choice { ref modifiers, .. } if modifiers.is_empty()));
        let body = parse(
            vec![crafting_record(
                "BP_CRAFT_vgl",
                "vgl",
                1,
                root(json!([slot("CASING", "k", json!([modifiers_ctx(json!([null_range]))]),
                    resource_leaf("Iron", 1.0, json!([])))]), "Include"),
            )],
            &empty(),
        );
        assert_eq!(body["summary"]["modifiers"], 1);
        assert_eq!(body["summary"]["modifiersWithoutRanges"], 1);
    }

    /// LIVE `bp_craft_volt_rifle_energy_01`: the `REGULATOR` item leaf has its own context.
    #[test]
    fn a_modifier_on_a_leaf_is_written_on_the_leaf() {
        let damage = linear("gpp_weapon_damage", &[(0.0, 1000.0, 0.9, 1.1)]);
        let null_damage = json!({"_Type_": "CraftingGameplayPropertyModifierCommon",
            "gameplayPropertyRecord": format!("{PROPS}/gpp_weapon_damage.json"), "valueRanges": [null]});
        let c = cost(slot(
            "REGULATOR",
            "crafting_ui_slotname_regulator",
            json!([modifiers_ctx(json!([damage]))]),
            json!({"_Type_": "CraftingCost_Item", "context": [modifiers_ctx(json!([null_damage]))],
                   "entityClass": "file://./x/volt_part.json", "quantity": 1, "minQuality": 0}),
        ))
        .unwrap();
        let v = serde_json::to_value(&c).unwrap();
        assert_eq!(v["modifiers"][0]["kind"], "factor");
        assert_eq!(
            v["options"][0],
            json!({"kind": "item", "item": "volt_part", "quantity": 1.0,
                   "modifiers": [{"property": "gpp_weapon_damage", "ranges": [], "rangesNull": true}]})
        );
    }

    /// LIVE `BP_CRAFT_slaver_armor_medium_arms_01_01_01` (multiplier) and an `Exclude` root.
    #[test]
    fn writes_composition_exclude_and_the_quantity_multiplier() {
        let qm = json!([{"_Type_": "CraftingCostContext_QuantityMultiplier", "multiplier": 1.15}]);
        let body = parse(
            vec![crafting_record(
                "BP_CRAFT_slaver",
                "slaver",
                1,
                root(json!([slot("ARMOURED CARAPACE", "k", json!([]), resource_leaf("Ouratite", 0.04, qm))]), "Exclude"),
            )],
            &empty(),
        );
        let b = &body["blueprints"][0];
        assert_eq!(b["composition"], "Exclude");
        let keys: Vec<&str> = b.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, ["name", "recordName", "id", "category", "produces", "composition", "tiers"]);
        assert_eq!(
            b["tiers"][0]["costs"][0]["options"][0]["options"][0],
            json!({"kind": "resource", "resource": "Ouratite", "scu": 0.04, "minQuality": 1.0, "quantityMultiplier": 1.15})
        );
        assert_eq!(body["summary"]["withModifiers"], 0);
    }

    #[test]
    fn lists_every_crafted_property_with_its_display_chain_and_use_count() {
        let loc = parse_global_ini(
            "StatName_GPP_Weapon_Damage=Damage\nStatName_GPP_Weapon_Damage_Override_Laser=Laser Power\n\
             StatUnits_Percent=%+.2f %%\nStatName_GPP_Shield_MaxHealth=Max. Shield Strength\nStatUnit_MmPerSec=%.2f Mm/s",
        );
        let records = vec![
            shield(),
            property_record(
                "gpp_weapon_damage",
                json!({"propertyName": "@StatName_GPP_Weapon_Damage", "unitFormat": "@StatUnits_Percent",
                       "displayTransformation": {"_Type_": "CraftingDisplayTransformation_Sequence", "transformations": [
                           {"_Type_": "CraftingDisplayTransformation_ConvertValueToFactorOfBaseValue"},
                           {"_Type_": "CraftingDisplayTransformation_ConvertFactorToPercentChange"}]},
                       "nameOverrides": [{"_Type_": "CraftingPropertyNameOverride",
                           "propertyName": "@StatName_GPP_Weapon_Damage_Override_Laser",
                           "condition": {"_Type_": "CraftingPropertyNameOverrideCondition_ItemType",
                                         "matchItemTypes": ["WeaponMining"], "matchSubTypes": []}}]}),
            ),
            property_record(
                "gpp_shield_maxhealth",
                json!({"propertyName": "@StatName_GPP_Shield_MaxHealth", "displayTransformation": null,
                       "unitFormat": "@LOC_EMPTY", "nameOverrides": []}),
            ),
            property_record(
                "gpp_quantum_speed",
                json!({"propertyName": "@StatName_GPP_Quantum_Speed", "unitFormat": "@StatUnit_MmPerSec",
                       "displayTransformation": {"_Type_": "CraftingDisplayTransformation_Scale", "scale": 0.000001},
                       "nameOverrides": []}),
            ),
        ];
        let body = parse(records, &loc);
        let props = body["properties"].as_array().unwrap();
        let names: Vec<&str> = props.iter().map(|p| p["property"].as_str().unwrap()).collect();
        assert_eq!(names, ["gpp_quantum_speed", "gpp_shield_maxhealth", "gpp_weapon_damage"]);
        assert_eq!(
            props[0],
            json!({"property": "gpp_quantum_speed", "recordName": "CraftingGameplayPropertyDef.GPP_QUANTUM_SPEED",
                   "name": "@StatName_GPP_Quantum_Speed", "nameKey": "StatName_GPP_Quantum_Speed",
                   "unitKey": "StatUnit_MmPerSec", "unitFormat": "%.2f Mm/s",
                   "display": [{"type": "Scale", "scale": 0.000001}], "used": 0})
        );
        assert_eq!(
            props[1],
            json!({"property": "gpp_shield_maxhealth", "recordName": "CraftingGameplayPropertyDef.GPP_SHIELD_MAXHEALTH",
                   "name": "Max. Shield Strength", "nameKey": "StatName_GPP_Shield_MaxHealth", "used": 2})
        );
        assert_eq!(
            props[2]["display"],
            json!([{"type": "ConvertValueToFactorOfBaseValue"}, {"type": "ConvertFactorToPercentChange"}])
        );
        assert_eq!(props[2]["unitFormat"], "%+.2f %%");
        assert_eq!(
            props[2]["nameOverrides"],
            json!([{"name": "Laser Power", "nameKey": "StatName_GPP_Weapon_Damage_Override_Laser", "itemTypes": ["WeaponMining"]}])
        );
        assert_eq!(props[2]["used"], 0);
        // gpp_health_maxhealth is used by the shield but has no record in this fixture.
        assert_eq!(body["summary"]["propertiesUsed"], 2);
    }
}
