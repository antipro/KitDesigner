use super::super::schema::Node;
use super::shared::{Properties, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::progress::Progress;

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let id = node.id.clone();
    let number_property = |key: &str, default: f32| properties.number(key, default);
    Progress::new(id)
        .value(number_property("value", 68.))
        .map(|element| style(element, node))
        .into_any_element()
}
