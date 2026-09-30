use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder, px, rgb,
};
#[allow(unused_imports)]
use gpui_component::{StyledExt, h_flex, label::Label};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let id = node.id.clone();
    div()
        .v_flex()
        .gap_2()
        .child(Label::new("Monthly activity"))
        .child(
            h_flex().h(px(76.)).items_end().gap_2().children(
                [28., 52., 40., 68., 46., 60., 34.]
                    .into_iter()
                    .enumerate()
                    .map(|(index, height)| {
                        div()
                            .id(format!("{id}-bar-{index}"))
                            .w(px(16.))
                            .h(px(height))
                            .rounded(px(3.))
                            .bg(rgb(0x6366f1))
                    }),
            ),
        )
        .map(|element| style(element, node))
        .into_any_element()
}
