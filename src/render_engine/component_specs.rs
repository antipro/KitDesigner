use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, sync::OnceLock};

const COMPONENT_SPECS_JSON: &str = include_str!("../../assets/component-properties.json");

#[derive(Debug, Deserialize)]
pub struct ComponentCatalog {
    pub version: u32,
    pub api: String,
    pub components: BTreeMap<String, ComponentSpec>,
}

#[derive(Debug, Deserialize)]
pub struct ComponentSpec {
    pub name: String,
    pub category: String,
    #[serde(rename = "crate")]
    pub crate_name: Option<String>,
    pub docs: String,
    pub constructor: String,
    pub available_in_0_7_0: bool,
    pub state_model: String,
    #[serde(default)]
    pub attributes: Vec<PropertyDefinition>,
    #[serde(default)]
    pub shortcuts: Vec<ShortcutDefinition>,
    #[serde(default)]
    pub api_attributes: Vec<PropertyDefinition>,
    #[serde(default)]
    pub callbacks: Vec<CallbackDefinition>,
    #[serde(default)]
    pub limitations: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PropertyDefinition {
    pub key: String,
    pub label: String,
    #[serde(rename = "type")]
    pub value_type: String,
    #[serde(default)]
    pub default: Option<Value>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub storage: String,
    #[serde(default)]
    pub rust: String,
    #[serde(default)]
    pub rust_method: String,
    #[serde(default)]
    pub rust_type: String,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub step: Option<f64>,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub editor: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct ShortcutDefinition {
    pub key: String,
    pub label: String,
    #[serde(rename = "type", default)]
    pub value_type: String,
    #[serde(default)]
    pub value: Option<Value>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub rust_method: String,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Deserialize)]
pub struct CallbackDefinition {
    pub method: String,
    #[serde(default)]
    pub description: String,
}

static CATALOG: OnceLock<ComponentCatalog> = OnceLock::new();

pub fn catalog() -> &'static ComponentCatalog {
    CATALOG.get_or_init(|| {
        serde_json::from_str(COMPONENT_SPECS_JSON)
            .expect("checked-in component property catalog must be valid JSON")
    })
}

pub fn component_spec(name: &str) -> Option<&'static ComponentSpec> {
    catalog().components.get(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_every_current_sidebar_component() {
        let catalog = catalog();
        assert_eq!(catalog.version, 1);
        assert_eq!(catalog.api, "gpui-component 0.7.0");
        assert_eq!(catalog.components.len(), 68);
        for name in [
            "Button",
            "Alert",
            "Textarea",
            "Input",
            "DatePicker",
            "DataTable",
            "Div",
        ] {
            assert!(catalog.components.contains_key(name), "missing {name}");
        }
    }

    #[test]
    fn button_has_auditable_variants_and_style_attributes() {
        let button = component_spec("Button").unwrap();
        let keys: Vec<_> = button
            .attributes
            .iter()
            .map(|attribute| attribute.key.as_str())
            .collect();
        assert!(keys.contains(&"variant"));
        assert!(keys.contains(&"size"));
        assert!(keys.contains(&"text_align"));
        assert!(keys.contains(&"font_size"));
        let variant = button
            .attributes
            .iter()
            .find(|attribute| attribute.key == "variant")
            .unwrap();
        assert!(variant.options.contains(&"primary".to_owned()));
        assert!(variant.options.contains(&"warning".to_owned()));
        assert!(variant.options.contains(&"link".to_owned()));
    }

    #[test]
    fn configured_catalog_components_publish_editable_api_properties() {
        let icon = component_spec("Icon").unwrap();
        assert_eq!(icon.constructor, "gpui_component::Icon");
        assert!(icon.attributes.iter().any(|property| {
            property.key == "icon" && property.options.contains(&"Search".to_owned())
        }));
        assert!(
            icon.attributes
                .iter()
                .any(|property| property.key == "path" && property.value_type == "string")
        );

        let label = component_spec("Label").unwrap();
        for key in ["label", "secondary", "masked", "highlights"] {
            assert!(label.attributes.iter().any(|property| property.key == key));
        }

        let spinner = component_spec("Spinner").unwrap();
        for key in ["size", "color", "icon"] {
            assert!(
                spinner
                    .attributes
                    .iter()
                    .any(|property| property.key == key)
            );
        }
        assert!(
            spinner
                .api_attributes
                .iter()
                .any(|property| property.key == "ease" && property.editor == "readonly")
        );

        let tag = component_spec("Tag").unwrap();
        let variant = tag
            .attributes
            .iter()
            .find(|property| property.key == "variant")
            .unwrap();
        assert!(variant.options.contains(&"warning".to_owned()));
        assert!(
            !tag.api_attributes
                .iter()
                .any(|property| property.key == "with_variant" || property.key == "rounded")
        );
        assert!(
            tag.shortcuts
                .iter()
                .any(|shortcut| shortcut.key == "outline")
        );

        let skeleton = component_spec("Skeleton").unwrap();
        assert!(
            skeleton
                .shortcuts
                .iter()
                .any(|shortcut| shortcut.key == "secondary")
        );

        let kbd = component_spec("Kbd").unwrap();
        assert!(
            kbd.attributes
                .iter()
                .any(|property| property.key == "keystroke" && property.value_type == "string")
        );
        assert!(
            kbd.attributes
                .iter()
                .any(|property| property.key == "appearance" && property.value_type == "boolean")
        );
        assert!(
            kbd.shortcuts
                .iter()
                .any(|shortcut| shortcut.key == "outline")
        );

        let badge = component_spec("Badge").unwrap();
        for key in ["count", "max", "size", "color", "icon"] {
            assert!(badge.attributes.iter().any(|property| property.key == key));
        }
        assert!(badge.shortcuts.iter().any(|shortcut| shortcut.key == "dot"));

        let rating = component_spec("Rating").unwrap();
        for key in ["value", "max", "size", "disabled", "color"] {
            assert!(rating.attributes.iter().any(|property| property.key == key));
        }

        let toggle = component_spec("Toggle").unwrap();
        for key in ["label", "checked", "disabled", "size", "icon", "tooltip"] {
            assert!(toggle.attributes.iter().any(|property| property.key == key));
        }
    }
}
