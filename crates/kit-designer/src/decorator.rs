use crate::i18n::tr;
use gxml_render::{DecorateInfo, GxmlNode, NodeDecorator, style::apply_margin};
use gpui_kit::component::{
    IconName,
    menu::{ContextMenuExt as _, PopupMenu},
};
use gpui_kit::{
    Action, AnyElement, App, AppContext as _, Context, FocusHandle, InteractiveElement as _,
    IntoElement, MouseButton, MouseDownEvent, ParentElement as _, Pixels, Render,
    StatefulInteractiveElement as _, Styled, Window, div, prelude::FluentBuilder as _, px, rgb,
};
use std::cell::Cell;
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

        let mut content_frame = apply_inner_sizing(
            div()
                .flex()
                .flex_col()
                .debug_selector(move || format!("designer-content-{uid}"))
                .relative(),
            info.node,
            is_root,
        )
        .child(element);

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
            .drag_over::<DraggedItem>(|style, _, _, _| {
                style.border_1().border_color(rgb(0x2563eb))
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
