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
    description_list::DescriptionList,
    form::{Field, Form},
    group_box::GroupBox,
    h_flex,
    kbd::Kbd,
    label::Label,
    marker::{Marker, MarkerContent},
    message::{Message, MessageContent},
    pagination::Pagination,
    progress::Progress,
    radio::Radio,
    rating::Rating,
    shimmer::ShimmerText,
    skeleton::Skeleton,
    spinner::Spinner,
    status_bar::StatusBar,
    stepper::{Stepper, StepperItem},
    switch::Switch,
    tag::Tag,
    text::TextView,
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

/// Recursively turns the design schema into GPUI elements.
pub fn render_node(node: &Node) -> AnyElement {
    let content = match &node.component_type {
        ComponentType::Container | ComponentType::Div => render_layout_node(node, None),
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
        ComponentType::CatalogComponent => {
            let name = node.props.component_name.as_deref().unwrap_or_default();
            if is_layout_component(name) {
                render_layout_node(node, Some(render_catalog_component(node)))
            } else {
                render_catalog_component(node)
            }
        }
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

fn is_layout_component(name: &str) -> bool {
    matches!(
        name,
        "Div"
            | "DescriptionList"
            | "GroupBox"
            | "Root"
            | "Theme"
            | "Dialog"
            | "Notification"
            | "Popover"
            | "Resizable"
            | "Scrollable"
            | "Sheet"
            | "Sidebar"
            | "Toolbar"
            | "StatusBar"
    )
}

fn render_layout_node(node: &Node, own_component: Option<AnyElement>) -> AnyElement {
    let mut layout = div().id(node.id.clone()).flex();
    if matches!(node.component_type, ComponentType::Div) {
        layout = layout
            .min_w(px(120.))
            .min_h(px(80.))
            .p_2()
            .rounded(px(4.))
            .border_1()
            .border_color(rgb(0xcbd5e1));
    }
    match node
        .props
        .flex_direction
        .as_ref()
        .unwrap_or(&FlexDirection::Column)
    {
        FlexDirection::Row => layout = layout.flex_row(),
        FlexDirection::Column => layout = layout.flex_col(),
    }
    layout = layout.gap(px(node.props.gap.unwrap_or(12.)));
    match node
        .props
        .justify_content
        .as_ref()
        .unwrap_or(&MainAxisAlignment::Start)
    {
        MainAxisAlignment::Start => layout = layout.justify_start(),
        MainAxisAlignment::Center => layout = layout.justify_center(),
        MainAxisAlignment::End => layout = layout.justify_end(),
        MainAxisAlignment::Between => layout = layout.justify_between(),
    }
    match node
        .props
        .align_items
        .as_ref()
        .unwrap_or(&CrossAxisAlignment::Start)
    {
        CrossAxisAlignment::Start => layout = layout.items_start(),
        CrossAxisAlignment::Center => layout = layout.items_center(),
        CrossAxisAlignment::End => layout = layout.items_end(),
        CrossAxisAlignment::Stretch => layout = layout.items_stretch(),
    }
    if let Some(component) = own_component {
        layout = layout.child(component);
    }
    for child in &node.children {
        layout = layout.child(render_node(child));
    }
    layout.into_any_element()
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
        "Div" => div()
            .min_w(px(80.))
            .min_h(px(48.))
            .p_2()
            .rounded(px(4.))
            .border_1()
            .border_color(rgb(0xcbd5e1))
            .bg(rgb(0xf8fafc))
            .child("Div")
            .into_any_element(),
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
        "Input Field" | "Input" => div()
            .v_flex()
            .gap_1()
            .w(px(240.))
            .child(Label::new("Email address"))
            .child(
                div()
                    .w_full()
                    .px_3()
                    .py_2()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(rgb(0xcbd5e1))
                    .bg(rgb(0xffffff))
                    .text_color(rgb(0x64748b))
                    .child("name@example.com"),
            )
            .into_any_element(),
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
        "DescriptionList" => DescriptionList::new()
            .columns(2)
            .item("Name", "Jane Doe", 1)
            .item("Role", "Designer", 1)
            .item("Team", "Product", 2)
            .into_any_element(),
        "GroupBox" => GroupBox::new()
            .title("Account details")
            .child("Jane Doe")
            .child("jane@example.com")
            .into_any_element(),
        "Form" => Form::new()
            .child(Field::new().label("Name").child("Jane Doe"))
            .child(Field::new().label("Email").child("jane@example.com"))
            .into_any_element(),
        "StatusBar" => StatusBar::new()
            .left("Ready")
            .right("2 items")
            .into_any_element(),
        "Stepper" => Stepper::new(id)
            .selected_index(1)
            .item(StepperItem::new().child("Details"))
            .item(StepperItem::new().child("Review"))
            .item(StepperItem::new().child("Complete"))
            .into_any_element(),
        "TextView" => TextView::markdown(
            id,
            "### Markdown preview\n\nRendered with **GPUI Kit TextView**.",
        )
        .into_any_element(),
        "Shimmer" => ShimmerText::new("Loading your content…")
            .id(id)
            .into_any_element(),
        // These component families need app-level state, data models, or
        // overlays. Show a representative native layout rather than the old
        // empty rectangle while keeping their interaction out of the canvas.
        "Calendar" => preview_card(
            "September 2026",
            [
                "Mo  Tu  We  Th  Fr  Sa  Su",
                "14  15  16  17  18  19  20",
                "21  22  23  24  25  26  27",
            ],
        ),
        "Chart" | "Plot" => div()
            .v_flex()
            .gap_2()
            .child(Label::new("Monthly activity"))
            .child(
                h_flex().h(px(76.)).items_end().gap_2().children(
                    [28., 52., 40., 68., 46., 60., 34.]
                        .into_iter()
                        .enumerate()
                        .map(|(index, height)| {
                            div()
                                .id(format!("{id}-bar-{index}"))
                                .w(px(16.))
                                .h(px(height))
                                .rounded(px(3.))
                                .bg(rgb(0x6366f1))
                        }),
                ),
            )
            .into_any_element(),
        "DataTable" | "Table" => preview_card(
            "Recent items",
            [
                "Name              Status",
                "Draft proposal    In review",
                "Design system     Ready",
            ],
        ),
        "List" | "VirtualList" => preview_card(
            "Tasks",
            [
                "✓  Define layout",
                "◉  Build components",
                "○  Review design",
            ],
        ),
        "Tabs" => preview_card(
            "Overview     Activity     Settings",
            ["Project summary and recent updates"],
        ),
        "Tree" => preview_card(
            "Files",
            ["▾ src", "   ▾ components", "      button.rs", "   main.rs"],
        ),
        "Tooltip" | "HoverCard" | "Popover" => div()
            .v_flex()
            .gap_2()
            .child(Button::new(id).label("Hover for details"))
            .child(Label::new("Tooltip / popover content"))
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

fn preview_card<const N: usize>(title: &str, rows: [&str; N]) -> AnyElement {
    let mut card = div()
        .v_flex()
        .gap_2()
        .p_3()
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(0xd1d5db))
        .child(Label::new(title.to_owned()));
    for row in rows {
        card = card.child(div().text_sm().child(row.to_owned()));
    }
    card.into_any_element()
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
