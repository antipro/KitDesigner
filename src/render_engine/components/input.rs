use super::super::schema::Node;
use super::shared::{Properties, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder, px, rgb,
};
#[allow(unused_imports)]
use gpui_component::{StyledExt, label::Label};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let string_property = |key: &str| properties.string(key);
    let bool_property = |key: &str, default: bool| properties.boolean(key, default);
    {
        let disabled = bool_property("disabled", false);
        let value = string_property("value").filter(|value| !value.is_empty());
        let prompt = value
            .or_else(|| string_property("placeholder"))
            .unwrap_or("Enter text…");
        let mut input = div()
            .w_full()
            .px_3()
            .py_2()
            .rounded(px(6.))
            .border_1()
            .border_color(if disabled {
                rgb(0xe2e8f0)
            } else {
                rgb(0xcbd5e1)
            })
            .bg(if disabled {
                rgb(0xf8fafc)
            } else {
                rgb(0xffffff)
            })
            .text_color(if disabled {
                rgb(0x94a3b8)
            } else {
                rgb(0x64748b)
            })
            .child(prompt.to_owned());
        if disabled {
            input = input.opacity(0.65);
        }
        let mut container = div()
            .v_flex()
            .gap_1()
            .w_full()
            .min_w(px(0.))
            .flex_shrink_1();
        if let Some(label) = string_property("label") {
            container = container.child(Label::new(label));
        }
        container
            .child(input)
            .map(|element| style(element, node))
            .into_any_element()
    }
}
