use gpui::{InteractiveElement, prelude::FluentBuilder, *};
use gpui_component::{
    Collapsible, Icon, IconName, Side, Sizable,
    button::Button,
    combobox::{Combobox, ComboboxEvent, ComboboxState},
    h_flex,
    input::{Input, InputState},
    label::Label,
    scroll::{ScrollableElement, Scrollbar, ScrollbarAxis, ScrollbarMode},
    searchable_list::SearchableVec,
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
    current_file_path: Option<std::path::PathBuf>,
    resize_session: Option<ResizeSession>,
    properties_resize_session: Option<PropertiesResizeSession>,
    properties_panel_width: f32,
    properties_scroll_handle: ScrollHandle,
    component_filter: Entity<InputState>,
    _filter_subscription: Subscription,
    property_inputs: HashMap<String, Entity<InputState>>,
    property_input_subscriptions: HashMap<String, Subscription>,
    property_combos: HashMap<String, Entity<ComboboxState<SearchableVec<String>>>>,
    property_combo_subscriptions: HashMap<String, Subscription>,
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

#[derive(Clone, Copy)]
struct PropertiesResizeSession {
    start_x: Pixels,
    start_width: f32,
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
            current_file_path: None,
            resize_session: None,
            properties_resize_session: None,
            properties_panel_width: 286.,
            properties_scroll_handle: ScrollHandle::default(),
            component_filter,
            _filter_subscription: filter_subscription,
            property_inputs: HashMap::new(),
            property_input_subscriptions: HashMap::new(),
            property_combos: HashMap::new(),
            property_combo_subscriptions: HashMap::new(),
        }
    }

    fn next_id(&mut self) -> String {
        let id = format!("node-{}", self.next_node_id);
        self.next_node_id += 1;
        id
    }

    fn add_catalog_component_to(&mut self, name: String, target_id: &str) {
        let id = self.next_id();
        let mut node = match name.as_str() {
            "Div" => crate::render_engine::Node::new(id, crate::render_engine::ComponentType::Div),
            "Button" => crate::render_engine::Node::button(id, name.clone()),
            "Text" => crate::render_engine::Node::text(id, name.clone()),
            _ => crate::render_engine::Node::catalog_component(id, name),
        };
        let parent_id = find_node(&self.design, target_id)
            .filter(|target| can_contain_children(target))
            .map(|target| target.id.clone())
            .or_else(|| find_parent_id(&self.design, target_id))
            .unwrap_or_else(|| self.design.id.clone());
        // New nested containers start inset from their parent so both bounds
        // remain visible and individually selectable on the canvas.
        if crate::render_engine::is_layout_node(&node) {
            if let Some(parent) = find_node(&self.design, &parent_id) {
                let (width, height) = nested_container_size(parent, &node);
                node.props.width = Some(width);
                node.props.height = Some(height);
            }
        }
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
            "node.gap" => node.props.gap = number(),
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
                if value.is_null() {
                    node.props.component_attributes.remove(key);
                } else {
                    node.props
                        .component_attributes
                        .insert(key.to_owned(), value);
                }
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
            if !matches!(
                definition.value_type.as_str(),
                "string" | "color" | "number" | "integer"
            ) || definition.editor == "readonly"
                || !definition.options.is_empty()
                || definition.key == "font_family"
                || matches!(
                    definition.storage.as_str(),
                    "node.width" | "node.height" | "node.gap" | "node.padding" | "node.margin"
                )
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
                serde_json::Value::Number(value) if definition.value_type == "color" => {
                    format!("#{:06X}", value.as_u64().unwrap_or(0))
                }
                serde_json::Value::Number(value) => value.to_string(),
                _ => definition
                    .default
                    .as_ref()
                    .map(|value| {
                        value
                            .as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| value.to_string())
                    })
                    .unwrap_or_default(),
            };
            let placeholder = if matches!(definition.value_type.as_str(), "number" | "integer") {
                String::new()
            } else {
                definition.label.clone()
            };
            let input = cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(value)
                    .placeholder(placeholder)
            });
            let observed_input = input.clone();
            let observed_node_id = node.id.clone();
            let observed_key = definition.key.clone();
            let storage = definition.storage.clone();
            let value_type = definition.value_type.clone();
            let (minimum, maximum) = numeric_property_bounds(definition);
            let subscription = cx.observe(&observed_input, move |this, state, cx| {
                let raw = state.read(cx).value().to_string();
                let value = parse_property_input_value(&raw, &value_type, minimum, maximum);
                if let Some(value) = value {
                    this.set_component_property(&observed_node_id, &observed_key, &storage, value);
                }
                cx.notify();
            });
            self.property_inputs
                .insert(property_input_key.clone(), input);
            self.property_input_subscriptions
                .insert(property_input_key, subscription);
        }
    }

    fn prepare_property_combos(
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
            let system_font_list = definition.key == "font_family";
            if (definition.options.is_empty() && !system_font_list)
                || definition.editor == "readonly"
            {
                continue;
            }

            let combo_key = format!("{}::{}", node.id, definition.key);
            if self.property_combos.contains_key(&combo_key) {
                continue;
            }

            let mut options = if system_font_list {
                cx.text_system().all_font_names()
            } else {
                definition.options.clone()
            };
            let selected = component_property_value(node, definition)
                .as_str()
                .map(str::to_owned);
            if let Some(selected) = &selected
                && !options.contains(selected)
            {
                options.push(selected.clone());
            }
            let selected_indices = selected
                .as_ref()
                .and_then(|selected| options.iter().position(|option| option == selected))
                .map(gpui_component::IndexPath::new)
                .into_iter()
                .collect();
            let state = cx.new(|cx| {
                ComboboxState::new(SearchableVec::new(options), selected_indices, window, cx)
                    .searchable(true)
            });

            let observed_state = state.clone();
            let node_id = node.id.clone();
            let key = definition.key.clone();
            let storage = definition.storage.clone();
            let subscription = cx.subscribe(
                &observed_state,
                move |this, _, event: &ComboboxEvent<SearchableVec<String>>, cx| {
                    if let ComboboxEvent::Change(values) = event {
                        let value = values
                            .first()
                            .cloned()
                            .map(serde_json::Value::String)
                            .unwrap_or(serde_json::Value::Null);
                        this.set_component_property(&node_id, &key, &storage, value);
                        cx.notify();
                    }
                },
            );
            self.property_combos.insert(combo_key.clone(), state);
            self.property_combo_subscriptions
                .insert(combo_key, subscription);
        }
    }

    fn prepare_layout_inputs(
        &mut self,
        node: &crate::render_engine::Node,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let values = [
            ("gap", "node.gap", node.props.gap, 0.),
            ("width", "node.width", node.props.width, 20.),
            ("height", "node.height", node.props.height, 20.),
            ("padding", "node.padding", node.props.padding, 0.),
            ("margin", "node.margin", node.props.margin, 0.),
        ];
        for (key, storage, current, minimum) in values {
            let input_key = format!("{}::layout::{key}", node.id);
            if self.property_inputs.contains_key(&input_key) {
                continue;
            }
            let initial = current.map(|value| value.to_string()).unwrap_or_default();
            let mut previous = initial.clone();
            let input = cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(initial)
                    .placeholder("Auto")
            });
            let observed_input = input.clone();
            let node_id = node.id.clone();
            let key = key.to_owned();
            let storage = storage.to_owned();
            let subscription = cx.observe(&observed_input, move |this, state, cx| {
                let raw = state.read(cx).value().to_string();
                // Focus, caret and layout notifications are not value edits.
                if raw == previous {
                    return;
                }
                previous = raw.clone();
                if let Some(value) =
                    parse_property_input_value(&raw, "number", Some(minimum as f64), None)
                {
                    this.set_component_property(&node_id, &key, &storage, value);
                }
                cx.notify();
            });
            self.property_inputs.insert(input_key.clone(), input);
            self.property_input_subscriptions
                .insert(input_key, subscription);
        }
    }

    fn prepare_layout_combos(
        &mut self,
        node: &crate::render_engine::Node,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::render_engine::{CrossAxisAlignment, FlexDirection, MainAxisAlignment};

        let selections = [
            (
                "direction",
                vec!["Column".to_owned(), "Row".to_owned()],
                if matches!(node.props.flex_direction, Some(FlexDirection::Row)) {
                    "Row".to_owned()
                } else {
                    "Column".to_owned()
                },
            ),
            (
                "justify",
                vec![
                    "Start".to_owned(),
                    "Center".to_owned(),
                    "End".to_owned(),
                    "Space between".to_owned(),
                ],
                match node.props.justify_content {
                    Some(MainAxisAlignment::Center) => "Center",
                    Some(MainAxisAlignment::End) => "End",
                    Some(MainAxisAlignment::Between) => "Space between",
                    _ => "Start",
                }
                .to_owned(),
            ),
            (
                "align",
                vec![
                    "Start".to_owned(),
                    "Center".to_owned(),
                    "End".to_owned(),
                    "Stretch".to_owned(),
                ],
                match node.props.align_items {
                    Some(CrossAxisAlignment::Center) => "Center",
                    Some(CrossAxisAlignment::End) => "End",
                    Some(CrossAxisAlignment::Stretch) => "Stretch",
                    _ => "Start",
                }
                .to_owned(),
            ),
        ];

        for (property, options, selected) in selections {
            let combo_key = format!("{}::layout-combo::{property}", node.id);
            if self.property_combos.contains_key(&combo_key) {
                continue;
            }
            let selected_index = options
                .iter()
                .position(|option| option == &selected)
                .map(gpui_component::IndexPath::new)
                .into_iter()
                .collect();
            let state = cx.new(|cx| {
                ComboboxState::new(SearchableVec::new(options), selected_index, window, cx)
                    .searchable(false)
            });

            let observed_state = state.clone();
            let node_id = node.id.clone();
            let property = property.to_owned();
            let subscription = cx.subscribe(
                &observed_state,
                move |this, _, event: &ComboboxEvent<SearchableVec<String>>, cx| {
                    if let ComboboxEvent::Change(values) = event {
                        if let Some(node) = find_node_mut(&mut this.design, &node_id) {
                            let selected = values.first().map(String::as_str);
                            match property.as_str() {
                                "direction" => {
                                    node.props.flex_direction = selected.map(|value| {
                                        if value == "Row" {
                                            FlexDirection::Row
                                        } else {
                                            FlexDirection::Column
                                        }
                                    });
                                }
                                "justify" => {
                                    node.props.justify_content =
                                        selected.map(|value| match value {
                                            "Center" => MainAxisAlignment::Center,
                                            "End" => MainAxisAlignment::End,
                                            "Space between" => MainAxisAlignment::Between,
                                            _ => MainAxisAlignment::Start,
                                        });
                                }
                                "align" => {
                                    node.props.align_items = selected.map(|value| match value {
                                        "Center" => CrossAxisAlignment::Center,
                                        "End" => CrossAxisAlignment::End,
                                        "Stretch" => CrossAxisAlignment::Stretch,
                                        _ => CrossAxisAlignment::Start,
                                    });
                                }
                                _ => {}
                            }
                        }
                        cx.notify();
                    }
                },
            );
            self.property_combos.insert(combo_key.clone(), state);
            self.property_combo_subscriptions
                .insert(combo_key, subscription);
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

    fn save_rust_design(&mut self, cx: &mut Context<Self>) {
        let design = self.design.clone();
        let current_file_path = self.current_file_path.clone();
        // Native modal dialogs must not pump Windows messages inside a GPUI update.
        cx.spawn(async move |this, cx| {
            let path = if let Some(path) = current_file_path {
                path
            } else {
                let Some(file) = rfd::AsyncFileDialog::new()
                    .add_filter("Rust source", &["rs"])
                    .set_file_name("design.rs")
                    .save_file()
                    .await
                else {
                    return;
                };
                file.path().to_path_buf()
            };
            let write_path = path.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    crate::render_engine::rust_source::generate_rust_source(&design)
                        .map_err(|error| error.to_string())
                        .and_then(|source| {
                            std::fs::write(&write_path, source).map_err(|error| error.to_string())
                        })
                })
                .await;
            if let Err(error) = result {
                eprintln!("Could not save {}: {error}", path.display());
                rfd::AsyncMessageDialog::new()
                    .set_level(rfd::MessageLevel::Error)
                    .set_title("Could not export Rust layout")
                    .set_description(error)
                    .show()
                    .await;
            } else {
                let _ = this.update(cx, |this, cx| {
                    this.current_file_path = Some(path.clone());
                    this.document_name = file_title(&path);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn open_rust_design(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let Some(file) = rfd::AsyncFileDialog::new()
                .add_filter("Rust source", &["rs"])
                .pick_file()
                .await
            else {
                return;
            };
            let path = file.path().to_path_buf();
            Self::load_rust_design(this, cx, path).await;
        })
        .detach();
    }

    pub fn open_rust_design_path(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            Self::load_rust_design(this, cx, path).await;
        })
        .detach();
    }

    async fn load_rust_design(
        this: gpui::WeakEntity<Self>,
        cx: &mut gpui::AsyncApp,
        path: std::path::PathBuf,
    ) {
        let read_path = path.clone();
        let result = cx
            .background_executor()
            .spawn(async move {
                std::fs::read_to_string(&read_path)
                    .map_err(|error| error.to_string())
                    .and_then(|source| parse_rust_design_on_large_stack(source))
            })
            .await;
        match result {
            Ok(design) => {
                eprintln!(
                    "[kit-designer] imported tree: {} nodes, depth {}",
                    design_node_count(&design),
                    design_tree_depth(&design)
                );
                let _ = this.update(cx, |this, cx| {
                    this.selected_node_id = design.id.clone();
                    this.next_node_id = next_available_node_id(&design);
                    this.design = *design;
                    this.current_file_path = Some(path.clone());
                    this.resize_session = None;
                    this.properties_resize_session = None;
                    this.property_inputs.clear();
                    this.property_input_subscriptions.clear();
                    this.property_combos.clear();
                    this.property_combo_subscriptions.clear();
                    this.document_name = file_title(&path);
                    cx.notify();
                });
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

    fn update_properties_panel_resize(&mut self, position: Point<Pixels>) {
        let Some(session) = self.properties_resize_session else {
            return;
        };
        let delta = (position.x - session.start_x).as_f32();
        self.properties_panel_width = (session.start_width - delta).clamp(180., 640.);
    }
}

fn parse_rust_design_on_large_stack(
    source: String,
) -> Result<Box<crate::render_engine::Node>, String> {
    eprintln!(
        "[kit-designer] starting Rust import ({} bytes)",
        source.len()
    );
    std::thread::Builder::new()
        .name("kit-designer-rust-import".to_owned())
        .stack_size(8 * 1024 * 1024)
        .spawn(move || {
            let result =
                crate::render_engine::rust_source::parse_rust_source(&source).map(Box::new);
            eprintln!("[kit-designer] Rust import parser finished");
            result
        })
        .map_err(|error| format!("Could not start Rust import worker: {error}"))?
        .join()
        .map_err(|_| "Rust source import aborted (the source is too deeply nested).".to_owned())?
}

fn design_node_count(root: &crate::render_engine::Node) -> usize {
    let mut pending = vec![root];
    let mut count = 0;
    while let Some(node) = pending.pop() {
        count += 1;
        pending.extend(&node.children);
    }
    count
}

fn design_tree_depth(root: &crate::render_engine::Node) -> usize {
    let mut pending = vec![(root, 1)];
    let mut depth = 0;
    while let Some((node, level)) = pending.pop() {
        depth = depth.max(level);
        pending.extend(node.children.iter().map(|child| (child, level + 1)));
    }
    depth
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
            Some("DropdownButton") => (120., 36.),
            Some("Avatar" | "Icon" | "Spinner") => (48., 48.),
            Some("Badge" | "Tag" | "Kbd") => (96., 36.),
            Some("GroupBox" | "Form" | "DescriptionList" | "Scrollable" | "Resizable") => {
                (240., 120.)
            }
            _ => (200., 80.),
        },
    }
}

fn outline_rows(
    node: &crate::render_engine::Node,
    depth: usize,
    selected_id: &str,
    cx: &Context<Workbench>,
) -> Vec<gpui::AnyElement> {
    let name = node
        .props
        .component_name
        .as_deref()
        .or(node.props.label.as_deref())
        .unwrap_or(match node.component_type {
            crate::render_engine::ComponentType::Container => "Container",
            crate::render_engine::ComponentType::Div => "Div",
            crate::render_engine::ComponentType::Button => "Button",
            crate::render_engine::ComponentType::Text => "Text",
            crate::render_engine::ComponentType::CatalogComponent => "Component",
        });
    let mut rows = vec![
        div()
            .id(format!("outline-{}", node.id))
            .w_full()
            .px_2()
            .py_1()
            .pl(px(8. + depth as f32 * 14.))
            .rounded(px(4.))
            .when(node.id == selected_id, |row| {
                row.bg(rgb(0xdbeafe)).text_color(rgb(0x1d4ed8))
            })
            .hover(|row| row.bg(rgb(0xf1f5f9)))
            .cursor_pointer()
            .child(format!("{}  ·  {}", name, node.id))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener({
                    let id = node.id.clone();
                    move |this, _, _, cx| {
                        this.selected_node_id = id.clone();
                        cx.notify();
                    }
                }),
            )
            .into_any_element(),
    ];
    for child in &node.children {
        rows.extend(outline_rows(child, depth + 1, selected_id, cx));
    }
    rows
}

fn nested_container_size(
    parent: &crate::render_engine::Node,
    child: &crate::render_engine::Node,
) -> (f32, f32) {
    let (parent_w, parent_h) = default_component_size(parent);
    let (preferred_w, preferred_h) = default_component_size(child);
    (
        preferred_w.min((parent.props.width.unwrap_or(parent_w) - 32.).max(48.)),
        preferred_h.min((parent.props.height.unwrap_or(parent_h) - 32.).max(48.)),
    )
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
    crate::render_engine::is_layout_node(node)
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

fn editable_component_shortcut(component: &str, key: &str) -> bool {
    matches!(
        (component, key),
        ("Skeleton", "secondary")
            | ("Tag", "outline" | "rounded_full")
            | ("Kbd", "outline")
            | ("Badge", "dot")
    )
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
        "node.gap" => node
            .props
            .gap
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

fn parse_property_input_value(
    raw: &str,
    value_type: &str,
    minimum: Option<f64>,
    maximum: Option<f64>,
) -> Option<serde_json::Value> {
    let trimmed = raw.trim();
    if matches!(value_type, "number" | "integer") && trimmed.is_empty() {
        return Some(serde_json::Value::Null);
    }
    match value_type {
        "number" => trimmed
            .parse::<f64>()
            .ok()
            .filter(|value| {
                value.is_finite()
                    && minimum.is_none_or(|minimum| *value >= minimum)
                    && maximum.is_none_or(|maximum| *value <= maximum)
            })
            .and_then(serde_json::Number::from_f64)
            .map(serde_json::Value::Number),
        "integer" => trimmed
            .parse::<i64>()
            .ok()
            .filter(|value| {
                minimum.is_none_or(|minimum| (*value as f64) >= minimum)
                    && maximum.is_none_or(|maximum| (*value as f64) <= maximum)
            })
            .map(serde_json::Value::from),
        _ => Some(serde_json::Value::String(raw.to_owned())),
    }
}

fn numeric_property_bounds(
    definition: &crate::render_engine::component_specs::PropertyDefinition,
) -> (Option<f64>, Option<f64>) {
    let minimum = definition.min.or_else(|| {
        matches!(
            definition.key.as_str(),
            "width" | "height" | "min_width" | "max_width" | "min_height" | "max_height"
        )
        .then_some(1.)
    });
    (minimum, definition.max)
}

fn property_definition_row(
    cx: &Context<Workbench>,
    node: &crate::render_engine::Node,
    definition: &crate::render_engine::component_specs::PropertyDefinition,
    input: Option<Entity<InputState>>,
    combo: Option<Entity<ComboboxState<SearchableVec<String>>>>,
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
        if !definition.options.is_empty() || definition.key == "font_family" {
            let (placeholder, search_placeholder) = if definition.key == "font_family" {
                ("Select a system font…", "Search installed fonts…")
            } else {
                ("Choose an option…", "Search options…")
            };
            combo
                .map(|state| {
                    Combobox::new(&state)
                        .w(px(136.))
                        .placeholder(placeholder)
                        .search_placeholder(search_placeholder)
                        .menu_width(px(220.))
                        .menu_max_h(px(280.))
                        .cleanable(true)
                        .into_any_element()
                })
                .unwrap_or_else(|| Label::new(current_label).into_any_element())
        } else {
            match definition.value_type.as_str() {
                "number" | "integer" => {
                    let raw = current
                        .as_f64()
                        .or_else(|| definition.default.as_ref().and_then(Value::as_f64))
                        .unwrap_or(0.);
                    let step = definition
                        .step
                        .unwrap_or(if definition.value_type == "integer" {
                            1.
                        } else {
                            1.
                        });
                    let (minimum, maximum) = numeric_property_bounds(definition);
                    let minimum = minimum.unwrap_or(f64::MIN);
                    let maximum = maximum.unwrap_or(f64::MAX);
                    let make_value_button = |delta: f64, sign: &'static str| {
                        let node_id = node_id.clone();
                        let key = key.clone();
                        let storage = storage.clone();
                        let input = input.clone();
                        let value_type = definition.value_type.clone();
                        let value = (raw + delta).clamp(minimum, maximum);
                        let value = if value_type == "integer" {
                            value.round()
                        } else {
                            value
                        };
                        Button::new(format!("{base_id}-{sign}"))
                            .xsmall()
                            .label(sign)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if let Some(input) = &input {
                                    let value = value.to_string();
                                    let _ = input.update(cx, |state, input_cx| {
                                        state.set_value(value, window, input_cx);
                                    });
                                } else {
                                    let value = if value_type == "integer" {
                                        json!(value as i64)
                                    } else {
                                        json!(value)
                                    };
                                    this.set_component_property(&node_id, &key, &storage, value);
                                }
                                cx.notify();
                            }))
                            .into_any_element()
                    };
                    let value_input = input
                        .as_ref()
                        .map(|state| Input::new(state).w(px(76.)).into_any_element())
                        .unwrap_or_else(|| Label::new(current_label.clone()).into_any_element());
                    let mut row = h_flex().items_center().gap_1().child(value_input);
                    if let Some(unit) = &definition.unit {
                        row = row.child(Label::new(unit.clone()));
                    }
                    row.child(make_value_button(-step, "−"))
                        .child(make_value_button(step, "+"))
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
                "string" | "color" => input
                    .map(|state| Input::new(&state).w(px(124.)).into_any_element())
                    .unwrap_or_else(|| Label::new(current_label).into_any_element()),
                _ => Label::new(current_label).into_any_element(),
            }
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
            self.prepare_property_combos(node, window, cx);
            self.prepare_layout_inputs(node, window, cx);
            self.prepare_layout_combos(node, window, cx);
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
                    "node.width" | "node.height" | "node.gap" | "node.padding" | "node.margin"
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
                    self.property_combos.get(&input_key).cloned(),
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
                    if editable_component_shortcut(name, &shortcut.key) {
                        let enabled = node
                            .props
                            .component_attributes
                            .get(&shortcut.key)
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false);
                        let node_id = node.id.clone();
                        let key = shortcut.key.clone();
                        component_property_controls.push(
                            h_flex()
                                .w_full()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(Label::new(shortcut.label.clone()))
                                .child(
                                    Button::new(format!("shortcut-{node_id}-{key}"))
                                        .xsmall()
                                        .label(if enabled { "On" } else { "Off" })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.set_component_property(
                                                &node_id,
                                                &key,
                                                "attribute",
                                                serde_json::json!(!enabled),
                                            );
                                            cx.notify();
                                        })),
                                )
                                .into_any_element(),
                        );
                    } else {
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
                if event.pressed_button == Some(MouseButton::Left) {
                    if this.properties_resize_session.is_some() {
                        this.update_properties_panel_resize(event.position);
                        cx.notify();
                    } else if this.resize_session.is_some() {
                        this.update_resize(event.position);
                        cx.notify();
                    }
                }
            }))
            .capture_any_mouse_up(cx.listener(|this, event: &MouseUpEvent, _, cx| {
                if event.button == MouseButton::Left {
                    let ended_node_resize = this.resize_session.take().is_some();
                    let ended_panel_resize = this.properties_resize_session.take().is_some();
                    if ended_node_resize || ended_panel_resize {
                        cx.notify();
                    }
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
                    .footer(
                        v_flex()
                            .id("component-outline")
                            .h(px(240.))
                            .w_full()
                            .flex_none()
                            .border_t_1()
                            .p_2()
                            .gap_1()
                            .overflow_y_scrollbar()
                            .child(Label::new("Outline"))
                            .children(outline_rows(
                                &self.design,
                                0,
                                &self.selected_node_id,
                                cx,
                            )),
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
                    )
            )
            .child(
                v_flex()
                    .flex_1()
                    .h_full()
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
                                                this.open_rust_design(cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("save-file")
                                            .icon(IconName::File)
                                            .large()
                                            .label("Save")
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.save_rust_design(cx)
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
                div()
                    .id("properties-resize-handle")
                    .w(px(5.))
                    .h_full()
                    .flex_none()
                    .bg(rgb(0xe2e8f0))
                    .cursor_ew_resize()
                    .hover(|style| style.bg(rgb(0x94a3b8)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                            this.properties_resize_session = Some(PropertiesResizeSession {
                                start_x: event.position.x,
                                start_width: this.properties_panel_width,
                            });
                            cx.notify();
                        }),
                    ),
            )
            .child(
                v_flex()
                    .w(px(self.properties_panel_width))
                    .h_full()
                    .flex_none()
                    .min_w_0()
                    .min_h_0()
                    .border_l_1()
                    .border_color(rgb(0xe2e8f0))
                    .bg(rgb(0xffffff))
                    .relative()
                    .child(
                        div()
                            .id("properties-scroll-area")
                            .size_full()
                            .min_w_0()
                            .min_h_0()
                            .track_scroll(&self.properties_scroll_handle)
                            .overflow_scroll()
                            .child(v_flex()
                            .flex_none()
                            .min_w(px(340.))
                            .p_3()
                            .gap_3()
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
                            .child(layout_combo_row(
                                "Direction",
                                self.property_combos
                                    .get(&format!("{id}::layout-combo::direction"))
                                    .expect("Direction combobox is prepared before rendering properties"),
                            ))
                            .child(layout_combo_row(
                                "Justify",
                                self.property_combos
                                    .get(&format!("{id}::layout-combo::justify"))
                                    .expect("Justify combobox is prepared before rendering properties"),
                            ))
                            .child(layout_combo_row(
                                "Align",
                                self.property_combos
                                    .get(&format!("{id}::layout-combo::align"))
                                    .expect("Align combobox is prepared before rendering properties"),
                            ))
                            .child(property_stepper(
                                cx,
                                &id,
                                "Gap",
                                node.props.gap.unwrap_or(12.),
                                4.,
                                0.,
                                self.property_inputs
                                    .get(&format!("{id}::layout::gap"))
                                    .cloned()
                                    .expect("Gap input is prepared before rendering properties"),
                            ))
                            .child(Label::new("Self attributes"))
                            .child(property_stepper(
                                cx,
                                &id,
                                "Width",
                                node.props.width.unwrap_or(default_width),
                                20.,
                                20.,
                                self.property_inputs
                                    .get(&format!("{id}::layout::width"))
                                    .cloned()
                                    .expect("Width input is prepared before rendering properties"),
                            ))
                            .child(property_stepper(
                                cx,
                                &id,
                                "Height",
                                node.props.height.unwrap_or(default_height),
                                20.,
                                20.,
                                self.property_inputs
                                    .get(&format!("{id}::layout::height"))
                                    .cloned()
                                    .expect("Height input is prepared before rendering properties"),
                            ))
                            .child(Label::new("Common CSS"))
                            .child(property_stepper(
                                cx,
                                &id,
                                "Padding",
                                node.props.padding.unwrap_or(8.),
                                4.,
                                0.,
                                self.property_inputs
                                    .get(&format!("{id}::layout::padding"))
                                    .cloned()
                                    .expect(
                                        "Padding input is prepared before rendering properties",
                                    ),
                            ))
                            .child(property_stepper(
                                cx,
                                &id,
                                "Margin",
                                node.props.margin.unwrap_or(0.),
                                4.,
                                0.,
                                self.property_inputs
                                    .get(&format!("{id}::layout::margin"))
                                    .cloned()
                                    .expect("Margin input is prepared before rendering properties"),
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
                            }))
                    )
                    .child(
                        div().absolute().inset_0().child(
                            Scrollbar::new(&self.properties_scroll_handle)
                                .id("properties-scrollbars")
                                .axis(ScrollbarAxis::Both)
                                .mode(ScrollbarMode::Always)
                                .viewport_from_layout(),
                        ),
                    ),
            )
    }
}

fn layout_combo_row(
    title: &str,
    state: &Entity<ComboboxState<SearchableVec<String>>>,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_2()
        .child(Label::new(title.to_owned()))
        .child(
            Combobox::new(state)
                .w(px(136.))
                .placeholder(format!("Select {title}"))
                .menu_width(px(180.)),
        )
}

fn property_stepper(
    cx: &Context<Workbench>,
    id: &str,
    title: &str,
    value: f32,
    step: f32,
    minimum: f32,
    input: Entity<InputState>,
) -> impl IntoElement {
    let make_value_button = |delta: f32, sign: &'static str| {
        let input = input.clone();
        let next_value = (value + delta).max(minimum);
        Button::new(format!("{id}-{title}-{sign}"))
            .xsmall()
            .label(sign)
            .on_click(cx.listener(move |_, _, window, cx| {
                let value = next_value.to_string();
                let _ = input.update(cx, |state, input_cx| {
                    state.set_value(value, window, input_cx);
                });
                cx.notify();
            }))
    };
    h_flex()
        .items_center()
        .justify_between()
        .child(Label::new(title.to_owned()))
        .child(
            h_flex()
                .items_center()
                .gap_1()
                .child(Input::new(&input).w(px(76.)))
                .child(Label::new("px"))
                .child(make_value_button(-step, "−"))
                .child(make_value_button(step, "+")),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render_engine::Node;

    #[std::prelude::v1::test]
    fn numeric_property_input_accepts_free_values_and_respects_units_separately() {
        assert_eq!(
            parse_property_input_value(" 12.75 ", "number", Some(0.), Some(100.)),
            Some(serde_json::json!(12.75))
        );
        assert_eq!(
            parse_property_input_value("12px", "number", None, None),
            None
        );
        assert_eq!(
            parse_property_input_value("-2.5", "number", None, None),
            Some(serde_json::json!(-2.5))
        );
        assert_eq!(
            parse_property_input_value("101", "number", Some(0.), Some(100.)),
            None
        );
        assert_eq!(
            parse_property_input_value("7", "integer", Some(1.), Some(10.)),
            Some(serde_json::json!(7))
        );
        assert_eq!(
            parse_property_input_value("7.5", "integer", None, None),
            None
        );
        assert_eq!(
            parse_property_input_value("", "number", None, None),
            Some(serde_json::Value::Null)
        );

        let definition: crate::render_engine::component_specs::PropertyDefinition =
            serde_json::from_value(serde_json::json!({
                "key": "width",
                "label": "Width",
                "type": "number",
                "unit": "px"
            }))
            .unwrap();
        assert_eq!(
            property_value_label(&serde_json::json!(12.5), &definition),
            "12.5px"
        );
    }

    #[std::prelude::v1::test]
    fn nested_layout_defaults_are_inset_from_the_parent() {
        let parent = Node::new("parent", crate::render_engine::ComponentType::Div);
        let child = Node::new("child", crate::render_engine::ComponentType::Div);
        assert_eq!(nested_container_size(&parent, &child), (88., 48.));

        let mut large_parent = Node::container("large", vec![]);
        large_parent.props.width = Some(500.);
        large_parent.props.height = Some(300.);
        let group = Node::catalog_component("group", "GroupBox");
        let (width, height) = nested_container_size(&large_parent, &group);
        assert!(width < 500. && height < 300.);
        assert_eq!((width, height), (240., 120.));
    }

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
    fn inspecting_checkbox_does_not_write_fallback_dimensions() {
        let mut test = gpui::TestAppContext::build(gpui::TestDispatcher::new(0), None);
        test.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = test.add_window_view(|window, cx| {
            let workbench = cx.new(|cx| {
                let mut workbench = Workbench::new(window, cx);
                workbench
                    .design
                    .children
                    .push(Node::catalog_component("check", "Checkbox"));
                workbench.selected_node_id = "check".to_owned();
                workbench
            });
            view = Some(workbench.clone());
            gpui_component::Root::new(workbench, window, cx)
        });
        let view = view.unwrap();
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            let input = view.read(cx).property_inputs["check::layout::width"].clone();
            input.update(cx, |_, cx| cx.notify());
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            let props = &view.read(cx).design.children[0].props;
            assert_eq!(props.width, None);
            assert_eq!(props.height, None);
            assert_eq!(props.padding, None);
        });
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
