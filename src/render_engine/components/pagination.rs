use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::pagination::Pagination;

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let id = node.id.clone();
    Pagination::new(id)
        .current_page(2)
        .total_pages(5)
        .map(|element| style(element, node))
        .into_any_element()
}
