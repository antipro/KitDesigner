use super::{
    catalog::{render_button, render_catalog_component},
    layout::{is_layout_component, is_layout_node, render_layout_node},
    schema::*,
};
use gpui::{
    AnyElement, App, AppContext, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
    rgb,
};
use gpui_component::menu::ContextMenuExt;
use std::rc::Rc;
#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(no_json)]
pub struct DeleteComponent {
    pub node_id: String,
}

pub type NodeClickHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;
#[derive(Clone, Copy)]
pub enum ResizeAxis {
    Horizontal,
    Vertical,
    Both,
}
pub type NodeResizeHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;
#[derive(Clone)]
pub struct ResizePreview {
    pub node_id: String,
    pub width: f32,
    pub height: f32,
    pub offset_x: f32,
    pub offset_y: f32,
}

#[derive(Clone)]
pub enum DraggedComponent {
    Catalog(String),
    Node(String),
}

pub(crate) struct NodeDragPreview {
    label: String,
}
impl gpui::Render for NodeDragPreview {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .px_3()
            .py_2()
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(0x60a5fa))
            .bg(rgb(0xffffff))
            .shadow_md()
            .child(format!("Move {}", self.label))
    }
}

pub type NodeDropHandler = Rc<dyn Fn(&DraggedComponent, &mut Window, &mut App)>;

/// Recursively turns the design schema into GPUI elements.
pub fn render_node(
    node: &Node,
    selected_node_id: &str,
    is_root: bool,
    make_click_handler: &dyn Fn(String) -> NodeClickHandler,
    make_resize_handler: &dyn Fn(String, ResizeAxis) -> NodeResizeHandler,
    make_drop_handler: &dyn Fn(String) -> NodeDropHandler,
    resize_preview: Option<&ResizePreview>,
) -> AnyElement {
    // Build children before parents without nesting GPUI builder stack frames.
    let mut pending = vec![(node, false)];
    let mut rendered = Vec::new();
    while let Some((current, visited)) = pending.pop() {
        if visited {
            let split = rendered.len() - current.children.len();
            let children = rendered.split_off(split);
            rendered.push(render_single_node(
                current,
                children,
                selected_node_id,
                is_root && std::ptr::eq(current, node),
                make_click_handler,
                make_resize_handler,
                make_drop_handler,
                resize_preview,
            ));
        } else {
            pending.push((current, true));
            for child in current.children.iter().rev() {
                pending.push((child, false));
            }
        }
    }
    rendered.pop().expect("root node must render")
}

fn render_single_node(
    node: &Node,
    children: Vec<AnyElement>,
    selected_node_id: &str,
    is_root: bool,
    make_click_handler: &dyn Fn(String) -> NodeClickHandler,
    make_resize_handler: &dyn Fn(String, ResizeAxis) -> NodeResizeHandler,
    make_drop_handler: &dyn Fn(String) -> NodeDropHandler,
    resize_preview: Option<&ResizePreview>,
) -> AnyElement {
    let content = match &node.component_type {
        ComponentType::Container | ComponentType::Div => render_layout_node(node, None, children),
        ComponentType::Button => render_button(node),
        ComponentType::Text => {
            let label = node
                .props
                .label
                .clone()
                .unwrap_or_else(|| "Text".to_owned());
            div().id(node.id.clone()).child(label).into_any_element()
        }
        ComponentType::CatalogComponent => {
            let name = node.props.component_name.as_deref().unwrap_or_default();
            if is_layout_component(name) {
                render_layout_node(node, Some(render_catalog_component(node)), children)
            } else {
                render_catalog_component(node)
            }
        }
    };

    let click_handler = make_click_handler(node.id.clone());
    // Keep the selection overlay in the component's content box. The node
    // wrapper may have designer padding; putting the overlay on that wrapper
    // makes the highlight visibly drift away from the native control.
    let mut content_frame = div()
        .debug_selector({
            let id = node.id.clone();
            move || format!("node-content-{id}")
        })
        .relative()
        .flex_none()
        .child(content);
    if let Some(width) = node.props.width {
        content_frame = content_frame.min_w(px(width));
    }
    if let Some(height) = node.props.height {
        content_frame = content_frame.min_h(px(height));
    }
    let mut wrapper = div()
        .id(format!("node-frame-{}", node.id))
        .debug_selector({
            let id = node.id.clone();
            move || format!("node-frame-{id}")
        })
        .min_w_0()
        .max_w_full()
        .capture_any_mouse_down(move |event, window, cx| click_handler(event, window, cx));
    if !is_root {
        let selected = node.id == selected_node_id;
        let resizing = resize_preview.is_some_and(|preview| preview.node_id == node.id);
        let frame = div()
            .absolute()
            .inset_0()
            .border_1()
            .when(resizing, |this| this.border_dashed())
            .border_color(if selected {
                rgb(0x2563eb)
            } else {
                rgb(0x000000).opacity(0.)
            })
            .when(node.children.is_empty() && !selected, |this| {
                this.hover(|this| this.border_color(rgb(0x94a3b8)))
            });
        content_frame = content_frame.child(frame);
    }
    wrapper = wrapper.child(content_frame);
    if let Some(preview) = resize_preview.filter(|preview| preview.node_id == node.id) {
        wrapper = wrapper.relative().child(
            div()
                .absolute()
                .left(px((preview.offset_x + 12.).max(0.)))
                .top(px((preview.offset_y + 12.).max(0.)))
                .px_1()
                .py(px(2.))
                .rounded(px(3.))
                .bg(rgb(0x1e293b))
                .text_xs()
                .text_color(rgb(0xffffff))
                .child(format!("{:.0} × {:.0}", preview.width, preview.height)),
        );
    }
    if !is_root && node.id == selected_node_id {
        let resize_handle = |axis, id: String| {
            let handler = make_resize_handler(id, axis);
            let handle = div().absolute();
            let handle = match axis {
                ResizeAxis::Horizontal => handle.cursor_ew_resize(),
                ResizeAxis::Vertical => handle.cursor_ns_resize(),
                ResizeAxis::Both => handle.cursor_nwse_resize(),
            };
            handle.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                handler(event, window, cx)
            })
        };
        wrapper = wrapper
            .relative()
            .child(
                resize_handle(ResizeAxis::Horizontal, node.id.clone())
                    .top(px(6.))
                    .bottom(px(6.))
                    .right(px(0.))
                    .w(px(6.)),
            )
            .child(
                resize_handle(ResizeAxis::Vertical, node.id.clone())
                    .left(px(6.))
                    .right(px(6.))
                    .bottom(px(0.))
                    .h(px(6.)),
            )
            .child(
                resize_handle(ResizeAxis::Both, node.id.clone())
                    .right(px(0.))
                    .bottom(px(0.))
                    .size(px(10.)),
            );
    }
    if is_layout_node(node) {
        let drop_handler = make_drop_handler(node.id.clone());
        wrapper = wrapper
            .can_drop(|drag, _, _| drag.is::<DraggedComponent>())
            .drag_over::<DraggedComponent>(|style, _, _, _| {
                style.border_1().border_color(rgb(0x2563eb))
            })
            .on_drop(move |drag: &DraggedComponent, window, cx| drop_handler(drag, window, cx));
    } else {
        let drop_handler = make_drop_handler(node.id.clone());
        wrapper = wrapper
            .can_drop(|drag, _, _| drag.is::<DraggedComponent>())
            .drag_over::<DraggedComponent>(|style, _, _, _| {
                style.border_1().border_color(rgb(0x2563eb))
            })
            .on_drop(move |drag: &DraggedComponent, window, cx| drop_handler(drag, window, cx));
    }
    if !is_root {
        let node_id = node.id.clone();
        let label = node
            .props
            .component_name
            .clone()
            .or_else(|| node.props.label.clone())
            .unwrap_or_else(|| format!("{:?}", node.component_type));
        wrapper = wrapper.on_drag(DraggedComponent::Node(node_id), move |_, _, _, cx| {
            let label = label.clone();
            cx.new(|_| NodeDragPreview { label })
        });
    }
    if let Some(padding) = node.props.padding {
        wrapper = wrapper.p(px(padding));
    }
    if let Some(margin) = node.props.margin {
        wrapper = wrapper.m(px(margin));
    }
    if let Some(color) = node.props.bg_color {
        wrapper = wrapper.bg(rgb(color));
    }
    if let Some(color) = node.props.text_color {
        wrapper = wrapper.text_color(rgb(color));
    }
    if node.props.border_width.is_some_and(|width| width > 0.) {
        wrapper = wrapper.border_1();
    }
    if let Some(color) = node.props.border_color {
        wrapper = wrapper.border_color(rgb(color));
    }
    let numeric_property = |key: &str| {
        node.props
            .component_attributes
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .map(|value| value as f32)
    };
    if let Some(value) = numeric_property("min_width") {
        wrapper = wrapper.min_w(px(value));
    }
    if let Some(value) = numeric_property("max_width") {
        wrapper = wrapper.max_w(px(value));
    }
    if let Some(value) = numeric_property("min_height") {
        wrapper = wrapper.min_h(px(value));
    }
    if let Some(value) = numeric_property("max_height") {
        wrapper = wrapper.max_h(px(value));
    }
    if let Some(value) = numeric_property("font_size") {
        wrapper = wrapper.text_size(px(value));
    }
    if let Some(value) = numeric_property("font_weight") {
        wrapper = wrapper.font_weight(gpui::FontWeight(value));
    }
    if let Some(value) = numeric_property("line_height") {
        wrapper = wrapper.line_height(px(value));
    }
    match node
        .props
        .component_attributes
        .get("font_style")
        .and_then(serde_json::Value::as_str)
    {
        Some("italic") => wrapper = wrapper.italic(),
        Some("normal") => wrapper = wrapper.not_italic(),
        _ => {}
    }
    match node
        .props
        .component_attributes
        .get("text_decoration")
        .and_then(serde_json::Value::as_str)
    {
        Some("underline") => wrapper = wrapper.underline(),
        Some("line_through") => wrapper = wrapper.line_through(),
        Some("none") => wrapper = wrapper.text_decoration_none(),
        _ => {}
    }
    if let Some(value) = node
        .props
        .component_attributes
        .get("font_family")
        .and_then(serde_json::Value::as_str)
    {
        wrapper = wrapper.font_family(value.to_owned());
    }
    if let Some(value) = node
        .props
        .component_attributes
        .get("text_align")
        .and_then(serde_json::Value::as_str)
    {
        wrapper = wrapper.text_align(match value {
            "center" => gpui::TextAlign::Center,
            "right" => gpui::TextAlign::Right,
            _ => gpui::TextAlign::Left,
        });
    }
    if is_root {
        wrapper.into_any_element()
    } else {
        let target_id = node.id.clone();
        wrapper
            .context_menu(move |menu, _, _| {
                menu.menu(
                    "Delete component",
                    Box::new(DeleteComponent {
                        node_id: target_id.clone(),
                    }),
                )
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod visual_regression_tests {
    use super::*;
    use crate::render_engine::{Node, component_specs};
    use gpui::{
        Context, Render, TestAppContext, TestDispatcher, VisualTestContext, Window, div, px, size,
    };
    use std::{fs, rc::Rc};

    struct CatalogGallery {
        design: Node,
    }

    impl Render for CatalogGallery {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let click = |_: String| -> NodeClickHandler { Rc::new(|_, _, _| {}) };
            let resize = |_: String, _: ResizeAxis| -> NodeResizeHandler { Rc::new(|_, _, _| {}) };
            let drop = |_: String| -> NodeDropHandler { Rc::new(|_, _, _| {}) };
            div().size_full().child(render_node(
                &self.design,
                "",
                true,
                &click,
                &resize,
                &drop,
                None,
            ))
        }
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }

    fn escape(value: &str) -> String {
        value
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }

    /// Run with `cargo test render_catalog_gallery_report -- --ignored --nocapture`.
    ///
    /// Windows' GPUI test backend has no pixel renderer, so this writes a
    /// deterministic SVG geometry image plus JSON diagnostics. On a platform
    /// with a headless GPU renderer the same harness can additionally capture
    /// a PNG without changing the gallery or assertions.
    #[test]
    #[ignore]
    fn render_catalog_gallery_report() {
        let names: Vec<String> = component_specs::catalog()
            .components
            .keys()
            .cloned()
            .collect();
        let children = names
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let mut node = Node::catalog_component(format!("visual-{index}"), name.clone());
                node.props.width = Some(240.);
                node.props.height = Some(96.);
                node.props.padding = Some(8.);
                node
            })
            .collect();
        let mut design = Node::container("visual-root", children);
        design.props.width = Some(720.);
        design.props.height = Some(names.len() as f32 * 112. + 32.);
        design.props.padding = Some(16.);
        design.props.gap = Some(16.);
        design.props.flex_direction = Some(FlexDirection::Column);

        let mut test = TestAppContext::build(TestDispatcher::new(0), None);
        test.update(|cx| gpui_component::init(cx));
        let (_, cx) = test.add_window_view(|_, _| CatalogGallery { design });
        cx.simulate_resize(size(px(800.), px(8000.)));
        draw(cx);

        let mut svg = String::from(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"800\" height=\"8000\" viewBox=\"0 0 800 8000\"><rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n",
        );
        let mut diagnostics = Vec::new();
        let mut previous: Option<(f32, f32, String)> = None;
        for (index, name) in names.iter().enumerate() {
            let id = format!("visual-{index}");
            let frame = cx.debug_bounds(Box::leak(format!("node-frame-{id}").into_boxed_str()));
            let content = cx.debug_bounds(Box::leak(format!("node-content-{id}").into_boxed_str()));
            let (Some(frame), Some(content)) = (frame, content) else {
                diagnostics.push(serde_json::json!({"name": name, "status": "missing-bounds"}));
                continue;
            };
            let frame_x = frame.origin.x.as_f32();
            let frame_y = frame.origin.y.as_f32();
            let frame_w = frame.size.width.as_f32();
            let frame_h = frame.size.height.as_f32();
            let content_x = content.origin.x.as_f32();
            let content_y = content.origin.y.as_f32();
            let content_w = content.size.width.as_f32();
            let content_h = content.size.height.as_f32();
            let overlap =
                previous.is_some_and(|(_, previous_bottom, _)| frame_y < previous_bottom - 0.5);
            let status = if overlap { "overlap" } else { "ok" };
            svg.push_str(&format!(
                "<rect x=\"{frame_x}\" y=\"{frame_y}\" width=\"{frame_w}\" height=\"{frame_h}\" fill=\"none\" stroke=\"#2563eb\"/><rect x=\"{content_x}\" y=\"{content_y}\" width=\"{content_w}\" height=\"{content_h}\" fill=\"none\" stroke=\"#dc2626\" stroke-dasharray=\"4 3\"/><text x=\"{}\" y=\"{}\" font-size=\"11\">{}</text>\n",
                frame_x + 4.,
                frame_y + 14.,
                escape(&format!("{name} [{status}]")),
            ));
            diagnostics.push(serde_json::json!({
                "name": name,
                "frame": {"x": frame_x, "y": frame_y, "width": frame_w, "height": frame_h},
                "content": {"x": content_x, "y": content_y, "width": content_w, "height": content_h},
                "overlap": overlap,
            }));
            previous = Some((frame_y, frame_y + frame_h, name.clone()));
        }
        svg.push_str("</svg>\n");
        let output = std::path::Path::new("target/catalog-visual");
        fs::create_dir_all(output).unwrap();
        fs::write(output.join("catalog-gallery.svg"), svg).unwrap();
        fs::write(
            output.join("catalog-gallery.json"),
            serde_json::to_string_pretty(&diagnostics).unwrap(),
        )
        .unwrap();
        assert!(
            !diagnostics.iter().any(|item| item["overlap"] == true),
            "catalog gallery contains overlapping component frames; see target/catalog-visual/catalog-gallery.json"
        );
    }
}
