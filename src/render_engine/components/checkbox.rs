use super::super::schema::Node;
use super::shared::{Properties, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::{Disableable, checkbox::Checkbox};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let id = node.id.clone();
    let string_property = |key: &str| properties.string(key);
    let bool_property = |key: &str, default: bool| properties.boolean(key, default);
    Checkbox::new(id)
        .checked(bool_property("checked", false))
        .label(
            string_property("label")
                .unwrap_or("Accept terms")
                .to_owned(),
        )
        .disabled(bool_property("disabled", false))
        .map(|element| style(element, node))
        .into_any_element()
}
