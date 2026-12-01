//! The tools' argument shapes in the helpers' small form
//! ([`crate::features::ai::engine::Shape`]): written once in Rust and
//! given to each engine in its own form (ADR-0040 §3.1). The small form
//! has no optional fields, so an argument the model may leave out is a
//! blank string, an empty list or an enum's `any`, which the `Args` type
//! reads as none.

use serde_json::{Value, json};

/// An object with `properties`: each its name, one line, and its shape.
#[must_use]
pub fn object(name: &str, properties: &[(&str, &str, Value)]) -> Value {
    let properties: Vec<Value> = properties
        .iter()
        .map(|(name, description, schema)| {
            json!({ "name": name, "description": description, "schema": schema })
        })
        .collect();
    json!({ "type": "object", "name": name, "properties": properties })
}

/// Free text.
#[must_use]
pub fn text() -> Value {
    Value::String("string".to_owned())
}

/// A whole number within `min..=max`.
#[must_use]
pub fn integer(min: u32, max: u32) -> Value {
    json!({ "type": "integer", "min": min, "max": max })
}

/// One of `values`.
#[must_use]
pub fn one_of(name: &str, values: &[&str]) -> Value {
    json!({ "type": "enum", "name": name, "values": values })
}

/// A list of `items`, `min` to `max` long.
#[must_use]
pub fn list(items: Value, min: u32, max: u32) -> Value {
    let mut map = serde_json::Map::new();
    map.insert("type".to_owned(), json!("array"));
    map.insert("items".to_owned(), items);
    map.insert("min".to_owned(), json!(min));
    map.insert("max".to_owned(), json!(max));
    Value::Object(map)
}

/// Yes or no.
#[must_use]
pub fn yes_no() -> Value {
    Value::String("bool".to_owned())
}

/// No arguments.
#[must_use]
pub fn none(name: &str) -> Value {
    object(name, &[])
}

/// The property names of an object shape, in order (the agreement test
/// reads them against each tool's `Args`).
#[must_use]
pub fn property_names(shape: &Value) -> Vec<String> {
    shape["properties"]
        .as_array()
        .map(|props| {
            props
                .iter()
                .filter_map(|p| p["name"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}
