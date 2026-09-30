use super::super::schema::Node;
use super::shared::{preview_card, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    preview_card(
        "September 2026",
        [
            "Mo  Tu  We  Th  Fr  Sa  Su",
            "14  15  16  17  18  19  20",
            "21  22  23  24  25  26  27",
        ],
    )
    .map(|element| style(element, node))
    .into_any_element()
}
