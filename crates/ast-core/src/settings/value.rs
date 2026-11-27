//! A settings value.

use serde::{Deserialize, Serialize};

/// The value of a setting.
///
/// Settings are typed rather than free-form, so a wrong value is caught
/// when it is set rather than when it is read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    /// A string that must be one of a known set.
    Enum(String),
    /// A colour, as red, green, blue, and alpha.
    Color([u8; 4]),
    List(Vec<Value>),
}

impl Value {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_float(&self) -> Option<f64> {
        match self {
            Value::Float(value) => Some(*value),
            Value::Int(value) => Some(*value as f64),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(value) | Value::Enum(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_color(&self) -> Option<[u8; 4]> {
        match self {
            Value::Color(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[Value]> {
        match self {
            Value::List(values) => Some(values),
            _ => None,
        }
    }

    /// The name of the type, for an error message.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Bool(_) => "boolean",
            Value::Int(_) => "integer",
            Value::Float(_) => "number",
            Value::String(_) => "string",
            Value::Enum(_) => "option",
            Value::Color(_) => "colour",
            Value::List(_) => "list",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessors_return_none_for_the_wrong_type() {
        let value = Value::Bool(true);
        assert_eq!(value.as_bool(), Some(true));
        assert_eq!(value.as_int(), None);
        assert_eq!(value.as_str(), None);
    }

    #[test]
    fn int_converts_to_float() {
        assert_eq!(Value::Int(3).as_float(), Some(3.0));
    }

    #[test]
    fn enum_reads_as_a_string() {
        assert_eq!(Value::Enum("dark".into()).as_str(), Some("dark"));
    }

    #[test]
    fn type_names_are_readable() {
        assert_eq!(Value::Bool(true).type_name(), "boolean");
        assert_eq!(Value::Enum("x".into()).type_name(), "option");
    }
}
