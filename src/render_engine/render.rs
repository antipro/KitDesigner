use super::{
    catalog::render_catalog_component,
    layout::{is_layout_component, is_layout_node, render_layout_node},
    schema::*,
};
use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, MouseDownEvent, ParentElement, Styled,
    Window, div, px, rgb,
};
use gpui_component::button::Button;
use gpui_component::menu::ContextMenuExt;
use std::rc::Rc;
#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(no_json)]
pub struct DeleteComponent {
    pub node_id: String,
}

pub type NodeClickHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

#[derive(Clone)]
pub enum DraggedComponent {
    Catalog(String),
}

pub type NodeDropHandler = Rc<dyn Fn(&DraggedComponent, &mut Window, &mut App)>;

/// Recursively turns the design schema into GPUI elements.
pub fn render_node(
    node: &Node,
    selected_node_id: &str,
    is_root: bool,
    make_click_handler: &dyn Fn(String) -> NodeClickHandler,
    make_drop_handler: &dyn Fn(String) -> NodeDropHandler,
) -> AnyElement {
    let content = match &node.component_type {
        ComponentType::Container | ComponentType::Div => render_layout_node(
            node,
            None,
            selected_node_id,
            make_click_handler,
            make_drop_handler,
        ),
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
                render_layout_node(
                    node,
                    Some(render_catalog_component(node)),
                    selected_node_id,
                    make_click_handler,
                    make_drop_handler,
                )
            } else {
                render_catalog_component(node)
            }
        }
    };

    let click_handler = make_click_handler(node.id.clone());
    let mut wrapper = div()
        .id(format!("node-frame-{}", node.id))
        .child(content)
        .capture_any_mouse_down(move |event, window, cx| click_handler(event, window, cx));
    if !is_root {
        wrapper = wrapper
            .border_1()
            .border_color(if node.id == selected_node_id {
                rgb(0x2563eb)
            } else {
                rgb(0x000000).opacity(0.)
            });
        if node.children.is_empty() {
            wrapper = wrapper.hover(|this| this.border_color(rgb(0x94a3b8)));
        }
    }
    if is_layout_node(node) {
        let drop_handler = make_drop_handler(node.id.clone());
        wrapper = wrapper
            .can_drop(|drag, _, _| drag.is::<DraggedComponent>())
            .drag_over::<DraggedComponent>(|style, _, _, _| style.border_color(rgb(0x2563eb)))
            .on_drop(move |drag: &DraggedComponent, window, cx| drop_handler(drag, window, cx));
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
