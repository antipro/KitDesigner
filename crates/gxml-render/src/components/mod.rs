use crate::ast::GxmlNode;
use crate::controller::{GxmlBindings, GxmlEventPayload};
use crate::state::{EventQueue, StateStore};
use crate::style::apply_common_style;
use gpui_kit::component::label::Label;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    Styled as _, Window, div, px, rgb,
};

pub mod basic;
pub mod data;
pub mod feedback;
pub mod forms;
pub mod layout;
pub mod navigation;

#[macro_export]
#[doc(hidden)]
macro_rules! apply_accessibility_id {
    ($el:expr, $node:expr) => {{
        let mut el = $el;
        if let Some(aid) = $node.attr("accessibility_id").filter(|s| !s.is_empty()) {
            el = el.accessibility_id(aid.to_owned());
        }
        el
    }};
}

/// Shared rendering context available to every component renderer.
pub struct RenderCtx<'a> {
    pub states: &'a StateStore,
    pub events: &'a EventQueue,
    pub bindings: &'a GxmlBindings,
    pub interactive: bool,
    pub include_margin: bool,
    pub embedded: bool,
}

impl<'a> RenderCtx<'a> {
    pub fn emit_event(&self, node: &GxmlNode, path: &str, attr_key: &str, payload: GxmlEventPayload) {
        if !self.interactive {
            return;
        }
        if let Some(handler) = node.attr(attr_key).filter(|h| !h.is_empty()) {
            let nid = node.id().unwrap_or(path).to_owned();
            self.events.push(nid, handler.to_owned(), payload);
        }
    }

    pub fn node_element_id(&self, node: &GxmlNode, path: &str) -> ElementId {
        if !self.embedded
            && let Some(id) = node.id().filter(|id| !id.trim().is_empty())
        {
            ElementId::Name(id.to_owned().into())
        } else {
            ElementId::Name(format!("gxml-{}-{}", path, node.uid).into())
        }
    }

    pub fn state_key(&self, node: &GxmlNode, path: &str) -> String {
        node.state_key(path)
    }

    pub fn bool_value(&self, node: &GxmlNode, path: &str, attr: &str, default: bool) -> bool {
        let key = self.state_key(node, path);
        self.states
            .bool_states
            .get(&key)
            .copied()
            .unwrap_or_else(|| node.attr_bool(&[attr]).unwrap_or(default))
    }

    pub fn index_value(&self, node: &GxmlNode, path: &str, attr: &str, default: usize) -> usize {
        let key = self.state_key(node, path);
        self.states
            .index_states
            .get(&key)
            .copied()
            .unwrap_or_else(|| node.attr_usize(&[attr]).unwrap_or(default))
    }
}

pub type ChildRenderer<'a> = &'a dyn Fn(&GxmlNode, &str, &mut Window, &mut App) -> AnyElement;

/// Dispatch a GXML node to its authentic `gpui-kit 1.1.0` component renderer.
pub fn dispatch_component(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let tag = node.canonical_tag();

    if let Some(custom) = ctx.bindings.custom_widgets.get(tag) {
        let rendered_children = render_all_children(node, path, render_child, window, cx);
        return custom(node, rendered_children, window, cx);
    }

    if let Some(el) = layout::try_render(tag, node, path, ctx, render_child, window, cx) {
        return el;
    }
    if let Some(el) = basic::try_render(tag, node, path, ctx, render_child, window, cx) {
        return el;
    }
    if let Some(el) = forms::try_render(tag, node, path, ctx, render_child, window, cx) {
        return el;
    }
    if let Some(el) = navigation::try_render(tag, node, path, ctx, render_child, window, cx) {
        return el;
    }
    if let Some(el) = feedback::try_render(tag, node, path, ctx, render_child, window, cx) {
        return el;
    }
    if let Some(el) = data::try_render(tag, node, path, ctx, render_child, window, cx) {
        return el;
    }

    // Unknown tag diagnostic fallback
    ctx.states.unknown_tags.borrow_mut().push(node.tag.clone());
    let msg = format!("Unknown GXML tag <{}>", node.tag);
    apply_common_style(
        div()
            .id(ctx.node_element_id(node, path))
            .px_3()
            .py_2()
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(0xef4444))
            .bg(rgb(0xfef2f2))
            .text_color(rgb(0x991b1b))
            .child(Label::new(msg).id(format!("unknown-{}", node.uid))),
        node,
        cx,
        ctx.include_margin,
    )
    .into_any_element()
}

pub fn render_all_children(
    node: &GxmlNode,
    path: &str,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let mut out = Vec::with_capacity(node.children.len());
    for (idx, child) in node.children.iter().enumerate() {
        if child.is_visible() {
            let child_path = format!("{path}.{idx}");
            out.push(render_child(child, &child_path, window, cx));
        }
    }
    out
}

/// Returns whether a tag accepts arbitrary UI children as a layout/container target.
pub fn accepts_children(tag: &str) -> bool {
    matches!(
        crate::ast::canonical_tag_name(tag),
        "Div"
            | "VStack"
            | "HStack"
            | "GroupBox"
            | "Collapsible"
            | "Scrollable"
            | "Resizable"
            | "ResizablePanel"
            | "GridLayout"
            | "GridItem"
            | "Form"
            | "Field"
            | "Accordion"
            | "AccordionItem"
            | "TabBar"
            | "Tab"
            | "Breadcrumb"
            | "Stepper"
            | "Sidebar"
            | "SidebarHeader"
            | "SidebarFooter"
            | "SidebarGroup"
            | "SidebarMenu"
            | "Toolbar"
            | "TitleBar"
            | "StatusBar"
            | "ButtonGroup"
            | "ToggleGroup"
            | "RadioGroup"
            | "InputGroup"
            | "InputGroupAddon"
            | "AvatarGroup"
            | "DescriptionList"
            | "Empty"
            | "Table"
            | "TableHeader"
            | "TableBody"
            | "TableRow"
            | "TableHead"
            | "TableCell"
            | "Dialog"
            | "AlertDialog"
            | "Popover"
            | "HoverCard"
            | "Sheet"
            | "Notification"
            | "Bubble"
            | "Message"
            | "Root"
            | "Theme"
            | "Carousel"
            | "Trigger"
            | "Content"
    )
}
