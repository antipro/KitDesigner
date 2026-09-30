use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::{button::Button, button::DropdownButton};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let id = node.id.clone();
    DropdownButton::new(id.clone())
        .button(Button::new(format!("{id}-action")).label("Options"))
        .map(|element| style(element, node))
        .into_any_element()
}
