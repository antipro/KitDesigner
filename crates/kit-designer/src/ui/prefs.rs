use crate::file_assoc::{
    AssocStatus, check_gxml_association, platform_label, register_gxml_association,
    unregister_gxml_association,
};
use crate::i18n::{Language, current_language, set_language, tr};
use crate::prefs::{MAX_RECENT_FILES_LIMIT, load_recent_files_limit, save_language, save_recent_files_limit};
use crate::ui::Workbench;
use gpui_kit::component::{
    ActiveTheme as _, IconName, IndexPath, Sizable as _, StyledExt as _, TitleBar, h_flex, v_flex,
    button::{Button, ButtonVariants as _},
    input::{Input, InputEvent, InputState},
    select::{Select, SelectEvent, SelectItem, SelectState},
    tag::Tag,
};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, Styled as _, Subscription,
    TitlebarOptions, WeakEntity, Window, WindowBounds, WindowOptions, div, open_window,
    prelude::FluentBuilder as _, px, size,
};

#[derive(Clone, Debug)]
struct LanguageOption {
    lang: Language,
}

impl SelectItem for LanguageOption {
    type Value = Language;

    fn title(&self) -> SharedString {
        self.lang.native_name().into()
    }

    fn value(&self) -> &Self::Value {
        &self.lang
    }
}

pub struct PrefsView {
    workbench: Option<WeakEntity<Workbench>>,
    lang_select: Entity<SelectState<Vec<LanguageOption>>>,
    _lang_sub: Subscription,
    recent_limit: usize,
    recent_limit_input: Entity<InputState>,
    suppress_limit_sync: bool,
    _recent_limit_sub: Subscription,
    assoc_status: AssocStatus,
    assoc_message: Option<String>,
    persist_on_change: bool,
}

impl PrefsView {
    pub fn new(
        workbench: Option<WeakEntity<Workbench>>,
        persist_on_change: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let options: Vec<LanguageOption> = Language::ALL
            .iter()
            .copied()
            .map(|lang| LanguageOption { lang })
            .collect();
        let active = current_language();
        let selected_ix = options
            .iter()
            .position(|opt| opt.lang == active)
            .map(IndexPath::new);

        let lang_select = cx.new(|cx| SelectState::new(options, selected_ix, window, cx));
        let wb_clone = workbench.clone();
        let _lang_sub = cx.subscribe_in(
            &lang_select,
            window,
            move |this, _, event: &SelectEvent<Vec<LanguageOption>>, _, cx| {
                if let SelectEvent::Confirm(Some(lang)) = event {
                    set_language(*lang);
                    if this.persist_on_change {
                        save_language(*lang);
                    }
                    crate::rebuild_menus(cx);
                    if let Some(wb) = wb_clone.as_ref().and_then(|w| w.upgrade()) {
                        wb.update(cx, |_, cx| cx.notify());
                    }
                    cx.notify();
                }
            },
        );

        let recent_limit = if persist_on_change {
            load_recent_files_limit()
        } else {
            crate::registered_recent_limit(cx)
        }
        .min(MAX_RECENT_FILES_LIMIT);
        let recent_limit_input =
            cx.new(|cx| InputState::new(window, cx).default_value(recent_limit.to_string()));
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

        Self {
            workbench,
            lang_select,
            _lang_sub,
            recent_limit,
            recent_limit_input,
            suppress_limit_sync: false,
            _recent_limit_sub,
            assoc_status: check_gxml_association(),
            assoc_message: None,
            persist_on_change,
        }
    }

    pub fn set_persist_on_change(&mut self, persist: bool) {
        self.persist_on_change = persist;
    }

    pub fn selected_language(&self, cx: &App) -> Option<Language> {
        self.lang_select.read(cx).selected_value().copied()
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
        if let Some(ix) = Language::ALL.iter().position(|&l| l == lang) {
            self.lang_select
                .update(cx, |state, cx| state.set_selected_index(Some(IndexPath::new(ix)), window, cx));
        }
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
}

impl Render for PrefsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_registered = self.assoc_status.is_registered();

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
                    .child(
                        v_flex()
                            .gap_4()
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(tr("prefs.lang.section")),
                                    )
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .justify_between()
                                            .items_center()
                                            .gap_3()
                                            .child(div().text_sm().child(tr("prefs.lang.label")))
                                            .child(
                                                div().id("prefs-lang-host").w(px(220.)).child(
                                                    Select::new(&self.lang_select)
                                                        .id("prefs-lang-select")
                                                        .small()
                                                        .menu_max_h(px(400.)),
                                                ),
                                            ),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .gap_2()
                                    .p_3()
                                    .rounded(cx.theme().radius_lg)
                                    .border_1()
                                    .border_color(cx.theme().border)
                                    .bg(cx.theme().secondary.opacity(0.35))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(tr("prefs.recent.section")),
                                    )
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .justify_between()
                                            .items_center()
                                            .gap_3()
                                            .child(
                                                h_flex()
                                                    .gap_2()
                                                    .items_center()
                                                    .child(div().text_sm().child(tr("prefs.recent.limit_label")))
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child(format!("(0–{MAX_RECENT_FILES_LIMIT})")),
                                                    ),
                                            )
                                            .child(
                                                h_flex()
                                                    .gap_1()
                                                    .items_center()
                                                    .child(
                                                        Button::new("prefs-recent-dec")
                                                            .outline()
                                                            .small()
                                                            .icon(IconName::Minus)
                                                            .on_click(cx.listener(|this, _, window, cx| {
                                                                let next = this.recent_limit.saturating_sub(1);
                                                                this.apply_recent_limit(next, true, window, cx);
                                                            })),
                                                    )
                                                    .child(
                                                        div()
                                                            .w(px(64.))
                                                            .child(Input::new(&self.recent_limit_input).small()),
                                                    )
                                                    .child(
                                                        Button::new("prefs-recent-inc")
                                                            .outline()
                                                            .small()
                                                            .icon(IconName::Plus)
                                                            .on_click(cx.listener(|this, _, window, cx| {
                                                                let next = (this.recent_limit + 1).min(MAX_RECENT_FILES_LIMIT);
                                                                this.apply_recent_limit(next, true, window, cx);
                                                            })),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .gap_2p5()
                                    .p_3()
                                    .rounded(cx.theme().radius_lg)
                                    .border_1()
                                    .border_color(cx.theme().border)
                                    .bg(cx.theme().secondary.opacity(0.35))
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .items_center()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(tr("prefs.assoc.section")),
                                            )
                                            .child(if is_registered {
                                                Tag::success().xsmall().child(tr("prefs.assoc.registered"))
                                            } else {
                                                Tag::secondary().xsmall().child(tr("prefs.assoc.not_registered"))
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(tr("prefs.assoc.desc")),
                                    )
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .text_xs()
                                            .child(
                                                div()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(platform_label()),
                                            )
                                            .child(
                                                div().font_semibold().child(if let AssocStatus::Registered(p) = &self.assoc_status {
                                                    p.clone()
                                                } else {
                                                    String::new()
                                                }),
                                            ),
                                    )
                                    .when_some(self.assoc_message.as_ref(), |this, msg| {
                                        this.child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().primary)
                                                .child(msg.clone()),
                                        )
                                    })
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .pt_1()
                                            .child(
                                                Button::new("prefs-register-gxml")
                                                    .primary()
                                                    .small()
                                                    .label(tr("prefs.assoc.register_btn"))
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.handle_register(cx);
                                                    })),
                                            )
                                            .child(
                                                Button::new("prefs-unregister-gxml")
                                                    .outline()
                                                    .small()
                                                    .label(tr("prefs.assoc.unregister_btn"))
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.handle_unregister(cx);
                                                    })),
                                            ),
                                    ),
                            ),
                    )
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
    }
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
