use crate::decorator::{DesignerDecorator, DraggedItem, ResizeAxis, ResizePreview};
use crate::document::{DropPosition, breadcrumbs_for_uid};
use crate::ui::ViewportPreset;
use crate::ui::workbench::{ResizeSession, Workbench};
use gxml_render::{GxmlRuntime, NoopDecorator};
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, h_flex, v_flex,
    breadcrumb::{Breadcrumb, BreadcrumbItem},
    button::{Button, ButtonVariants as _},
    scroll::ScrollableElement as _,
};
use gpui_kit::{
    AnyElement, Bounds, Context, FocusHandle, InteractiveElement as _, IntoElement, MouseDownEvent,
    ParentElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use std::cell::Cell;
use std::rc::Rc;

pub fn render_canvas(
    runtime: &mut GxmlRuntime,
    selected_uid: u64,
    viewport: ViewportPreset,
    live_preview: bool,
    resize_session: Option<&ResizeSession>,
    artboard_bounds_slot: &Rc<Cell<Option<Bounds<gpui_kit::Pixels>>>>,
    action_context: &FocusHandle,
    window: &mut Window,
    cx: &mut Context<Workbench>,
) -> AnyElement {
    let crumbs = breadcrumbs_for_uid(&runtime.document.root, selected_uid);
    let mut breadcrumb = Breadcrumb::new();
    for (uid, label) in crumbs {
        breadcrumb = breadcrumb.child(BreadcrumbItem::new(label).on_click(cx.listener(
            move |this, _, window, cx| {
                this.select_uid(uid, window, cx);
            },
        )));
    }

    let entity = cx.entity().downgrade();
    let entity_drop = entity.clone();
    let entity_resize = entity.clone();

    let resize_preview = resize_session.map(|s| ResizePreview {
        uid: s.uid,
        width: s.width,
        height: s.height,
        offset_x: s.offset_x,
        offset_y: s.offset_y,
    });

    let rendered_ui = if live_preview {
        runtime.render_with(true, true, &NoopDecorator, window, cx)
    } else {
        let decorator = DesignerDecorator::new(
            selected_uid,
            resize_preview,
            Rc::new(move |uid, window, cx| {
                if let Some(view) = entity.upgrade() {
                    view.update(cx, |this, cx| this.select_uid(uid, window, cx));
                }
            }),
            Rc::new(move |drag: &DraggedItem, target_uid, window, cx| {
                if let Some(view) = entity_drop.upgrade() {
                    let drag = drag.clone();
                    view.update(cx, |this, cx| {
                        this.handle_drop(&drag, target_uid, DropPosition::Inside, window, cx);
                    });
                }
            }),
            Rc::new(
                move |uid, axis: ResizeAxis, event: &MouseDownEvent, _window, cx| {
                    if let Some(view) = entity_resize.upgrade() {
                        let pos = event.position;
                        view.update(cx, |this, cx| {
                            this.start_node_resize(uid, axis, pos);
                            cx.notify();
                        });
                    }
                },
            ),
            action_context.clone(),
        );
        runtime.render_with(false, false, &decorator, window, cx)
    };

    let viewport_bar = h_flex()
        .w_full()
        .min_w_0()
        .px_3()
        .py_1p5()
        .gap_2()
        .justify_between()
        .items_center()
        .overflow_hidden()
        .border_b_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().title_bar)
        .child(
            div()
                .id("canvas-breadcrumb")
                .debug_selector(|| "canvas-breadcrumb".to_owned())
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .child(breadcrumb.flex_wrap()),
        )
        .child(
            h_flex()
                .id("canvas-viewport-presets")
                .debug_selector(|| "canvas-viewport-presets".to_owned())
                .flex_shrink_0()
                .gap_1()
                .items_center()
                .children([
                    ViewportPreset::Responsive,
                    ViewportPreset::Desktop,
                    ViewportPreset::Tablet,
                    ViewportPreset::Mobile,
                ]
                .into_iter()
                .map(|preset| {
                    let active = preset == viewport;
                    Button::new(format!("vp-{}", preset.label()))
                        .xsmall()
                        .label(preset.label())
                        .when(active, |b| b.primary())
                        .when(!active, |b| b.ghost())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_viewport(preset);
                            cx.notify();
                        }))
                })),
        );

    let bounds_slot = Rc::clone(artboard_bounds_slot);
    let artboard = div()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().background)
        .shadow_md()
        .overflow_hidden()
        .map(|d| match viewport.dimensions() {
            Some((w, h)) => d.w(px(w)).h(px(h)).flex_none(),
            None => d.size_full(),
        })
        .child(
            div()
                .size_full()
                .on_prepaint(move |bounds, _, _| {
                    bounds_slot.set(Some(bounds));
                })
                .child(rendered_ui),
        );

    let stage = div()
        .id("canvas-stage")
        .flex_1()
        .min_w_0()
        .min_h_0()
        .p_4()
        .bg(cx.theme().muted)
        .child(artboard);

    v_flex()
        .size_full()
        .min_w_0()
        .min_h_0()
        .overflow_hidden()
        .child(viewport_bar)
        .child(if viewport.dimensions().is_some() {
            stage.overflow_scrollbar().into_any_element()
        } else {
            stage.into_any_element()
        })
        .into_any_element()
}
