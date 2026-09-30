use super::super::schema::Node;
use super::shared::style;
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::{stepper::Stepper, stepper::StepperItem};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let id = node.id.clone();
    Stepper::new(id)
        .selected_index(1)
        .item(StepperItem::new().child("Details"))
        .item(StepperItem::new().child("Review"))
        .item(StepperItem::new().child("Complete"))
        .map(|element| style(element, node))
        .into_any_element()
}
