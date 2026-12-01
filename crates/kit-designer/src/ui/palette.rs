use crate::catalog::{CATEGORY_ORDER, ComponentSpec, catalog, component_icon};
use crate::decorator::DraggedItem;
use crate::i18n::tr;
use crate::ui::workbench::Workbench;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
    button::{Button, ButtonVariants as _},
    input::{Input, InputState},
    scroll::ScrollableElement as _,
};
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window, div,
};
use std::collections::HashSet;

struct PaletteDragPreview {
    name: String,
}

impl Render for PaletteDragPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2p5()
            .py_1()
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(cx.theme().primary)
            .bg(cx.theme().popover)
            .text_color(cx.theme().popover_foreground)
            .text_xs()
            .shadow_md()
            .child(format!("+ <{}>", self.name))
    }
}

pub fn render_palette(
    filter: &Entity<InputState>,
    collapsed: &HashSet<String>,
    panel_collapsed: bool,
    cx: &mut Context<Workbench>,
) -> AnyElement {
    let cat = catalog();
    let header_bar = h_flex()
        .w_full()
        .justify_between()
        .items_center()
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(cx.theme().muted_foreground)
                .child(tr("palette.title")),
        )
        .child(
            h_flex()
                .gap_1()
                .items_center()
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("{}", cat.components.len())),
                )
                .child(
                    Button::new("btn-collapse-library")
                        .ghost()
                        .xsmall()
                        .icon(if panel_collapsed {
                            IconName::ChevronRight
                        } else {
                            IconName::ChevronDown
                        })
                        .tooltip(if panel_collapsed {
                            "Expand Library"
                        } else {
                            "Collapse Library"
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_library_collapsed(cx);
                        })),
                ),
        );

    if panel_collapsed {
        return v_flex()
            .w_full()
            .px_2()
            .py_1p5()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(header_bar)
            .into_any_element();
    }

    let query = filter.read(cx).value().trim().to_ascii_lowercase();

    let mut sections: Vec<AnyElement> = Vec::new();
    for &category in CATEGORY_ORDER {
        let matching: Vec<&ComponentSpec> = cat
            .components
            .values()
            .filter(|spec| spec.category == category)
            .filter(|spec| {
                query.is_empty()
                    || spec.name.to_ascii_lowercase().contains(&query)
                    || spec.category.to_ascii_lowercase().contains(&query)
            })
            .collect();
        if matching.is_empty() {
            continue;
        }

        let is_collapsed = query.is_empty() && collapsed.contains(category);
        let category_owned = category.to_owned();
        let header = h_flex()
            .id(format!("pal-cat-{category}"))
            .w_full()
            .px_2()
            .py_1()
            .justify_between()
            .items_center()
            .cursor_pointer()
            .rounded(cx.theme().radius)
            .hover(|s| s.bg(cx.theme().list_hover))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.toggle_palette_category(&category_owned);
                cx.notify();
            }))
            .child(
                h_flex()
                    .gap_1p5()
                    .items_center()
                    .child(
                        Icon::new(if is_collapsed {
                            IconName::ChevronRight
                        } else {
                            IconName::ChevronDown
                        })
                        .xsmall(),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(cx.theme().foreground)
                            .child(category),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(format!("{}", matching.len())),
            );

        sections.push(header.into_any_element());

        if !is_collapsed {
            let mut list = v_flex().gap_0p5().pl_1();
            for spec in matching {
                let name = spec.name.clone();
                let drag_name = name.clone();
                let insert_name = name.clone();
                let badge = if spec.accepts_children { "box" } else { "ui" };

                let row = h_flex()
                    .id(format!("pal-item-{}", spec.name))
                    .w_full()
                    .px_2()
                    .py_1()
                    .justify_between()
                    .items_center()
                    .rounded(cx.theme().radius)
                    .cursor_grab()
                    .hover(|s| s.bg(cx.theme().list_hover))
                    .on_drag(DraggedItem::Palette(drag_name.clone()), move |_, _, _, cx| {
                        let name = drag_name.clone();
                        cx.new(|_| PaletteDragPreview { name })
                    })
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .min_w_0()
                            .child(
                                Icon::new(component_icon(&spec.name))
                                    .xsmall()
                                    .text_color(cx.theme().muted_foreground),
                            )
                            .child(div().text_xs().truncate().child(name)),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(badge),
                            )
                            .child(
                                Button::new(format!("pal-add-{}", spec.name))
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::Plus)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.insert_component(&insert_name, window, cx);
                                    })),
                            ),
                    );
                list = list.child(row);
            }
            sections.push(list.into_any_element());
        }
    }

    v_flex()
        .size_full()
        .gap_2()
        .p_2()
        .child(header_bar)
        .child(Input::new(filter).xsmall().cleanable(true))
        .child(
            v_flex()
                .id("palette-scroll")
                .flex_1()
                .min_h_0()
                .gap_0p5()
                .children(sections)
                .overflow_y_scrollbar(),
        )
        .into_any_element()
}
