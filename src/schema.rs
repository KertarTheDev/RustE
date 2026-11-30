//! A closed, local subset of JSON Schema. Unimplemented keywords are errors at registration.
use crate::{Result, fail};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Schema {
    kind: Kind,
    choices: Option<Vec<Value>>,
}
enum Kind {
    Object {
        fields: BTreeMap<String, Schema>,
        required: BTreeSet<String>,
    },
    Array {
        items: Box<Schema>,
        max: usize,
    },
    String {
        max: usize,
    },
    Integer {
        minimum: Option<i64>,
        maximum: Option<i64>,
    },
    Boolean,
    Number,
    Null,
}

fn max_len(row: &Map<String, Value>, key: &str, bound: usize) -> Result<usize> {
    row.get(key).map_or(Ok(bound), |value| {
        value
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| *n <= bound)
            .ok_or_else(|| format!("Invalid schema {key}").into())
    })
}

impl Schema {
    pub(crate) fn arguments(value: &Value) -> Result<Self> {
        let schema = Self::compile(value, 0)?;
        if !matches!(schema.kind, Kind::Object { .. }) {
            return fail("Tool argument schema must be an object");
        }
        Ok(schema)
    }

    fn compile(value: &Value, depth: usize) -> Result<Self> {
        const ANNOTATIONS: &[&str] = &["type", "description", "title", "enum", "$schema"];
        let row = value.as_object().ok_or("Tool schema must be an object")?;
        if depth > 16 || row.len() > 32 {
            return fail("Tool schema exceeds structural bounds");
        }
        if let Some(draft) = row.get("$schema")
            && draft != "https://json-schema.org/draft/2020-12/schema"
        {
            return fail("Only the 2020-12 tool schema dialect is supported");
        }
        let (kind, keys): (_, &[_]) = match row.get("type").and_then(Value::as_str) {
            Some("object") => {
                if row.get("additionalProperties") != Some(&Value::Bool(false)) {
                    return fail(
                        "Tool object schemas must explicitly set additionalProperties to false",
                    );
                }
                let empty = Map::new();
                let fields = row
                    .get("properties")
                    .map_or(Ok(&empty), |p| p.as_object().ok_or("Invalid properties"))?;
                if fields.len() > 64
                    || fields.keys().any(|key| {
                        key.is_empty() || key.len() > 128 || key.chars().any(char::is_control)
                    })
                {
                    return fail("Invalid object field names or count");
                }
                let fields = fields
                    .iter()
                    .map(|(name, field)| Ok((name.clone(), Self::compile(field, depth + 1)?)))
                    .collect::<Result<BTreeMap<_, _>>>()?;
                let mut required = BTreeSet::new();
                if let Some(value) = row.get("required") {
                    for name in value.as_array().ok_or("Invalid required fields")? {
                        let name = name.as_str().ok_or("Invalid required field name")?;
                        if !fields.contains_key(name) || !required.insert(name.to_owned()) {
                            return fail("Unknown or duplicate required field");
                        }
                    }
                }
                (
                    Kind::Object { fields, required },
                    &["properties", "additionalProperties", "required"],
                )
            }
            Some("array") => (
                Kind::Array {
                    items: Box::new(Self::compile(
                        row.get("items").ok_or("Array schema requires items")?,
                        depth + 1,
                    )?),
                    max: max_len(row, "maxItems", 4096)?,
                },
                &["items", "maxItems"],
            ),
            Some("string") => (
                Kind::String {
                    max: max_len(row, "maxLength", 65536)?,
                },
                &["maxLength"],
            ),
            Some("integer") => {
                let bound = |key| {
                    row.get(key)
                        .map(|v| {
                            v.as_i64()
                                .ok_or("Integer bounds must be signed 64-bit integers")
                        })
                        .transpose()
                };
                let (minimum, maximum) = (bound("minimum")?, bound("maximum")?);
                if minimum.zip(maximum).is_some_and(|(lo, hi)| lo > hi) {
                    return fail("Integer minimum exceeds maximum");
                }
                (Kind::Integer { minimum, maximum }, &["minimum", "maximum"])
            }
            Some("boolean") => (Kind::Boolean, &[]),
            Some("number") => (Kind::Number, &[]),
            Some("null") => (Kind::Null, &[]),
            _ => return fail("Unsupported tool schema type"),
        };
        if let Some(key) = row
            .keys()
            .find(|k| !keys.contains(&k.as_str()) && !ANNOTATIONS.contains(&k.as_str()))
        {
            return fail(format!("Unsupported tool schema keyword {key}"));
        }
        let choices = row
            .get("enum")
            .map(|v| {
                v.as_array()
                    .filter(|values| !values.is_empty() && values.len() <= 64)
                    .cloned()
                    .ok_or("Invalid enum")
            })
            .transpose()?;
        let schema = Self { kind, choices };
        if let Some(values) = &schema.choices {
            for value in values {
                schema.check(value)?;
            }
        }
        Ok(schema)
    }

    pub(crate) fn check(&self, value: &Value) -> Result<()> {
        let valid = match &self.kind {
            Kind::Object { fields, required } => {
                let Some(row) = value.as_object() else {
                    return fail("Tool argument has the wrong type");
                };
                if !required.iter().all(|key| row.contains_key(key)) {
                    return fail("Tool arguments omit a required field");
                }
                for (name, value) in row {
                    fields
                        .get(name)
                        .ok_or("Tool arguments contain an unknown field")?
                        .check(value)?;
                }
                true
            }
            Kind::Array { items, max } => {
                let Some(values) = value.as_array() else {
                    return fail("Tool argument has the wrong type");
                };
                if values.len() > *max {
                    return fail("Tool array exceeds its item bound");
                }
                for value in values {
                    items.check(value)?;
                }
                true
            }
            Kind::String { max } => value
                .as_str()
                .is_some_and(|text| text.chars().count() <= *max),
            Kind::Integer { minimum, maximum } => value.as_i64().is_some_and(|n| {
                minimum.is_none_or(|lo| n >= lo) && maximum.is_none_or(|hi| n <= hi)
            }),
            Kind::Number => value.is_number(),
            Kind::Boolean => value.is_boolean(),
            Kind::Null => value.is_null(),
        };
        if !valid
            || self
                .choices
                .as_ref()
                .is_some_and(|values| !values.contains(value))
        {
            return fail("Tool argument is outside its approved schema");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn nested_local_schema_accepts_values_and_refuses_unknown_fields() -> Result<()> {
        let schema = Schema::arguments(&json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["rows"],
            "properties": {
                "rows": {
                    "type": "array", "maxItems": 1,
                    "items": {"type": "integer", "minimum": 1, "maximum": 2}
                }
            }
        }))?;
        schema.check(&json!({"rows": [2]}))?;
        for invalid in [
            json!({}),
            json!({"rows": [1, 2]}),
            json!({"rows": [0]}),
            json!({"rows": ["2"]}),
            json!({"rows": [1], "extra": null}),
        ] {
            assert!(schema.check(&invalid).is_err(), "{invalid}");
        }
        Ok(())
    }

    #[test]
    fn schema_rejects_remote_references_and_open_objects() {
        assert!(Schema::arguments(&json!({"type": "object"})).is_err());
        assert!(Schema::arguments(&json!({
            "type": "object", "additionalProperties": false, "$ref": "https://example.invalid/schema"
        })).is_err());
    }
}
