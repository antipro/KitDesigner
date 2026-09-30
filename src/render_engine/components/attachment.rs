use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::{
    attachment::Attachment, attachment::AttachmentContent, attachment::AttachmentDescription,
    attachment::AttachmentTitle,
};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    Attachment::new()
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new("design.sketch"))
                .description(AttachmentDescription::new("4.2 MB · Sketch file")),
        )
        .map(|element| style(element, node))
        .into_any_element()
}
