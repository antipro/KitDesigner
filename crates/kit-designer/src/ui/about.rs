use crate::catalog::catalog;
use crate::i18n::tr;
use crate::upgrade::{UpgradeStatus, check_for_upgrade};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, TitleBar, h_flex, v_flex,
    button::{Button, ButtonVariants as _},
    dialog::{DialogClose, DialogFooter},
    WindowExt as _,
};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Entity, Image, ImageFormat,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _,
    TitlebarOptions, Window, WindowBounds, WindowOptions, div, open_window, px, size,
};
use gxml_render::{GxmlDocument, GxmlRuntime};
use std::sync::{Arc, OnceLock};

const APP_ICON_PNG: &[u8] = include_bytes!("../../../../assets/icons/KitDesigner.png");
const ABOUT_BODY_GXML: &str = include_str!("about.gxml");

fn app_icon_image() -> Arc<Image> {
    static ICON: OnceLock<Arc<Image>> = OnceLock::new();
    ICON.get_or_init(|| Arc::new(Image::from_bytes(ImageFormat::Png, APP_ICON_PNG.to_vec())))
        .clone()
}

fn format_status_note(status: &UpgradeStatus, version: &str) -> Option<(String, bool)> {
    match status {
        UpgradeStatus::UpToDate => Some((format!("You are up to date (v{version})."), false)),
        UpgradeStatus::Available(r) => Some((format!("Update available: {}", r.tag_name), false)),
        UpgradeStatus::Error { message, .. } => {
            Some((format!("Update check failed: {message}"), true))
        }
        _ => None,
    }
}

fn update_about_status_note(runtime: &mut GxmlRuntime, status: &UpgradeStatus) {
    let version = env!("CARGO_PKG_VERSION");
    if let Some((msg, is_err)) = format_status_note(status, version) {
        runtime.set_text("about_status_note", msg);
        runtime.set_attr(
            "about_status_note",
            "text_color",
            if is_err { "$danger" } else { "$primary" },
        );
        runtime.set_visible("about_status_note", true);
    } else {
        runtime.set_visible("about_status_note", false);
    }
}

fn build_about_body_runtime(status: &UpgradeStatus) -> GxmlRuntime {
    let component_count = catalog().components.len();
    let version = env!("CARGO_PKG_VERSION");
    let license = env!("CARGO_PKG_LICENSE");

    let doc = GxmlDocument::from_str(ABOUT_BODY_GXML).expect("valid about.gxml");
    let mut runtime = GxmlRuntime::new(doc);
    runtime.register_image("about_icon", app_icon_image());
    runtime.set_attr("about_version_tag", "label", format!("v{version}"));
    runtime.set_text("about_subtitle", tr("about.subtitle"));
    runtime.set_attr("spec_engine", "value", format!("gxml-render {version}"));
    runtime.set_attr("spec_catalog", "value", format!("{component_count} components"));
    runtime.set_attr("spec_license", "value", license);
    update_about_status_note(&mut runtime, status);
    runtime
}

/// Dedicated About window view displaying application metadata, license, and links.
pub struct AboutView {
    upgrade_status: UpgradeStatus,
    body_runtime: GxmlRuntime,
}

impl AboutView {
    pub fn new() -> Self {
        let upgrade_status = UpgradeStatus::Idle;
        let body_runtime = build_about_body_runtime(&upgrade_status);
        Self {
            upgrade_status,
            body_runtime,
        }
    }

    fn check_updates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if cfg!(debug_assertions) {
            self.upgrade_status = UpgradeStatus::Error {
                release: None,
                message: "Only available in release builds.".to_owned(),
            };
            cx.notify();
            return;
        }
        if matches!(self.upgrade_status, UpgradeStatus::Checking) {
            return;
        }
        self.upgrade_status = UpgradeStatus::Checking;
        cx.notify();

        let current_version = env!("CARGO_PKG_VERSION").to_owned();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(check_for_upgrade(&current_version));
        });

        cx.spawn_in(window, async move |weak_self, cx| {
            let outcome = loop {
                match rx.try_recv() {
                    Ok(res) => break Ok(res),
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(50))
                            .await;
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        break Err("Update check task disconnected".to_owned());
                    }
                }
            };

            _ = weak_self.update_in(cx, |this, window, cx| {
                match outcome {
                    Ok(Ok(res)) if res.has_upgrade => {
                        let release = res.latest.clone();
                        this.upgrade_status = UpgradeStatus::Available(res.latest);
                        window.defer(cx, move |window, cx| {
                            window.close_dialog(cx);
                            crate::open_upgrade_in_workbench(release, cx);
                        });
                    }
                    Ok(Ok(_)) => {
                        this.upgrade_status = UpgradeStatus::UpToDate;
                    }
                    Ok(Err(err)) | Err(err) => {
                        this.upgrade_status = UpgradeStatus::Error {
                            release: None,
                            message: err,
                        };
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for AboutView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let checking = matches!(self.upgrade_status, UpgradeStatus::Checking);
        update_about_status_note(&mut self.body_runtime, &self.upgrade_status);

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
                    .child(self.body_runtime.render(window, cx))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .child(
                                Button::new("about-check-updates-btn")
                                    .outline()
                                    .small()
                                    .disabled(checking)
                                    .label(if checking {
                                        "Checking..."
                                    } else {
                                        "Check for Updates"
                                    })
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.check_updates(window, cx);
                                    })),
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

/// Opens the About modal dialog on the given workbench window.
pub fn open_about_dialog(
    wb_entity: Entity<crate::ui::Workbench>,
    about_open: std::rc::Rc<std::cell::Cell<bool>>,
    window: &mut Window,
    cx: &mut App,
) {
    if about_open.get() {
        return;
    }
    about_open.set(true);
    let about_open_close = about_open.clone();
    let body_runtime = std::rc::Rc::new(std::cell::RefCell::new(build_about_body_runtime(
        &UpgradeStatus::Idle,
    )));

    window.open_dialog(cx, move |dialog, window, cx| {
        let status = wb_entity.read(cx).upgrade_status.clone();
        let checking = matches!(status, UpgradeStatus::Checking);
        let wb_for_check = wb_entity.clone();
        let about_open_for_close = about_open_close.clone();

        let mut rt = body_runtime.borrow_mut();
        update_about_status_note(&mut rt, &status);
        let body = v_flex()
            .id("about-dialog-body")
            .child(rt.render(window, cx));

        let footer = h_flex()
            .w_full()
            .justify_between()
            .items_center()
            .child(
                Button::new("about-check-updates-btn")
                    .outline()
                    .small()
                    .disabled(checking)
                    .label(if checking {
                        "Checking..."
                    } else {
                        "Check for Updates"
                    })
                    .on_click(move |_, window, cx| {
                        let wb = wb_for_check.clone();
                        window.defer(cx, move |window, cx| {
                            wb.update(cx, |this, cx| {
                                this.check_for_updates(true, window, cx);
                            });
                        });
                    }),
            )
            .child(
                DialogFooter::new().child(
                    DialogClose::new().child(
                        Button::new("about-close")
                            .primary()
                            .small()
                            .label(tr("common.close")),
                    ),
                ),
            );

        dialog
            .title(tr("about.title"))
            .width(px(460.))
            .overlay_closable(false)
            .on_close(move |_, _, _| {
                about_open_for_close.set(false);
            })
            .child(body)
            .footer(footer)
    });
}

/// Opens the About window (or activates the existing one if still open).
pub fn open_about_window(
    existing: Option<AnyWindowHandle>,
    cx: &mut App,
) -> gpui_kit::Task<Option<AnyWindowHandle>> {
    if let Some(handle) = existing
        && handle
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .is_ok()
    {
        return gpui_kit::Task::ready(Some(handle));
    }

    let bounds = Bounds::centered(None, size(px(450.), px(375.)), cx);
    let task = open_window(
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
        |_, cx| cx.new(|_| AboutView::new()),
    );
    cx.spawn(async move |_| task.await.ok().map(|(handle, _)| handle))
}
