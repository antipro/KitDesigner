use super::{components, schema::*};

pub(crate) fn is_layout_component(name: &str) -> bool {
    components::get(name).is_some_and(|renderer| renderer.accepts_children)
}

pub(crate) fn is_layout_node(node: &Node) -> bool {
    matches!(
        node.component_type,
        ComponentType::Container | ComponentType::Div
    ) || node
        .props
        .component_name
        .as_deref()
        .is_some_and(is_layout_component)
}
