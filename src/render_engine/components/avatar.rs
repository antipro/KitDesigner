use super::super::schema::Node;
use super::shared::{Properties, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::avatar::Avatar;

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let string_property = |key: &str| properties.string(key);
    {
        use gpui_component::{Sizable, Size};
        let mut avatar =
            Avatar::new().name(string_property("name").unwrap_or("Jane Doe").to_owned());
        if let Some(source) = string_property("src") {
            avatar = avatar.src(source.to_owned());
        }
        avatar = avatar.with_size(match string_property("size").unwrap_or("medium") {
            "xsmall" => Size::XSmall,
            "small" => Size::Small,
            "large" => Size::Large,
            _ => Size::Medium,
        });
        avatar
            .map(|element| style(element, node))
            .into_any_element()
    }
}
