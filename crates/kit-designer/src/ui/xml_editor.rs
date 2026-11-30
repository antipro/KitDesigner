use crate::i18n::tr;
use crate::ui::workbench::Workbench;
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, StyledExt as _, h_flex, v_flex,
    alert::Alert,
    button::{Button, ButtonVariants as _},
    input::{Editor, EditorState},
};
use gpui_kit::{
    AnyElement, Context, Entity, IntoElement, ParentElement as _, Styled as _, div,
};

pub fn render_xml_editor(
    editor: &Entity<EditorState>,
    parse_error: Option<&str>,
    cx: &mut Context<Workbench>,
) -> AnyElement {
    let header = h_flex()
        .w_full()
        .px_3()
        .py_1p5()
        .justify_between()
        .items_center()
        .border_b_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().title_bar)
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(cx.theme().muted_foreground)
                .child(tr("xml.title")),
        )
        .child(
            h_flex()
                .gap_1()
                .child(
                    Button::new("xml-format")
                        .xsmall()
                        .ghost()
                        .label(tr("xml.format"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.format_xml_from_document(window, cx);
                        })),
                )
                .child(
                    Button::new("xml-revert")
                        .xsmall()
                        .ghost()
                        .label("Sync from Canvas")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.sync_editor_from_document(window, cx);
                        })),
                ),
        );

    let mut panel = v_flex()
        .size_full()
        .min_w_0()
        .min_h_0()
        .child(header);

    if let Some(err) = parse_error {
        panel = panel.child(
            div().px_2().pt_2().child(
                Alert::error("xml-parse-err", err.to_owned())
                    .small()
                    .title("XML Syntax Diagnostic"),
            ),
        );
    }

    panel
        .child(
            div()
                .flex_1()
                .min_h_0()
                .p_2()
                .child(Editor::new(editor).size_full().small()),
        )
        .into_any_element()
}
