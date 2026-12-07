use crate::file_assoc::{
    AssocStatus, check_gxml_association, platform_label, register_gxml_association,
    unregister_gxml_association,
};
use crate::i18n::{Language, current_language, set_language, tr};
use crate::prefs::{
    MAX_RECENT_FILES_LIMIT, load_recent_files_limit, save_language, save_recent_files_limit,
};
use crate::ui::Workbench;
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, StyledExt as _, TitleBar, WindowExt as _, h_flex, v_flex,
    button::{Button, ButtonVariants as _},
    dialog::{DialogClose, DialogFooter},
};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, TitlebarOptions, WeakEntity, Window, WindowBounds,
    WindowOptions, div, open_window, px, size,
};
use gxml_render::{GxmlDocument, GxmlEventPayload, GxmlRuntime};

const PREFS_BODY_GXML: &str = include_str!("prefs.gxml");

pub struct PrefsView {
    workbench: Option<WeakEntity<Workbench>>,
    body_runtime: GxmlRuntime,
    recent_limit: usize,
    assoc_status: AssocStatus,
    assoc_message: Option<String>,
    persist_on_change: bool,
    in_dialog: bool,
}

impl PrefsView {
    pub fn new(
        workbench: Option<WeakEntity<Workbench>>,
        persist_on_change: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let recent_limit = if persist_on_change {
            load_recent_files_limit()
        } else {
            crate::registered_recent_limit(cx)
        }
        .min(MAX_RECENT_FILES_LIMIT);

        let doc = GxmlDocument::from_str(PREFS_BODY_GXML).expect("valid prefs.gxml");
        let mut body_runtime = GxmlRuntime::new(doc);
        body_runtime.bind_host(cx);
        body_runtime.register_resolver("i18n", |key| Some(tr(key).to_owned()));
        body_runtime.set_var("recent_limit", recent_limit.to_string());
        body_runtime.set_var("recent_limit_range", format!("(0–{MAX_RECENT_FILES_LIMIT})"));
        body_runtime.set_var("assoc_platform", platform_label());

        let mut view = Self {
            workbench,
            body_runtime,
            recent_limit,
            assoc_status: check_gxml_association(),
            assoc_message: None,
            persist_on_change,
            in_dialog: false,
        };
        view.sync_body_runtime();
        let _ = view.body_runtime.drain_events(window, cx);
        view
    }

    pub fn set_persist_on_change(&mut self, persist: bool) {
        self.persist_on_change = persist;
    }

    pub fn selected_language(&self, cx: &App) -> Option<Language> {
        self.body_runtime
            .states
            .select_by_id("prefs-lang-host")?
            .read(cx)
            .selected_value()
            .map(|code| Language::from_code(code))
    }

    pub fn recent_files_limit(&self) -> usize {
        self.recent_limit
    }

    pub fn set_recent_files_limit(
        &mut self,
        limit: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_recent_limit(limit, true, window, cx);
    }

    fn apply_recent_limit(
        &mut self,
        limit: usize,
        sync_input_text: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let clamped = limit.min(MAX_RECENT_FILES_LIMIT);
        self.recent_limit = clamped;
        if sync_input_text {
            let text = clamped.to_string();
            self.body_runtime.set_var("recent_limit", text.clone());
            if let Some(input) = self.body_runtime.states.input_by_id("prefs-recent-input") {
                input.update(cx, |state, cx| state.set_value(text, window, cx));
            }
        }
        if self.persist_on_change {
            save_recent_files_limit(clamped);
        }
        crate::set_registered_recent_limit(clamped, cx);
        if let Some(wb) = self.workbench.as_ref().and_then(|w| w.upgrade()) {
            wb.update(cx, |wb, cx| wb.set_recent_files_limit(clamped, cx));
        }
        cx.notify();
    }

    fn apply_language(&mut self, lang: Language, cx: &mut Context<Self>) {
        set_language(lang);
        if self.persist_on_change {
            save_language(lang);
        }
        crate::rebuild_menus(cx);
        self.body_runtime.set_var("active_lang", lang.code());
        if let Some(wb) = self.workbench.as_ref().and_then(|w| w.upgrade()) {
            wb.update(cx, |_, cx| cx.notify());
        }
        cx.notify();
    }

    pub fn select_language(&mut self, lang: Language, window: &mut Window, cx: &mut Context<Self>) {
        self.apply_language(lang, cx);
        let code = lang.code().to_owned();
        if let Some(select) = self.body_runtime.states.select_by_id("prefs-lang-host") {
            select.update(cx, |state, cx| state.set_selected_value(&code, window, cx));
        }
    }

    fn handle_register(&mut self, cx: &mut Context<Self>) {
        match register_gxml_association() {
            Ok(msg) => {
                crate::logger::info("file_assoc", &msg);
                self.assoc_status = check_gxml_association();
                self.assoc_message = Some(msg);
            }
            Err(err) => {
                crate::logger::warn("file_assoc", &err);
                self.assoc_message = Some(err);
            }
        }
        cx.notify();
    }

    fn handle_unregister(&mut self, cx: &mut Context<Self>) {
        match unregister_gxml_association() {
            Ok(msg) => {
                crate::logger::info("file_assoc", &msg);
                self.assoc_status = check_gxml_association();
                self.assoc_message = Some(msg);
            }
            Err(err) => {
                crate::logger::warn("file_assoc", &err);
                self.assoc_message = Some(err);
            }
        }
        cx.notify();
    }

    fn sync_body_runtime(&mut self) {
        self.body_runtime
            .set_var("active_lang", current_language().code());

        let is_registered = self.assoc_status.is_registered();
        self.body_runtime.set_var(
            "assoc_variant",
            if is_registered { "success" } else { "secondary" },
        );
        self.body_runtime.set_var(
            "assoc_label",
            if is_registered {
                tr("prefs.assoc.registered")
            } else {
                tr("prefs.assoc.not_registered")
            },
        );
        self.body_runtime.set_var(
            "assoc_path",
            if let AssocStatus::Registered(p) = &self.assoc_status {
                p.as_str()
            } else {
                ""
            },
        );
        self.body_runtime
            .set_bool("has_assoc_message", self.assoc_message.is_some());
        self.body_runtime.set_var(
            "assoc_message",
            self.assoc_message.as_deref().unwrap_or(""),
        );
    }
}

impl Render for PrefsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let events = self.body_runtime.drain_events(window, cx);
        for ev in events {
            match (ev.handler.as_str(), ev.payload) {
                ("on_lang_select", GxmlEventPayload::Select(Some(code))) => {
                    self.apply_language(Language::from_code(&code), cx);
                }
                ("on_recent_dec", GxmlEventPayload::Click) => {
                    let next = self.recent_limit.saturating_sub(1);
                    self.apply_recent_limit(next, true, window, cx);
                }
                ("on_recent_inc", GxmlEventPayload::Click) => {
                    let next = (self.recent_limit + 1).min(MAX_RECENT_FILES_LIMIT);
                    self.apply_recent_limit(next, true, window, cx);
                }
                ("on_recent_input_change", GxmlEventPayload::Text(raw)) => {
                    if let Ok(parsed) = raw.trim().parse::<usize>() {
                        self.apply_recent_limit(parsed, false, window, cx);
                    }
                }
                ("on_recent_input_commit", GxmlEventPayload::Text(raw)) => {
                    let next = raw.trim().parse::<usize>().unwrap_or(self.recent_limit);
                    self.apply_recent_limit(next, true, window, cx);
                }
                ("on_register_gxml", GxmlEventPayload::Click) => {
                    self.handle_register(cx);
                }
                ("on_unregister_gxml", GxmlEventPayload::Click) => {
                    self.handle_unregister(cx);
                }
                _ => {}
            }
        }
        self.sync_body_runtime();

        let body = self.body_runtime.render(window, cx);

        if self.in_dialog {
            return v_flex()
                .id("prefs-dialog-body")
                .w_full()
                .child(body)
                .into_any_element();
        }

        v_flex()
            .id("prefs-window-root")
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
                        .child(tr("prefs.title")),
                ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .p_5()
                    .gap_5()
                    .justify_between()
                    .child(body)
                    .child(
                        h_flex().w_full().justify_end().child(
                            Button::new("prefs-close")
                                .outline()
                                .small()
                                .label(tr("common.close"))
                                .on_click(|_, window, _| {
                                    window.remove_window();
                                }),
                        ),
                    ),
            )
            .into_any_element()
    }
}

/// Opens the Preferences modal dialog on the given workbench window.
pub fn open_prefs_dialog(
    workbench: Option<WeakEntity<Workbench>>,
    persist_on_change: bool,
    prefs_open: std::rc::Rc<std::cell::Cell<bool>>,
    window: &mut Window,
    cx: &mut App,
) -> Option<WeakEntity<PrefsView>> {
    if prefs_open.get() {
        return None;
    }
    prefs_open.set(true);
    let prefs_open_close = prefs_open.clone();
    let prefs_entity = cx.new(|cx| {
        let mut view = PrefsView::new(workbench, persist_on_change, window, cx);
        view.in_dialog = true;
        view
    });
    let weak = prefs_entity.downgrade();

    window.open_dialog(cx, move |dialog, _, _| {
        let prefs_open_for_close = prefs_open_close.clone();
        dialog
            .title(tr("prefs.title"))
            .width(px(540.))
            .overlay_closable(false)
            .on_close(move |_, _, _| {
                prefs_open_for_close.set(false);
            })
            .child(prefs_entity.clone())
            .footer(
                DialogFooter::new().child(
                    DialogClose::new().child(
                        Button::new("prefs-close")
                            .primary()
                            .small()
                            .label(tr("common.close")),
                    ),
                ),
            )
    });

    Some(weak)
}

pub fn open_prefs_window(
    existing: Option<AnyWindowHandle>,
    existing_view: Option<WeakEntity<PrefsView>>,
    workbench: Option<WeakEntity<Workbench>>,
    persist_on_change: bool,
    cx: &mut App,
) -> (Option<AnyWindowHandle>, Option<WeakEntity<PrefsView>>) {
    if let Some(handle) = existing
        && handle
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .is_ok()
    {
        return (Some(handle), existing_view);
    }

    let mut created_view: Option<WeakEntity<PrefsView>> = None;
    let bounds = Bounds::centered(None, size(px(540.), px(630.)), cx);
    let handle = open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            is_resizable: false,
            titlebar: Some(TitlebarOptions {
                title: Some(tr("prefs.title").into()),
                appears_transparent: true,
                ..Default::default()
            }),
            ..Default::default()
        },
        cx,
        |window, cx| {
            let view = cx.new(|cx| PrefsView::new(workbench, persist_on_change, window, cx));
            created_view = Some(view.downgrade());
            view
        },
    )
    .ok()
    .map(|(handle, _)| handle);
    (handle, created_view)
}
