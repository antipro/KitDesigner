use super::{components, layout::is_layout_node, schema::*};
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
        ComponentType::Container | ComponentType::Div => components::render("Div", node, children),
        ComponentType::Button => components::render("Button", node, children),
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
            components::render(name, node, children)
        }
    };

    let click_handler = make_click_handler(node.id.clone());
    // The component owns its painted box. Editor chrome measures that box;
    // it must not reapply width, height, padding, borders or clipping.
    let mut content_frame = div()
        .debug_selector({
            let id = node.id.clone();
            move || format!("node-content-{id}")
        })
        .relative()
        .flex_none()
        .child(content);
    let mut wrapper = div()
        .id(format!("node-frame-{}", node.id))
        .debug_selector({
            let id = node.id.clone();
            move || format!("node-frame-{id}")
        })
        .min_w_0()
        .max_w_full()
        .flex()
        .flex_col()
        .items_start()
        .flex_none()
        .capture_any_mouse_down(move |event, window, cx| click_handler(event, window, cx));
    if !is_root {
        let selected = node.id == selected_node_id;
        let resizing = resize_preview.is_some_and(|preview| preview.node_id == node.id);
        let frame = div()
            .debug_selector({
                let id = node.id.clone();
                move || format!("node-selection-{id}")
            })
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
    if let Some(preview) = resize_preview.filter(|preview| preview.node_id == node.id) {
        content_frame = content_frame.child(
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
        content_frame = content_frame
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
    if !is_root {
        let target_id = node.id.clone();
        // Paint the menu trigger before descendants so their right-click
        // handlers run first during bubbling. The trigger is layout-neutral.
        wrapper = wrapper.relative().child(
            div()
                .id(format!("node-menu-{}", node.id))
                .absolute()
                .inset_0()
                .context_menu(move |menu, _, _| {
                    #[cfg(test)]
                    OPENED_NODE_MENUS.with(|menus| menus.borrow_mut().push(target_id.clone()));
                    menu.menu(
                        "Delete component",
                        Box::new(DeleteComponent {
                            node_id: target_id.clone(),
                        }),
                    )
                }),
        );
        wrapper = wrapper.on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation());
    }
    wrapper = wrapper.child(content_frame);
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
    if let Some(margin) = node.props.margin {
        wrapper = wrapper.m(px(margin));
    }
    wrapper.into_any_element()
}

#[cfg(test)]
thread_local! {
    static OPENED_NODE_MENUS: std::cell::RefCell<Vec<String>> = Default::default();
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

    #[test]
    fn component_owned_boxes_preserve_size_padding_and_flex_gap() {
        let mut test = TestAppContext::build(TestDispatcher::new(0), None);
        test.update(gpui_component::init);
        let mut nodes = Vec::new();
        for (name, width, height) in [
            ("Textarea", 240., 64.),
            ("Alert", 200., 80.),
            ("Button", 120., 36.),
        ] {
            let mut node = Node::catalog_component(name, name);
            node.props.width = Some(width);
            node.props.height = Some(height);
            node.props.padding = Some(8.);
            node.props.margin = Some(3.);
            nodes.push(node);
        }
        let mut design = Node::container("root", nodes);
        design.props.width = Some(480.);
        design.props.height = Some(160.);
        design.props.gap = Some(12.);
        let (_, cx) = test.add_window_view(|_, _| CatalogGallery { design });
        cx.simulate_resize(size(px(800.), px(800.)));
        draw(cx);
        let mut bottom = None;
        for (name, width, height) in [
            ("Textarea", 240., 64.),
            ("Alert", 200., 80.),
            ("Button", 120., 36.),
        ] {
            let (content_selector, selection_selector) = match name {
                "Textarea" => ("node-content-Textarea", "node-selection-Textarea"),
                "Alert" => ("node-content-Alert", "node-selection-Alert"),
                _ => ("node-content-Button", "node-selection-Button"),
            };
            let bounds = cx.debug_bounds(content_selector).unwrap();
            let outline = cx.debug_bounds(selection_selector).unwrap();
            assert_eq!(
                bounds, outline,
                "{name}: selection must follow measured component box"
            );
            assert_eq!(
                bounds.size,
                size(px(width), px(height)),
                "{name}: padding must not be added twice"
            );
            if let Some(bottom) = bottom {
                assert!(
                    bounds.origin.y >= bottom + px(12.),
                    "{name}: flex siblings overlap"
                );
            }
            bottom = Some(bounds.origin.y + bounds.size.height);
        }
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

    #[test]
    fn right_click_nested_node_does_not_open_ancestor_menus() {
        for (selector, expected) in [
            ("node-content-nested-button", "nested-button"),
            ("node-content-parent", "parent"),
        ] {
            OPENED_NODE_MENUS.with(|menus| menus.borrow_mut().clear());
            let mut test = TestAppContext::build(TestDispatcher::new(0), None);
            test.update(gpui_component::init);
            let mut button = Node::button("nested-button", "Right click");
            button.props.width = Some(120.);
            button.props.height = Some(36.);
            let mut parent = Node::container("parent", vec![button]);
            parent.props.padding = Some(24.);
            let design = Node::container("root", vec![parent]);
            let (_, cx) = test.add_window_view(|window, cx| {
                let gallery = cx.new(|_| CatalogGallery { design });
                gpui_component::Root::new(gallery, window, cx)
            });
            draw(cx);
            let bounds = cx.debug_bounds(selector).unwrap();
            let point = bounds.origin + gpui::point(px(10.), px(10.));
            cx.simulate_mouse_move(point, None, Default::default());
            cx.simulate_mouse_down(point, MouseButton::Right, Default::default());
            cx.simulate_mouse_up(point, MouseButton::Right, Default::default());
            draw(cx);
            // Check menu creation directly: headless drawing alone does not
            // reproduce the desktop accessibility panic reliably.
            let focus = cx.update(|window, cx| window.focused(cx));
            assert!(focus.is_some(), "the target menu must actually open");
            OPENED_NODE_MENUS.with(|menus| {
                assert_eq!(&*menus.borrow(), &[expected.to_owned()]);
            });
            draw(cx);
            assert_eq!(cx.update(|window, cx| window.focused(cx)), focus);
        }
    }

    #[test]
    fn registered_containers_render_their_supplied_children() {
        for renderer in components::RENDERERS.iter().filter(|r| r.accepts_children) {
            let mut test = TestAppContext::build(TestDispatcher::new(0), None);
            test.update(gpui_component::init);
            let mut parent = Node::catalog_component("parent", renderer.name);
            parent.props.width = Some(480.);
            parent.props.height = Some(200.);
            parent.props.padding = Some(8.);
            let mut child = Node::button("child", "Nested");
            child.props.width = Some(120.);
            child.props.height = Some(36.);
            parent.children.push(child);
            let design = Node::container("root", vec![parent]);
            let (_, cx) = test.add_window_view(|_, _| CatalogGallery { design });
            cx.simulate_resize(size(px(800.), px(800.)));
            draw(cx);
            let child = cx
                .debug_bounds("node-content-child")
                .unwrap_or_else(|| panic!("{} discarded its child", renderer.name));
            assert_eq!(
                child.size,
                size(px(120.), px(36.)),
                "{} altered its child's size",
                renderer.name
            );
        }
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
