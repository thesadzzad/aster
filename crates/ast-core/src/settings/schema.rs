//! The settings schema: every setting, its type, and its default.
//!
//! The schema is the contract. Every setting the interface can change is
//! listed here, and nothing is hidden. It is built once at startup rather
//! than being a compile-time constant, because the defaults hold strings
//! and a `const` cannot own a `String`.

use crate::settings::value::Value;
use serde::{Deserialize, Serialize};

/// The type of a setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FieldType {
    Bool,
    Int,
    Float,
    Str,
    /// A string that must be one of `options`.
    Enum,
    Color,
    List,
}

impl FieldType {
    /// Whether a value of this type is acceptable.
    pub fn accepts(&self, value: &Value) -> bool {
        matches!(
            (self, value),
            (FieldType::Bool, Value::Bool(_))
                | (FieldType::Int, Value::Int(_))
                | (FieldType::Float, Value::Float(_))
                | (FieldType::Float, Value::Int(_))
                | (FieldType::Str, Value::String(_))
                | (FieldType::Enum, Value::Enum(_))
                | (FieldType::Enum, Value::String(_))
                | (FieldType::Color, Value::Color(_))
                | (FieldType::List, Value::List(_))
        )
    }

    /// The name used in an error message.
    pub fn name(&self) -> &'static str {
        match self {
            FieldType::Bool => "boolean",
            FieldType::Int => "integer",
            FieldType::Float => "number",
            FieldType::Str => "string",
            FieldType::Enum => "option",
            FieldType::Color => "colour",
            FieldType::List => "list",
        }
    }
}

impl std::fmt::Display for FieldType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// One setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Field {
    /// The key, such as `appearance.theme`.
    pub key: String,
    pub ty: FieldType,
    /// The value used when nothing else sets it.
    pub default: Value,
    /// The allowed values, for `FieldType::Enum`.
    pub options: Vec<String>,
}

impl Field {
    fn new(key: &str, ty: FieldType, default: Value) -> Self {
        Self {
            key: key.to_string(),
            ty,
            default,
            options: Vec::new(),
        }
    }

    fn with_options(key: &str, default: &str, options: &[&str]) -> Self {
        Self {
            key: key.to_string(),
            ty: FieldType::Enum,
            default: Value::Enum(default.to_string()),
            options: options.iter().map(|o| o.to_string()).collect(),
        }
    }
}

/// The whole schema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Schema {
    pub fields: Vec<Field>,
}

impl Schema {
    /// Find a setting by key.
    pub fn field(&self, key: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.key == key)
    }

    /// Check that a value is valid for a setting.
    pub fn validate(&self, key: &str, value: &Value) -> Result<(), SettingsError> {
        let Some(field) = self.field(key) else {
            return Err(SettingsError::Unknown(key.to_string()));
        };

        if !field.ty.accepts(value) {
            return Err(SettingsError::WrongType {
                key: key.to_string(),
                expected: field.ty,
            });
        }

        if field.ty == FieldType::Enum {
            let text = value.as_str().unwrap_or_default();
            if !field.options.iter().any(|option| option == text) {
                return Err(SettingsError::NotAllowed(text.to_string(), key.to_string()));
            }
        }

        Ok(())
    }
}

/// Why a setting was refused.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum SettingsError {
    #[error("unknown setting: {0}")]
    Unknown(String),
    #[error("wrong type for {key}: expected {expected}")]
    WrongType { key: String, expected: FieldType },
    #[error("{0} is not a valid value for {1}")]
    NotAllowed(String, String),
}

/// The error type used when reading or writing the settings file.
pub type SettingsResult<T> = Result<T, SettingsError>;

/// Every setting Aster has.
///
/// This is the single source of truth. The settings screen is built from it,
/// the daemon validates against it, and there is no other way to change a
/// setting — so nothing is hidden.
pub fn aster_schema() -> Schema {
    Schema {
        fields: vec![
            // --- General ---
            Field::new(
                "general.clock_format_24h",
                FieldType::Bool,
                Value::Bool(false),
            ),
            Field::new(
                "general.locale",
                FieldType::Str,
                Value::String("system".to_string()),
            ),
            // --- Appearance ---
            Field::with_options("appearance.theme", "auto", &["auto", "light", "dark"]),
            Field::with_options(
                "appearance.accent",
                "wallpaper",
                &["wallpaper", "default", "manual"],
            ),
            Field::new(
                "appearance.reduce_motion",
                FieldType::Bool,
                Value::Bool(false),
            ),
            Field::new(
                "appearance.reduce_transparency",
                FieldType::Bool,
                Value::Bool(false),
            ),
            Field::new(
                "appearance.high_contrast",
                FieldType::Bool,
                Value::Bool(false),
            ),
            Field::new("appearance.text_scale", FieldType::Float, Value::Float(1.0)),
            // --- Shell ---
            Field::with_options(
                "shell.island_position",
                "top-center",
                &["top-center", "top-left", "top-right"],
            ),
            Field::with_options(
                "shell.dock_position",
                "bottom",
                &["bottom", "left", "right", "hidden"],
            ),
            Field::new(
                "shell.dock_magnification",
                FieldType::Bool,
                Value::Bool(true),
            ),
            Field::new("shell.menu_bar", FieldType::Bool, Value::Bool(true)),
            Field::new("shell.blur", FieldType::Bool, Value::Bool(true)),
            Field::new("shell.animations", FieldType::Bool, Value::Bool(true)),
            // --- Window manager ---
            Field::new("wm.tiling", FieldType::Bool, Value::Bool(true)),
            Field::new("wm.master_ratio", FieldType::Float, Value::Float(0.6)),
            Field::with_options("wm.keyboard", "vim", &["vim", "windows"]),
            // --- Power ---
            Field::new("power.dim_screen", FieldType::Int, Value::Int(300)),
            Field::new("power.suspend", FieldType::Int, Value::Int(900)),
            Field::new("power.battery_notify", FieldType::Bool, Value::Bool(true)),
            // --- Privacy ---
            Field::new(
                "privacy.clipboard_history",
                FieldType::Bool,
                Value::Bool(false),
            ),
            Field::new(
                "privacy.screen_recording_indicator",
                FieldType::Bool,
                Value::Bool(true),
            ),
            // --- Login screen ---
            Field::new(
                "login.wallpaper",
                FieldType::Str,
                Value::String(String::new()),
            ),
            Field::new("login.blur", FieldType::Float, Value::Float(24.0)),
            Field::new("login.auto_login", FieldType::Bool, Value::Bool(false)),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schema() -> Schema {
        Schema {
            fields: vec![
                Field::with_options("appearance.theme", "auto", &["auto", "light", "dark"]),
                Field::new("shell.blur", FieldType::Bool, Value::Bool(true)),
                Field::new("wm.master_ratio", FieldType::Float, Value::Float(0.6)),
            ],
        }
    }

    #[test]
    fn finds_a_field_by_key() {
        assert!(schema().field("shell.blur").is_some());
        assert!(schema().field("nope").is_none());
    }

    #[test]
    fn rejects_an_unknown_key() {
        let result = schema().validate("nope", &Value::Bool(true));
        assert!(matches!(result, Err(SettingsError::Unknown(_))));
    }

    #[test]
    fn rejects_the_wrong_type() {
        let result = schema().validate("shell.blur", &Value::String("yes".to_string()));
        assert!(matches!(result, Err(SettingsError::WrongType { .. })));
    }

    #[test]
    fn rejects_a_value_outside_the_options() {
        let result = schema().validate("appearance.theme", &Value::Enum("purple".to_string()));
        assert!(matches!(result, Err(SettingsError::NotAllowed(_, _))));
    }

    #[test]
    fn accepts_a_valid_value() {
        assert!(schema()
            .validate("appearance.theme", &Value::Enum("dark".to_string()))
            .is_ok());
    }

    #[test]
    fn an_integer_is_accepted_where_a_float_is_wanted() {
        assert!(schema().validate("wm.master_ratio", &Value::Int(1)).is_ok());
    }

    #[test]
    fn the_real_schema_has_no_duplicate_keys() {
        let schema = aster_schema();
        let mut keys: Vec<&str> = schema.fields.iter().map(|f| f.key.as_str()).collect();
        let count = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), count, "two settings share a key");
    }

    #[test]
    fn the_real_schema_validates_its_own_defaults() {
        let schema = aster_schema();
        for field in &schema.fields {
            schema
                .validate(&field.key, &field.default)
                .unwrap_or_else(|error| panic!("{} has a bad default: {error}", field.key));
        }
    }

    #[test]
    fn the_real_schema_uses_dotted_key_groups() {
        let schema = aster_schema();
        for field in &schema.fields {
            assert!(
                field.key.contains('.'),
                "{} should be in a group, like appearance.theme",
                field.key
            );
        }
    }
}
