use super::super::schema::Node;
use super::shared::{preview_card, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    preview_card(
        "Recent items",
        [
            "Name              Status",
            "Draft proposal    In review",
            "Design system     Ready",
        ],
    )
    .map(|element| style(element, node))
    .into_any_element()
}
