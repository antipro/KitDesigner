use super::super::schema::Node;
use super::shared::flow;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};

// Explicit design-time placeholder; native retained state is not wired yet.

pub(super) fn render(node: &Node, children: Vec<AnyElement>) -> AnyElement {
    flow(node, children)
        .child("Notification · retained preview")
        .into_any_element()
}
