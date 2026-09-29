use super::{
    render::{
        NodeClickHandler, NodeDropHandler, NodeResizeHandler, ResizeAxis, ResizePreview,
        render_node,
    },
    schema::*,
};
use gpui::{AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
pub(crate) fn is_layout_component(name: &str) -> bool {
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

pub(crate) fn is_layout_node(node: &Node) -> bool {
    matches!(
        node.component_type,
        ComponentType::Container | ComponentType::Div
    ) || node
        .props
        .component_name
        .as_deref()
        .is_some_and(is_layout_component)
}

pub(crate) fn render_layout_node(
    node: &Node,
    own_component: Option<AnyElement>,
    selected_node_id: &str,
    make_click_handler: &dyn Fn(String) -> NodeClickHandler,
    make_resize_handler: &dyn Fn(String, ResizeAxis) -> NodeResizeHandler,
    make_drop_handler: &dyn Fn(String) -> NodeDropHandler,
    resize_preview: Option<&ResizePreview>,
) -> AnyElement {
    let mut layout = div().id(node.id.clone()).flex();
    if matches!(node.component_type, ComponentType::Div) {
        layout = layout.min_w(px(120.)).min_h(px(80.));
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
        layout = layout.child(render_node(
            child,
            selected_node_id,
            false,
            make_click_handler,
            make_resize_handler,
            make_drop_handler,
            resize_preview,
        ));
    }
    layout.into_any_element()
}
