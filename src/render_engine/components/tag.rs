use super::super::schema::Node;
use super::shared::{Properties, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::tag::Tag;

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let string_property = |key: &str| properties.string(key);
    let bool_property = |key: &str, default: bool| properties.boolean(key, default);
    {
        let variant = match string_property("variant").unwrap_or("primary") {
            "secondary" => gpui_component::tag::TagVariant::Secondary,
            "danger" => gpui_component::tag::TagVariant::Danger,
            "success" => gpui_component::tag::TagVariant::Success,
            "warning" => gpui_component::tag::TagVariant::Warning,
            "info" => gpui_component::tag::TagVariant::Info,
            _ => gpui_component::tag::TagVariant::Primary,
        };
        let mut tag = Tag::new().with_variant(variant);
        if bool_property("outline", false) {
            tag = tag.outline();
        }
        if bool_property("rounded_full", false) {
            tag = tag.rounded_full();
        }
        tag.child("Design")
            .map(|element| style(element, node))
            .into_any_element()
    }
}
