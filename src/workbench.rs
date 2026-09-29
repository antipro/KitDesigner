use gpui::{InteractiveElement, prelude::FluentBuilder, *};
use gpui_component::{
    Collapsible, Icon, IconName, Side, Sizable,
    button::{Button, ButtonVariants},
    h_flex,
    input::{Input, InputState},
    label::Label,
    separator::Separator,
    sidebar::{Sidebar, SidebarGroup, SidebarHeader, SidebarItem},
    toolbar::{Toolbar, ToolbarGroup},
    v_flex,
};

pub struct Workbench {
    design: crate::render_engine::Node,
    next_node_id: u64,
    selected_node_id: String,
    component_filter: Entity<InputState>,
    _filter_subscription: Subscription,
}

impl Workbench {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let design = crate::render_engine::parse_schema(crate::render_engine::DEMO_SCHEMA_JSON)
            .unwrap_or_else(|_| crate::render_engine::demo_schema());
        let next_node_id = design.children.len() as u64 + 1;
        let selected_node_id = design.id.clone();
        let component_filter =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter components…"));
        let observed_filter = component_filter.clone();
        let filter_subscription = cx.observe(&observed_filter, |_, _, cx| cx.notify());
        Self {
            design,
            next_node_id,
            selected_node_id,
            component_filter,
            _filter_subscription: filter_subscription,
        }
    }

    fn next_id(&mut self) -> String {
        let id = format!("node-{}", self.next_node_id);
        self.next_node_id += 1;
        id
    }

    fn add_catalog_component(&mut self, name: String) {
        let id = self.next_id();
        let node = match name.as_str() {
            "Div" => crate::render_engine::Node::new(id, crate::render_engine::ComponentType::Div),
            "Button" | "DropdownButton" => {
                crate::render_engine::Node::new(id, crate::render_engine::ComponentType::Button)
            }
            "Text" | "Label" | "TextView" => {
                crate::render_engine::Node::new(id, crate::render_engine::ComponentType::Text)
            }
            _ => crate::render_engine::Node::catalog_component(id, name),
        };
        let parent_id = find_node(&self.design, &self.selected_node_id)
            .filter(|parent| can_contain_children(parent))
            .map(|parent| parent.id.clone())
            .unwrap_or_else(|| self.design.id.clone());
        if let Some(parent) = find_node_mut(&mut self.design, &parent_id) {
            parent.children.push(node);
            self.selected_node_id = parent.children.last().unwrap().id.clone();
        }
    }

    fn adjust_selected(&mut self, change: PropertyChange) {
        let selected_id = self.selected_node_id.clone();
        if let Some(node) = find_node_mut(&mut self.design, &selected_id) {
            change.apply(&mut node.props);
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

fn collect_nodes<'a>(
    node: &'a crate::render_engine::Node,
    depth: usize,
    out: &mut Vec<(String, String)>,
) {
    let label = node
        .props
        .component_name
        .as_deref()
        .or(node.props.label.as_deref())
        .unwrap_or(match &node.component_type {
            crate::render_engine::ComponentType::Container => "Container",
            crate::render_engine::ComponentType::Div => "Div",
            crate::render_engine::ComponentType::Button => "Button",
            crate::render_engine::ComponentType::Text => "Text",
            crate::render_engine::ComponentType::CatalogComponent => "Component",
        });
    out.push((node.id.clone(), format!("{}{}", "  ".repeat(depth), label)));
    for child in &node.children {
        collect_nodes(child, depth + 1, out);
    }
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

#[derive(Clone)]
enum DraggedComponent {
    Catalog(String),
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
                DraggedComponent::Catalog(label.to_owned()),
                |drag: &DraggedComponent, _, _, cx| {
                    let label = match drag {
                        DraggedComponent::Catalog(name) => name.clone(),
                    };
                    cx.new(|_| DragPreview { label })
                },
            )
    }
}

impl Render for Workbench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.component_filter.read(cx).value().to_lowercase();
        let selected = find_node(&self.design, &self.selected_node_id).cloned();
        let selected_id = self.selected_node_id.clone();
        let mut nodes = Vec::new();
        collect_nodes(&self.design, 0, &mut nodes);
        let make_click_handler = |id: String| {
            let handler = cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                this.selected_node_id = id.clone();
                cx.notify();
            });
            std::rc::Rc::new(handler) as crate::render_engine::NodeClickHandler
        };
        h_flex()
            .size_full()
            .on_action(cx.listener(
                |this, action: &crate::render_engine::DeleteComponent, _, cx| {
                    this.delete_node(&action.node_id);
                    cx.notify();
                },
            ))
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
                                    .content(div().child(Label::new("Unknown"))),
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
                                            .on_click(|_, _, _| println!("Open clicked")),
                                    )
                                    .child(
                                        Button::new("save-file")
                                            .icon(IconName::File)
                                            .large()
                                            .label("Save")
                                            .on_click(|_, _, _| println!("Save clicked")),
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
                        v_flex().flex_1().items_center().justify_center().child(
                            div()
                                .id("design-canvas")
                                .w_full()
                                .max_w(px(760.))
                                .p(px(32.))
                                .rounded(px(12.))
                                .border_1()
                                .border_color(rgb(0xd1d5db))
                                .bg(rgb(0xffffff))
                                .child(crate::render_engine::render_node(
                                    &self.design,
                                    &self.selected_node_id,
                                    true,
                                    &make_click_handler,
                                ))
                                .on_drop(cx.listener(|this, dragged: &DraggedComponent, _, cx| {
                                    let DraggedComponent::Catalog(name) = dragged;
                                    this.add_catalog_component(name.clone());
                                    cx.notify();
                                }))
                                .hover(|this| this.border_color(rgb(0x2563eb))),
                        ),
                    ),
            )
            .child(
                v_flex()
                    .w(px(286.))
                    .h_full()
                    .p_3()
                    .gap_3()
                    .border_l_1()
                    .border_color(rgb(0xe2e8f0))
                    .bg(rgb(0xffffff))
                    .child(Label::new("Properties"))
                    .child(
                        v_flex()
                            .gap_1()
                            .max_h(px(180.))
                            .children(nodes.into_iter().map(|(id, label)| {
                                let selected_item = id == selected_id;
                                Button::new(format!("select-node-{id}"))
                                    .small()
                                    .when(selected_item, |button| button.primary())
                                    .label(label)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.selected_node_id = id.clone();
                                        cx.notify();
                                    }))
                            })),
                    )
                    .when_some(selected, |panel, node| {
                        let id = node.id.clone();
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
                                node.props.width.unwrap_or(240.),
                                20.,
                                PropertyChange::Width(0.),
                            ))
                            .child(property_stepper(
                                cx,
                                &id,
                                "Height",
                                node.props.height.unwrap_or(80.),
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
}
