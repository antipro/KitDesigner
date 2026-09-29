use gpui::{
    AnyElement, InteractiveElement, IntoElement, Keystroke, ParentElement, Styled, div, img, px,
    rgb,
};
use gpui_component::{
    Icon, IconName, StyledExt,
    accordion::Accordion,
    alert::Alert,
    attachment::{Attachment, AttachmentContent, AttachmentDescription, AttachmentTitle},
    avatar::Avatar,
    badge::Badge,
    bubble::Bubble,
    button::{Button, ButtonVariants as _, DropdownButton, Toggle},
    checkbox::Checkbox,
    collapsible::Collapsible,
    kbd::Kbd,
    label::Label,
    marker::{Marker, MarkerContent},
    message::{Message, MessageContent},
    pagination::Pagination,
    progress::Progress,
    radio::Radio,
    rating::Rating,
    skeleton::Skeleton,
    spinner::Spinner,
    switch::Switch,
    tag::Tag,
};
use serde::{Deserialize, Serialize};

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
    Button,
    Text,
    CatalogComponent,
}

impl ComponentType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Container => "Container",
            Self::Button => "Button",
            Self::Text => "Text",
            Self::CatalogComponent => "Component",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FlexDirection {
    Row,
    #[default]
    Column,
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
    /// RGB color in 0xRRGGBB form.
    pub bg_color: Option<u32>,
    /// RGB color in 0xRRGGBB form.
    pub text_color: Option<u32>,
    pub border_width: Option<f32>,
    /// RGB color in 0xRRGGBB form.
    pub border_color: Option<u32>,
}

impl Node {
    pub fn new(id: impl Into<String>, component_type: ComponentType) -> Self {
        let label = match &component_type {
            ComponentType::Container => None,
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

/// Recursively turns the design schema into GPUI elements.
pub fn render_node(node: &Node) -> AnyElement {
    let content = match &node.component_type {
        ComponentType::Container => {
            let mut container = div().id(node.id.clone()).flex().gap_3();
            match node
                .props
                .flex_direction
                .as_ref()
                .unwrap_or(&FlexDirection::Column)
            {
                FlexDirection::Row => container = container.flex_row(),
                FlexDirection::Column => container = container.flex_col(),
            }
            for child in &node.children {
                container = container.child(render_node(child));
            }
            container.into_any_element()
        }
        ComponentType::Button => Button::new(node.id.clone())
            .label(node.props.label.as_deref().unwrap_or("Button"))
            .into_any_element(),
        ComponentType::Text => {
            let label = node
                .props
                .label
                .clone()
                .unwrap_or_else(|| "Text".to_owned());
            div().id(node.id.clone()).child(label).into_any_element()
        }
        ComponentType::CatalogComponent => render_catalog_component(node),
    };

    let mut wrapper = div().child(content);
    if let Some(width) = node.props.width {
        wrapper = wrapper.w(px(width));
    }
    if let Some(height) = node.props.height {
        wrapper = wrapper.h(px(height));
    }
    if let Some(padding) = node.props.padding {
        wrapper = wrapper.p(px(padding));
    }
    if let Some(margin) = node.props.margin {
        wrapper = wrapper.m(px(margin));
    }
    if let Some(color) = node.props.bg_color {
        wrapper = wrapper.bg(rgb(color));
    }
    if let Some(color) = node.props.text_color {
        wrapper = wrapper.text_color(rgb(color));
    }
    if node.props.border_width.is_some_and(|width| width > 0.) {
        wrapper = wrapper.border_1();
    }
    if let Some(color) = node.props.border_color {
        wrapper = wrapper.border_color(rgb(color));
    }
    wrapper.into_any_element()
}

/// Prefer real GPUI Kit controls for catalog previews. Complex controls that
/// require retained state use an explicit text fallback until their editor
/// state is wired into the schema renderer.
fn render_catalog_component(node: &Node) -> AnyElement {
    let name = node
        .props
        .component_name
        .as_deref()
        .or(node.props.label.as_deref())
        .unwrap_or("Component");
    let id = node.id.clone();

    match name {
        "Alert" => Alert::info(id, "Your changes have been saved.").into_any_element(),
        "Accordion" => Accordion::new(id)
            .item(|item| {
                item.title("What is GPUI Kit?")
                    .open(true)
                    .child("A component library for native GPUI applications.")
            })
            .into_any_element(),
        "Attachment" => Attachment::new()
            .content(
                AttachmentContent::new()
                    .title(AttachmentTitle::new("design.sketch"))
                    .description(AttachmentDescription::new("4.2 MB · Sketch file")),
            )
            .into_any_element(),
        "Avatar" => Avatar::new().name("Jane Doe").into_any_element(),
        "Badge" => Badge::new().count(3).into_any_element(),
        "Bubble" => Bubble::new().child("A message bubble").into_any_element(),
        "Button" => Button::new(id).primary().label(name).into_any_element(),
        "DropdownButton" => DropdownButton::new(id)
            .button(Button::new("dropdown-action").label("Options"))
            .into_any_element(),
        "Checkbox" => Checkbox::new(id)
            .checked(true)
            .label("Accept terms")
            .into_any_element(),
        "Icon" => Icon::new(IconName::CircleCheck).into_any_element(),
        "Image" => img("icons/inbox.svg").size(px(64.)).into_any_element(),
        "Kbd" => Kbd::new(Keystroke::parse("cmd-s").expect("valid shortcut")).into_any_element(),
        "Label" => Label::new("Form label").into_any_element(),
        "Marker" => Marker::new()
            .content(MarkerContent::new().text("Today"))
            .into_any_element(),
        "Message" => Message::new()
            .content(MessageContent::new().bubble(Bubble::new().child("Hello there!")))
            .into_any_element(),
        "Pagination" => Pagination::new(id)
            .current_page(2)
            .total_pages(5)
            .into_any_element(),
        "Progress" => Progress::new(id).value(68.).into_any_element(),
        "Radio" => Radio::new(id)
            .checked(true)
            .label("Option A")
            .into_any_element(),
        "Rating" => Rating::new(id).value(4).disabled(true).into_any_element(),
        "Skeleton" => Skeleton::new().w(px(180.)).into_any_element(),
        "Spinner" => Spinner::new().into_any_element(),
        "Switch" => Switch::new(id)
            .checked(true)
            .label("Enabled")
            .into_any_element(),
        "Tag" => Tag::new().child("Design").into_any_element(),
        "Toggle" => Toggle::new(id)
            .label("Bold")
            .checked(true)
            .into_any_element(),
        "Collapsible" => Collapsible::new()
            .open(true)
            .child("Details")
            .content("Expanded component content")
            .into_any_element(),
        _ => div()
            .v_flex()
            .gap_1()
            .child(Label::new(name))
            .child(
                div()
                    .text_xs()
                    .child("Preview needs retained component state"),
            )
            .into_any_element(),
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
}
