use super::super::schema::Node;
use super::shared::{child_flow as flow, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::{form::Field, form::Form};

pub(super) fn render(node: &Node, children: Vec<AnyElement>) -> AnyElement {
    style(
        Form::new().child(Field::new().child(flow(node, children))),
        node,
    )
    .into_any_element()
}
