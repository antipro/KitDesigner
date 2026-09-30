use super::super::schema::Node;
use super::shared::{Properties, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder, rgb,
};
#[allow(unused_imports)]
use gpui_component::{Icon, spinner::Spinner};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let string_property = |key: &str| properties.string(key);
    let color_property = |key: &str| properties.color(key);
    {
        use gpui_component::{Sizable, Size};
        let size = match string_property("size").unwrap_or("medium") {
            "xsmall" => Size::XSmall,
            "small" => Size::Small,
            "large" => Size::Large,
            _ => Size::Medium,
        };
        let mut spinner = Spinner::new().with_size(size);
        if let Some(path) = string_property("icon") {
            spinner = spinner.icon(Icon::default().path(path.to_owned()));
        }
        if let Some(color) = color_property("color") {
            spinner = spinner.color(rgb(color).into());
        }
        style(gpui::div().child(spinner), node).into_any_element()
    }
}
