use super::super::schema::Node;
use super::shared::{Properties, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::{form::Form, label::Label};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let string_property = |key: &str| properties.string(key);
    let bool_property = |key: &str, default: bool| properties.boolean(key, default);
    {
        let mut label = Label::new(string_property("label").unwrap_or("Form label").to_owned());
        if let Some(secondary) = string_property("secondary") {
            label = label.secondary(secondary.to_owned());
        }
        label = label.masked(bool_property("masked", false));
        if let Some(highlights) = string_property("highlights") {
            label = label.highlights(highlights.to_owned());
        }
        label.map(|element| style(element, node)).into_any_element()
    }
}
