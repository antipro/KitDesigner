use super::super::schema::Node;
use super::shared::{Properties, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder, px,
};
#[allow(unused_imports)]
use gpui_component::alert::Alert;

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let id = node.id.clone();
    let string_property = |key: &str| properties.string(key);
    let bool_property = |key: &str, default: bool| properties.boolean(key, default);
    {
        let message = string_property("message").unwrap_or("Your changes have been saved.");
        let mut alert = match string_property("variant").unwrap_or("info") {
            "success" => Alert::success(id.clone(), message),
            "warning" => Alert::warning(id.clone(), message),
            "error" => Alert::error(id.clone(), message),
            _ => Alert::info(id.clone(), message),
        };
        if let Some(title) = string_property("title") {
            alert = alert.title(title.to_owned());
        }
        alert = alert.visible(bool_property("visible", true));
        if bool_property("banner", false) {
            alert = alert.banner();
        }
        style(alert.w(px(node.props.width.unwrap_or(320.))), node).into_any_element()
    }
}
