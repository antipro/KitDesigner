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
    input::{InputEvent, InputState},
    searchable_list::SearchableVec,
    select::{SelectEvent, SelectState},
};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Styled as _, Subscription, TitlebarOptions,
    WeakEntity, Window, WindowBounds, WindowOptions, div, open_window, px, size,
};
use gxml_render::delegates::GxmlSelectItem;
use gxml_render::{GxmlDocument, GxmlRuntime};
use std::cell::RefCell;
use std::rc::Rc;

const PREFS_BODY_GXML: &str = include_str!("prefs.gxml");

#[derive(Clone, Copy, Debug)]
enum PrefsAction {
    RecentDec,
    RecentInc,
    RegisterGxml,
    UnregisterGxml,
}

fn build_prefs_body_runtime(
    active_lang: Language,
    recent_limit: usize,
    pending_actions: Rc<RefCell<Vec<PrefsAction>>>,
) -> GxmlRuntime {
    let doc = GxmlDocument::from_str(PREFS_BODY_GXML).expect("valid prefs.gxml");
    let mut runtime = GxmlRuntime::new(doc);
    runtime.set_attr("prefs-lang-host", "value", active_lang.code());
    runtime.set_attr("prefs-recent-input", "value", recent_limit.to_string());

    for (name, action) in [
        ("on_recent_dec", PrefsAction::RecentDec),
        ("on_recent_inc", PrefsAction::RecentInc),
        ("on_register_gxml", PrefsAction::RegisterGxml),
        ("on_unregister_gxml", PrefsAction::UnregisterGxml),
    ] {
        let queue = pending_actions.clone();
        runtime.on_action(name, move |_, _, _| {
            queue.borrow_mut().push(action);
        });
    }

    runtime
}

pub struct PrefsView {
    workbench: Option<WeakEntity<Workbench>>,
    body_runtime: GxmlRuntime,
    pending_actions: Rc<RefCell<Vec<PrefsAction>>>,
    lang_select: Entity<SelectState<SearchableVec<GxmlSelectItem>>>,
    _lang_sub: Subscription,
    recent_limit: usize,
    recent_limit_input: Entity<InputState>,
    suppress_limit_sync: bool,
    _recent_limit_sub: Subscription,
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
        let active = current_language();
        let recent_limit = if persist_on_change {
            load_recent_files_limit()
        } else {
            crate::registered_recent_limit(cx)
        }
        .min(MAX_RECENT_FILES_LIMIT);

        let pending_actions = Rc::new(RefCell::new(Vec::new()));
        let mut body_runtime =
            build_prefs_body_runtime(active, recent_limit, pending_actions.clone());
        body_runtime.states.sync(&body_runtime.document.root, window, cx);

        let lang_select = body_runtime
            .states
            .select_by_id("prefs-lang-host")
            .expect("prefs.gxml must define Select#prefs-lang-host");
        let wb_clone = workbench.clone();
        let _lang_sub = cx.subscribe_in(
            &lang_select,
            window,
            move |this, _, event: &SelectEvent<SearchableVec<GxmlSelectItem>>, _, cx| {
                if let SelectEvent::Confirm(Some(code)) = event {
                    let lang = Language::from_code(code);
                    set_language(lang);
                    if this.persist_on_change {
                        save_language(lang);
                    }
                    crate::rebuild_menus(cx);
                    if let Some(wb) = wb_clone.as_ref().and_then(|w| w.upgrade()) {
                        wb.update(cx, |_, cx| cx.notify());
                    }
                    cx.notify();
                }
            },
        );

        let recent_limit_input = body_runtime
            .states
            .input_by_id("prefs-recent-input")
            .expect("prefs.gxml must define Input#prefs-recent-input");
        let _recent_limit_sub = cx.subscribe_in(
            &recent_limit_input,
            window,
            move |this, state, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    if this.suppress_limit_sync {
                        return;
                    }
                    let raw = state.read(cx).value().trim().to_owned();
                    if let Ok(parsed) = raw.parse::<usize>() {
                        this.apply_recent_limit(parsed, false, window, cx);
                    }
                }
                InputEvent::PressEnter { .. } | InputEvent::Blur => {
                    let raw = state.read(cx).value().trim().to_owned();
                    let next = raw.parse::<usize>().unwrap_or(this.recent_limit);
                    this.apply_recent_limit(next, true, window, cx);
                }
                _ => {}
            },
        );

        let mut view = Self {
            workbench,
            body_runtime,
            pending_actions,
            lang_select,
            _lang_sub,
            recent_limit,
            recent_limit_input,
            suppress_limit_sync: false,
            _recent_limit_sub,
            assoc_status: check_gxml_association(),
            assoc_message: None,
            persist_on_change,
            in_dialog: false,
        };
        view.sync_body_runtime();
        view
    }

    pub fn set_persist_on_change(&mut self, persist: bool) {
        self.persist_on_change = persist;
    }

    pub fn selected_language(&self, cx: &App) -> Option<Language> {
        self.lang_select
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
            self.suppress_limit_sync = true;
            let text = clamped.to_string();
            self.body_runtime
                .set_attr("prefs-recent-input", "value", text.clone());
            self.recent_limit_input
                .update(cx, |input, cx| input.set_value(text, window, cx));
            self.suppress_limit_sync = false;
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

    pub fn select_language(&mut self, lang: Language, window: &mut Window, cx: &mut Context<Self>) {
        set_language(lang);
        if self.persist_on_change {
            save_language(lang);
        }
        crate::rebuild_menus(cx);
        let code = lang.code().to_owned();
        self.body_runtime
            .set_attr("prefs-lang-host", "value", code.clone());
        self.lang_select
            .update(cx, |state, cx| state.set_selected_value(&code, window, cx));
        if let Some(wb) = self.workbench.as_ref().and_then(|w| w.upgrade()) {
            wb.update(cx, |_, cx| cx.notify());
        }
        cx.notify();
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
            .set_text("prefs_lang_section", tr("prefs.lang.section"));
        self.body_runtime
            .set_text("prefs_lang_label", tr("prefs.lang.label"));
        self.body_runtime
            .set_text("prefs_recent_section", tr("prefs.recent.section"));
        self.body_runtime
            .set_text("prefs_recent_limit_label", tr("prefs.recent.limit_label"));
        self.body_runtime.set_text(
            "prefs_recent_limit_range",
            format!("(0–{MAX_RECENT_FILES_LIMIT})"),
        );

        let is_registered = self.assoc_status.is_registered();
        self.body_runtime
            .set_text("prefs_assoc_section", tr("prefs.assoc.section"));
        self.body_runtime.set_attr(
            "prefs_assoc_tag",
            "variant",
            if is_registered { "success" } else { "secondary" },
        );
        self.body_runtime.set_attr(
            "prefs_assoc_tag",
            "label",
            if is_registered {
                tr("prefs.assoc.registered")
            } else {
                tr("prefs.assoc.not_registered")
            },
        );
        self.body_runtime
            .set_text("prefs_assoc_desc", tr("prefs.assoc.desc"));
        self.body_runtime
            .set_text("prefs_assoc_platform", platform_label());
        self.body_runtime.set_text(
            "prefs_assoc_path",
            if let AssocStatus::Registered(p) = &self.assoc_status {
                p.clone()
            } else {
                String::new()
            },
        );
        if let Some(msg) = &self.assoc_message {
            self.body_runtime
                .set_text("prefs_assoc_message", msg.clone());
            self.body_runtime.set_visible("prefs_assoc_message", true);
        } else {
            self.body_runtime.set_visible("prefs_assoc_message", false);
        }
        self.body_runtime
            .set_attr("prefs-register-gxml", "label", tr("prefs.assoc.register_btn"));
        self.body_runtime.set_attr(
            "prefs-unregister-gxml",
            "label",
            tr("prefs.assoc.unregister_btn"),
        );
    }
}

impl Render for PrefsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.body_runtime.prepare(window, cx);
        let actions: Vec<PrefsAction> = self.pending_actions.borrow_mut().drain(..).collect();
        for action in actions {
            match action {
                PrefsAction::RecentDec => {
                    let next = self.recent_limit.saturating_sub(1);
                    self.apply_recent_limit(next, true, window, cx);
                }
                PrefsAction::RecentInc => {
                    let next = (self.recent_limit + 1).min(MAX_RECENT_FILES_LIMIT);
                    self.apply_recent_limit(next, true, window, cx);
                }
                PrefsAction::RegisterGxml => {
                    self.handle_register(cx);
                }
                PrefsAction::UnregisterGxml => {
                    self.handle_unregister(cx);
                }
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
