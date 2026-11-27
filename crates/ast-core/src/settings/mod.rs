//! The settings model.
//!
//! Settings come in layers. Later layers win: the defaults are the schema,
//! the system layer is set by the administrator, and the user layer is what
//! the person at the keyboard chose.

pub mod schema;
pub mod value;

use std::collections::BTreeMap;

pub use schema::{Field, FieldType, Schema, SettingsError, SettingsResult};
pub use value::Value;

/// The layers of settings, from lowest to highest.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettingsLayers {
    /// The schema's own defaults. Filled in from the schema.
    pub defaults: BTreeMap<String, Value>,
    /// Set by the administrator, in `/etc/aster/settings.toml`.
    pub system: BTreeMap<String, Value>,
    /// Set by the user, in `~/.config/aster/settings.toml`.
    pub user: BTreeMap<String, Value>,
}

impl SettingsLayers {
    /// Build the layers from a schema and the two override files.
    pub fn new(
        schema: &Schema,
        system: BTreeMap<String, Value>,
        user: BTreeMap<String, Value>,
    ) -> Self {
        let mut defaults = BTreeMap::new();
        for field in &schema.fields {
            defaults.insert(field.key.clone(), field.default.clone());
        }
        Self {
            defaults,
            system,
            user,
        }
    }

    /// The value that applies: user, else system, else default.
    pub fn effective(&self, schema: &Schema, key: &str) -> Option<Value> {
        if !schema.field(key).is_some() {
            return None;
        }
        self.user
            .get(key)
            .or_else(|| self.system.get(key))
            .or_else(|| self.defaults.get(key))
            .cloned()
    }

    /// Every setting whose value differs from the default.
    ///
    /// This is what the settings screen shows under "changed".
    pub fn overrides(&self, schema: &Schema) -> Vec<(String, Value)> {
        let mut out = Vec::new();
        for field in &schema.fields {
            let effective = self.effective(schema, &field.key);
            let default = self.defaults.get(&field.key).cloned();
            if effective != default {
                if let Some(value) = effective {
                    out.push((field.key.clone(), value));
                }
            }
        }
        out
    }

    /// Check that every value in every layer is valid.
    pub fn validate(&self, schema: &Schema) -> SettingsResult<()> {
        for (key, value) in self.system.iter().chain(self.user.iter()) {
            schema.validate(key, value)?;
        }
        Ok(())
    }

    /// Set a user-level value, after checking it.
    pub fn set(&mut self, schema: &Schema, key: &str, value: Value) -> SettingsResult<()> {
        schema.validate(key, &value)?;
        self.user.insert(key.to_string(), value);
        Ok(())
    }

    /// Reset a setting to its default, removing the user's choice.
    pub fn reset(&mut self, schema: &Schema, key: &str) -> SettingsResult<()> {
        if schema.field(key).is_none() {
            return Err(SettingsError::Unknown(key.to_string()));
        }
        self.user.remove(key);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_used_when_nothing_else_sets_it() {
        let layers = SettingsLayers::new(&test_schema(), BTreeMap::new(), BTreeMap::new());
        assert_eq!(
            layers.effective(&test_schema(), "shell.blur"),
            Some(Value::Bool(true))
        );
    }

    #[test]
    fn user_beats_system_beats_default() {
        let mut system = BTreeMap::new();
        system.insert("shell.blur".to_string(), Value::Bool(false));
        let mut user = BTreeMap::new();
        user.insert("shell.blur".to_string(), Value::Bool(true));

        let layers = SettingsLayers::new(&test_schema(), system.clone(), user.clone());
        // The user wins over the system.
        assert_eq!(
            layers.effective(&test_schema(), "shell.blur"),
            Some(Value::Bool(true))
        );

        // Without the user layer, the system wins over the default.
        let layers = SettingsLayers::new(&test_schema(), system, BTreeMap::new());
        assert_eq!(
            layers.effective(&test_schema(), "shell.blur"),
            Some(Value::Bool(false))
        );
    }

    #[test]
    fn an_unknown_key_has_no_value() {
        let layers = SettingsLayers::new(&test_schema(), BTreeMap::new(), BTreeMap::new());
        assert_eq!(layers.effective(&test_schema(), "nope"), None);
    }

    #[test]
    fn overrides_lists_only_what_changed() {
        let mut user = BTreeMap::new();
        user.insert("shell.blur".to_string(), Value::Bool(false));
        let layers = SettingsLayers::new(&test_schema(), BTreeMap::new(), user);
        let overrides = layers.overrides(&test_schema());
        assert_eq!(overrides.len(), 1);
        assert_eq!(overrides[0].0, "shell.blur");
    }

    fn test_schema() -> Schema {
        Schema {
            fields: vec![
                Field {
                    key: "appearance.theme".to_string(),
                    ty: FieldType::Enum,
                    default: Value::Enum("auto".to_string()),
                    options: vec!["auto".to_string(), "light".to_string(), "dark".to_string()],
                },
                Field {
                    key: "shell.blur".to_string(),
                    ty: FieldType::Bool,
                    default: Value::Bool(true),
                    options: Vec::new(),
                },
            ],
        }
    }

    #[test]
    fn setting_a_bad_value_is_refused() {
        let mut layers = SettingsLayers::new(&test_schema(), BTreeMap::new(), BTreeMap::new());
        let result = layers.set(&test_schema(), "shell.blur", Value::String("yes".into()));
        assert!(result.is_err());
        // Nothing was stored.
        assert_eq!(
            layers.effective(&test_schema(), "shell.blur"),
            Some(Value::Bool(true))
        );
    }

    #[test]
    fn setting_a_good_value_is_stored() {
        let mut layers = SettingsLayers::new(&test_schema(), BTreeMap::new(), BTreeMap::new());
        layers
            .set(&test_schema(), "shell.blur", Value::Bool(false))
            .unwrap();
        assert_eq!(
            layers.effective(&test_schema(), "shell.blur"),
            Some(Value::Bool(false))
        );
    }

    #[test]
    fn resetting_removes_the_user_value() {
        let mut layers = SettingsLayers::new(&test_schema(), BTreeMap::new(), BTreeMap::new());
        layers
            .set(&test_schema(), "shell.blur", Value::Bool(false))
            .unwrap();
        layers.reset(&test_schema(), "shell.blur").unwrap();
        assert_eq!(
            layers.effective(&test_schema(), "shell.blur"),
            Some(Value::Bool(true))
        );
    }

    #[test]
    fn validate_catches_a_bad_stored_value() {
        let mut user = BTreeMap::new();
        user.insert("shell.blur".to_string(), Value::Int(3));
        let layers = SettingsLayers::new(&test_schema(), BTreeMap::new(), user);
        assert!(layers.validate(&test_schema()).is_err());
    }
}
