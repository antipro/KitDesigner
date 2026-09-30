use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, img,
    prelude::FluentBuilder, px,
};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    img("icons/inbox.svg")
        .size(px(64.))
        .map(|element| style(element, node))
        .into_any_element()
}
