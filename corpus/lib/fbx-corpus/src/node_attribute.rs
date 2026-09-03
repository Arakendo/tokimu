use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{FbxError, FbxProperty, FbxRecord, FbxRecordDocument, FbxResult, FbxSourceScene};

/// Provider-local camera and light `NodeAttribute` source evidence.
///
/// Numeric values, enum ordinals, names, and connections are retained exactly
/// enough for corpus inspection. This type does not define Tokimu camera,
/// projection, light, intensity, shadow, or renderer semantics.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FbxNodeAttributeEvidence {
    pub attributes: Vec<FbxSourceNodeAttribute>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FbxSourceNodeAttribute {
    pub source_id: i64,
    pub name: String,
    pub class: String,
    pub model_ids: Vec<i64>,
    pub properties: Vec<FbxNodeAttributeProperty>,
    pub source_offset: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FbxNodeAttributeProperty {
    pub name: String,
    pub value_type: String,
    pub semantic: String,
    pub flags: String,
    pub values: Vec<FbxNodeAttributeValue>,
    pub source_offset: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub enum FbxNodeAttributeValue {
    Bool(bool),
    Integer(i64),
    Number(f64),
    Text(String),
}

pub fn resolve_node_attributes(
    document: &impl FbxRecordDocument,
    scene: &FbxSourceScene,
) -> FbxResult<FbxNodeAttributeEvidence> {
    let objects = unique_top_level(document, "Objects")?;
    let records = objects
        .children
        .iter()
        .filter_map(|record| record_id(record).map(|id| (id, record)))
        .collect::<BTreeMap<_, _>>();
    let model_ids = scene
        .objects
        .iter()
        .filter(|object| object.kind == "Model")
        .map(|object| object.source_id)
        .collect::<std::collections::BTreeSet<_>>();

    let attributes = scene
        .objects
        .iter()
        .filter(|object| {
            object.kind == "NodeAttribute" && matches!(object.class.as_str(), "Camera" | "Light")
        })
        .map(|object| {
            let record = records.get(&object.source_id).ok_or_else(|| {
                node_attribute_error(
                    object.source_offset,
                    format!(
                        "missing {} node-attribute record for source ID {}",
                        object.class, object.source_id
                    ),
                )
            })?;
            let connected_models = scene
                .connections
                .iter()
                .filter(|connection| {
                    connection.relation == "OO"
                        && connection.child_id == object.source_id
                        && model_ids.contains(&connection.parent_id)
                })
                .map(|connection| connection.parent_id)
                .collect::<Vec<_>>();
            if connected_models.is_empty() {
                return Err(node_attribute_error(
                    object.source_offset,
                    format!(
                        "{} node attribute {} has no model connection",
                        object.class, object.source_id
                    ),
                ));
            }
            Ok(FbxSourceNodeAttribute {
                source_id: object.source_id,
                name: object.name.clone(),
                class: object.class.clone(),
                model_ids: connected_models,
                properties: decode_properties(record)?,
                source_offset: object.source_offset,
            })
        })
        .collect::<FbxResult<Vec<_>>>()?;

    Ok(FbxNodeAttributeEvidence { attributes })
}

pub fn node_attributes_json(evidence: &FbxNodeAttributeEvidence) -> FbxResult<String> {
    Ok(serde_json::to_string_pretty(evidence)?)
}

fn decode_properties(record: &FbxRecord) -> FbxResult<Vec<FbxNodeAttributeProperty>> {
    let Some(properties) = record
        .children
        .iter()
        .find(|child| child.name == "Properties70")
    else {
        return Ok(Vec::new());
    };
    properties
        .children
        .iter()
        .filter(|child| child.name == "P")
        .map(|property| {
            if property.properties.len() < 4 {
                return Err(node_attribute_error(
                    property.source_offset,
                    "node-attribute property has fewer than four metadata fields",
                ));
            }
            let name = string_property(property, 0, "name")?;
            let value_type = string_property(property, 1, "value type")?;
            let semantic = string_property(property, 2, "semantic")?;
            let flags = string_property(property, 3, "flags")?;
            let values = property
                .properties
                .iter()
                .skip(4)
                .map(|value| node_attribute_value(value, property.source_offset))
                .collect::<FbxResult<Vec<_>>>()?;
            Ok(FbxNodeAttributeProperty {
                name,
                value_type,
                semantic,
                flags,
                values,
                source_offset: property.source_offset,
            })
        })
        .collect()
}

fn string_property(record: &FbxRecord, index: usize, label: &str) -> FbxResult<String> {
    match record.properties.get(index) {
        Some(FbxProperty::String(value)) => Ok(value.clone()),
        _ => Err(node_attribute_error(
            record.source_offset,
            format!("node-attribute property {label} is not a string"),
        )),
    }
}

fn node_attribute_value(
    value: &FbxProperty,
    source_offset: usize,
) -> FbxResult<FbxNodeAttributeValue> {
    match value {
        FbxProperty::Bool(value) => Ok(FbxNodeAttributeValue::Bool(*value)),
        FbxProperty::I16(value) => Ok(FbxNodeAttributeValue::Integer(i64::from(*value))),
        FbxProperty::I32(value) => Ok(FbxNodeAttributeValue::Integer(i64::from(*value))),
        FbxProperty::I64(value) => Ok(FbxNodeAttributeValue::Integer(*value)),
        FbxProperty::F32(value) if value.is_finite() => {
            Ok(FbxNodeAttributeValue::Number(f64::from(*value)))
        }
        FbxProperty::F64(value) if value.is_finite() => Ok(FbxNodeAttributeValue::Number(*value)),
        FbxProperty::String(value) => Ok(FbxNodeAttributeValue::Text(value.clone())),
        _ => Err(node_attribute_error(
            source_offset,
            "node-attribute property uses an unsupported or non-finite value",
        )),
    }
}

fn record_id(record: &FbxRecord) -> Option<i64> {
    match record.properties.first() {
        Some(FbxProperty::I64(value)) => Some(*value),
        _ => None,
    }
}

fn unique_top_level<'a>(
    document: &'a impl FbxRecordDocument,
    name: &str,
) -> FbxResult<&'a FbxRecord> {
    let mut matches = document
        .records()
        .iter()
        .filter(|record| record.name == name);
    let first = matches
        .next()
        .ok_or_else(|| node_attribute_error(0, format!("missing top-level `{name}` record")))?;
    if matches.next().is_some() {
        return Err(node_attribute_error(
            first.source_offset,
            format!("duplicate top-level `{name}` record"),
        ));
    }
    Ok(first)
}

fn node_attribute_error(offset: usize, reason: impl Into<String>) -> FbxError {
    FbxError::NodeAttribute {
        offset,
        reason: reason.into(),
    }
}
