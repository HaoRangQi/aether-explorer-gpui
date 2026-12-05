use std::{collections::HashSet, fmt, io::Read};

use aether_plugin_sdk::{PluginError, TableUpdate, failed};
use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};

use super::{MAX_CELL_BYTES, MAX_COLUMNS, limited, table::Table};

const RESOURCE: &str = "preview resource limit:";

pub(super) fn parse<F: FnMut(TableUpdate) -> Result<(), PluginError>>(
    reader: impl Read,
    table: &mut Table<F>,
) -> Result<(), PluginError> {
    let mut decoder = serde_json::Deserializer::from_reader(reader);
    serde::Deserializer::deserialize_any(&mut decoder, Root(table))
        .and_then(|_| decoder.end())
        .map_err(|error| {
            let text = error.to_string();
            if text.starts_with(RESOURCE) {
                limited(text)
            } else {
                failed(text)
            }
        })
}

struct Root<'a, F>(&'a mut Table<F>);

impl<'de, F: FnMut(TableUpdate) -> Result<(), PluginError>> Visitor<'de> for Root<'_, F> {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a JSON array or object")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut values: A) -> Result<(), A::Error> {
        let mut shape = None;
        while let Some(value) = values.next_element_seed(BoundedValue {
            budget: &mut Budget::new(),
            depth: 0,
        })? {
            if shape.is_none() {
                let schema = Shape::for_value(&value);
                columns(self.0, schema.columns())?;
                shape = Some(schema);
            }
            let row = shape
                .as_ref()
                .unwrap()
                .cells(value)
                .map_err(de::Error::custom)?;
            push(self.0, row)?;
        }
        if shape.is_none() {
            columns(self.0, vec!["Value".into()])?;
        }
        Ok(())
    }

    fn visit_map<A: MapAccess<'de>>(self, mut values: A) -> Result<(), A::Error> {
        columns(self.0, vec!["Key".into(), "Value".into()])?;
        let mut keys = HashSet::new();
        while let Some(key) = values.next_key::<String>()? {
            if key.len() > MAX_CELL_BYTES {
                return Err(de::Error::custom(format!(
                    "{RESOURCE} JSON key exceeds 16384 UTF-8 bytes"
                )));
            }
            if !keys.insert(key.clone()) {
                return Err(de::Error::custom("duplicate JSON object key"));
            }
            let value = values.next_value_seed(BoundedValue {
                budget: &mut Budget::new(),
                depth: 0,
            })?;
            push(self.0, vec![key, cell(value)])?;
        }
        Ok(())
    }
}

fn push<F: FnMut(TableUpdate) -> Result<(), PluginError>, E: de::Error>(
    table: &mut Table<F>,
    cells: Vec<String>,
) -> Result<(), E> {
    table.push(cells).map_err(|error| {
        let message = error.message.clone();
        table.error = Some(error);
        E::custom(message)
    })
}

fn columns<F: FnMut(TableUpdate) -> Result<(), PluginError>, E: de::Error>(
    table: &mut Table<F>,
    names: Vec<String>,
) -> Result<(), E> {
    table.columns(names).map_err(|error| {
        let message = error.message.clone();
        table.error = Some(error);
        E::custom(message)
    })
}

enum Shape {
    Object(Vec<String>),
    Array(usize),
    EmptyObject,
    EmptyArray,
    Scalar,
}

impl Shape {
    fn for_value(value: &Value) -> Self {
        match value {
            Value::Object(object) if !object.is_empty() => {
                Self::Object(object.keys().cloned().collect())
            }
            Value::Array(values) if !values.is_empty() => Self::Array(values.len()),
            Value::Object(_) => Self::EmptyObject,
            Value::Array(_) => Self::EmptyArray,
            _ => Self::Scalar,
        }
    }

    fn columns(&self) -> Vec<String> {
        match self {
            Self::Object(keys) => keys.clone(),
            Self::Array(length) => (1..=*length)
                .map(|index| format!("Column {index}"))
                .collect(),
            Self::Scalar | Self::EmptyArray | Self::EmptyObject => vec!["Value".into()],
        }
    }

    fn cells(&self, value: Value) -> Result<Vec<String>, PluginError> {
        match (self, value) {
            (Self::Object(keys), Value::Object(mut object)) => {
                if object.keys().any(|key| !keys.contains(key)) {
                    return Err(failed(
                        "JSON row introduces columns absent from the first row",
                    ));
                }
                Ok(keys
                    .iter()
                    .map(|key| object.remove(key).map(cell).unwrap_or_default())
                    .collect())
            }
            (Self::Array(length), Value::Array(values)) if *length == values.len() => {
                Ok(values.into_iter().map(cell).collect())
            }
            (Self::Scalar, value) if !value.is_array() && !value.is_object() => {
                Ok(vec![cell(value)])
            }
            (Self::EmptyObject, Value::Object(object)) if object.is_empty() => {
                Ok(vec!["{}".into()])
            }
            (Self::EmptyArray, Value::Array(values)) if values.is_empty() => Ok(vec!["[]".into()]),
            _ => Err(failed(
                "JSON array rows must have the same object, array, or scalar shape",
            )),
        }
    }
}

fn cell(value: Value) -> String {
    match value {
        Value::String(value) => value,
        value => value.to_string(),
    }
}

struct Budget {
    nodes: usize,
    bytes: usize,
}

impl Budget {
    fn new() -> Self {
        Self {
            nodes: 4096,
            bytes: 1024 * 1024,
        }
    }

    fn consume<E: de::Error>(&mut self, bytes: usize) -> Result<(), E> {
        if self.nodes == 0 || bytes > self.bytes {
            return Err(E::custom(format!("{RESOURCE} JSON row is too complex")));
        }
        self.nodes -= 1;
        self.bytes -= bytes;
        Ok(())
    }
}

// 逐行解析，限制每行节点/嵌套/字段，而不是构建整份 JSON 文档。
struct BoundedValue<'a> {
    budget: &'a mut Budget,
    depth: usize,
}

impl<'de> DeserializeSeed<'de> for BoundedValue<'_> {
    type Value = Value;

    fn deserialize<D: de::Deserializer<'de>>(self, decoder: D) -> Result<Value, D::Error> {
        if self.depth > 32 {
            return Err(de::Error::custom(format!(
                "{RESOURCE} JSON nesting exceeds 32"
            )));
        }
        self.budget.consume::<D::Error>(1)?;
        decoder.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for BoundedValue<'_> {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a bounded JSON value")
    }
    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }
    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Value, E> {
        Ok(Value::from(value))
    }
    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Value, E> {
        Ok(Value::from(value))
    }
    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Value, E> {
        Ok(Value::from(value))
    }
    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Value, E> {
        if value.len() > MAX_CELL_BYTES {
            return Err(E::custom(format!(
                "{RESOURCE} JSON string exceeds 16384 UTF-8 bytes"
            )));
        }
        self.budget.consume::<E>(value.len())?;
        Ok(Value::String(value.into()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut values: A) -> Result<Value, A::Error> {
        let mut result = Vec::new();
        while let Some(value) = values.next_element_seed(BoundedValue {
            budget: self.budget,
            depth: self.depth + 1,
        })? {
            if result.len() >= if self.depth == 0 { MAX_COLUMNS } else { 1024 } {
                return Err(de::Error::custom(format!(
                    "{RESOURCE} JSON array has too many elements"
                )));
            }
            result.push(value);
        }
        Ok(Value::Array(result))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut values: A) -> Result<Value, A::Error> {
        let mut result = Map::new();
        while let Some(key) = values.next_key::<String>()? {
            if key.len() > 128 || result.len() >= MAX_COLUMNS {
                return Err(de::Error::custom(format!(
                    "{RESOURCE} JSON object exceeds its column/key limit"
                )));
            }
            self.budget.consume::<A::Error>(key.len())?;
            if result.contains_key(&key) {
                return Err(de::Error::custom("duplicate JSON object key"));
            }
            let value = values.next_value_seed(BoundedValue {
                budget: self.budget,
                depth: self.depth + 1,
            })?;
            result.insert(key, value);
        }
        Ok(Value::Object(result))
    }
}
