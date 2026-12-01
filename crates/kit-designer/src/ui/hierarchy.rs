use crate::catalog::component_icon;
use crate::decorator::{
    DeleteNodeAction, DraggedItem, DuplicateNodeAction, MoveSiblingAction, populate_context_menu,
};
use crate::document::{DropPosition, OutlineRow, build_outline_with_collapsed};
use std::collections::HashSet;
use crate::i18n::tr;
use crate::ui::workbench::Workbench;
use gxml_render::GxmlDocument;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
    button::{Button, ButtonVariants as _},
    menu::ContextMenuExt as _,
    scroll::ScrollableElement as _,
};
use gpui_kit::{
    AnyElement, AppContext as _, Context, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, ScrollHandle, StatefulInteractiveElement as _, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};

struct OutlineDragBadge {
    title: String,
}

impl Render for OutlineDragBadge {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(cx.theme().primary)
            .bg(cx.theme().popover)
            .text_xs()
            .shadow_md()
            .child(self.title.clone())
    }
}

pub fn render_hierarchy(
    doc: &GxmlDocument,
    selected_uid: u64,
    action_context: &FocusHandle,
    panel_collapsed: bool,
    collapsed_nodes: &HashSet<u64>,
    scroll_handle: &ScrollHandle,
    cx: &mut Context<Workbench>,
) -> AnyElement {
    let header_bar = h_flex()
        .w_full()
        .justify_between()
        .items_center()
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(cx.theme().muted_foreground)
                .child(tr("hierarchy.title")),
        )
        .child(
            Button::new("btn-collapse-outline")
                .ghost()
                .xsmall()
                .icon(if panel_collapsed {
                    IconName::ChevronRight
                } else {
                    IconName::ChevronDown
                })
                .tooltip(if panel_collapsed {
                    "Expand Outline"
                } else {
                    "Collapse Outline"
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_outline_collapsed(cx);
                })),
        );

    if panel_collapsed {
        return v_flex()
            .w_full()
            .px_2()
            .py_1p5()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(header_bar)
            .into_any_element();
    }

    let rows: Vec<OutlineRow> = build_outline_with_collapsed(&doc.root, collapsed_nodes);
    let root_uid = doc.root.uid;

    let mut list = v_flex()
        .id("hierarchy-scroll")
        .flex_1()
        .min_h_0()
        .gap_0p5()
        .track_scroll(scroll_handle);
    for row in rows {
        let uid = row.uid;
        let selected = uid == selected_uid;
        let is_root = uid == root_uid;
        let is_collapsed = collapsed_nodes.contains(&uid);
        let indent = px(row.depth as f32 * 12.0 + 4.0);
        let drag_title = row.title.clone();

        let toggle_el: AnyElement = if row.has_children {
            Button::new(format!("outline-toggle-{uid}"))
                .ghost()
                .xsmall()
                .icon(if is_collapsed {
                    IconName::ChevronRight
                } else {
                    IconName::ChevronDown
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_outline_node_collapsed(uid, cx);
                }))
                .into_any_element()
        } else {
            div().w(px(18.)).flex_none().into_any_element()
        };

        let mut item = h_flex()
            .id(format!("outline-row-{uid}"))
            .debug_selector(move || format!("outline-row-{uid}"))
            .w_full()
            .pl(indent)
            .pr_1p5()
            .py_1()
            .justify_between()
            .items_center()
            .rounded(cx.theme().radius)
            .cursor_pointer()
            .when(selected, |s| {
                s.bg(cx.theme().list_active)
                    .border_l_2()
                    .border_color(cx.theme().primary)
            })
            .when(!selected, |s| s.hover(|h| h.bg(cx.theme().list_hover)))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.select_uid(uid, window, cx);
            }))
            .can_drop(|drag, _, _| drag.is::<DraggedItem>())
            .drag_over::<DraggedItem>(|style, _, _, _| style.border_1())
            .on_drop(cx.listener(move |this, drag: &DraggedItem, window, cx| {
                this.handle_drop(drag, uid, DropPosition::Inside, window, cx);
            }))
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .min_w_0()
                    .child(toggle_el)
                    .child(
                        Icon::new(component_icon(&row.tag))
                            .xsmall()
                            .text_color(if selected {
                                cx.theme().primary
                            } else {
                                cx.theme().muted_foreground
                            }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .truncate()
                            .when(selected, |s| s.font_semibold())
                            .child(row.title),
                    ),
            );

        if !is_root {
            item = item.on_drag(DraggedItem::Node(uid), move |_, _, _, cx| {
                let title = drag_title.clone();
                cx.new(|_| OutlineDragBadge { title })
            });
        }

        if selected && !is_root {
            item = item.child(
                h_flex()
                    .gap_0p5()
                    .items_center()
                    .child(
                        Button::new(format!("out-up-{uid}"))
                            .ghost()
                            .xsmall()
                            .icon(IconName::ArrowUp)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dispatch_move_sibling(&MoveSiblingAction { uid, delta: -1 }, window, cx);
                            })),
                    )
                    .child(
                        Button::new(format!("out-dn-{uid}"))
                            .ghost()
                            .xsmall()
                            .icon(IconName::ArrowDown)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dispatch_move_sibling(&MoveSiblingAction { uid, delta: 1 }, window, cx);
                            })),
                    )
                    .child(
                        Button::new(format!("out-dup-{uid}"))
                            .ghost()
                            .xsmall()
                            .icon(IconName::Copy)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dispatch_duplicate(&DuplicateNodeAction { uid }, window, cx);
                            })),
                    )
                    .child(
                        Button::new(format!("out-del-{uid}"))
                            .ghost()
                            .xsmall()
                            .icon(IconName::Delete)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dispatch_delete(&DeleteNodeAction { uid }, window, cx);
                            })),
                    ),
            );
        }

        if !is_root {
            let action_ctx = action_context.clone();
            list = list.child(item.context_menu(move |menu, _, _| {
                populate_context_menu(uid, action_ctx.clone(), menu)
            }));
        } else {
            list = list.child(item);
        }
    }

    v_flex()
        .size_full()
        .gap_2()
        .p_2()
        .child(header_bar)
        .child(list.overflow_y_scrollbar())
        .into_any_element()
}
