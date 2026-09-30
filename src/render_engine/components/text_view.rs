use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::text::TextView;

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let id = node.id.clone();
    TextView::markdown(
        id,
        "### Markdown preview\n\nRendered with **GPUI Kit TextView**.",
    )
    .map(|element| style(element, node))
    .into_any_element()
}
