use crate::i18n::tr;
use gxml_render::{DecorateInfo, GxmlNode, NodeDecorator, style::apply_margin};
use gpui_kit::component::{
    IconName,
    menu::{ContextMenuExt as _, PopupMenu},
};
use gpui_kit::{
    Action, AnyElement, App, AppContext as _, BorderStyle, Bounds, Context, Corners, Edges,
    FocusHandle, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement as _, Pixels, Render, SharedString, StatefulInteractiveElement as _, Styled,
    TextAlign, TextRun, Window, canvas, div, fill, point, prelude::FluentBuilder as _, px, quad,
    rgb, size,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = kit_designer, no_json)]
pub struct DeleteNodeAction {
    pub uid: u64,
}

#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = kit_designer, no_json)]
pub struct DuplicateNodeAction {
    pub uid: u64,
}

#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = kit_designer, no_json)]
pub struct WrapNodeAction {
    pub uid: u64,
    pub wrapper: String,
}

#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = kit_designer, no_json)]
pub struct MoveSiblingAction {
    pub uid: u64,
    pub delta: isize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeAxis {
    Horizontal,
    Vertical,
    Both,
}

#[derive(Clone, Debug)]
pub struct ResizePreview {
    pub uid: u64,
    pub width: f32,
    pub height: f32,
    pub offset_x: f32,
    pub offset_y: f32,
}

/// Payload carried during GPUI drag-and-drop onto the canvas or hierarchy tree.
#[derive(Clone, Debug)]
pub enum DraggedItem {
    Palette(String),
    Node(u64),
}

struct DragBadge {
    label: String,
}

impl Render for DragBadge {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2p5()
            .py_1()
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(0x2563eb))
            .bg(rgb(0xffffff))
            .text_color(rgb(0x0f172a))
            .text_xs()
            .shadow_md()
            .child(self.label.clone())
    }
}

pub type SelectCallback = Rc<dyn Fn(u64, &mut Window, &mut App)>;
pub type DropCallback = Rc<dyn Fn(&DraggedItem, u64, &mut Window, &mut App)>;
pub type ResizeStartCallback = Rc<dyn Fn(u64, ResizeAxis, &MouseDownEvent, &mut Window, &mut App)>;

/// SceneBuilder-style designer decorator wrapping real rendered `gpui-kit` widgets
/// with selection outlines, tag badges, resize handles, drag/drop targets, and context menus.
pub struct DesignerDecorator {
    pub selected_uid: u64,
    pub resize_preview: Option<ResizePreview>,
    pub on_select: SelectCallback,
    pub on_drop: DropCallback,
    pub on_resize_start: ResizeStartCallback,
    pub action_context: FocusHandle,
    pub pending_select: Rc<Cell<Option<u64>>>,
    pub select_scheduled: Rc<Cell<bool>>,
    pub hovered_drop_container: Rc<Cell<Option<u64>>>,
    pub drag_item_active: Rc<Cell<bool>>,
    pub hovering_inside_drag_source: Rc<Cell<bool>>,
    pub node_bounds: Rc<RefCell<HashMap<u64, Bounds<Pixels>>>>,
}

impl DesignerDecorator {
    pub fn new(
        selected_uid: u64,
        resize_preview: Option<ResizePreview>,
        on_select: SelectCallback,
        on_drop: DropCallback,
        on_resize_start: ResizeStartCallback,
        action_context: FocusHandle,
    ) -> Self {
        Self {
            selected_uid,
            resize_preview,
            on_select,
            on_drop,
            on_resize_start,
            action_context,
            pending_select: Rc::new(Cell::new(None)),
            select_scheduled: Rc::new(Cell::new(false)),
            hovered_drop_container: Rc::new(Cell::new(None)),
            drag_item_active: Rc::new(Cell::new(false)),
            hovering_inside_drag_source: Rc::new(Cell::new(false)),
            node_bounds: Rc::new(RefCell::new(HashMap::new())),
        }
    }
}

pub fn populate_context_menu(
    uid: u64,
    action_context: FocusHandle,
    menu: PopupMenu,
) -> PopupMenu {
    menu.action_context(action_context)
        .menu_with_icon(
            tr("ctx.duplicate"),
            IconName::Copy,
            Box::new(DuplicateNodeAction { uid }),
        )
        .separator()
        .menu(
            tr("ctx.wrap_vstack"),
            Box::new(WrapNodeAction {
                uid,
                wrapper: "VStack".to_owned(),
            }),
        )
        .menu(
            tr("ctx.wrap_hstack"),
            Box::new(WrapNodeAction {
                uid,
                wrapper: "HStack".to_owned(),
            }),
        )
        .menu(
            tr("ctx.wrap_groupbox"),
            Box::new(WrapNodeAction {
                uid,
                wrapper: "GroupBox".to_owned(),
            }),
        )
        .separator()
        .menu_with_icon(
            tr("ctx.move_up"),
            IconName::ArrowUp,
            Box::new(MoveSiblingAction { uid, delta: -1 }),
        )
        .menu_with_icon(
            tr("ctx.move_down"),
            IconName::ArrowDown,
            Box::new(MoveSiblingAction { uid, delta: 1 }),
        )
        .separator()
        .menu_with_icon(
            tr("ctx.delete"),
            IconName::Delete,
            Box::new(DeleteNodeAction { uid }),
        )
}

fn apply_outer_sizing<T: Styled>(mut frame: T, node: &GxmlNode, is_root: bool) -> T {
    if is_root {
        return frame.size_full();
    }
    let w_full = matches!(
        node.attr_any(&["w", "width"]).map(str::trim),
        Some("full" | "100%")
    );
    let h_full = matches!(
        node.attr_any(&["h", "height"]).map(str::trim),
        Some("full" | "100%")
    );
    if w_full {
        frame = frame.w_full();
        if node.attr_any(&["min_w", "min_width"]).is_none() {
            frame = frame.min_w_0();
        }
    }
    if h_full {
        frame = frame.h_full();
        if node.attr_any(&["min_h", "min_height"]).is_none() {
            frame = frame.min_h_0();
        }
    }
    if node.attr_bool(&["flex_1"]).unwrap_or(false) {
        frame = frame.flex_1();
        if node.attr_any(&["min_w", "min_width"]).is_none() {
            frame = frame.min_w_0();
        }
        if node.attr_any(&["min_h", "min_height"]).is_none() {
            frame = frame.min_h_0();
        }
    }
    if node.attr_bool(&["flex_none"]).unwrap_or(false) {
        frame = frame.flex_none();
    }
    if node.attr_bool(&["flex_shrink_0"]).unwrap_or(false) {
        frame = frame.flex_shrink_0();
    }
    if node.attr_bool(&["flex_grow"]).unwrap_or(false) {
        frame = frame.flex_grow(1.0);
    }
    frame
}

fn apply_inner_sizing<T: Styled>(mut frame: T, node: &GxmlNode, is_root: bool) -> T {
    if is_root || node.attr_bool(&["flex_1"]).unwrap_or(false) {
        return frame.size_full().min_w_0().min_h_0();
    }
    let w_full = matches!(
        node.attr_any(&["w", "width"]).map(str::trim),
        Some("full" | "100%")
    );
    let h_full = matches!(
        node.attr_any(&["h", "height"]).map(str::trim),
        Some("full" | "100%")
    );
    if w_full {
        frame = frame.w_full().min_w_0();
    }
    if h_full {
        frame = frame.h_full().min_h_0();
    }
    frame
}

impl NodeDecorator for DesignerDecorator {
    fn decorate(
        &self,
        element: AnyElement,
        info: DecorateInfo<'_>,
        _window: &mut Window,
        _cx: &mut App,
    ) -> AnyElement {
        let uid = info.node.uid;
        let selected = uid == self.selected_uid;
        let is_root = info.is_root;

        let is_container = gxml_render::components::accepts_children(&info.node.tag);
        let mut content_frame = apply_inner_sizing(
            div()
                .flex()
                .flex_col()
                .debug_selector(move || format!("designer-content-{uid}"))
                .relative(),
            info.node,
            is_root,
        );

        {
            let hovered_drop_container = self.hovered_drop_container.clone();
            let drag_item_active = self.drag_item_active.clone();
            let hovering_inside_drag_source = self.hovering_inside_drag_source.clone();
            let node_bounds = self.node_bounds.clone();
            content_frame = content_frame.child(
                canvas(
                    move |bounds, window, cx| {
                        if is_root {
                            hovered_drop_container.set(None);
                            drag_item_active.set(false);
                            hovering_inside_drag_source.set(false);
                            node_bounds.borrow_mut().clear();
                        }
                        if cx.has_active_drag() {
                            node_bounds.borrow_mut().insert(uid, bounds);
                            if is_container
                                && bounds.contains(&window.mouse_position())
                                && window.content_mask().bounds.contains(&window.mouse_position())
                            {
                                hovered_drop_container.set(Some(uid));
                            }
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            );
        }

        content_frame = content_frame.child(element);

        if !is_root && !info.has_decorated_children {
            let drag_label = format!("Move {}", info.node.display_title());
            content_frame = content_frame.child(
                div()
                    .id(format!("designer-shield-{uid}"))
                    .absolute()
                    .inset_0()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_drag(DraggedItem::Node(uid), move |_, _, _, cx| {
                        let label = drag_label.clone();
                        cx.new(|_| DragBadge { label })
                    }),
            );
        }

        if !is_root {
            let resizing = self
                .resize_preview
                .as_ref()
                .is_some_and(|preview| preview.uid == uid);
            let outline = div()
                .debug_selector(move || format!("designer-selection-{uid}"))
                .absolute()
                .inset_0()
                .border_1()
                .when(resizing, |this| this.border_dashed())
                .border_color(if selected {
                    rgb(0x2563eb)
                } else {
                    rgb(0x000000).opacity(0.)
                })
                .when(!selected, |this| {
                    this.hover(|s| s.border_color(rgb(0x94a3b8)))
                });
            content_frame = content_frame.child(outline);
        } else if selected {
            content_frame = content_frame.child(
                div()
                    .absolute()
                    .inset_0()
                    .border_1()
                    .border_dashed()
                    .border_color(rgb(0x60a5fa)),
            );
        }

        if is_container {
            let hovered_drop_for_paint = self.hovered_drop_container.clone();
            let drag_active_for_paint = self.drag_item_active.clone();
            let inside_source_for_paint = self.hovering_inside_drag_source.clone();
            let node_bounds_for_paint = self.node_bounds.clone();
            let container_label: SharedString = info.node.display_title().into();
            let first_child_uid = info.node.children.first().map(|c| c.uid);
            let last_child_uid = info.node.children.last().map(|c| c.uid);
            let canonical_tag = gxml_render::ast::canonical_tag_name(&info.node.tag);
            let explicit_axis = info
                .node
                .attr_any(&["flex_direction", "direction", "layout", "axis"])
                .map(str::trim);
            let is_horizontal_tag = matches!(
                canonical_tag,
                "HStack"
                    | "Toolbar"
                    | "TitleBar"
                    | "StatusBar"
                    | "TabBar"
                    | "Breadcrumb"
                    | "Stepper"
                    | "ButtonGroup"
                    | "ToggleGroup"
                    | "InputGroup"
                    | "InputGroupAddon"
                    | "AvatarGroup"
                    | "TableRow"
                    | "GridLayout"
            );
            let is_horizontal_hint = match explicit_axis {
                Some("row" | "horizontal") => Some(true),
                Some("column" | "vertical") => Some(false),
                _ if is_horizontal_tag => Some(true),
                _ => None,
            };
            content_frame = content_frame.child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        if cx.has_active_drag()
                            && drag_active_for_paint.get()
                            && !inside_source_for_paint.get()
                            && hovered_drop_for_paint.get() == Some(uid)
                            && bounds.size.width > px(0.)
                            && bounds.size.height > px(0.)
                        {
                            let inset = if bounds.size.width > px(8.) && bounds.size.height > px(8.)
                            {
                                px(2.)
                            } else {
                                px(0.)
                            };
                            let square_bounds = Bounds::new(
                                bounds.origin + point(inset, inset),
                                bounds.size - size(inset * 2., inset * 2.),
                            );
                            let accent = rgb(0x2563eb);
                            window.paint_quad(quad(
                                square_bounds,
                                Corners::all(px(4.)),
                                accent.opacity(0.06),
                                Edges::all(px(1.5)),
                                accent,
                                BorderStyle::Dashed,
                            ));

                            // Target container label pill (Type #id)
                            let font_size = px(11.);
                            let line_height = px(14.);
                            let run = TextRun {
                                len: container_label.len(),
                                font: window.text_style().font(),
                                color: rgb(0xffffff).into(),
                                background_color: None,
                                underline: None,
                                strikethrough: None,
                            };
                            let shaped = window.text_system().shape_line(
                                container_label.clone(),
                                font_size,
                                &[run],
                                None,
                            );
                            let pad_x = px(6.);
                            let pad_y = px(2.);
                            let pill_w =
                                (shaped.width + pad_x * 2.).min(square_bounds.size.width - px(8.));
                            let pill_h = line_height + pad_y * 2.;
                            if pill_w > px(12.) && square_bounds.size.height > px(12.) {
                                let pill_origin = if !is_root
                                    && square_bounds.origin.y > pill_h + px(4.)
                                {
                                    square_bounds.origin + point(px(0.), -(pill_h + px(2.)))
                                } else {
                                    square_bounds.origin + point(px(4.), px(4.))
                                };
                                window.paint_quad(quad(
                                    Bounds::new(pill_origin, size(pill_w, pill_h)),
                                    Corners::all(px(3.)),
                                    accent,
                                    Edges::default(),
                                    accent,
                                    BorderStyle::Solid,
                                ));
                                let _ = shaped.paint(
                                    pill_origin + point(pad_x, pad_y),
                                    line_height,
                                    TextAlign::Left,
                                    None,
                                    window,
                                    cx,
                                );
                            }

                            // Insertion caret line at the end of children in the container
                            let bounds_map = node_bounds_for_paint.borrow();
                            let first_child_bounds =
                                first_child_uid.and_then(|cid| bounds_map.get(&cid).copied());
                            let last_child_bounds =
                                last_child_uid.and_then(|cid| bounds_map.get(&cid).copied());
                            let is_horizontal = is_horizontal_hint.unwrap_or_else(|| {
                                match (first_child_bounds, last_child_bounds) {
                                    (Some(fb), Some(lb)) if first_child_uid != last_child_uid => {
                                        (lb.origin.y - fb.origin.y).abs() <= px(4.)
                                            && lb.origin.x > fb.origin.x + px(4.)
                                    }
                                    _ => false,
                                }
                            });
                            if is_horizontal {
                                let caret_x = match last_child_bounds {
                                    Some(cb) => (cb.origin.x + cb.size.width + px(4.)).min(
                                        square_bounds.origin.x + square_bounds.size.width - px(6.),
                                    ),
                                    None => square_bounds.origin.x + px(10.),
                                };
                                let caret_y = match last_child_bounds {
                                    Some(cb) => cb.origin.y.max(square_bounds.origin.y + px(4.)),
                                    None => square_bounds.origin.y + px(6.),
                                };
                                let caret_h = match last_child_bounds {
                                    Some(cb) => cb
                                        .size
                                        .height
                                        .min(square_bounds.size.height - px(8.))
                                        .max(px(14.)),
                                    None => (square_bounds.size.height - px(12.)).max(px(12.)),
                                };
                                window.paint_quad(quad(
                                    Bounds::new(point(caret_x, caret_y), size(px(2.5), caret_h)),
                                    Corners::all(px(1.25)),
                                    accent,
                                    Edges::default(),
                                    accent,
                                    BorderStyle::Solid,
                                ));
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(caret_x - px(1.75), caret_y - px(2.)),
                                        size(px(6.), px(6.)),
                                    ),
                                    accent,
                                ));
                            } else {
                                let caret_x = square_bounds.origin.x + px(8.);
                                let caret_w = (square_bounds.size.width - px(16.)).max(px(16.));
                                let caret_y = match last_child_bounds {
                                    Some(cb) => (cb.origin.y + cb.size.height + px(4.)).min(
                                        square_bounds.origin.y
                                            + square_bounds.size.height
                                            - px(6.),
                                    ),
                                    None => (square_bounds.origin.y + px(26.)).min(
                                        square_bounds.origin.y
                                            + square_bounds.size.height
                                            - px(6.),
                                    ),
                                };
                                window.paint_quad(quad(
                                    Bounds::new(point(caret_x, caret_y), size(caret_w, px(2.5))),
                                    Corners::all(px(1.25)),
                                    accent,
                                    Edges::default(),
                                    accent,
                                    BorderStyle::Solid,
                                ));
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(caret_x - px(2.), caret_y - px(1.75)),
                                        size(px(6.), px(6.)),
                                    ),
                                    accent,
                                ));
                            }
                        }
                    },
                )
                .absolute()
                .inset_0(),
            );
        }

        if selected && !is_root {
            let tag_badge = info.node.display_title();
            content_frame = content_frame.child(
                div()
                    .absolute()
                    .top(px(-18.))
                    .left(px(0.))
                    .px_1p5()
                    .py(px(1.))
                    .rounded(px(3.))
                    .bg(rgb(0x2563eb))
                    .text_color(rgb(0xffffff))
                    .text_xs()
                    .whitespace_nowrap()
                    .child(tag_badge),
            );
        }

        if let Some(preview) = self.resize_preview.as_ref().filter(|p| p.uid == uid) {
            content_frame = content_frame.child(
                div()
                    .absolute()
                    .left(px((preview.offset_x + 12.).max(0.)))
                    .top(px((preview.offset_y + 12.).max(0.)))
                    .px_1p5()
                    .py(px(2.))
                    .rounded(px(4.))
                    .bg(rgb(0x0f172a))
                    .text_xs()
                    .text_color(rgb(0xffffff))
                    .whitespace_nowrap()
                    .child(format!("{:.0} × {:.0}", preview.width, preview.height)),
            );
        }

        if selected && !is_root {
            let on_resize = self.on_resize_start.clone();
            let pending_resize = self.pending_select.clone();
            let make_handle = |axis: ResizeAxis| {
                let cb = on_resize.clone();
                let pending = pending_resize.clone();
                let handle = div().absolute();
                let handle = match axis {
                    ResizeAxis::Horizontal => handle.cursor_ew_resize(),
                    ResizeAxis::Vertical => handle.cursor_ns_resize(),
                    ResizeAxis::Both => handle.cursor_nwse_resize(),
                };
                handle.capture_any_mouse_down(move |event, window, cx| {
                    if event.button == MouseButton::Left {
                        pending.set(None);
                        cx.stop_propagation();
                        cb(uid, axis, event, window, cx);
                    }
                })
            };
            content_frame = content_frame
                .child(
                    make_handle(ResizeAxis::Horizontal)
                        .top(px(4.))
                        .bottom(px(4.))
                        .right(px(-2.))
                        .w(px(6.)),
                )
                .child(
                    make_handle(ResizeAxis::Vertical)
                        .left(px(4.))
                        .right(px(4.))
                        .bottom(px(-2.))
                        .h(px(6.)),
                )
                .child(
                    make_handle(ResizeAxis::Both)
                        .right(px(-3.))
                        .bottom(px(-3.))
                        .size(px(10.))
                        .rounded(px(2.))
                        .bg(rgb(0x2563eb)),
                );
        }

        let on_select = self.on_select.clone();
        let on_drop = self.on_drop.clone();
        let pending_select = self.pending_select.clone();
        let select_scheduled = self.select_scheduled.clone();

        let mut wrapper = apply_outer_sizing(
            div()
                .flex()
                .flex_col()
                .id(format!("designer-frame-{uid}"))
                .debug_selector(move || format!("designer-frame-{uid}"))
                .relative(),
            info.node,
            is_root,
        )
        .capture_any_mouse_down(move |event, window, cx| {
            if event.button == MouseButton::Left {
                // Capture runs top-down (parent -> child -> grandchild). Letting it
                // continue ensures the deepest hovered decorated component wins.
                pending_select.set(Some(uid));
                if !select_scheduled.replace(true) {
                    let pending_commit = pending_select.clone();
                    let scheduled_reset = select_scheduled.clone();
                    let on_select = on_select.clone();
                    window.defer(cx, move |window, cx| {
                        scheduled_reset.set(false);
                        if let Some(target_uid) = pending_commit.take() {
                            on_select(target_uid, window, cx);
                        }
                    });
                }
            }
        })
            .can_drop(|drag, _, _| drag.is::<DraggedItem>())
            .drag_over::<DraggedItem>({
                let drag_item_active = self.drag_item_active.clone();
                let hovering_inside_drag_source = self.hovering_inside_drag_source.clone();
                move |style, drag, _, _| {
                    drag_item_active.set(true);
                    if let DraggedItem::Node(source_uid) = drag
                        && *source_uid == uid
                    {
                        hovering_inside_drag_source.set(true);
                    }
                    style
                }
            })
            .on_drop(move |drag: &DraggedItem, window, cx| {
                on_drop(drag, uid, window, cx);
            });

        if !is_root && info.has_decorated_children {
            let drag_label = format!("Move {}", info.node.display_title());
            wrapper = wrapper.on_drag(DraggedItem::Node(uid), move |_, _, _, cx| {
                let label = drag_label.clone();
                cx.new(|_| DragBadge { label })
            });
        }

        let wrapper = apply_margin(wrapper.child(content_frame), info.node);
        if !is_root {
            let action_context = self.action_context.clone();
            wrapper
                .context_menu(move |menu, _, _| {
                    populate_context_menu(uid, action_context.clone(), menu)
                })
                .into_any_element()
        } else {
            wrapper.into_any_element()
        }
    }
}

pub fn default_resize_bounds(node: &GxmlNode) -> (Pixels, Pixels) {
    let w = node.attr_f32(&["w", "width"]).unwrap_or(200.0);
    let h = node.attr_f32(&["h", "height"]).unwrap_or(44.0);
    (px(w), px(h))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gxml_render::GxmlRuntime;
    use gpui_kit::{
        AnyWindowHandle, App, Bounds, Entity, Render, Size, TestAppContext,
        test::TestWindowExt as _,
    };
    use std::cell::RefCell;

    fn open_test_window<V: Render>(
        cx: &mut TestAppContext,
        win_size: Size<Pixels>,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) -> (AnyWindowHandle, Entity<V>) {
        let mut content = None;
        let window = cx.open_window(win_size, |window, cx| {
            let view = build(window, cx);
            content = Some(view.clone());
            gpui_kit::base::Root::new(view, window, cx)
        });
        (window.into(), content.expect("window builder should run"))
    }

    struct DragTestView {
        runtime: GxmlRuntime,
        hovered_drop_container: Rc<Cell<Option<u64>>>,
        drag_item_active: Rc<Cell<bool>>,
        hovering_inside_drag_source: Rc<Cell<bool>>,
        node_bounds: Rc<RefCell<HashMap<u64, Bounds<Pixels>>>>,
        dropped: Rc<RefCell<Option<(DraggedItem, u64)>>>,
        drag_payload: Rc<RefCell<DraggedItem>>,
    }

    impl Render for DragTestView {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let decorator = DesignerDecorator::new(
                0,
                None,
                Rc::new(|_, _, _| {}),
                {
                    let dropped = self.dropped.clone();
                    Rc::new(move |drag, target_uid, _, _| {
                        *dropped.borrow_mut() = Some((drag.clone(), target_uid));
                    })
                },
                Rc::new(|_, _, _, _, _| {}),
                cx.focus_handle(),
            );
            self.hovered_drop_container = decorator.hovered_drop_container.clone();
            self.drag_item_active = decorator.drag_item_active.clone();
            self.hovering_inside_drag_source = decorator.hovering_inside_drag_source.clone();
            self.node_bounds = decorator.node_bounds.clone();

            let canvas_el = self.runtime.render_with(false, false, &decorator, window, cx);
            let payload = self.drag_payload.borrow().clone();

            div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("test-drag-source")
                        .w(px(120.))
                        .h(px(32.))
                        .on_drag(payload, |_, _, _, cx| {
                            cx.new(|_| DragBadge {
                                label: "Drag".to_owned(),
                            })
                        }),
                )
                .child(div().flex_1().size_full().child(canvas_el))
        }
    }

    #[gpui_kit::test]
    fn dotted_square_targets_innermost_container_and_skips_drag_source(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let xml = r#"<Gxml version="1">
            <VStack id="root" w="full" h="full" p="24" gap="16">
                <GroupBox id="box" title="Target" w="240" h="160">
                    <Button id="btn" label="Click" />
                </GroupBox>
            </VStack>
        </Gxml>"#;
        let runtime = GxmlRuntime::from_str(xml).expect("parse test xml");
        let root_uid = runtime.document.root.uid;
        let box_uid = runtime.document.root.find_by_id("box").unwrap().uid;
        let btn_uid = runtime.document.root.find_by_id("btn").unwrap().uid;
        let dropped = Rc::new(RefCell::new(None));
        let drag_payload = Rc::new(RefCell::new(DraggedItem::Palette("Label".to_owned())));

        let (handle, view) = open_test_window(cx, gpui_kit::size(px(600.), px(480.)), |_, cx| {
            cx.new(|_| DragTestView {
                runtime,
                hovered_drop_container: Rc::new(Cell::new(None)),
                drag_item_active: Rc::new(Cell::new(false)),
                hovering_inside_drag_source: Rc::new(Cell::new(false)),
                node_bounds: Rc::new(RefCell::new(HashMap::new())),
                dropped: dropped.clone(),
                drag_payload: drag_payload.clone(),
            })
        });

        let mut vcx = gpui_kit::VisualTestContext::from_window(handle, cx);
        vcx.run_until_parked();

        let box_sel: &'static str = format!("designer-frame-{box_uid}").leak();
        let box_bounds = vcx.debug_bounds(box_sel).expect("box bounds");
        let root_sel: &'static str = format!("designer-frame-{root_uid}").leak();
        let root_bounds = vcx.debug_bounds(root_sel).expect("root bounds");

        // Start dragging from test-drag-source.
        let src_pos = gpui_kit::point(px(20.), px(16.));
        vcx.simulate_mouse_move(src_pos, None, gpui_kit::Modifiers::none());
        vcx.simulate_mouse_down(src_pos, MouseButton::Left, gpui_kit::Modifiers::none());
        vcx.simulate_mouse_move(
            gpui_kit::point(px(34.), px(16.)),
            Some(MouseButton::Left),
            gpui_kit::Modifiers::none(),
        );
        vcx.run_until_parked();
        assert!(vcx.read(|cx| cx.has_active_drag()));

        // Move over the GroupBox container: innermost container should be box_uid, not root_uid.
        let box_pos = box_bounds.center();
        vcx.simulate_mouse_move(box_pos, Some(MouseButton::Left), gpui_kit::Modifiers::none());
        vcx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();
        vcx.read(|cx| {
            let v = view.read(cx);
            assert_eq!(
                v.hovered_drop_container.get(),
                Some(box_uid),
                "expected box_uid={box_uid} (root_uid={root_uid}, box_bounds={box_bounds:?}, root_bounds={root_bounds:?}, box_pos={box_pos:?})"
            );
            assert!(v.drag_item_active.get());
            assert!(!v.hovering_inside_drag_source.get());
            assert!(
                v.node_bounds.borrow().contains_key(&btn_uid),
                "last child bounds should be tracked for insertion caret placement"
            );
        });

        // Move outside GroupBox onto root padding: target container should become root_uid.
        let root_pos = gpui_kit::point(
            root_bounds.origin.x + px(8.),
            root_bounds.origin.y + px(8.),
        );
        vcx.simulate_mouse_move(root_pos, Some(MouseButton::Left), gpui_kit::Modifiers::none());
        vcx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();
        vcx.read(|cx| {
            let v = view.read(cx);
            assert_eq!(v.hovered_drop_container.get(), Some(root_uid));
            assert!(v.drag_item_active.get());
            assert!(!v.hovering_inside_drag_source.get());
            assert!(
                v.node_bounds.borrow().contains_key(&btn_uid),
                "last child bounds should be tracked for insertion caret placement"
            );
        });

        // Finish first drag, then verify dragging GroupBox over itself sets hovering_inside_drag_source.
        vcx.simulate_mouse_up(root_pos, MouseButton::Left, gpui_kit::Modifiers::none());
        vcx.run_until_parked();

        *drag_payload.borrow_mut() = DraggedItem::Node(box_uid);
        vcx.update_window(handle, |_, window, cx| {
            view.update(cx, |_, cx| cx.notify());
            window.render_frame(cx);
        })
        .unwrap();
        vcx.simulate_mouse_move(src_pos, None, gpui_kit::Modifiers::none());
        vcx.simulate_mouse_down(src_pos, MouseButton::Left, gpui_kit::Modifiers::none());
        vcx.simulate_mouse_move(
            gpui_kit::point(px(34.), px(16.)),
            Some(MouseButton::Left),
            gpui_kit::Modifiers::none(),
        );
        vcx.simulate_mouse_move(box_pos, Some(MouseButton::Left), gpui_kit::Modifiers::none());
        vcx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();
        vcx.read(|cx| {
            let v = view.read(cx);
            assert!(v.hovering_inside_drag_source.get());
        });
    }
}
