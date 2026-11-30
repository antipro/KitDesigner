use crate::catalog::catalog;
use crate::i18n::tr;
use gpui_kit::assets::IconName as AssetIconName;
use gpui_kit::component::{
    ActiveTheme as _, Icon, Sizable as _, StyledExt as _, TitleBar, h_flex, v_flex,
    button::{Button, ButtonVariants as _},
    description_list::DescriptionList,
    link::Link,
    tag::Tag,
};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, TitlebarOptions, Window, WindowBounds,
    WindowOptions, div, open_window, px, size,
};

/// Dedicated About window view displaying application metadata, license, and links.
pub struct AboutView;

impl Render for AboutView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let component_count = catalog().components.len();
        let version = env!("CARGO_PKG_VERSION");
        let license = env!("CARGO_PKG_LICENSE");

        v_flex()
            .id("about-window-root")
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                TitleBar::new().child(
                    div()
                        .px_2()
                        .text_xs()
                        .font_semibold()
                        .text_color(cx.theme().muted_foreground)
                        .child(tr("about.title")),
                ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .p_5()
                    .gap_4()
                    .justify_between()
                    .child(
                        v_flex()
                            .gap_4()
                            .child(
                                h_flex()
                                    .gap_3()
                                    .items_center()
                                    .child(
                                        div()
                                            .size(px(48.))
                                            .rounded(cx.theme().radius_lg)
                                            .bg(cx.theme().primary.opacity(0.12))
                                            .border_1()
                                            .border_color(cx.theme().primary.opacity(0.3))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                Icon::new(AssetIconName::LayoutDashboard)
                                                    .large()
                                                    .text_color(cx.theme().primary),
                                            ),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .child(
                                                h_flex()
                                                    .gap_2()
                                                    .items_center()
                                                    .child(
                                                        div()
                                                            .text_lg()
                                                            .font_bold()
                                                            .child("Kit Designer"),
                                                    )
                                                    .child(
                                                        Tag::primary()
                                                            .xsmall()
                                                            .child(format!("v{version}")),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(tr("about.subtitle")),
                                            ),
                                    ),
                            )
                            .child(
                                DescriptionList::horizontal()
                                    .small()
                                    .bordered(true)
                                    .columns(1)
                                    .item("Render Engine", "gxml-render 0.1.0", 1)
                                    .item("UI Kit", "gpui-kit 0.11.0", 1)
                                    .item("Catalog", format!("{component_count} components"), 1)
                                    .item("License", license, 1),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .child(
                                Link::new("about-gpui-link")
                                    .href("https://gpui-kit.com")
                                    .text_xs()
                                    .child("https://gpui-kit.com"),
                            )
                            .child(
                                Button::new("about-close")
                                    .primary()
                                    .small()
                                    .label(tr("common.close"))
                                    .on_click(|_, window, _| {
                                        window.remove_window();
                                    }),
                            ),
                    ),
            )
    }
}

/// Opens the About window (or activates the existing one if still open).
pub fn open_about_window(
    existing: Option<AnyWindowHandle>,
    cx: &mut App,
) -> Option<AnyWindowHandle> {
    if let Some(handle) = existing
        && handle
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .is_ok()
    {
        return Some(handle);
    }

    let bounds = Bounds::centered(None, size(px(430.), px(350.)), cx);
    open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            is_resizable: false,
            titlebar: Some(TitlebarOptions {
                title: Some(tr("about.title").into()),
                appears_transparent: true,
                ..Default::default()
            }),
            ..Default::default()
        },
        cx,
        |_, cx| cx.new(|_| AboutView),
    )
    .ok()
    .map(|(handle, _)| handle)
}
