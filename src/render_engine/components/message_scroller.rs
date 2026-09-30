use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::StyledExt;

// Explicit design-time placeholder; native retained state is not wired yet.

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    div()
        .v_flex()
        .gap_1()
        .child("MessageScroller")
        .child("Preview needs retained component state")
        .map(|element| style(element, node))
        .into_any_element()
}
