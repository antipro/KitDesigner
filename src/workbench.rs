use gpui::{InteractiveElement, *};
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
use gpui_kit::assets::IconName as AssetIconName;

pub struct Workbench {
    design: crate::render_engine::Node,
    next_node_id: u64,
    component_filter: Entity<InputState>,
    _filter_subscription: Subscription,
}

impl Workbench {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let design = crate::render_engine::parse_schema(crate::render_engine::DEMO_SCHEMA_JSON)
            .unwrap_or_else(|_| crate::render_engine::demo_schema());
        let next_node_id = design.children.len() as u64 + 1;
        let component_filter =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter components…"));
        let observed_filter = component_filter.clone();
        let filter_subscription = cx.observe(&observed_filter, |_, _, cx| cx.notify());
        Self {
            design,
            next_node_id,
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
            "Button" | "DropdownButton" => {
                crate::render_engine::Node::new(id, crate::render_engine::ComponentType::Button)
            }
            "Text" | "Label" | "TextView" => {
                crate::render_engine::Node::new(id, crate::render_engine::ComponentType::Text)
            }
            _ => crate::render_engine::Node::catalog_component(id, name),
        };
        self.design.children.push(node);
    }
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
        h_flex()
            .size_full()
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
                                "Input Field",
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
                                            .primary()
                                            .large()
                                            .label("Open")
                                            .on_click(|_, _, _| println!("Open clicked")),
                                    )
                                    .child(
                                        Button::new("save-file")
                                            .icon(AssetIconName::Save)
                                            .large()
                                            .label("Save")
                                            .on_click(|_, _, _| println!("Save clicked")),
                                    )
                                    .child(
                                        Button::new("preview-file")
                                            .primary()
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
                                .w(px(760.))
                                .p(px(32.))
                                .rounded(px(12.))
                                .border_1()
                                .border_color(rgb(0xd1d5db))
                                .bg(rgb(0xffffff))
                                .child(crate::render_engine::render_node(&self.design))
                                .on_drop(cx.listener(|this, dragged: &DraggedComponent, _, cx| {
                                    let DraggedComponent::Catalog(name) = dragged;
                                    this.add_catalog_component(name.clone());
                                    cx.notify();
                                }))
                                .hover(|this| this.border_color(rgb(0x2563eb))),
                        ),
                    ),
            )
    }
}
