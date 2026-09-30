use super::super::schema::Node;
use super::shared::{Properties, button_icon, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::{Disableable, button::Toggle};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let id = node.id.clone();
    let string_property = |key: &str| properties.string(key);
    let bool_property = |key: &str, default: bool| properties.boolean(key, default);
    {
        use gpui_component::{Sizable, Size};
        let mut toggle = Toggle::new(id)
            .label(string_property("label").unwrap_or("Bold"))
            .checked(bool_property("checked", false))
            .disabled(bool_property("disabled", false))
            .with_size(match string_property("size").unwrap_or("medium") {
                "xsmall" => Size::XSmall,
                "small" => Size::Small,
                "large" => Size::Large,
                _ => Size::Medium,
            });
        if let Some(icon) = string_property("icon").and_then(button_icon) {
            toggle = toggle.icon(icon);
        }
        if let Some(tooltip) = string_property("tooltip") {
            toggle = toggle.tooltip(tooltip.to_owned());
        }
        toggle
            .map(|element| style(element, node))
            .into_any_element()
    }
}
