use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::description_list::DescriptionList;

pub(super) fn render(node: &Node, children: Vec<AnyElement>) -> AnyElement {
    let mut list = DescriptionList::new().columns(2);
    for child in children {
        list = list.item("", child, 1);
    }
    style(gpui::div().child(list), node).into_any_element()
}
