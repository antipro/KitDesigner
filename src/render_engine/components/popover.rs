use super::super::schema::Node;
use super::shared::flow;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};

pub(super) fn render(node: &Node, children: Vec<AnyElement>) -> AnyElement {
    flow(node, children)
        .child("Popover · retained preview")
        .into_any_element()
}
