use super::super::schema::Node;
use super::shared::{Properties, button_icon, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::{Icon, IconName};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let string_property = |key: &str| properties.string(key);
    {
        if let Some(path) = string_property("path") {
            Icon::default()
                .path(path.to_owned())
                .map(|element| style(element, node))
                .into_any_element()
        } else {
            Icon::new(
                string_property("icon")
                    .and_then(button_icon)
                    .unwrap_or(IconName::CircleCheck),
            )
            .map(|element| style(element, node))
            .into_any_element()
        }
    }
}
