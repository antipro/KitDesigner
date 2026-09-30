use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::{marker::Marker, marker::MarkerContent};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    Marker::new()
        .content(MarkerContent::new().text("Today"))
        .map(|element| style(element, node))
        .into_any_element()
}
