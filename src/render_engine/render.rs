use super::{
    catalog::render_catalog_component,
    layout::{is_layout_component, is_layout_node, render_layout_node},
    schema::*,
};
use gpui::{
    AnyElement, App, AppContext, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
    rgb,
};
use gpui_component::menu::ContextMenuExt;
use std::rc::Rc;
#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(no_json)]
pub struct DeleteComponent {
    pub node_id: String,
}

pub type NodeClickHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;
#[derive(Clone, Copy)]
pub enum ResizeAxis {
    Horizontal,
    Vertical,
    Both,
}
pub type NodeResizeHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;
#[derive(Clone)]
pub struct ResizePreview {
    pub node_id: String,
    pub width: f32,
    pub height: f32,
    pub offset_x: f32,
    pub offset_y: f32,
}

#[derive(Clone)]
pub enum DraggedComponent {
    Catalog(String),
    Node(String),
}

pub(crate) struct NodeDragPreview {
    label: String,
}
impl gpui::Render for NodeDragPreview {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .px_3()
            .py_2()
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(0x60a5fa))
            .bg(rgb(0xffffff))
            .shadow_md()
            .child(format!("Move {}", self.label))
    }
}

pub type NodeDropHandler = Rc<dyn Fn(&DraggedComponent, &mut Window, &mut App)>;

/// Recursively turns the design schema into GPUI elements.
pub fn render_node(
    node: &Node,
    selected_node_id: &str,
    is_root: bool,
    make_click_handler: &dyn Fn(String) -> NodeClickHandler,
    make_resize_handler: &dyn Fn(String, ResizeAxis) -> NodeResizeHandler,
    make_drop_handler: &dyn Fn(String) -> NodeDropHandler,
    resize_preview: Option<&ResizePreview>,
) -> AnyElement {
    // Build children before parents without nesting GPUI builder stack frames.
    let mut pending = vec![(node, false)];
    let mut rendered = Vec::new();
    while let Some((current, visited)) = pending.pop() {
        if visited {
            let split = rendered.len() - current.children.len();
            let children = rendered.split_off(split);
            rendered.push(render_single_node(
                current,
                children,
                selected_node_id,
                is_root && std::ptr::eq(current, node),
                make_click_handler,
                make_resize_handler,
                make_drop_handler,
                resize_preview,
            ));
        } else {
            pending.push((current, true));
            for child in current.children.iter().rev() {
                pending.push((child, false));
            }
        }
    }
    rendered.pop().expect("root node must render")
}

fn render_single_node(
    node: &Node,
    children: Vec<AnyElement>,
    selected_node_id: &str,
    is_root: bool,
    make_click_handler: &dyn Fn(String) -> NodeClickHandler,
    make_resize_handler: &dyn Fn(String, ResizeAxis) -> NodeResizeHandler,
    make_drop_handler: &dyn Fn(String) -> NodeDropHandler,
    resize_preview: Option<&ResizePreview>,
) -> AnyElement {
    let content = match &node.component_type {
        ComponentType::Container | ComponentType::Div => render_layout_node(node, None, children),
        ComponentType::Button => div()
            .flex()
            .size_full()
            .items_center()
            .justify_center()
            .child(
                node.props
                    .label
                    .clone()
                    .unwrap_or_else(|| "Button".to_owned()),
            )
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
                render_layout_node(node, Some(render_catalog_component(node)), children)
            } else {
                render_catalog_component(node)
            }
        }
    };

    let click_handler = make_click_handler(node.id.clone());
    let mut wrapper = div()
        .id(format!("node-frame-{}", node.id))
        .min_w_0()
        .max_w_full()
        .child(content)
        .capture_any_mouse_down(move |event, window, cx| click_handler(event, window, cx));
    if !is_root {
        wrapper = wrapper
            .border_1()
            .when(
                resize_preview.is_some_and(|preview| preview.node_id == node.id),
                |this| this.border_dashed(),
            )
            .border_color(if node.id == selected_node_id {
                rgb(0x2563eb)
            } else {
                rgb(0x000000).opacity(0.)
            });
        if node.children.is_empty() {
            wrapper = wrapper.hover(|this| this.border_color(rgb(0x94a3b8)));
        }
    }
    if let Some(preview) = resize_preview.filter(|preview| preview.node_id == node.id) {
        wrapper = wrapper.relative().child(
            div()
                .absolute()
                .left(px((preview.offset_x + 12.).max(0.)))
                .top(px((preview.offset_y + 12.).max(0.)))
                .px_1()
                .py(px(2.))
                .rounded(px(3.))
                .bg(rgb(0x1e293b))
                .text_xs()
                .text_color(rgb(0xffffff))
                .child(format!("{:.0} × {:.0}", preview.width, preview.height)),
        );
    }
    if !is_root && node.id == selected_node_id {
        let resize_handle = |axis, id: String| {
            let handler = make_resize_handler(id, axis);
            let handle = div().absolute();
            let handle = match axis {
                ResizeAxis::Horizontal => handle.cursor_ew_resize(),
                ResizeAxis::Vertical => handle.cursor_ns_resize(),
                ResizeAxis::Both => handle.cursor_nwse_resize(),
            };
            handle.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                handler(event, window, cx)
            })
        };
        wrapper = wrapper
            .relative()
            .child(
                resize_handle(ResizeAxis::Horizontal, node.id.clone())
                    .top(px(6.))
                    .bottom(px(6.))
                    .right(px(0.))
                    .w(px(6.)),
            )
            .child(
                resize_handle(ResizeAxis::Vertical, node.id.clone())
                    .left(px(6.))
                    .right(px(6.))
                    .bottom(px(0.))
                    .h(px(6.)),
            )
            .child(
                resize_handle(ResizeAxis::Both, node.id.clone())
                    .right(px(0.))
                    .bottom(px(0.))
                    .size(px(10.)),
            );
    }
    if is_layout_node(node) {
        let drop_handler = make_drop_handler(node.id.clone());
        wrapper = wrapper
            .can_drop(|drag, _, _| drag.is::<DraggedComponent>())
            .drag_over::<DraggedComponent>(|style, _, _, _| style.border_color(rgb(0x2563eb)))
            .on_drop(move |drag: &DraggedComponent, window, cx| drop_handler(drag, window, cx));
    } else {
        let drop_handler = make_drop_handler(node.id.clone());
        wrapper = wrapper
            .can_drop(|drag, _, _| drag.is::<DraggedComponent>())
            .drag_over::<DraggedComponent>(|style, _, _, _| style.border_color(rgb(0x2563eb)))
            .on_drop(move |drag: &DraggedComponent, window, cx| drop_handler(drag, window, cx));
    }
    if !is_root {
        let node_id = node.id.clone();
        let label = node
            .props
            .component_name
            .clone()
            .or_else(|| node.props.label.clone())
            .unwrap_or_else(|| format!("{:?}", node.component_type));
        wrapper = wrapper.on_drag(DraggedComponent::Node(node_id), move |_, _, _, cx| {
            let label = label.clone();
            cx.new(|_| NodeDragPreview { label })
        });
    }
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
    if is_root {
        wrapper.into_any_element()
    } else {
        let target_id = node.id.clone();
        wrapper
            .context_menu(move |menu, _, _| {
                menu.menu(
                    "Delete component",
                    Box::new(DeleteComponent {
                        node_id: target_id.clone(),
                    }),
                )
            })
            .into_any_element()
    }
}
