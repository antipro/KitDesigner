use super::super::schema::Node;
use super::shared::{child_flow as flow, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::collapsible::Collapsible;

pub(super) fn render(node: &Node, children: Vec<AnyElement>) -> AnyElement {
    style(
        Collapsible::new()
            .open(true)
            .child("Details")
            .content(flow(node, children)),
        node,
    )
    .into_any_element()
}
