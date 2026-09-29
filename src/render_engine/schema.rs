use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DEMO_SCHEMA_JSON: &str = r#"
{
  "id": "demo-root",
  "component_type": "container",
  "props": { "padding": 20, "bg_color": 16777215, "border_width": 1, "border_color": 13882323 },
  "children": [
    { "id": "demo-heading", "component_type": "text", "props": { "label": "Your design starts here", "text_color": 2236962 } },
    { "id": "demo-description", "component_type": "text", "props": { "label": "Rendered from a serializable component schema.", "text_color": 6710886 } },
    { "id": "demo-button", "component_type": "button", "props": { "label": "Get started" } }
  ]
}
"#;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentType {
    Container,
    Div,
    Button,
    Text,
    CatalogComponent,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FlexDirection {
    Row,
    #[default]
    Column,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MainAxisAlignment {
    #[default]
    Start,
    Center,
    End,
    Between,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CrossAxisAlignment {
    #[default]
    Start,
    Center,
    End,
    Stretch,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub component_type: ComponentType,
    #[serde(default)]
    pub props: NodeProps,
    #[serde(default)]
    pub children: Vec<Node>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NodeProps {
    pub label: Option<String>,
    #[serde(default)]
    pub component_name: Option<String>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub padding: Option<f32>,
    pub margin: Option<f32>,
    pub flex_direction: Option<FlexDirection>,
    #[serde(default)]
    pub justify_content: Option<MainAxisAlignment>,
    #[serde(default)]
    pub align_items: Option<CrossAxisAlignment>,
    pub gap: Option<f32>,
    /// RGB color in 0xRRGGBB form.
    pub bg_color: Option<u32>,
    /// RGB color in 0xRRGGBB form.
    pub text_color: Option<u32>,
    pub border_width: Option<f32>,
    /// RGB color in 0xRRGGBB form.
    pub border_color: Option<u32>,
    /// Component-specific attributes not modeled by the common editor yet.
    /// Flattening preserves arbitrary schema properties for inspection and
    /// round-tripping without maintaining a separate struct for every widget.
    #[serde(default, flatten)]
    pub component_attributes: BTreeMap<String, serde_json::Value>,
}

impl Node {
    pub fn new(id: impl Into<String>, component_type: ComponentType) -> Self {
        let label = match &component_type {
            ComponentType::Container => None,
            ComponentType::Div => None,
            ComponentType::Button => Some("Button".to_owned()),
            ComponentType::Text => Some("Text".to_owned()),
            ComponentType::CatalogComponent => None,
        };
        Self {
            id: id.into(),
            component_type,
            props: NodeProps {
                label,
                ..Default::default()
            },
            children: Vec::new(),
        }
    }

    pub fn catalog_component(id: impl Into<String>, name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            id: id.into(),
            component_type: ComponentType::CatalogComponent,
            props: NodeProps {
                component_name: Some(name.clone()),
                label: Some(name),
                ..Default::default()
            },
            children: Vec::new(),
        }
    }

    pub fn container(id: impl Into<String>, children: Vec<Node>) -> Self {
        Self {
            id: id.into(),
            component_type: ComponentType::Container,
            props: NodeProps::default(),
            children,
        }
    }

    pub fn button(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            component_type: ComponentType::Button,
            props: NodeProps {
                label: Some(label.into()),
                ..Default::default()
            },
            children: Vec::new(),
        }
    }

    pub fn text(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            component_type: ComponentType::Text,
            props: NodeProps {
                label: Some(label.into()),
                ..Default::default()
            },
            children: Vec::new(),
        }
    }
}

/// Deserialize a design document from JSON before passing it to the renderer.
pub fn parse_schema(json: &str) -> Result<Node, serde_json::Error> {
    serde_json::from_str(json)
}

pub fn demo_schema() -> Node {
    Node::container(
        "demo-root",
        vec![
            Node::text("demo-heading", "Your design starts here"),
            Node::text(
                "demo-description",
                "Rendered from a serializable component schema.",
            ),
            Node::button("demo-button", "Get started"),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_round_trips_through_json() {
        let schema = demo_schema();
        let json = serde_json::to_string(&schema).expect("schema should serialize");
        let parsed = parse_schema(&json).expect("schema should deserialize");
        assert_eq!(parsed.id, "demo-root");
        assert_eq!(parsed.children.len(), 3);
    }

    #[test]
    fn parses_a_json_design_document() {
        let schema = parse_schema(
            r#"{"id":"root","component_type":"container","children":[{"id":"title","component_type":"text","props":{"label":"Hello"}}]}"#,
        )
        .expect("valid document should parse");
        assert_eq!(schema.children[0].props.label.as_deref(), Some("Hello"));
    }

    #[test]
    fn preserves_unmodeled_component_attributes() {
        let schema = parse_schema(
            r#"{"id":"input","component_type":"catalog_component","props":{"component_name":"Input","placeholder":"Search…","disabled":true}}"#,
        )
        .expect("arbitrary component attributes should be retained");
        assert_eq!(schema.props.component_attributes["placeholder"], "Search…");
        assert_eq!(schema.props.component_attributes["disabled"], true);
    }
}
