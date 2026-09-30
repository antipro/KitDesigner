use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::{StyledExt, button::Button, label::Label};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let id = node.id.clone();
    div()
        .v_flex()
        .gap_2()
        .child(Button::new(id).label("Hover for details"))
        .child(Label::new("Tooltip / popover content"))
        .map(|element| style(element, node))
        .into_any_element()
}
