use super::super::schema::Node;
use super::shared::{Properties, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::{Disableable, radio::Radio};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let id = node.id.clone();
    let string_property = |key: &str| properties.string(key);
    let bool_property = |key: &str, default: bool| properties.boolean(key, default);
    Radio::new(id)
        .checked(bool_property("checked", false))
        .disabled(bool_property("disabled", false))
        .label(string_property("label").unwrap_or("Option A").to_owned())
        .map(|element| style(element, node))
        .into_any_element()
}
