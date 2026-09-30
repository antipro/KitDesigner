use super::super::schema::Node;
use super::shared::{Properties, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, Keystroke, ParentElement, Styled,
    prelude::FluentBuilder,
};
#[allow(unused_imports)]
use gpui_component::kbd::Kbd;

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let string_property = |key: &str| properties.string(key);
    let bool_property = |key: &str, default: bool| properties.boolean(key, default);
    {
        let keystroke = string_property("keystroke").unwrap_or("cmd-s");
        let mut key = Kbd::new(Keystroke::parse(keystroke).unwrap_or_else(|_| {
            Keystroke::parse("cmd-s").expect("the built-in fallback keystroke is valid")
        }));
        if let Some(appearance) = node
            .props
            .component_attributes
            .get("appearance")
            .and_then(serde_json::Value::as_bool)
        {
            key = key.appearance(appearance);
        }
        if bool_property("outline", false) {
            key = key.outline();
        }
        key.map(|element| style(element, node)).into_any_element()
    }
}
