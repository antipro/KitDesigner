use super::super::schema::Node;
use super::shared::{Properties, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder, px,
};
#[allow(unused_imports)]
use gpui_component::skeleton::Skeleton;

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let bool_property = |key: &str, default: bool| properties.boolean(key, default);
    {
        let mut skeleton = Skeleton::new().w(px(node.props.width.unwrap_or(180.)));
        if bool_property("secondary", false) {
            skeleton = skeleton.secondary();
        }
        skeleton
            .map(|element| style(element, node))
            .into_any_element()
    }
}
