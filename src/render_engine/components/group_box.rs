use super::super::schema::Node;
use super::shared::{child_flow as flow, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::group_box::GroupBox;

pub(super) fn render(node: &Node, children: Vec<AnyElement>) -> AnyElement {
    style(
        GroupBox::new()
            .title("Account details")
            .child(flow(node, children)),
        node,
    )
    .into_any_element()
}
