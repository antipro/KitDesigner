use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::{bubble::Bubble, message::Message, message::MessageContent};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    Message::new()
        .content(MessageContent::new().bubble(Bubble::new().child("Hello there!")))
        .map(|element| style(element, node))
        .into_any_element()
}
