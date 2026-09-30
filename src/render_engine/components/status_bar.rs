use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::status_bar::StatusBar;

pub(super) fn render(node: &Node, children: Vec<AnyElement>) -> AnyElement {
    style(
        StatusBar::new()
            .left("Ready")
            .right("2 items")
            .children(children),
        node,
    )
    .into_any_element()
}
