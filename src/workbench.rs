use gpui::{InteractiveElement, prelude::FluentBuilder, *};
use gpui_component::{
    Collapsible, Icon, IconName, Side, Sizable,
    button::Button,
    h_flex,
    input::{Input, InputState},
    label::Label,
    scroll::ScrollableElement,
    separator::Separator,
    sidebar::{Sidebar, SidebarGroup, SidebarHeader, SidebarItem},
    toolbar::{Toolbar, ToolbarGroup},
    v_flex,
};
use std::collections::HashMap;

pub struct Workbench {
    design: crate::render_engine::Node,
    next_node_id: u64,
    selected_node_id: String,
    document_name: String,
    resize_session: Option<ResizeSession>,
    component_filter: Entity<InputState>,
    _filter_subscription: Subscription,
    property_inputs: HashMap<String, Entity<InputState>>,
    property_input_subscriptions: HashMap<String, Subscription>,
}

#[derive(Clone)]
struct ResizeSession {
    node_id: String,
    start_position: Point<Pixels>,
    start_width: f32,
    start_height: f32,
    axis: crate::render_engine::ResizeAxis,
    width: f32,
    height: f32,
    offset_x: f32,
    offset_y: f32,
}

impl Workbench {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let design = crate::render_engine::Node::container("root", Vec::new());
        let next_node_id = 1;
        let selected_node_id = design.id.clone();
        let component_filter =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter components…"));
        let observed_filter = component_filter.clone();
        let filter_subscription = cx.observe(&observed_filter, |_, _, cx| cx.notify());
        Self {
            design,
            next_node_id,
            selected_node_id,
            document_name: "Untitled".to_owned(),
            resize_session: None,
            component_filter,
            _filter_subscription: filter_subscription,
            property_inputs: HashMap::new(),
            property_input_subscriptions: HashMap::new(),
        }
    }

    fn next_id(&mut self) -> String {
        let id = format!("node-{}", self.next_node_id);
        self.next_node_id += 1;
        id
    }

    fn add_catalog_component_to(&mut self, name: String, target_id: &str) {
        let id = self.next_id();
        let node = match name.as_str() {
            "Div" => crate::render_engine::Node::new(id, crate::render_engine::ComponentType::Div),
            "Button" | "DropdownButton" => crate::render_engine::Node::button(id, name.clone()),
            "Text" | "Label" | "TextView" => crate::render_engine::Node::text(id, name.clone()),
            _ => crate::render_engine::Node::catalog_component(id, name),
        };
        let parent_id = find_node(&self.design, target_id)
            .filter(|target| can_contain_children(target))
            .map(|target| target.id.clone())
            .or_else(|| find_parent_id(&self.design, target_id))
            .unwrap_or_else(|| self.design.id.clone());
        if parent_id == target_id || target_id == self.design.id {
            if let Some(parent) = find_node_mut(&mut self.design, &parent_id) {
                parent.children.push(node);
                self.selected_node_id = parent.children.last().unwrap().id.clone();
            }
        } else if let Some(parent) = find_node_mut(&mut self.design, &parent_id) {
            let index = parent
                .children
                .iter()
                .position(|child| child.id == target_id)
                .unwrap_or(parent.children.len());
            parent.children.insert(index, node);
            self.selected_node_id = parent.children[index].id.clone();
        }
    }

    fn move_node_to(&mut self, source_id: &str, target_id: &str) {
        if source_id == self.design.id
            || source_id == target_id
            || is_descendant(&self.design, source_id, target_id)
        {
            return;
        }
        let Some(mut moving) = extract_node(&mut self.design, source_id) else {
            return;
        };
        let destination_id = find_node(&self.design, target_id)
            .filter(|target| can_contain_children(target))
            .map(|target| target.id.clone())
            .or_else(|| find_parent_id(&self.design, target_id))
            .unwrap_or_else(|| self.design.id.clone());
        if destination_id == target_id || target_id == self.design.id {
            if let Some(destination) = find_node_mut(&mut self.design, &destination_id) {
                destination.children.push(moving);
            }
        } else if let Some(destination) = find_node_mut(&mut self.design, &destination_id) {
            let index = destination
                .children
                .iter()
                .position(|child| child.id == target_id)
                .unwrap_or(destination.children.len());
            destination.children.insert(index, moving);
        } else {
            moving.id = source_id.to_owned();
            self.design.children.push(moving);
        }
        self.selected_node_id = source_id.to_owned();
    }

    fn adjust_selected(&mut self, change: PropertyChange) {
        let selected_id = self.selected_node_id.clone();
        if let Some(node) = find_node_mut(&mut self.design, &selected_id) {
            change.apply(&mut node.props);
        }
    }

    fn set_component_property(
        &mut self,
        node_id: &str,
        key: &str,
        storage: &str,
        value: serde_json::Value,
    ) {
        let Some(node) = find_node_mut(&mut self.design, node_id) else {
            return;
        };
        let number = || value.as_f64().map(|number| number as f32);
        let color = || {
            value
                .as_u64()
                .and_then(|value| u32::try_from(value).ok())
                .or_else(|| {
                    value.as_str().and_then(|value| {
                        u32::from_str_radix(value.trim_start_matches('#'), 16).ok()
                    })
                })
        };
        match storage {
            "node.width" => node.props.width = number(),
            "node.height" => node.props.height = number(),
            "node.padding" => node.props.padding = number(),
            "node.margin" => node.props.margin = number(),
            "node.bg_color" => node.props.bg_color = color(),
            "node.text_color" => node.props.text_color = color(),
            "node.border_width" => node.props.border_width = number(),
            "node.border_color" => node.props.border_color = color(),
            "node.label" => node.props.label = value.as_str().map(str::to_owned),
            _ if key == "label"
                && matches!(
                    node.component_type,
                    crate::render_engine::ComponentType::Button
                ) =>
            {
                node.props.label = value.as_str().map(str::to_owned);
            }
            _ => {
                node.props
                    .component_attributes
                    .insert(key.to_owned(), value);
            }
        }
    }

    fn prepare_property_inputs(
        &mut self,
        node: &crate::render_engine::Node,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(name) = component_spec_name(node) else {
            return;
        };
        let Some(spec) = crate::render_engine::component_specs::component_spec(name) else {
            return;
        };
        for definition in spec.attributes.iter().chain(spec.api_attributes.iter()) {
            if !matches!(definition.value_type.as_str(), "string" | "color")
                || definition.editor == "readonly"
                || (definition.storage.starts_with("node.")
                    && !matches!(
                        definition.key.as_str(),
                        "text_color" | "bg_color" | "border_color"
                    ))
            {
                continue;
            }
            let property_input_key = format!("{}::{}", node.id, definition.key);
            if self.property_inputs.contains_key(&property_input_key) {
                continue;
            }
            let current = component_property_value(node, definition);
            let value = match current {
                serde_json::Value::String(value) => value,
                serde_json::Value::Number(value) => format!("#{:06X}", value.as_u64().unwrap_or(0)),
                _ => definition
                    .default
                    .as_ref()
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            };
            let input = cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(value)
                    .placeholder(definition.label.clone())
            });
            let observed_input = input.clone();
            let observed_node_id = node.id.clone();
            let observed_key = definition.key.clone();
            let storage = definition.storage.clone();
            let subscription = cx.observe(&observed_input, move |this, state, cx| {
                let value = state.read(cx).value().to_string();
                this.set_component_property(
                    &observed_node_id,
                    &observed_key,
                    &storage,
                    serde_json::Value::String(value),
                );
                cx.notify();
            });
            self.property_inputs
                .insert(property_input_key.clone(), input);
            self.property_input_subscriptions
                .insert(property_input_key, subscription);
        }
    }

    fn delete_node(&mut self, id: &str) {
        if id == self.design.id {
            return;
        }
        let parent_id = find_parent_id(&self.design, id).unwrap_or_else(|| self.design.id.clone());
        if remove_child(&mut self.design, id) {
            self.selected_node_id = parent_id;
        }
    }

    fn save_rust_design(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Rust source", &["rs"])
            .set_file_name("design.rs")
            .save_file()
        else {
            return;
        };
        let result = crate::render_engine::rust_source::generate_rust_source(&self.design)
            .map_err(|error| error.to_string())
            .and_then(|source| std::fs::write(&path, source).map_err(|error| error.to_string()));
        if let Err(error) = result {
            eprintln!("Could not save {}: {error}", path.display());
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Could not export Rust layout")
                .set_description(error)
                .show();
        } else {
            self.document_name = file_title(&path);
        }
    }

    fn open_rust_design(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Rust source", &["rs"])
            .pick_file()
        else {
            return;
        };
        let result = std::fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|source| crate::render_engine::rust_source::parse_rust_source(&source));
        match result {
            Ok(design) => {
                self.selected_node_id = design.id.clone();
                self.next_node_id = next_available_node_id(&design);
                self.design = design;
                self.resize_session = None;
                self.property_inputs.clear();
                self.property_input_subscriptions.clear();
                self.document_name = file_title(&path);
            }
            Err(error) => eprintln!("Could not open {}: {error}", path.display()),
        }
    }

    fn update_resize(&mut self, position: Point<Pixels>) {
        let Some(session) = self.resize_session.clone() else {
            return;
        };
        let dx = (position.x - session.start_position.x).as_f32();
        let dy = (position.y - session.start_position.y).as_f32();
        let width = if matches!(
            session.axis,
            crate::render_engine::ResizeAxis::Horizontal | crate::render_engine::ResizeAxis::Both
        ) {
            (session.start_width + dx).max(24.)
        } else {
            session.start_width
        };
        let height = if matches!(
            session.axis,
            crate::render_engine::ResizeAxis::Vertical | crate::render_engine::ResizeAxis::Both
        ) {
            (session.start_height + dy).max(24.)
        } else {
            session.start_height
        };
        if let Some(active) = self.resize_session.as_mut() {
            active.width = width;
            active.height = height;
            active.offset_x = dx;
            active.offset_y = dy;
        }
        if let Some(node) = find_node_mut(&mut self.design, &session.node_id) {
            if matches!(
                session.axis,
                crate::render_engine::ResizeAxis::Horizontal
                    | crate::render_engine::ResizeAxis::Both
            ) {
                node.props.width = Some(width);
            }
            if matches!(
                session.axis,
                crate::render_engine::ResizeAxis::Vertical | crate::render_engine::ResizeAxis::Both
            ) {
                node.props.height = Some(height);
            }
        }
    }
}

fn file_title(path: &std::path::Path) -> String {
    path.file_stem()
        .and_then(std::ffi::OsStr::to_str)
        .filter(|name| !name.is_empty())
        .unwrap_or("Untitled")
        .to_owned()
}

fn default_component_size(node: &crate::render_engine::Node) -> (f32, f32) {
    use crate::render_engine::ComponentType;
    match &node.component_type {
        ComponentType::Container => (480., 160.),
        ComponentType::Div => (120., 80.),
        ComponentType::Button => (120., 36.),
        ComponentType::Text => {
            let width = node
                .props
                .label
                .as_deref()
                .unwrap_or("Text")
                .chars()
                .count() as f32
                * 8.;
            (width.max(48.) + 16., 28.)
        }
        ComponentType::CatalogComponent => match node.props.component_name.as_deref() {
            Some("Input" | "Textarea" | "Select" | "Combobox") => (240., 64.),
            Some("Avatar" | "Icon" | "Spinner") => (48., 48.),
            Some("Badge" | "Tag" | "Kbd") => (96., 36.),
            Some("GroupBox" | "Form" | "DescriptionList" | "Scrollable" | "Resizable") => {
                (240., 120.)
            }
            _ => (200., 80.),
        },
    }
}

fn next_available_node_id(node: &crate::render_engine::Node) -> u64 {
    fn max_id(node: &crate::render_engine::Node) -> u64 {
        let current = node
            .id
            .strip_prefix("node-")
            .and_then(|id| id.parse::<u64>().ok())
            .unwrap_or(0);
        node.children
            .iter()
            .map(max_id)
            .max()
            .unwrap_or(0)
            .max(current)
    }
    max_id(node) + 1
}

#[derive(Clone, Copy)]
enum PropertyChange {
    ToggleDirection,
    Gap(f32),
    Width(f32),
    Height(f32),
    Padding(f32),
    Margin(f32),
    ToggleJustify,
    ToggleAlign,
}

impl PropertyChange {
    fn apply(self, props: &mut crate::render_engine::NodeProps) {
        use crate::render_engine::FlexDirection;
        match self {
            Self::ToggleDirection => {
                props.flex_direction = Some(match props.flex_direction {
                    Some(FlexDirection::Row) => FlexDirection::Column,
                    _ => FlexDirection::Row,
                });
            }
            Self::Gap(delta) => props.gap = Some((props.gap.unwrap_or(12.) + delta).max(0.)),
            Self::Width(delta) => {
                props.width = Some((props.width.unwrap_or(240.) + delta).max(20.))
            }
            Self::Height(delta) => {
                props.height = Some((props.height.unwrap_or(80.) + delta).max(20.))
            }
            Self::Padding(delta) => {
                props.padding = Some((props.padding.unwrap_or(8.) + delta).max(0.))
            }
            Self::Margin(delta) => {
                props.margin = Some((props.margin.unwrap_or(0.) + delta).max(0.))
            }
            Self::ToggleJustify => {
                use crate::render_engine::MainAxisAlignment as Align;
                props.justify_content = Some(match props.justify_content {
                    None | Some(Align::Start) => Align::Center,
                    Some(Align::Center) => Align::End,
                    Some(Align::End) => Align::Between,
                    Some(Align::Between) => Align::Start,
                });
            }
            Self::ToggleAlign => {
                use crate::render_engine::CrossAxisAlignment as Align;
                props.align_items = Some(match props.align_items {
                    None | Some(Align::Start) => Align::Center,
                    Some(Align::Center) => Align::End,
                    Some(Align::End) => Align::Stretch,
                    Some(Align::Stretch) => Align::Start,
                });
            }
        }
    }
}

fn find_node<'a>(
    node: &'a crate::render_engine::Node,
    id: &str,
) -> Option<&'a crate::render_engine::Node> {
    if node.id == id {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_node(child, id))
}

fn find_node_mut<'a>(
    node: &'a mut crate::render_engine::Node,
    id: &str,
) -> Option<&'a mut crate::render_engine::Node> {
    if node.id == id {
        return Some(node);
    }
    node.children
        .iter_mut()
        .find_map(|child| find_node_mut(child, id))
}

fn find_parent_id(node: &crate::render_engine::Node, child_id: &str) -> Option<String> {
    if node.children.iter().any(|child| child.id == child_id) {
        return Some(node.id.clone());
    }
    node.children
        .iter()
        .find_map(|child| find_parent_id(child, child_id))
}

fn remove_child(node: &mut crate::render_engine::Node, id: &str) -> bool {
    if let Some(index) = node.children.iter().position(|child| child.id == id) {
        node.children.remove(index);
        return true;
    }
    node.children
        .iter_mut()
        .any(|child| remove_child(child, id))
}

fn extract_node(
    node: &mut crate::render_engine::Node,
    id: &str,
) -> Option<crate::render_engine::Node> {
    if let Some(index) = node.children.iter().position(|child| child.id == id) {
        return Some(node.children.remove(index));
    }
    node.children
        .iter_mut()
        .find_map(|child| extract_node(child, id))
}

fn is_descendant(node: &crate::render_engine::Node, ancestor_id: &str, candidate_id: &str) -> bool {
    if node.id == ancestor_id {
        return node
            .children
            .iter()
            .any(|child| contains_id(child, candidate_id));
    }
    node.children
        .iter()
        .any(|child| is_descendant(child, ancestor_id, candidate_id))
}

fn contains_id(node: &crate::render_engine::Node, id: &str) -> bool {
    node.id == id || node.children.iter().any(|child| contains_id(child, id))
}

fn can_contain_children(node: &crate::render_engine::Node) -> bool {
    matches!(
        &node.component_type,
        crate::render_engine::ComponentType::Container | crate::render_engine::ComponentType::Div
    ) || node.props.component_name.as_deref().is_some_and(|name| {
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
    })
}

fn component_spec_name(node: &crate::render_engine::Node) -> Option<&str> {
    if let Some(name) = node.props.component_name.as_deref() {
        return Some(name);
    }
    use crate::render_engine::ComponentType;
    match node.component_type {
        ComponentType::Container => None,
        ComponentType::Div => Some("Div"),
        ComponentType::Button => Some("Button"),
        ComponentType::Text => node
            .props
            .label
            .as_deref()
            .filter(|name| crate::render_engine::component_specs::component_spec(name).is_some())
            .or(Some("TextView")),
        ComponentType::CatalogComponent => None,
    }
}

fn component_property_value(
    node: &crate::render_engine::Node,
    definition: &crate::render_engine::component_specs::PropertyDefinition,
) -> serde_json::Value {
    use serde_json::json;
    match definition.storage.as_str() {
        "node.width" => node
            .props
            .width
            .map_or(serde_json::Value::Null, |value| json!(value)),
        "node.height" => node
            .props
            .height
            .map_or(serde_json::Value::Null, |value| json!(value)),
        "node.padding" => node
            .props
            .padding
            .map_or(serde_json::Value::Null, |value| json!(value)),
        "node.margin" => node
            .props
            .margin
            .map_or(serde_json::Value::Null, |value| json!(value)),
        "node.bg_color" => node
            .props
            .bg_color
            .map_or(serde_json::Value::Null, |value| json!(value)),
        "node.text_color" => node
            .props
            .text_color
            .map_or(serde_json::Value::Null, |value| json!(value)),
        "node.border_width" => node
            .props
            .border_width
            .map_or(serde_json::Value::Null, |value| json!(value)),
        "node.border_color" => node
            .props
            .border_color
            .map_or(serde_json::Value::Null, |value| json!(value)),
        "node.label" => node
            .props
            .label
            .as_ref()
            .map_or(serde_json::Value::Null, |value| json!(value)),
        _ if definition.key == "label"
            && matches!(
                node.component_type,
                crate::render_engine::ComponentType::Button
            ) =>
        {
            node.props
                .label
                .as_ref()
                .map_or(serde_json::Value::Null, |value| json!(value))
        }
        _ => node
            .props
            .component_attributes
            .get(&definition.key)
            .cloned()
            .or_else(|| definition.default.clone())
            .unwrap_or(serde_json::Value::Null),
    }
}

fn property_value_label(
    value: &serde_json::Value,
    definition: &crate::render_engine::component_specs::PropertyDefinition,
) -> String {
    if definition.value_type == "color" {
        if let Some(color) = value.as_u64() {
            return format!("#{:06X}", color as u32);
        }
    }
    if value.is_null() {
        return "—".to_owned();
    }
    let text = value
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| value.to_string());
    if let Some(unit) = &definition.unit {
        format!("{text}{unit}")
    } else {
        text
    }
}

fn property_definition_row(
    cx: &Context<Workbench>,
    node: &crate::render_engine::Node,
    definition: &crate::render_engine::component_specs::PropertyDefinition,
    input: Option<Entity<InputState>>,
) -> AnyElement {
    use serde_json::{Value, json};

    let current = component_property_value(node, definition);
    let node_id = node.id.clone();
    let key = definition.key.clone();
    let storage = definition.storage.clone();
    let base_id = format!("property-{}-{}", node.id, definition.key);
    let current_label = property_value_label(&current, definition);
    let readonly = definition.editor == "readonly"
        || matches!(
            definition.value_type.as_str(),
            "content" | "callback" | "optional" | "enum_or_custom"
        );

    let control: AnyElement = if readonly {
        let rust_detail = if !definition.rust.is_empty() {
            definition.rust.clone()
        } else if !definition.rust_method.is_empty() {
            format!(".{}({})", definition.rust_method, definition.rust_type)
        } else {
            definition.rust_type.clone()
        };
        div()
            .text_xs()
            .text_color(rgb(0x64748b))
            .child(
                [definition.description.as_str(), rust_detail.as_str()]
                    .into_iter()
                    .filter(|part| !part.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · "),
            )
            .into_any_element()
    } else {
        match definition.value_type.as_str() {
            "number" | "integer" => {
                let raw = current
                    .as_f64()
                    .or_else(|| definition.default.as_ref().and_then(Value::as_f64))
                    .unwrap_or(if definition.value_type == "integer" {
                        0.
                    } else {
                        14.
                    });
                let step = definition
                    .step
                    .unwrap_or(if definition.value_type == "integer" {
                        1.
                    } else {
                        1.
                    });
                let minimum = definition.min.unwrap_or(
                    if matches!(
                        definition.key.as_str(),
                        "width" | "height" | "min_width" | "min_height"
                    ) {
                        1.
                    } else {
                        0.
                    },
                );
                let maximum = definition.max.unwrap_or(f64::MAX);
                let make_value_button = |delta: f64, sign: &'static str| {
                    let node_id = node_id.clone();
                    let key = key.clone();
                    let storage = storage.clone();
                    let value = (raw + delta).clamp(minimum, maximum);
                    Button::new(format!("{base_id}-{sign}"))
                        .xsmall()
                        .label(sign)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_component_property(&node_id, &key, &storage, json!(value));
                            cx.notify();
                        }))
                        .into_any_element()
                };
                h_flex()
                    .items_center()
                    .gap_1()
                    .child(Label::new(current_label))
                    .child(make_value_button(-step, "minus"))
                    .child(make_value_button(step, "plus"))
                    .into_any_element()
            }
            "boolean" => {
                let default = definition
                    .default
                    .as_ref()
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let checked = current.as_bool().unwrap_or(default);
                Button::new(base_id)
                    .xsmall()
                    .label(if checked { "On" } else { "Off" })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_component_property(&node_id, &key, &storage, json!(!checked));
                        cx.notify();
                    }))
                    .into_any_element()
            }
            "enum" if !definition.options.is_empty() => {
                let selected = current
                    .as_str()
                    .or_else(|| definition.default.as_ref().and_then(Value::as_str))
                    .unwrap_or(
                        definition
                            .options
                            .first()
                            .map(String::as_str)
                            .unwrap_or("—"),
                    );
                let next_index = definition
                    .options
                    .iter()
                    .position(|option| option == selected)
                    .map_or(0, |index| (index + 1) % definition.options.len());
                let next = definition.options[next_index].clone();
                Button::new(base_id)
                    .xsmall()
                    .label(current_label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_component_property(&node_id, &key, &storage, json!(next));
                        cx.notify();
                    }))
                    .into_any_element()
            }
            "string" | "color" => input
                .map(|state| Input::new(&state).w(px(124.)).into_any_element())
                .unwrap_or_else(|| Label::new(current_label).into_any_element()),
            _ => Label::new(current_label).into_any_element(),
        }
    };

    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_2()
        .child(Label::new(definition.label.clone()))
        .child(control)
        .into_any_element()
}

fn attribute_rows(node: &crate::render_engine::Node) -> Vec<(String, String)> {
    use crate::render_engine::{
        ComponentType, CrossAxisAlignment, FlexDirection, MainAxisAlignment,
    };
    let component_type = match node.component_type {
        ComponentType::Container => "Container",
        ComponentType::Div => "Div",
        ComponentType::Button => "Button",
        ComponentType::Text => "Text",
        ComponentType::CatalogComponent => "Catalog component",
    };
    let option_value = |value: Option<String>| value.unwrap_or_else(|| "—".to_owned());
    let color_value = |value: Option<u32>| {
        value
            .map(|color| format!("#{color:06X}"))
            .unwrap_or_else(|| "—".to_owned())
    };
    let mut rows = vec![
        ("id".to_owned(), node.id.clone()),
        ("component_type".to_owned(), component_type.to_owned()),
        (
            "component_name".to_owned(),
            option_value(node.props.component_name.clone()),
        ),
        ("label".to_owned(), option_value(node.props.label.clone())),
        (
            "width".to_owned(),
            option_value(node.props.width.map(|value| format!("{value}px"))),
        ),
        (
            "height".to_owned(),
            option_value(node.props.height.map(|value| format!("{value}px"))),
        ),
        (
            "padding".to_owned(),
            option_value(node.props.padding.map(|value| format!("{value}px"))),
        ),
        (
            "margin".to_owned(),
            option_value(node.props.margin.map(|value| format!("{value}px"))),
        ),
        (
            "flex_direction".to_owned(),
            option_value(
                node.props
                    .flex_direction
                    .as_ref()
                    .map(|direction| match direction {
                        FlexDirection::Row => "row".to_owned(),
                        FlexDirection::Column => "column".to_owned(),
                    }),
            ),
        ),
        (
            "gap".to_owned(),
            option_value(node.props.gap.map(|value| format!("{value}px"))),
        ),
        (
            "justify_content".to_owned(),
            option_value(
                node.props
                    .justify_content
                    .as_ref()
                    .map(|value| match value {
                        MainAxisAlignment::Start => "start".to_owned(),
                        MainAxisAlignment::Center => "center".to_owned(),
                        MainAxisAlignment::End => "end".to_owned(),
                        MainAxisAlignment::Between => "space-between".to_owned(),
                    }),
            ),
        ),
        (
            "align_items".to_owned(),
            option_value(node.props.align_items.as_ref().map(|value| match value {
                CrossAxisAlignment::Start => "start".to_owned(),
                CrossAxisAlignment::Center => "center".to_owned(),
                CrossAxisAlignment::End => "end".to_owned(),
                CrossAxisAlignment::Stretch => "stretch".to_owned(),
            })),
        ),
        ("background".to_owned(), color_value(node.props.bg_color)),
        ("text_color".to_owned(), color_value(node.props.text_color)),
        (
            "border_width".to_owned(),
            option_value(node.props.border_width.map(|value| format!("{value}px"))),
        ),
        (
            "border_color".to_owned(),
            color_value(node.props.border_color),
        ),
        ("children".to_owned(), node.children.len().to_string()),
    ];
    rows.extend(node.props.component_attributes.iter().map(|(key, value)| {
        (
            key.clone(),
            value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| value.to_string()),
        )
    }));
    rows
}

fn property_button(
    cx: &Context<Workbench>,
    id: String,
    label: String,
    change: PropertyChange,
) -> impl IntoElement {
    Button::new(id)
        .small()
        .label(label)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.adjust_selected(change);
            cx.notify();
        }))
}

struct DragPreview {
    label: String,
}

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_3()
            .py_2()
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(0x94a3b8))
            .bg(rgb(0xffffff))
            .shadow_md()
            .child(format!("Add {}", self.label))
    }
}

#[derive(Clone)]
struct ComponentCatalogItem {
    label: &'static str,
}

impl ComponentCatalogItem {
    fn new(label: &'static str) -> Self {
        Self { label }
    }
}

impl Collapsible for ComponentCatalogItem {
    fn collapsed(self, _: bool) -> Self {
        self
    }

    fn is_collapsed(&self) -> bool {
        false
    }
}

impl SidebarItem for ComponentCatalogItem {
    fn render(self, id: impl Into<ElementId>, _: &mut Window, _: &mut App) -> impl IntoElement {
        let label = self.label;
        div()
            .id(id)
            .w_full()
            .px_2()
            .py_1()
            .rounded(px(5.))
            .cursor_move()
            .hover(|this| this.bg(rgb(0xf1f5f9)))
            .child(label)
            .on_drag(
                crate::render_engine::DraggedComponent::Catalog(label.to_owned()),
                |drag: &crate::render_engine::DraggedComponent, _, _, cx| {
                    let label = match drag {
                        crate::render_engine::DraggedComponent::Catalog(label) => label.clone(),
                        crate::render_engine::DraggedComponent::Node(id) => format!("Move {id}"),
                    };
                    cx.new(|_| DragPreview { label })
                },
            )
    }
}

impl Render for Workbench {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.component_filter.read(cx).value().to_lowercase();
        let selected = find_node(&self.design, &self.selected_node_id).cloned();
        if let Some(node) = selected.as_ref() {
            self.prepare_property_inputs(node, window, cx);
        }
        let mut component_property_controls: Vec<AnyElement> = Vec::new();
        if let Some(node) = selected.as_ref()
            && let Some(name) = component_spec_name(node)
            && let Some(spec) = crate::render_engine::component_specs::component_spec(name)
        {
            let mut last_group = String::new();
            for definition in spec.attributes.iter().chain(spec.api_attributes.iter()) {
                if matches!(
                    definition.storage.as_str(),
                    "node.width" | "node.height" | "node.padding" | "node.margin"
                ) {
                    continue;
                }
                if definition.group != last_group {
                    last_group = definition.group.clone();
                    component_property_controls
                        .push(Label::new(last_group.clone()).into_any_element());
                }
                let input_key = format!("{}::{}", node.id, definition.key);
                component_property_controls.push(property_definition_row(
                    cx,
                    node,
                    definition,
                    self.property_inputs.get(&input_key).cloned(),
                ));
            }
            let known_keys: std::collections::HashSet<_> = spec
                .attributes
                .iter()
                .chain(spec.api_attributes.iter())
                .map(|definition| definition.key.as_str())
                .collect();
            let shortcut_definitions: Vec<_> = spec
                .shortcuts
                .iter()
                .filter(|shortcut| !known_keys.contains(shortcut.key.as_str()))
                .collect();
            if !shortcut_definitions.is_empty() {
                component_property_controls
                    .push(Label::new("Quick options · API shortcuts").into_any_element());
                for shortcut in shortcut_definitions {
                    component_property_controls.push(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(Label::new(shortcut.label.clone()))
                            .child(div().text_xs().text_color(rgb(0x64748b)).child(format!(
                                        "{} · {}{}{}{}",
                                        if shortcut.rust_method.is_empty() {
                                            "preset".to_owned()
                                        } else {
                                            format!(".{}()", shortcut.rust_method)
                                        },
                                        shortcut.source,
                                        if shortcut.value_type.is_empty() {
                                            String::new()
                                        } else {
                                            format!(" · {}", shortcut.value_type)
                                        },
                                        if shortcut.options.is_empty() {
                                            String::new()
                                        } else {
                                            format!(" · {}", shortcut.options.join(" / "))
                                        },
                                        shortcut
                                            .value
                                            .as_ref()
                                            .map(|value| format!(" · default {value}"))
                                            .unwrap_or_default(),
                                    )))
                            .into_any_element(),
                    );
                }
            }
            component_property_controls.push(Label::new("Component API").into_any_element());
            component_property_controls.push(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(Label::new("API documentation"))
                    .child(div().text_xs().text_color(rgb(0x2563eb)).child(format!(
                        "{} · {} · {}",
                        spec.category,
                        spec.state_model,
                        if spec.available_in_0_7_0 {
                            "native type"
                        } else {
                            "adapter / no direct type"
                        },
                    )))
                    .into_any_element(),
            );
            component_property_controls.push(
                div()
                    .text_xs()
                    .text_color(rgb(0x64748b))
                    .child(format!(
                        "{} · {} · {}",
                        spec.crate_name.as_deref().unwrap_or("crate not classified"),
                        spec.name,
                        spec.constructor,
                    ))
                    .into_any_element(),
            );
            component_property_controls.push(
                div()
                    .text_xs()
                    .text_color(rgb(0x2563eb))
                    .child(spec.docs.clone())
                    .into_any_element(),
            );
            for limitation in &spec.limitations {
                component_property_controls.push(
                    div()
                        .text_xs()
                        .text_color(rgb(0xb45309))
                        .child(limitation.clone())
                        .into_any_element(),
                );
            }
            if !spec.callbacks.is_empty() {
                component_property_controls.push(
                    div()
                        .text_xs()
                        .text_color(rgb(0x64748b))
                        .child(format!(
                            "Runtime callbacks (application code): {}",
                            spec.callbacks
                                .iter()
                                .map(|callback| {
                                    if callback.description.is_empty() {
                                        callback.method.clone()
                                    } else {
                                        format!("{} ({})", callback.method, callback.description)
                                    }
                                })
                                .map(|callback| callback.as_str().to_owned())
                                .collect::<Vec<_>>()
                                .join(", ")
                        ))
                        .into_any_element(),
                );
            }
        }
        let resize_preview =
            self.resize_session
                .as_ref()
                .map(|session| crate::render_engine::ResizePreview {
                    node_id: session.node_id.clone(),
                    width: session.width,
                    height: session.height,
                    offset_x: session.offset_x,
                    offset_y: session.offset_y,
                });
        let make_click_handler = |id: String| {
            let handler = cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                this.selected_node_id = id.clone();
                cx.notify();
            });
            std::rc::Rc::new(handler) as crate::render_engine::NodeClickHandler
        };
        let make_drop_handler = |target_id: String| {
            let handler = cx.listener(
                move |this, drag: &crate::render_engine::DraggedComponent, _, cx| {
                    match drag {
                        crate::render_engine::DraggedComponent::Catalog(name) => {
                            this.add_catalog_component_to(name.clone(), &target_id);
                        }
                        crate::render_engine::DraggedComponent::Node(source_id) => {
                            this.move_node_to(source_id, &target_id);
                        }
                    }
                    cx.notify();
                },
            );
            std::rc::Rc::new(handler) as crate::render_engine::NodeDropHandler
        };
        let make_resize_handler = |target_id: String, axis: crate::render_engine::ResizeAxis| {
            let handler = cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                if let Some(node) = find_node(&this.design, &target_id) {
                    let (default_width, default_height) = default_component_size(node);
                    this.resize_session = Some(ResizeSession {
                        node_id: target_id.clone(),
                        start_position: event.position,
                        start_width: node.props.width.unwrap_or(default_width),
                        start_height: node.props.height.unwrap_or(default_height),
                        axis,
                        width: node.props.width.unwrap_or(default_width),
                        height: node.props.height.unwrap_or(default_height),
                        offset_x: 0.,
                        offset_y: 0.,
                    });
                    cx.notify();
                }
            });
            std::rc::Rc::new(handler) as crate::render_engine::NodeResizeHandler
        };
        h_flex()
            .size_full()
            .on_action(cx.listener(
                |this, action: &crate::render_engine::DeleteComponent, _, cx| {
                    this.delete_node(&action.node_id);
                    cx.notify();
                },
            ))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(MouseButton::Left) && this.resize_session.is_some()
                {
                    this.update_resize(event.position);
                    cx.notify();
                }
            }))
            .capture_any_mouse_up(cx.listener(|this, event: &MouseUpEvent, _, cx| {
                if event.button == MouseButton::Left && this.resize_session.take().is_some() {
                    cx.notify();
                }
            }))
            .child(
                Sidebar::new("main-sidebar")
                    .side(Side::Left)
                    .collapsible(false)
                    .w(px(240.))
                    .header(
                        SidebarHeader::new().child(
                            v_flex()
                                .gap_3()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap_2()
                                        .child(Icon::new(IconName::GalleryVerticalEnd))
                                        .child("Kit Designer"),
                                )
                                .child(Input::new(&self.component_filter).w_full()),
                        ),
                    )
                    .child(
                        SidebarGroup::new("Basic Components").children(
                            [
                                "Accordion",
                                "Alert",
                                "Attachment",
                                "Avatar",
                                "Badge",
                                "Bubble",
                                "Button",
                                "Checkbox",
                                "Collapsible",
                                "DropdownButton",
                                "Icon",
                                "Image",
                                "Kbd",
                                "Label",
                                "Marker",
                                "Message",
                                "MessageScroller",
                                "Pagination",
                                "Progress",
                                "Questionnaire",
                                "Radio",
                                "Rating",
                                "Skeleton",
                                "Slider",
                                "Spinner",
                                "Stepper",
                                "Switch",
                                "Tag",
                                "TextView",
                                "Toggle",
                                "Tooltip",
                            ]
                            .into_iter()
                            .filter(|name| name.to_lowercase().contains(&query))
                            .map(ComponentCatalogItem::new),
                        ),
                    )
                    .child(
                        SidebarGroup::new("Form Components").children(
                            [
                                "Input",
                                "Textarea",
                                "Editor",
                                "Select",
                                "Combobox",
                                "NumberInput",
                                "DatePicker",
                                "TimeField",
                                "OtpInput",
                                "ColorPicker",
                                "Form",
                            ]
                            .into_iter()
                            .filter(|name| name.to_lowercase().contains(&query))
                            .map(ComponentCatalogItem::new),
                        ),
                    )
                    .child(
                        SidebarGroup::new("Layout Components").children(
                            [
                                "Div",
                                "DescriptionList",
                                "GroupBox",
                                "Root",
                                "Theme",
                                "Dialog",
                                "Notification",
                                "Popover",
                                "Resizable",
                                "Scrollable",
                                "Sheet",
                                "Sidebar",
                                "StatusBar",
                                "Toolbar",
                            ]
                            .into_iter()
                            .filter(|name| name.to_lowercase().contains(&query))
                            .map(ComponentCatalogItem::new),
                        ),
                    )
                    .child(
                        SidebarGroup::new("Advanced Components").children(
                            [
                                "Calendar",
                                "Carousel",
                                "Command",
                                "Chart",
                                "List",
                                "Menu",
                                "Settings",
                                "DataTable",
                                "Dock",
                                "Tabs",
                                "Tree",
                                "VirtualList",
                            ]
                            .into_iter()
                            .filter(|name| name.to_lowercase().contains(&query))
                            .map(ComponentCatalogItem::new),
                        ),
                    ),
            )
            .child(
                v_flex()
                    .size_full()
                    .min_w_0()
                    .child(
                        Toolbar::new("main-toolbar")
                            .w_full()
                            .border_b_1()
                            .child(
                                ToolbarGroup::new("workspace-title")
                                    .content(div().child(Label::new(self.document_name.clone()))),
                            )
                            .content(div().flex_1())
                            .child(
                                ToolbarGroup::new("workspace-actions")
                                    .gap_1()
                                    .child(
                                        Button::new("new-file")
                                            .icon(IconName::Plus)
                                            .label("New")
                                            .on_click(|_, _, _| println!("New clicked")),
                                    )
                                    .child(
                                        Button::new("open-file")
                                            .icon(IconName::Folder)
                                            .large()
                                            .label("Open")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.open_rust_design();
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("save-file")
                                            .icon(IconName::File)
                                            .large()
                                            .label("Save")
                                            .on_click(
                                                cx.listener(|this, _, _, _| {
                                                    this.save_rust_design()
                                                }),
                                            ),
                                    )
                                    .child(
                                        Button::new("preview-file")
                                            .icon(IconName::Play)
                                            .large()
                                            .label("Preview")
                                            .on_click(|_, _, _| println!("Preview clicked")),
                                    ),
                            ),
                    )
                    .child(Separator::horizontal())
                    .child(
                        // Render Engine
                        v_flex()
                            .flex_1()
                            .w_full()
                            .min_h_0()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .id("design-canvas")
                                    .w_full()
                                    .max_w(px(900.))
                                    .h_full()
                                    .min_h(px(320.))
                                    .p(px(32.))
                                    .bg(rgb(0xffffff))
                                    .can_drop(|drag, _, _| {
                                        drag.is::<crate::render_engine::DraggedComponent>()
                                    })
                                    .drag_over::<crate::render_engine::DraggedComponent>(
                                        |style, _, _, _| {
                                            style.border_1().border_color(rgb(0x2563eb))
                                        },
                                    )
                                    .when(!self.design.children.is_empty(), |canvas| {
                                        canvas.child(crate::render_engine::render_node(
                                            &self.design,
                                            &self.selected_node_id,
                                            true,
                                            &make_click_handler,
                                            &make_resize_handler,
                                            &make_drop_handler,
                                            resize_preview.as_ref(),
                                        ))
                                    })
                                    .on_drop(cx.listener(
                                        |this,
                                         dragged: &crate::render_engine::DraggedComponent,
                                         _,
                                         cx| {
                                            match dragged {
                                                crate::render_engine::DraggedComponent::Catalog(
                                                    name,
                                                ) => {
                                                    let root_id = this.design.id.clone();
                                                    this.add_catalog_component_to(
                                                        name.clone(),
                                                        &root_id,
                                                    );
                                                }
                                                crate::render_engine::DraggedComponent::Node(
                                                    source_id,
                                                ) => {
                                                    let root_id = this.design.id.clone();
                                                    this.move_node_to(source_id, &root_id);
                                                }
                                            }
                                            cx.notify();
                                        },
                                    )),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .w(px(286.))
                    .h_full()
                    .overflow_y_scrollbar()
                    .p_3()
                    .gap_3()
                    .border_l_1()
                    .border_color(rgb(0xe2e8f0))
                    .bg(rgb(0xffffff))
                    .child(Label::new("Properties"))
                    .when_some(selected, |panel, node| {
                        let id = node.id.clone();
                        let (default_width, default_height) = default_component_size(&node);
                        let name = node
                            .props
                            .component_name
                            .as_deref()
                            .or(node.props.label.as_deref())
                            .unwrap_or(match &node.component_type {
                                crate::render_engine::ComponentType::Container => "Container",
                                crate::render_engine::ComponentType::Div => "Div",
                                crate::render_engine::ComponentType::Button => "Button",
                                crate::render_engine::ComponentType::Text => "Text",
                                crate::render_engine::ComponentType::CatalogComponent => {
                                    "Component"
                                }
                            })
                            .to_owned();
                        panel
                            .child(Label::new(format!("{name} · {}", node.id)))
                            .child(Label::new("Layout"))
                            .child(property_button(
                                cx,
                                format!("direction-{id}"),
                                format!(
                                    "Direction: {}",
                                    match node.props.flex_direction {
                                        Some(crate::render_engine::FlexDirection::Row) => "Row",
                                        _ => "Column",
                                    }
                                ),
                                PropertyChange::ToggleDirection,
                            ))
                            .child(property_button(
                                cx,
                                format!("justify-{id}"),
                                format!(
                                    "Justify: {}",
                                    match node.props.justify_content {
                                        Some(crate::render_engine::MainAxisAlignment::Center) =>
                                            "Center",
                                        Some(crate::render_engine::MainAxisAlignment::End) => "End",
                                        Some(crate::render_engine::MainAxisAlignment::Between) =>
                                            "Space between",
                                        _ => "Start",
                                    }
                                ),
                                PropertyChange::ToggleJustify,
                            ))
                            .child(property_button(
                                cx,
                                format!("align-{id}"),
                                format!(
                                    "Align: {}",
                                    match node.props.align_items {
                                        Some(crate::render_engine::CrossAxisAlignment::Center) =>
                                            "Center",
                                        Some(crate::render_engine::CrossAxisAlignment::End) =>
                                            "End",
                                        Some(crate::render_engine::CrossAxisAlignment::Stretch) =>
                                            "Stretch",
                                        _ => "Start",
                                    }
                                ),
                                PropertyChange::ToggleAlign,
                            ))
                            .child(property_stepper(
                                cx,
                                &id,
                                "Gap",
                                node.props.gap.unwrap_or(12.),
                                4.,
                                PropertyChange::Gap(0.),
                            ))
                            .child(Label::new("Self attributes"))
                            .child(property_stepper(
                                cx,
                                &id,
                                "Width",
                                node.props.width.unwrap_or(default_width),
                                20.,
                                PropertyChange::Width(0.),
                            ))
                            .child(property_stepper(
                                cx,
                                &id,
                                "Height",
                                node.props.height.unwrap_or(default_height),
                                20.,
                                PropertyChange::Height(0.),
                            ))
                            .child(Label::new("Common CSS"))
                            .child(property_stepper(
                                cx,
                                &id,
                                "Padding",
                                node.props.padding.unwrap_or(8.),
                                4.,
                                PropertyChange::Padding(0.),
                            ))
                            .child(property_stepper(
                                cx,
                                &id,
                                "Margin",
                                node.props.margin.unwrap_or(0.),
                                4.,
                                PropertyChange::Margin(0.),
                            ))
                            .child(Label::new("Drop components into the selected layout node."))
                            .child(Label::new(format!(
                                "Component properties · {} · schema v{}",
                                crate::render_engine::component_specs::catalog().api,
                                crate::render_engine::component_specs::catalog().version,
                            )))
                            .children(component_property_controls)
                            .child(Label::new("All schema attributes"))
                            .children(attribute_rows(&node).into_iter().map(|(key, value)| {
                                h_flex()
                                    .justify_between()
                                    .gap_2()
                                    .child(div().text_xs().child(key))
                                    .child(div().text_xs().text_color(rgb(0x64748b)).child(value))
                            }))
                    }),
            )
    }
}

fn property_stepper(
    cx: &Context<Workbench>,
    id: &str,
    title: &str,
    value: f32,
    step: f32,
    change: PropertyChange,
) -> impl IntoElement {
    let down = match change {
        PropertyChange::Gap(_) => PropertyChange::Gap(-step),
        PropertyChange::Width(_) => PropertyChange::Width(-step),
        PropertyChange::Height(_) => PropertyChange::Height(-step),
        PropertyChange::Padding(_) => PropertyChange::Padding(-step),
        PropertyChange::Margin(_) => PropertyChange::Margin(-step),
        PropertyChange::ToggleDirection => PropertyChange::ToggleDirection,
        PropertyChange::ToggleJustify => PropertyChange::ToggleJustify,
        PropertyChange::ToggleAlign => PropertyChange::ToggleAlign,
    };
    let up = match change {
        PropertyChange::Gap(_) => PropertyChange::Gap(step),
        PropertyChange::Width(_) => PropertyChange::Width(step),
        PropertyChange::Height(_) => PropertyChange::Height(step),
        PropertyChange::Padding(_) => PropertyChange::Padding(step),
        PropertyChange::Margin(_) => PropertyChange::Margin(step),
        PropertyChange::ToggleDirection => PropertyChange::ToggleDirection,
        PropertyChange::ToggleJustify => PropertyChange::ToggleJustify,
        PropertyChange::ToggleAlign => PropertyChange::ToggleAlign,
    };
    h_flex()
        .items_center()
        .justify_between()
        .child(Label::new(format!("{title}: {:.0}px", value)))
        .child(
            h_flex()
                .gap_1()
                .child(property_button(
                    cx,
                    format!("{id}-{title}-minus"),
                    "−".to_owned(),
                    down,
                ))
                .child(property_button(
                    cx,
                    format!("{id}-{title}-plus"),
                    "+".to_owned(),
                    up,
                )),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render_engine::Node;

    #[std::prelude::v1::test]
    fn deleting_a_layout_node_also_removes_its_descendants() {
        let mut root = Node::container(
            "root",
            vec![Node::container(
                "layout",
                vec![Node::button("nested-button", "OK")],
            )],
        );

        assert!(remove_child(&mut root, "layout"));
        assert!(find_node(&root, "layout").is_none());
        assert!(find_node(&root, "nested-button").is_none());
    }

    #[std::prelude::v1::test]
    fn moving_a_node_preserves_its_properties_and_reorders_siblings() {
        let mut root = Node::container(
            "root",
            vec![
                Node::button("first", "Keep me"),
                Node::button("second", "Second"),
            ],
        );
        find_node_mut(&mut root, "first").unwrap().props.width = Some(177.);
        let moving = extract_node(&mut root, "first").unwrap();
        let index = root
            .children
            .iter()
            .position(|child| child.id == "second")
            .unwrap();
        root.children.insert(index, moving);
        assert_eq!(root.children[0].id, "first");
        assert_eq!(root.children[0].props.width, Some(177.));
    }

    #[std::prelude::v1::test]
    fn imported_nodes_do_not_reuse_existing_component_ids() {
        let tree = Node::container("root", vec![Node::button("node-42", "OK")]);
        assert_eq!(next_available_node_id(&tree), 43);
    }

    #[std::prelude::v1::test]
    fn descendant_drop_cycle_detection_rejects_self_containment() {
        let tree = Node::container(
            "root",
            vec![Node::container(
                "parent",
                vec![Node::button("child", "Child")],
            )],
        );
        assert!(is_descendant(&tree, "parent", "child"));
        assert!(!is_descendant(&tree, "child", "parent"));
    }

    #[std::prelude::v1::test]
    fn drawing_imported_design_does_not_recurse() {
        use gpui_component::Root;
        std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(|| {
                let mut cx = gpui::TestAppContext::build(gpui::TestDispatcher::new(0), None);
                let source = r#"pub fn design() -> impl gpui::IntoElement {
            gpui::div().id("root").flex().flex_col().child(
                gpui::div().id("node-1").w(gpui::px(340)).h(gpui::px(252)).flex().flex_col()
                    .child(gpui::div().id("node-2").child("Textarea"))
                    .child(gpui::div().id("node-3").child(
                        gpui_component::button::Button::new("node-3").label("Button"))),
            )
        }"#;
                let design = crate::render_engine::rust_source::parse_rust_source(source).unwrap();
                cx.update(gpui_component::init);
                let window = cx.update(|cx| {
                    cx.open_window(Default::default(), |window, cx| {
                        let view = cx.new(|cx| {
                            let mut workbench = Workbench::new(window, cx);
                            workbench.design = design;
                            workbench
                        });
                        cx.new(|cx| Root::new(view, window, cx))
                    })
                    .unwrap()
                });
                cx.update_window(window.into(), |_, window, cx| {
                    let _ = window.draw(cx);
                })
                .unwrap();
                cx.update_window(window.into(), |_, window, cx| {
                    let _ = window.draw(cx);
                })
                .unwrap();
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
