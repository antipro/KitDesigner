use crate::catalog::{
    CopiedAttributes, PasteAttrsReport, apply_matched_attrs, capture_node_attrs,
    create_default_node,
};
use crate::decorator::{
    DeleteNodeAction, DraggedItem, DuplicateNodeAction, MoveSiblingAction, ResizeAxis,
    WrapNodeAction, default_resize_bounds,
};
use crate::document::{
    DropPosition, delete_node, duplicate_node, insert_near_target, move_node, node_count,
    reorder_sibling, wrap_node,
};
use crate::history::HistoryStack;
use crate::i18n::tr;
use crate::ui::{
    CenterMode, InspectorTab, ViewportPreset,
    canvas::render_canvas,
    hierarchy::render_hierarchy,
    inspector::render_inspector,
    palette::render_palette,
    xml_editor::render_xml_editor,
};
use gxml_render::{GxmlDocument, GxmlNode, GxmlRuntime};
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::{
    ActiveTheme as _, Colorize as _, Disableable as _, Icon, IconName, Sizable as _, StyledExt as _,
    Theme, ThemeMode, TitleBar, WindowExt as _, h_flex, v_flex,
    button::{Button, ButtonVariants as _, DropdownButton},
    color_picker::{ColorPickerEvent, ColorPickerState},
    slider::{SliderEvent, SliderState, SliderValue},
    combobox::{ComboboxEvent, ComboboxState},
    dialog::{DialogClose, DialogFooter},
    h_resizable,
    input::{EditorState, InputEvent, InputState, RopeExt as _},
    resizable_panel,
    scroll::ScrollableElement as _,
    searchable_list::SearchableVec,
    status_bar::StatusBar,
    tab::{Tab, TabBar},
    toolbar::Toolbar,
    v_resizable,
};
use gpui_kit::assets::IconName as AssetIconName;
use gpui_kit::{
    Anchor, AnyElement, AppContext as _, Bounds, Context, Entity, FocusHandle, Focusable,
    InteractiveElement as _, IntoElement, KeyBinding, MouseButton, MouseMoveEvent, MouseUpEvent,
    ParentElement as _, Pixels, Point, Render, ScrollHandle, Styled as _, Subscription, Window,
    actions, div, px,
};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

const SAMPLE_LOGIN: &str = include_str!("../../../../samples/login_form.gxml");

pub const SAMPLES: &[(&str, &str)] = &[
    ("Login Form", SAMPLE_LOGIN),
    ("Telemetry Dashboard", include_str!("../../../../samples/dashboard.gxml")),
    ("Settings Panel", include_str!("../../../../samples/settings_panel.gxml")),
    ("IDE Workbench", include_str!("../../../../samples/ide_workbench.gxml")),
    ("AI Chat Studio", include_str!("../../../../samples/ai_chat_workspace.gxml")),
    ("Onboarding Wizard", include_str!("../../../../samples/onboarding_wizard.gxml")),
    ("Kanban Project Grid", include_str!("../../../../samples/project_kanban_grid.gxml")),
    ("E-Commerce Catalog", include_str!("../../../../samples/ecommerce_catalog.gxml")),
    ("CRM Directory", include_str!("../../../../samples/crm_directory.gxml")),
    ("Analytics Suite", include_str!("../../../../samples/analytics_suite.gxml")),
    ("CSS Theming", include_str!("../../../../samples/css_theming.gxml")),
];

pub const DESIGNER_KEY_CONTEXT: &str = "KitDesigner";

actions!(
    kit_designer,
    [
        UndoAction,
        RedoAction,
        OpenAboutAction,
        CheckUpdatesAction,
        OpenPrefsAction,
        QuitAction,
        OpenFileDialogAction,
        ClearRecentFilesAction,
        ExportPngAction,
        DeleteSelectedAction
    ]
);

pub fn bind_keybindings(cx: &mut gpui_kit::App) {
    cx.bind_keys([
        KeyBinding::new("delete", DeleteSelectedAction, Some(DESIGNER_KEY_CONTEXT)),
        KeyBinding::new("backspace", DeleteSelectedAction, Some(DESIGNER_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-z", UndoAction, Some(DESIGNER_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-shift-z", RedoAction, Some(DESIGNER_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-e", ExportPngAction, Some(DESIGNER_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-,", OpenPrefsAction, None),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-q", QuitAction, None),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-z", UndoAction, Some(DESIGNER_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-y", RedoAction, Some(DESIGNER_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-shift-z", RedoAction, Some(DESIGNER_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-e", ExportPngAction, Some(DESIGNER_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-,", OpenPrefsAction, None),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-q", QuitAction, None),
    ]);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingDiscardAction {
    NewDocument,
    OpenFileDialog,
    OpenRecentFile(PathBuf),
    LoadSample(usize),
    CloseWindow,
}

#[derive(Clone)]
pub struct ResizeSession {
    pub uid: u64,
    pub start_pos: Point<Pixels>,
    pub start_width: f32,
    pub start_height: f32,
    pub axis: ResizeAxis,
    pub width: f32,
    pub height: f32,
    pub offset_x: f32,
    pub offset_y: f32,
}

pub struct Workbench {
    pub focus_handle: FocusHandle,
    pub runtime: GxmlRuntime,
    pub history: HistoryStack,
    pub selected_uid: u64,
    pub current_file: Option<PathBuf>,
    pub center_mode: CenterMode,
    pub viewport: ViewportPreset,
    pub inspector_tab: InspectorTab,
    pub collapsed_categories: HashSet<String>,
    pub collapsed_outline_nodes: HashSet<u64>,
    pub outline_scroll_handle: ScrollHandle,
    pub palette_filter: Entity<InputState>,
    _palette_sub: Subscription,
    pub xml_editor: Entity<EditorState>,
    _xml_sub: Subscription,
    _xml_obs: Subscription,
    pub xml_error: Option<String>,
    suppress_xml_sync: bool,
    last_xml: String,
    last_observed_xml: String,
    inspector_inputs: HashMap<String, (Entity<InputState>, Subscription)>,
    inspector_combos: HashMap<String, (Entity<ComboboxState<SearchableVec<String>>>, Subscription)>,
    inspector_colors: HashMap<String, (Entity<ColorPickerState>, Subscription)>,
    inspector_sliders: HashMap<String, (Entity<SliderState>, Subscription)>,
    inspector_dim_units: HashMap<String, String>,
    resize_session: Option<ResizeSession>,
    copied_attrs: Option<CopiedAttributes>,
    persist_config: bool,
    force_close: bool,
    pub preview_status: Option<String>,
    pub recent_files: Vec<PathBuf>,
    pub recent_files_limit: usize,
    pub library_collapsed: bool,
    pub outline_collapsed: bool,
    pub inspector_collapsed: bool,
    pub upgrade_status: crate::upgrade::UpgradeStatus,
    upgrade_check_interactive: bool,
    about_dialog_open: Rc<Cell<bool>>,
    prefs_dialog_open: Rc<Cell<bool>>,
    upgrade_dialog_open: Rc<Cell<bool>>,
    pub last_artboard_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Workbench {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let doc = GxmlDocument::default();
        let selected_uid = doc.root.uid;
        let initial_xml = doc.to_xml_string();
        let history = HistoryStack::new(&doc);
        let mut runtime = GxmlRuntime::new(doc);
        runtime.set_embedded(true);

        let entity_weak = cx.entity().downgrade();
        crate::register_workbench(entity_weak.clone(), false, cx);
        runtime.set_controller(PreviewEventBridge {
            workbench: entity_weak,
        });

        let palette_filter =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter components…"));
        let palette_sub = cx.observe(&palette_filter, |_, _, cx| cx.notify());

        let xml_editor = cx.new(|cx| {
            let mut state = EditorState::new(window, cx)
                .line_number(true)
                .language("xml")
                .default_value(initial_xml.clone());
            state.lsp_mut().completion_provider =
                Some(std::rc::Rc::new(crate::ui::xml_editor::GxmlCompletionProvider));
            state
        });
        let xml_sub = cx.subscribe_in(&xml_editor, window, |this, state, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::Change) && !this.suppress_xml_sync {
                let text = state.read(cx).value().to_string();
                this.apply_xml_edit(text, window, cx);
            }
        });
        let xml_obs = cx.observe_in(&xml_editor, window, |this, state, window, cx| {
            let (text, cursor) = {
                let ed = state.read(cx);
                (ed.value().to_string(), ed.cursor())
            };
            if text != this.last_observed_xml {
                let inserted_empty_attr = !this.suppress_xml_sync
                    && text.len() >= this.last_observed_xml.len() + 3
                    && cursor <= text.len()
                    && text.is_char_boundary(cursor)
                    && text[..cursor].ends_with("=\"\"")
                    && text[..cursor - 3]
                        .chars()
                        .next_back()
                        .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
                this.last_observed_xml = text;
                if inserted_empty_attr {
                    let target_pos = state.read(cx).text().offset_to_position(cursor - 1);
                    state.update(cx, |ed, cx| {
                        ed.set_cursor_position(target_pos, window, cx);
                    });
                }
            }
        });

        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);

        let wb_close = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            let Some(wb) = wb_close.upgrade() else {
                return true;
            };
            let should_close_now = {
                let state = wb.read(cx);
                state.force_close || !state.history.is_dirty(&state.runtime.document)
            };
            if should_close_now {
                cx.quit();
                return true;
            }
            wb.update(cx, |this, cx| {
                this.request_discard_or_run(PendingDiscardAction::CloseWindow, window, cx);
            });
            false
        });

        cx.spawn_in(window, async move |weak_self, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(300))
                    .await;
                let keep_going = weak_self
                    .update_in(cx, |this, _window, cx| {
                        if this.runtime.reload_changed_stylesheets() {
                            cx.notify();
                        }
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        })
        .detach();

        Self {
            focus_handle,
            runtime,
            history,
            selected_uid,
            current_file: None,
            center_mode: CenterMode::Design,
            viewport: ViewportPreset::Responsive,
            inspector_tab: InspectorTab::Properties,
            collapsed_categories: HashSet::new(),
            collapsed_outline_nodes: HashSet::new(),
            outline_scroll_handle: ScrollHandle::new(),
            palette_filter,
            _palette_sub: palette_sub,
            xml_editor,
            _xml_sub: xml_sub,
            _xml_obs: xml_obs,
            xml_error: None,
            suppress_xml_sync: false,
            last_xml: initial_xml.clone(),
            last_observed_xml: initial_xml,
            inspector_inputs: HashMap::new(),
            inspector_combos: HashMap::new(),
            inspector_colors: HashMap::new(),
            inspector_sliders: HashMap::new(),
            inspector_dim_units: HashMap::new(),
            resize_session: None,
            copied_attrs: None,
            persist_config: false,
            force_close: false,
            preview_status: None,
            recent_files: Vec::new(),
            recent_files_limit: crate::prefs::DEFAULT_RECENT_FILES_LIMIT,
            library_collapsed: false,
            outline_collapsed: false,
            inspector_collapsed: false,
            upgrade_status: crate::upgrade::UpgradeStatus::Idle,
            upgrade_check_interactive: false,
            about_dialog_open: Rc::new(Cell::new(false)),
            prefs_dialog_open: Rc::new(Cell::new(false)),
            upgrade_dialog_open: Rc::new(Cell::new(false)),
            last_artboard_bounds: Rc::new(Cell::new(None)),
        }
    }

    pub fn document_title(&self) -> String {
        let name = self
            .current_file
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled.gxml");
        if self.history.is_dirty(&self.runtime.document) {
            format!("{name} *")
        } else {
            name.to_owned()
        }
    }

    fn clear_inspector_caches(&mut self) {
        self.inspector_inputs.clear();
        self.inspector_combos.clear();
        self.inspector_colors.clear();
        self.inspector_sliders.clear();
        self.inspector_dim_units.clear();
    }

    pub fn select_uid(&mut self, uid: u64, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
        let mut changed = false;
        let crumbs = crate::document::breadcrumbs_for_uid(&self.runtime.document.root, uid);
        for (ancestor_uid, _) in crumbs {
            if ancestor_uid != uid && self.collapsed_outline_nodes.remove(&ancestor_uid) {
                changed = true;
            }
        }
        if self.selected_uid != uid {
            self.selected_uid = uid;
            self.clear_inspector_caches();
            changed = true;
        }
        let rows = crate::document::build_outline_with_collapsed(
            &self.runtime.document.root,
            &self.collapsed_outline_nodes,
        );
        if let Some(ix) = rows.iter().position(|r| r.uid == uid) {
            self.outline_scroll_handle.scroll_to_item(ix);
        }
        if changed {
            cx.notify();
        }
    }

    pub fn set_persist_config(&mut self, persist: bool, cx: &mut Context<Self>) {
        self.persist_config = persist;
        crate::register_workbench(cx.entity().downgrade(), persist, cx);
    }

    pub fn toggle_library_collapsed(&mut self, cx: &mut Context<Self>) {
        self.library_collapsed = !self.library_collapsed;
        self.save_config_if_enabled(cx);
        cx.notify();
    }

    pub fn toggle_outline_collapsed(&mut self, cx: &mut Context<Self>) {
        self.outline_collapsed = !self.outline_collapsed;
        self.save_config_if_enabled(cx);
        cx.notify();
    }

    pub fn toggle_outline_node_collapsed(&mut self, uid: u64, cx: &mut Context<Self>) {
        if !self.collapsed_outline_nodes.remove(&uid) {
            self.collapsed_outline_nodes.insert(uid);
        }
        cx.notify();
    }

    pub fn toggle_inspector_collapsed(&mut self, cx: &mut Context<Self>) {
        self.inspector_collapsed = !self.inspector_collapsed;
        self.save_config_if_enabled(cx);
        cx.notify();
    }

    pub fn current_config(&self, cx: &gpui_kit::App) -> crate::prefs::AppConfig {
        let limit = self.recent_files_limit.min(crate::prefs::MAX_RECENT_FILES_LIMIT);
        crate::prefs::AppConfig {
            language: crate::i18n::current_language().code().to_owned(),
            theme: if cx.theme().is_dark() {
                "dark".to_owned()
            } else {
                "light".to_owned()
            },
            view_mode: self.center_mode.config_key().to_owned(),
            last_file: self
                .current_file
                .as_ref()
                .map(|p| p.display().to_string()),
            recent_files_limit: limit,
            recent_files: self
                .recent_files
                .iter()
                .take(limit)
                .map(|p| p.display().to_string())
                .collect(),
            library_collapsed: self.library_collapsed,
            outline_collapsed: self.outline_collapsed,
            inspector_collapsed: self.inspector_collapsed,
        }
    }

    pub fn save_config_if_enabled(&self, cx: &gpui_kit::App) {
        if !self.persist_config {
            return;
        }
        crate::prefs::save_config(&self.current_config(cx));
    }

    pub fn apply_startup_config(
        &mut self,
        cfg: &crate::prefs::AppConfig,
        open_last_file: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mode = if cfg.theme.eq_ignore_ascii_case("dark") {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Theme::change(mode, Some(window), cx);
        self.center_mode = CenterMode::from_config_key(&cfg.view_mode);
        self.library_collapsed = cfg.library_collapsed;
        self.outline_collapsed = cfg.outline_collapsed;
        self.inspector_collapsed = cfg.inspector_collapsed;
        self.recent_files_limit = cfg.recent_files_limit.min(crate::prefs::MAX_RECENT_FILES_LIMIT);
        crate::set_registered_recent_limit(self.recent_files_limit, cx);
        self.recent_files = cfg
            .recent_files
            .iter()
            .take(self.recent_files_limit)
            .map(PathBuf::from)
            .collect();
        if open_last_file
            && let Some(path_str) = &cfg.last_file
        {
            let path = PathBuf::from(path_str);
            if path.is_file() {
                self.load_file_path(path, window, cx);
            }
        }
        cx.notify();
    }

    pub fn set_recent_files_limit(&mut self, limit: usize, cx: &mut Context<Self>) {
        self.recent_files_limit = limit.min(crate::prefs::MAX_RECENT_FILES_LIMIT);
        crate::set_registered_recent_limit(self.recent_files_limit, cx);
        self.recent_files.truncate(self.recent_files_limit);
        self.save_config_if_enabled(cx);
        cx.notify();
    }

    pub fn clear_recent_files(&mut self, cx: &mut Context<Self>) {
        self.recent_files.clear();
        self.save_config_if_enabled(cx);
        cx.notify();
    }

    pub fn open_recent_file(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(path) = self.recent_files.get(index).cloned() {
            self.request_discard_or_run(PendingDiscardAction::OpenRecentFile(path), window, cx);
        }
    }

    fn record_recent_file(&mut self, path: &Path) {
        self.recent_files.retain(|existing| existing != path);
        if self.recent_files_limit > 0 {
            self.recent_files.insert(0, path.to_path_buf());
            self.recent_files.truncate(self.recent_files_limit);
        }
    }

    pub fn open_about(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::about::open_about_dialog(cx.entity(), self.about_dialog_open.clone(), window, cx);
    }

    fn close_about_dialog_if_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.about_dialog_open.replace(false) {
            window.close_dialog(cx);
        }
    }

    pub fn show_upgrade_release(
        &mut self,
        release: crate::upgrade::ReleaseInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(
            self.upgrade_status,
            crate::upgrade::UpgradeStatus::Downloading { .. }
                | crate::upgrade::UpgradeStatus::ReadyToInstall { .. }
        ) {
            self.close_about_dialog_if_open(window, cx);
            self.open_upgrade_dialog(window, cx);
            return;
        }
        self.upgrade_status = crate::upgrade::UpgradeStatus::Available(release);
        self.close_about_dialog_if_open(window, cx);
        self.open_upgrade_dialog(window, cx);
    }

    pub fn check_for_updates(
        &mut self,
        interactive: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::upgrade::{UpgradeStatus, check_for_upgrade};
        if cfg!(debug_assertions) {
            if interactive {
                if self.about_dialog_open.get() {
                    self.upgrade_status = UpgradeStatus::Error {
                        release: None,
                        message: "Only available in release builds.".to_owned(),
                    };
                    cx.notify();
                } else {
                    window.push_notification(
                        "Update check is only available in release builds.",
                        cx,
                    );
                }
            }
            return;
        }
        if matches!(
            self.upgrade_status,
            UpgradeStatus::Downloading { .. } | UpgradeStatus::ReadyToInstall { .. }
        ) {
            if interactive {
                self.close_about_dialog_if_open(window, cx);
                self.open_upgrade_dialog(window, cx);
            }
            return;
        }
        if matches!(self.upgrade_status, UpgradeStatus::Checking) {
            self.upgrade_check_interactive |= interactive;
            cx.notify();
            return;
        }
        if interactive && matches!(self.upgrade_status, UpgradeStatus::Available(_)) {
            self.close_about_dialog_if_open(window, cx);
            self.open_upgrade_dialog(window, cx);
            return;
        }

        let current_version = env!("CARGO_PKG_VERSION").to_owned();
        self.upgrade_check_interactive = interactive;
        self.upgrade_status = UpgradeStatus::Checking;
        cx.notify();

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
                if matches!(
                    this.upgrade_status,
                    UpgradeStatus::Downloading { .. } | UpgradeStatus::ReadyToInstall { .. }
                ) {
                    return;
                }
                let interactive = std::mem::take(&mut this.upgrade_check_interactive);
                match outcome {
                    Ok(Ok(res)) if res.has_upgrade => {
                        this.upgrade_status = UpgradeStatus::Available(res.latest);
                        this.close_about_dialog_if_open(window, cx);
                        this.open_upgrade_dialog(window, cx);
                    }
                    Ok(Ok(res)) => {
                        this.upgrade_status = UpgradeStatus::UpToDate;
                        if interactive && !this.about_dialog_open.get() {
                            window.push_notification(
                                format!("Kit Designer is up to date (v{}).", res.current_version),
                                cx,
                            );
                        }
                    }
                    Ok(Err(err)) | Err(err) => {
                        if interactive {
                            this.upgrade_status = UpgradeStatus::Error {
                                release: None,
                                message: err.clone(),
                            };
                            if !this.about_dialog_open.get() {
                                window.push_notification(
                                    format!("Update check failed: {err}"),
                                    cx,
                                );
                            }
                        } else {
                            this.upgrade_status = UpgradeStatus::Idle;
                            crate::logger::warn("upgrade", &format!("Background update check failed: {err}"));
                        }
                    }
                }
                cx.notify();
                window.refresh();
            });
        })
        .detach();
    }

    pub fn start_upgrade_download(
        &mut self,
        release: crate::upgrade::ReleaseInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::upgrade::{DownloadProgressState, UpgradeStatus, download_release_asset};
        if matches!(
            self.upgrade_status,
            UpgradeStatus::Downloading { .. } | UpgradeStatus::ReadyToInstall { .. }
        ) {
            return;
        }
        let Some(asset) = release.asset.clone() else {
            cx.open_url(&release.html_url);
            return;
        };

        let progress = std::sync::Arc::new(DownloadProgressState::new());
        self.upgrade_status = UpgradeStatus::Downloading {
            release: release.clone(),
            downloaded: 0,
            total: (asset.size > 0).then_some(asset.size),
        };
        cx.notify();

        let progress_worker = progress.clone();
        let url = asset.download_url;
        let file_name = asset.name;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(download_release_asset(&url, &file_name, progress_worker));
        });

        cx.spawn_in(window, async move |weak_self, cx| {
            let outcome = loop {
                match rx.try_recv() {
                    Ok(res) => break Ok(res),
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        let (downloaded, total) = progress.snapshot();
                        let updated = weak_self
                            .update_in(cx, |this, _window, cx| {
                                if let UpgradeStatus::Downloading {
                                    downloaded: cur_dl,
                                    total: cur_tot,
                                    ..
                                } = &mut this.upgrade_status
                                {
                                    *cur_dl = downloaded;
                                    if total.is_some() {
                                        *cur_tot = total;
                                    }
                                    cx.notify();
                                }
                            })
                            .is_ok();
                        if !updated {
                            return;
                        }
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(100))
                            .await;
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        break Err("Download task closed unexpectedly".to_owned());
                    }
                }
            };

            _ = weak_self.update_in(cx, |this, _window, cx| {
                match outcome {
                    Ok(Ok(installer_path)) => {
                        this.launch_downloaded_installer_and_quit(
                            release,
                            &installer_path,
                            cx,
                        );
                    }
                    Ok(Err(err)) | Err(err) => {
                        this.upgrade_status = UpgradeStatus::Error {
                            release: Some(release),
                            message: err,
                        };
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    fn launch_downloaded_installer_and_quit(
        &mut self,
        release: crate::upgrade::ReleaseInfo,
        installer_path: &std::path::Path,
        cx: &mut Context<Self>,
    ) {
        use crate::upgrade::{UpgradeStatus, launch_installer};
        self.upgrade_status = UpgradeStatus::ReadyToInstall {
            release: release.clone(),
            installer_path: installer_path.to_path_buf(),
        };
        match launch_installer(installer_path) {
            Ok(()) => {
                self.force_close = true;
                cx.quit();
            }
            Err(err) => {
                self.upgrade_status = UpgradeStatus::Error {
                    release: Some(release),
                    message: err,
                };
                cx.notify();
            }
        }
    }

    pub fn open_upgrade_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use crate::upgrade::{UpgradeStatus, format_bytes};
        if self.upgrade_dialog_open.get() {
            return;
        }
        self.upgrade_dialog_open.set(true);
        let upgrade_open_close = self.upgrade_dialog_open.clone();
        let wb_entity = cx.entity();
        let current_version = format!("v{}", env!("CARGO_PKG_VERSION"));

        window.open_dialog(cx, move |dialog, _, cx| {
            let status = wb_entity.read(cx).upgrade_status.clone();
            let wb_download = wb_entity.clone();
            let wb_install = wb_entity.clone();
            let wb_retry = wb_entity.clone();
            let upgrade_open_for_close = upgrade_open_close.clone();

            let Some(release) = status.active_release().cloned() else {
                return dialog
                    .title("Software Update")
                    .width(px(480.))
                    .overlay_closable(false)
                    .on_close(move |_, _, _| {
                        upgrade_open_for_close.set(false);
                    })
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child("You are already running the latest version."),
                    )
                    .footer(
                        DialogFooter::new().child(
                            DialogClose::new().child(
                                Button::new("upgrade-close-empty")
                                    .primary()
                                    .label(tr("common.close")),
                            ),
                        ),
                    );
            };

            let notes = release.body.trim().to_string();
            let html_url = release.html_url.clone();

            let mut body = v_flex()
                .gap_3()
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child("A new version of Kit Designer is available."),
                )
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .p_3()
                        .rounded(cx.theme().radius)
                        .border_1()
                        .border_color(cx.theme().border)
                        .child(
                            v_flex()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child("Current Version"),
                                )
                                .child(div().text_sm().font_medium().child(current_version.clone())),
                        )
                        .child(Icon::new(IconName::ArrowRight).small())
                        .child(
                            v_flex()
                                .gap_0p5()
                                .items_end()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child("Latest Version"),
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .font_bold()
                                        .text_color(cx.theme().primary)
                                        .child(release.tag_name.clone()),
                                ),
                        ),
                );

            if !notes.is_empty() {
                body = body.child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_medium()
                                .text_color(cx.theme().muted_foreground)
                                .child("Release Notes"),
                        )
                        .child(
                            div()
                                .id("upgrade-release-notes")
                                .max_h(px(180.))
                                .overflow_y_scrollbar()
                                .p_2p5()
                                .rounded(cx.theme().radius)
                                .border_1()
                                .border_color(cx.theme().border)
                                .text_xs()
                                .child(notes),
                        ),
                );
            }

            if let Some(asset) = &release.asset {
                let size_str = if asset.size > 0 {
                    format!(" ({})", format_bytes(asset.size))
                } else {
                    String::new()
                };
                body = body.child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .text_xs()
                        .child(
                            div()
                                .text_color(cx.theme().muted_foreground)
                                .child("Package"),
                        )
                        .child(
                            div()
                                .font_medium()
                                .child(format!("{}{}", asset.name, size_str)),
                        ),
                );
            } else {
                body = body.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("No direct installer found for this platform. Open GitHub Releases to download manually."),
                );
            }

            match &status {
                UpgradeStatus::Downloading {
                    downloaded, total, ..
                } => {
                    let fraction = total
                        .filter(|&t| t > 0)
                        .map(|t| (*downloaded as f32 / t as f32).clamp(0.0, 1.0))
                        .unwrap_or(0.0);
                    let pct = (fraction * 100.0).round() as u64;
                    let progress_label = match total {
                        Some(t) if *t > 0 => format!(
                            "Downloading... {}% ({} / {})",
                            pct,
                            format_bytes(*downloaded),
                            format_bytes(*t)
                        ),
                        _ => format!("Downloading... ({})", format_bytes(*downloaded)),
                    };
                    body = body.child(
                        v_flex()
                            .gap_1p5()
                            .child(div().text_xs().font_medium().child(progress_label))
                            .child(
                                div()
                                    .w(px(430.))
                                    .h(px(6.))
                                    .rounded_full()
                                    .bg(cx.theme().secondary)
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .h_full()
                                            .w(px(430.0 * fraction))
                                            .rounded_full()
                                            .bg(cx.theme().primary),
                                    ),
                            ),
                    );
                }
                UpgradeStatus::ReadyToInstall { .. } => {
                    body = body.child(
                        div()
                            .text_xs()
                            .font_medium()
                            .text_color(cx.theme().primary)
                            .child("Installer downloaded and launching..."),
                    );
                }
                UpgradeStatus::Error { message, .. } => {
                    body = body.child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().danger)
                            .child(message.clone()),
                    );
                }
                _ => {}
            }

            let footer = match &status {
                UpgradeStatus::Downloading { .. } => DialogFooter::new().gap_2().child(
                    Button::new("upgrade-downloading-btn")
                        .primary()
                        .disabled(true)
                        .label("Downloading..."),
                ),
                UpgradeStatus::ReadyToInstall {
                    release,
                    installer_path,
                } => {
                    let rel = release.clone();
                    let path = installer_path.clone();
                    DialogFooter::new()
                        .gap_2()
                        .child(
                            DialogClose::new().child(
                                Button::new("upgrade-later-btn")
                                    .outline()
                                    .label("Later"),
                            ),
                        )
                        .child(
                            Button::new("upgrade-install-now-btn")
                                .primary()
                                .label("Install & Relaunch")
                                .on_click(move |_, window, cx| {
                                    let wb = wb_install.clone();
                                    let rel = rel.clone();
                                    let path = path.clone();
                                    window.defer(cx, move |_, cx| {
                                        wb.update(cx, |this, cx| {
                                            this.launch_downloaded_installer_and_quit(
                                                rel,
                                                &path,
                                                cx,
                                            );
                                        });
                                    });
                                }),
                        )
                }
                UpgradeStatus::Error { release, .. } => {
                    let rel_opt = release.clone();
                    let url_fallback = html_url.clone();
                    let mut ft = DialogFooter::new().gap_2().child(
                        DialogClose::new().child(
                            Button::new("upgrade-dismiss-err-btn")
                                .outline()
                                .label(tr("common.close")),
                        ),
                    );
                    if let Some(rel) = rel_opt {
                        if rel.asset.is_some() {
                            ft = ft.child(
                                Button::new("upgrade-retry-btn")
                                    .primary()
                                    .label("Retry")
                                    .on_click(move |_, window, cx| {
                                        let wb = wb_retry.clone();
                                        let rel = rel.clone();
                                        window.defer(cx, move |window, cx| {
                                            wb.update(cx, |this, cx| {
                                                this.start_upgrade_download(rel, window, cx);
                                            });
                                        });
                                    }),
                            );
                        } else {
                            ft = ft.child(
                                Button::new("upgrade-open-url-err-btn")
                                    .primary()
                                    .label("Open Releases")
                                    .on_click(move |_, _, cx| {
                                        cx.open_url(&url_fallback);
                                    }),
                            );
                        }
                    }
                    ft
                }
                _ => {
                    let rel = release.clone();
                    let url_fallback = html_url.clone();
                    let has_asset = rel.asset.is_some();
                    DialogFooter::new()
                        .gap_2()
                        .child(
                            DialogClose::new().child(
                                Button::new("upgrade-later-btn")
                                    .outline()
                                    .label("Later"),
                            ),
                        )
                        .child(if has_asset {
                            Button::new("upgrade-download-btn")
                                .primary()
                                .label("Download & Install")
                                .on_click(move |_, window, cx| {
                                    let wb = wb_download.clone();
                                    let rel = rel.clone();
                                    window.defer(cx, move |window, cx| {
                                        wb.update(cx, |this, cx| {
                                            this.start_upgrade_download(rel, window, cx);
                                        });
                                    });
                                })
                        } else {
                            Button::new("upgrade-open-url-btn")
                                .primary()
                                .label("Open Releases")
                                .on_click(move |_, _, cx| {
                                    cx.open_url(&url_fallback);
                                })
                        })
                }
            };

            let is_downloading = matches!(status, UpgradeStatus::Downloading { .. });
            dialog
                .title(format!("Update Available ({})", release.tag_name))
                .width(px(480.))
                .overlay_closable(false)
                .keyboard(!is_downloading)
                .close_button(!is_downloading)
                .on_close(move |_, _, _| {
                    upgrade_open_for_close.set(false);
                })
                .child(body)
                .footer(footer)
        });
    }

    pub fn open_prefs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        crate::set_registered_recent_limit(self.recent_files_limit, cx);
        if let Some(view) = crate::ui::prefs::open_prefs_dialog(
            Some(cx.entity().downgrade()),
            self.persist_config,
            self.prefs_dialog_open.clone(),
            window,
            cx,
        ) {
            crate::set_registered_prefs_view(Some(view), cx);
        }
    }

    pub fn copied_attrs(&self) -> Option<&CopiedAttributes> {
        self.copied_attrs.as_ref()
    }

    pub fn copy_node_attrs(&mut self, uid: u64, cx: &mut Context<Self>) {
        let Some(node) = self.runtime.document.find_by_uid(uid) else {
            return;
        };
        let captured = capture_node_attrs(node);
        let msg = format!(
            "Copied {} attrs from <{}>",
            captured.attrs.len(),
            captured.source_tag
        );
        crate::logger::info("inspector", &msg);
        self.preview_status = Some(msg);
        self.copied_attrs = Some(captured);
        cx.notify();
    }

    pub fn paste_matched_attrs(
        &mut self,
        uid: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<PasteAttrsReport> {
        let copied = self.copied_attrs.clone()?;
        let prev = self.runtime.document.clone();
        let before_attrs = prev.find_by_uid(uid)?.attrs.clone();
        let target_tag = prev.find_by_uid(uid)?.tag.clone();

        let report = {
            let target = self.runtime.document.find_by_uid_mut(uid)?;
            apply_matched_attrs(target, &copied)
        };
        let after_attrs = &self.runtime.document.find_by_uid(uid)?.attrs;

        let msg = if report.skipped.is_empty() {
            format!(
                "Applied {} matching attrs from <{}> to <{}>",
                report.applied.len(),
                copied.source_tag,
                target_tag
            )
        } else {
            format!(
                "Applied {}/{} matching attrs to <{}> (skipped: {})",
                report.applied.len(),
                copied.attrs.len(),
                target_tag,
                report.skipped.join(", ")
            )
        };
        crate::logger::info("inspector", &msg);
        self.preview_status = Some(msg);

        if after_attrs != &before_attrs {
            self.clear_inspector_caches();
            self.record_change(prev, window, cx);
        } else {
            cx.notify();
        }
        Some(report)
    }

    pub fn toggle_palette_category(&mut self, category: &str) {
        if !self.collapsed_categories.remove(category) {
            self.collapsed_categories.insert(category.to_owned());
        }
    }

    pub fn set_viewport(&mut self, preset: ViewportPreset) {
        self.viewport = preset;
    }

    pub fn set_inspector_tab(&mut self, tab: InspectorTab) {
        self.inspector_tab = tab;
    }

    fn record_change(&mut self, prev: GxmlDocument, window: &mut Window, cx: &mut Context<Self>) {
        self.history.push(prev);
        self.sync_editor_from_document(window, cx);
        cx.notify();
    }

    pub fn sync_editor_from_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let xml = self.runtime.document.to_xml_string();
        if xml != self.last_xml {
            self.last_xml = xml.clone();
            self.xml_error = None;
            let editor = self.xml_editor.clone();
            let wb = cx.entity().downgrade();
            window.defer(cx, move |window, cx| {
                let Some(wb) = wb.upgrade() else {
                    return;
                };
                wb.update(cx, |this, _| {
                    this.suppress_xml_sync = true;
                });
                editor.update(cx, |editor, cx| {
                    editor.set_value(xml, window, cx);
                });
                wb.update(cx, |this, _| {
                    this.suppress_xml_sync = false;
                });
            });
        }
    }

    pub fn format_xml_from_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.last_xml.clear();
        self.sync_editor_from_document(window, cx);
        cx.notify();
    }

    fn apply_xml_edit(&mut self, xml: String, _window: &mut Window, cx: &mut Context<Self>) {
        if xml == self.last_xml {
            return;
        }
        match GxmlDocument::from_str(&xml) {
            Ok(doc) => {
                let prev = self.runtime.document.clone();
                self.history.push(prev);
                self.last_xml = xml;
                self.xml_error = None;
                self.selected_uid = doc.root.uid;
                self.runtime.set_document(doc);
                self.clear_inspector_caches();
                cx.notify();
            }
            Err(err) => {
                self.xml_error = Some(err.to_string());
                cx.notify();
            }
        }
    }

    pub fn insert_component(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev = self.runtime.document.clone();
        let node = create_default_node(name);
        let new_uid = insert_near_target(&mut self.runtime.document, self.selected_uid, node);
        self.selected_uid = new_uid;
        self.clear_inspector_caches();
        self.record_change(prev, window, cx);
    }

    pub fn add_structural_child(
        &mut self,
        parent_uid: u64,
        child_tag: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev = self.runtime.document.clone();
        if let Some(parent) = self.runtime.document.find_by_uid_mut(parent_uid) {
            let idx = parent.children.len() + 1;
            let mut child = GxmlNode::new(child_tag);
            match child_tag {
                "Item" => {
                    child.set_attr("value", format!("opt_{idx}"));
                    child.set_attr("label", format!("Option {idx}"));
                }
                "Tab" => child.set_attr("label", format!("Tab {idx}")),
                "AccordionItem" => {
                    child.set_attr("title", format!("Section {idx}"));
                    child.set_attr("open", "true");
                }
                "BreadcrumbItem" => child.set_attr("label", format!("Page {idx}")),
                "StepperItem" => child.set_attr("label", format!("Step {idx}")),
                "Column" => {
                    child.set_attr("key", format!("col_{idx}"));
                    child.set_attr("title", format!("Column {idx}"));
                    child.set_attr("width", "120");
                }
                _ => child.set_attr("label", format!("{child_tag} {idx}")),
            }
            parent.children.push(child);
        }
        self.clear_inspector_caches();
        self.record_change(prev, window, cx);
    }

    pub fn handle_drop(
        &mut self,
        drag: &DraggedItem,
        target_uid: u64,
        position: DropPosition,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev = self.runtime.document.clone();
        match drag {
            DraggedItem::Palette(name) => {
                let node = create_default_node(name);
                self.selected_uid = insert_near_target(&mut self.runtime.document, target_uid, node);
            }
            DraggedItem::Node(source_uid) => {
                if !move_node(&mut self.runtime.document, *source_uid, target_uid, position) {
                    return;
                }
                self.selected_uid = *source_uid;
            }
        }
        self.clear_inspector_caches();
        self.record_change(prev, window, cx);
    }

    pub fn set_node_attr(
        &mut self,
        uid: u64,
        key: &str,
        value: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(current_node) = self.runtime.document.find_by_uid(uid) else {
            return;
        };
        let existing = current_node.attr(key);
        let target = value.filter(|v| !v.is_empty());
        if existing == target {
            return;
        }
        let prev = self.runtime.document.clone();
        if let Some(node) = self.runtime.document.find_by_uid_mut(uid) {
            if let Some(v) = target {
                node.set_attr(key, v);
            } else {
                node.remove_attr(key);
            }
        }
        if let Some((input_entity, _)) = self.inspector_inputs.get(&format!("{uid}::{key}")) {
            let next_str = target.unwrap_or("").to_owned();
            if input_entity.read(cx).value().as_ref() != next_str {
                let entity = input_entity.clone();
                window.defer(cx, move |window, cx| {
                    entity.update(cx, |state, cx| state.set_value(next_str, window, cx));
                });
            }
        }
        if let Some((color_entity, _)) = self.inspector_colors.get(&format!("{uid}::color::{key}"))
        {
            let resolved = target.and_then(|v| gxml_render::style::resolve_color(v, cx));
            let entity = color_entity.clone();
            window.defer(cx, move |window, cx| {
                entity.update(cx, |state, cx| {
                    if let Some(hsla) = resolved {
                        state.set_value(hsla, window, cx);
                    } else {
                        state.clear_value(window, cx);
                    }
                });
            });
        }
        if let Some((alpha_entity, _)) = self.inspector_inputs.get(&format!("{uid}::alpha::{key}")) {
            let alpha_str = format_color_alpha(target.unwrap_or(""));
            if alpha_entity.read(cx).value().as_ref() != alpha_str {
                let entity = alpha_entity.clone();
                window.defer(cx, move |window, cx| {
                    entity.update(cx, |state, cx| state.set_value(alpha_str, window, cx));
                });
            }
        }
        if key == "opacity"
            && let Some((slider_entity, _)) = self.inspector_sliders.get(&format!("{uid}::opacity"))
        {
            let val = target
                .and_then(|v| v.trim().parse::<f32>().ok())
                .unwrap_or(1.0)
                .clamp(0.0, 1.0);
            if (slider_entity.read(cx).value().end() - val).abs() > 0.001 {
                let entity = slider_entity.clone();
                window.defer(cx, move |window, cx| {
                    entity.update(cx, |state, cx| state.set_value(val, window, cx));
                });
            }
        }
        self.record_change(prev, window, cx);
    }

    pub fn set_node_text(
        &mut self,
        uid: u64,
        value: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev = self.runtime.document.clone();
        if let Some(node) = self.runtime.document.find_by_uid_mut(uid) {
            let trimmed = value.trim();
            node.text = (!trimmed.is_empty()).then(|| trimmed.to_owned());
        }
        self.record_change(prev, window, cx);
    }

    pub fn dispatch_delete(
        &mut self,
        action: &DeleteNodeAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev = self.runtime.document.clone();
        if let Some(next_uid) = delete_node(&mut self.runtime.document, action.uid) {
            if self.runtime.document.find_by_uid(self.selected_uid).is_none() {
                self.selected_uid = next_uid;
            }
            self.clear_inspector_caches();
            self.record_change(prev, window, cx);
        }
    }

    pub fn dispatch_duplicate(
        &mut self,
        action: &DuplicateNodeAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev = self.runtime.document.clone();
        if let Some(new_uid) = duplicate_node(&mut self.runtime.document, action.uid) {
            self.selected_uid = new_uid;
            self.clear_inspector_caches();
            self.record_change(prev, window, cx);
        }
    }

    pub fn dispatch_wrap(
        &mut self,
        action: &WrapNodeAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev = self.runtime.document.clone();
        if let Some(wrapper_uid) = wrap_node(&mut self.runtime.document, action.uid, &action.wrapper) {
            self.selected_uid = wrapper_uid;
            self.clear_inspector_caches();
            self.record_change(prev, window, cx);
        }
    }

    pub fn dispatch_move_sibling(
        &mut self,
        action: &MoveSiblingAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev = self.runtime.document.clone();
        if reorder_sibling(&mut self.runtime.document, action.uid, action.delta) {
            self.record_change(prev, window, cx);
        }
    }

    pub fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(prev) = self.history.undo(&self.runtime.document) {
            self.selected_uid = prev.root.uid;
            self.runtime.set_document(prev);
            self.clear_inspector_caches();
            self.sync_editor_from_document(window, cx);
            cx.notify();
        }
    }

    pub fn redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(next) = self.history.redo(&self.runtime.document) {
            self.selected_uid = next.root.uid;
            self.runtime.set_document(next);
            self.clear_inspector_caches();
            self.sync_editor_from_document(window, cx);
            cx.notify();
        }
    }

    pub fn new_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let doc = GxmlDocument::default();
        self.load_document(doc, None, window, cx);
    }

    pub fn load_sample(&mut self, xml: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Ok(doc) = GxmlDocument::from_str(xml) {
            self.load_document(doc, None, window, cx);
            let samples_dir = [
                PathBuf::from("samples"),
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples"),
            ]
            .into_iter()
            .find(|p| p.is_dir());
            if samples_dir.is_some() {
                self.runtime.set_base_dir(samples_dir);
            } else {
                self.runtime.set_fallback_stylesheet(
                    "css_theming.css",
                    include_str!("../../../../samples/css_theming.css"),
                );
                self.runtime.set_fallback_stylesheet(
                    "css_theming_dark.css",
                    include_str!("../../../../samples/css_theming_dark.css"),
                );
            }
        }
    }

    pub fn load_file_path(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        match GxmlDocument::from_file(&path) {
            Ok(doc) => {
                crate::logger::info("file", &format!("Opened {}", path.display()));
                self.record_recent_file(&path);
                self.load_document(doc, Some(path), window, cx);
            }
            Err(err) => {
                crate::logger::warn(
                    "file",
                    &format!("Failed to open {}: {err}", path.display()),
                );
                self.xml_error = Some(err.to_string());
                cx.notify();
            }
        }
    }

    fn load_document(
        &mut self,
        doc: GxmlDocument,
        path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_uid = doc.root.uid;
        self.runtime.clear_fallback_stylesheets();
        self.runtime.set_base_dir(
            path.as_deref()
                .and_then(Path::parent)
                .map(Path::to_path_buf),
        );
        self.current_file = path;
        self.history.reset(&doc);
        self.runtime.set_document(doc);
        self.clear_inspector_caches();
        self.xml_error = None;
        self.last_xml.clear();
        self.sync_editor_from_document(window, cx);
        self.save_config_if_enabled(cx);
        cx.notify();
    }

    pub fn open_file_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let file = rfd::AsyncFileDialog::new()
                .add_filter("GXML UI", &["gxml", "xml"])
                .pick_file()
                .await;
            if let Some(file) = file {
                let path = file.path().to_path_buf();
                let _ = cx.update_window(handle, |_, window, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.load_file_path(path, window, cx);
                    });
                });
            }
        })
        .detach();
    }

    pub fn save_file(&mut self, save_as: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.save_file_then(save_as, None, window, cx);
    }

    pub fn request_discard_or_run(
        &mut self,
        action: PendingDiscardAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.history.is_dirty(&self.runtime.document) {
            self.execute_discard_action(action, window, cx);
            return;
        }
        if window.has_active_dialog(cx) {
            return;
        }
        let title_name = self
            .current_file
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled.gxml")
            .to_owned();
        let wb = cx.entity().downgrade();
        window.open_dialog(cx, move |dialog, _, cx| {
            let wb_save = wb.clone();
            let wb_discard = wb.clone();
            let action_save = action.clone();
            let action_discard = action.clone();
            dialog
                .title(tr("dialog.unsaved.title"))
                .overlay_closable(false)
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().foreground)
                        .child(format!(
                            "Do you want to save changes to \"{title_name}\" before continuing?"
                        )),
                )
                .footer(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .justify_end()
                        .child(
                            Button::new("unsaved-cancel")
                                .label(tr("dialog.cancel"))
                                .on_click(|_, window, cx| {
                                    window.close_dialog(cx);
                                }),
                        )
                        .child(
                            Button::new("unsaved-discard")
                                .danger()
                                .label(tr("dialog.dont_save"))
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    if let Some(wb) = wb_discard.upgrade() {
                                        let act = action_discard.clone();
                                        wb.update(cx, |this, cx| {
                                            this.execute_discard_action(act, window, cx);
                                        });
                                    }
                                }),
                        )
                        .child(
                            Button::new("unsaved-save")
                                .primary()
                                .label(tr("tb.save"))
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    if let Some(wb) = wb_save.upgrade() {
                                        let act = action_save.clone();
                                        wb.update(cx, |this, cx| {
                                            this.save_file_then(false, Some(act), window, cx);
                                        });
                                    }
                                }),
                        ),
                )
        });
    }

    fn execute_discard_action(
        &mut self,
        action: PendingDiscardAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            PendingDiscardAction::NewDocument => self.new_document(window, cx),
            PendingDiscardAction::OpenFileDialog => self.open_file_dialog(window, cx),
            PendingDiscardAction::OpenRecentFile(path) => self.load_file_path(path, window, cx),
            PendingDiscardAction::LoadSample(idx) => {
                if let Some((_, sample)) = SAMPLES.get(idx) {
                    self.load_sample(sample, window, cx);
                }
            }
            PendingDiscardAction::CloseWindow => {
                self.force_close = true;
                window.remove_window();
                cx.quit();
            }
        }
    }

    fn save_file_then(
        &mut self,
        save_as: bool,
        then_action: Option<PendingDiscardAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let xml = self.runtime.document.to_xml_string();
        if !save_as
            && let Some(path) = self.current_file.clone()
        {
            if let Err(err) = std::fs::write(&path, xml) {
                crate::logger::error(
                    "file",
                    &format!("Failed to save {}: {err}", path.display()),
                );
                self.xml_error = Some(format!("Failed to save: {err}"));
                cx.notify();
                return;
            }
            crate::logger::info("file", &format!("Saved {}", path.display()));
            self.record_recent_file(&path);
            self.history.mark_saved(&self.runtime.document);
            self.save_config_if_enabled(cx);
            cx.notify();
            if let Some(act) = then_action {
                self.execute_discard_action(act, window, cx);
            }
            return;
        }
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let file = rfd::AsyncFileDialog::new()
                .set_file_name("design.gxml")
                .add_filter("GXML UI", &["gxml", "xml"])
                .save_file()
                .await;
            if let Some(file) = file {
                let path = file.path().to_path_buf();
                let write_res = std::fs::write(&path, xml);
                let _ = cx.update_window(handle, |_, window, cx| {
                    let _ = this.update(cx, |this, cx| {
                        if let Err(err) = write_res {
                            crate::logger::error(
                                "file",
                                &format!("Failed to save {}: {err}", path.display()),
                            );
                            this.xml_error = Some(format!("Failed to save: {err}"));
                            cx.notify();
                            return;
                        }
                        crate::logger::info("file", &format!("Saved {}", path.display()));
                        this.record_recent_file(&path);
                        this.runtime.set_base_dir(path.parent().map(Path::to_path_buf));
                        this.current_file = Some(path);
                        this.history.mark_saved(&this.runtime.document);
                        this.save_config_if_enabled(cx);
                        cx.notify();
                        if let Some(act) = then_action.clone() {
                            this.execute_discard_action(act, window, cx);
                        }
                    });
                });
            }
        })
        .detach();
    }

    pub fn export_png(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let default_name = crate::export::default_png_filename(self.current_file.as_deref());
        let export_size =
            crate::export::resolve_export_size(self.viewport, self.last_artboard_bounds.get());
        let fallback_bounds = self.last_artboard_bounds.get();
        let can_crop_main_preview =
            matches!(self.center_mode, CenterMode::Preview) && fallback_bounds.is_some();
        let handle = window.window_handle();

        cx.spawn(async move |this, cx| {
            let file = rfd::AsyncFileDialog::new()
                .set_file_name(&default_name)
                .add_filter("PNG Image", &["png"])
                .save_file()
                .await;
            let Some(file) = file else {
                return;
            };
            let mut path = file.path().to_path_buf();
            if path.extension().is_none() {
                path.set_extension("png");
            }
            let Ok((doc, base_dir)) = this.read_with(cx, |r, _| {
                (r.runtime.document.clone(), r.runtime.base_dir.clone())
            }) else {
                return;
            };
            let offscreen_res = crate::export::export_document_to_png_file_with_base_dir(
                &doc,
                base_dir.as_deref(),
                export_size,
                &path,
                cx,
            )
            .await;

            let _ = cx.update_window(handle, |_, window, cx| {
                let res: Result<(u32, u32), String> = match offscreen_res {
                    Ok(dims) => Ok(dims),
                    Err(offscreen_err) => {
                        if can_crop_main_preview
                            && let Some(bounds) = fallback_bounds
                        {
                            let scale = window.scale_factor();
                            window
                                .render_to_image()
                                .map_err(|err| {
                                    format!("{offscreen_err}; fallback failed: {err}")
                                })
                                .and_then(|img| {
                                    crate::export::crop_rgba_image(&img, bounds, scale)
                                })
                                .and_then(|cropped| {
                                    crate::export::write_rgba_as_png(&cropped, &path)
                                })
                        } else {
                            Err(offscreen_err)
                        }
                    }
                };

                let _ = this.update(cx, |this, cx| match res {
                    Ok((w, h)) => {
                        let file_label = path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("export.png");
                        crate::logger::info(
                            "export",
                            &format!("Exported PNG {} ({w}×{h})", path.display()),
                        );
                        this.xml_error = None;
                        this.preview_status =
                            Some(format!("Exported PNG: {file_label} ({w}×{h})"));
                        cx.notify();
                    }
                    Err(err) => {
                        crate::logger::error(
                            "export",
                            &format!("Failed to export PNG {}: {err}", path.display()),
                        );
                        this.preview_status = Some(format!("PNG export failed: {err}"));
                        cx.notify();
                    }
                });
            });
        })
        .detach();
    }

    pub fn start_node_resize(&mut self, uid: u64, axis: ResizeAxis, start_pos: Point<Pixels>) {
        if let Some(node) = self.runtime.document.find_by_uid(uid) {
            let (w, h) = default_resize_bounds(node);
            self.resize_session = Some(ResizeSession {
                uid,
                start_pos,
                start_width: w.as_f32(),
                start_height: h.as_f32(),
                axis,
                width: w.as_f32(),
                height: h.as_f32(),
                offset_x: 0.,
                offset_y: 0.,
            });
        }
    }

    fn update_resize_drag(&mut self, pos: Point<Pixels>) {
        let Some(session) = self.resize_session.as_mut() else {
            return;
        };
        let dx = (pos.x - session.start_pos.x).as_f32();
        let dy = (pos.y - session.start_pos.y).as_f32();
        session.offset_x = dx;
        session.offset_y = dy;
        let next_w = (session.start_width + dx).max(24.).round();
        let next_h = (session.start_height + dy).max(20.).round();
        if matches!(session.axis, ResizeAxis::Horizontal | ResizeAxis::Both) {
            session.width = next_w;
        }
        if matches!(session.axis, ResizeAxis::Vertical | ResizeAxis::Both) {
            session.height = next_h;
        }
    }

    fn commit_resize_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.resize_session.take() else {
            return;
        };
        if (session.width - session.start_width).abs() < 1.
            && (session.height - session.start_height).abs() < 1.
        {
            return;
        }
        let prev = self.runtime.document.clone();
        if let Some(node) = self.runtime.document.find_by_uid_mut(session.uid) {
            if matches!(session.axis, ResizeAxis::Horizontal | ResizeAxis::Both) {
                node.set_attr("w", format!("{:.0}px", session.width));
            }
            if matches!(session.axis, ResizeAxis::Vertical | ResizeAxis::Both) {
                node.set_attr("h", format!("{:.0}px", session.height));
            }
        }
        self.clear_inspector_caches();
        self.record_change(prev, window, cx);
    }

    pub fn ensure_attr_input(
        &mut self,
        uid: u64,
        key: &str,
        current: &str,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        let map_key = format!("{uid}::{key}");
        if let Some((entity, _)) = self.inspector_inputs.get(&map_key) {
            return entity.clone();
        }
        let initial = current.to_owned();
        let ph = placeholder.to_owned();
        let entity = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(initial)
                .placeholder(ph)
        });
        let key_owned = key.to_owned();
        let mut last_seen = current.to_owned();
        let sub = cx.subscribe_in(&entity, window, move |this, state, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::Change) {
                let raw = state.read(cx).value().to_string();
                if raw != last_seen {
                    last_seen = raw.clone();
                    this.set_node_attr(uid, &key_owned, Some(&raw), window, cx);
                }
            }
        });
        self.inspector_inputs.insert(map_key, (entity.clone(), sub));
        entity
    }

    pub fn ensure_text_content_input(
        &mut self,
        uid: u64,
        current: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        let map_key = format!("{uid}::__text");
        if let Some((entity, _)) = self.inspector_inputs.get(&map_key) {
            return entity.clone();
        }
        let initial = current.to_owned();
        let entity = cx.new(|cx| InputState::new(window, cx).default_value(initial));
        let mut last_seen = current.to_owned();
        let sub = cx.subscribe_in(&entity, window, move |this, state, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::Change) {
                let raw = state.read(cx).value().to_string();
                if raw != last_seen {
                    last_seen = raw.clone();
                    this.set_node_text(uid, &raw, window, cx);
                }
            }
        });
        self.inspector_inputs.insert(map_key, (entity.clone(), sub));
        entity
    }

    pub fn ensure_attr_combo(
        &mut self,
        uid: u64,
        key: &str,
        options: &[String],
        current: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<ComboboxState<SearchableVec<String>>> {
        let map_key = format!("{uid}::combo::{key}");
        if let Some((entity, _)) = self.inspector_combos.get(&map_key) {
            return entity.clone();
        }
        let mut opts = options.to_vec();
        if !current.is_empty() && !opts.iter().any(|o| o == current) {
            opts.push(current.to_owned());
        }
        let selected_ix = opts
            .iter()
            .position(|o| o == current)
            .map(gpui_kit::component::IndexPath::new)
            .into_iter()
            .collect();
        let entity = cx.new(|cx| {
            ComboboxState::new(SearchableVec::new(opts), selected_ix, window, cx).searchable(true)
        });
        let key_owned = key.to_owned();
        let sub = cx.subscribe_in(
            &entity,
            window,
            move |this, _, event: &ComboboxEvent<SearchableVec<String>>, window, cx| {
                if let ComboboxEvent::Change(vals) = event {
                    let next = vals.first().map(String::as_str);
                    this.set_node_attr(uid, &key_owned, next, window, cx);
                }
            },
        );
        self.inspector_combos.insert(map_key, (entity.clone(), sub));
        entity
    }

    pub fn ensure_attr_color(
        &mut self,
        uid: u64,
        key: &str,
        current: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<ColorPickerState> {
        let map_key = format!("{uid}::color::{key}");
        if let Some((entity, _)) = self.inspector_colors.get(&map_key) {
            return entity.clone();
        }
        let resolved = gxml_render::style::resolve_color(current, cx);
        let entity = cx.new(|cx| {
            let mut state = ColorPickerState::new(window, cx);
            if let Some(c) = resolved {
                state = state.default_value(c);
            }
            state
        });
        let key_owned = key.to_owned();
        let sub = cx.subscribe_in(
            &entity,
            window,
            move |this, _, event: &ColorPickerEvent, window, cx| {
                let ColorPickerEvent::Change(color) = event;
                let next = color.map(|c| c.to_hex());
                this.set_node_attr(uid, &key_owned, next.as_deref(), window, cx);
            },
        );
        self.inspector_colors.insert(map_key, (entity.clone(), sub));
        entity
    }

    pub fn ensure_color_alpha_input(
        &mut self,
        uid: u64,
        key: &str,
        current_color_attr: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        let map_key = format!("{uid}::alpha::{key}");
        if let Some((entity, _)) = self.inspector_inputs.get(&map_key) {
            return entity.clone();
        }
        let initial = format_color_alpha(current_color_attr);
        let entity = cx.new(|cx| {
            let mut state = InputState::new(window, cx).placeholder("100%");
            if !initial.is_empty() {
                state = state.default_value(initial);
            }
            state
        });
        let key_owned = key.to_owned();
        let sub = cx.subscribe_in(
            &entity,
            window,
            move |this, state, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let raw = state.read(cx).value().trim().to_owned();
                    let cur_attr = this
                        .runtime
                        .document
                        .find_by_uid(uid)
                        .and_then(|n| n.attr(&key_owned))
                        .unwrap_or("")
                        .trim()
                        .to_owned();
                    if cur_attr.is_empty() {
                        return;
                    }
                    let base = cur_attr
                        .rsplit_once('/')
                        .map(|(b, _)| b.trim())
                        .unwrap_or(cur_attr.as_str());
                    let next = if raw.is_empty() {
                        base.to_owned()
                    } else if let Some(pct) = parse_alpha_pct(&raw) {
                        if pct >= 100 {
                            base.to_owned()
                        } else {
                            format!("{base}/{pct}")
                        }
                    } else {
                        return;
                    };
                    this.set_node_attr(uid, &key_owned, Some(&next), window, cx);
                }
            },
        );
        self.inspector_inputs.insert(map_key, (entity.clone(), sub));
        entity
    }

    pub fn ensure_opacity_slider(
        &mut self,
        uid: u64,
        current: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<SliderState> {
        let map_key = format!("{uid}::opacity");
        if let Some((entity, _)) = self.inspector_sliders.get(&map_key) {
            return entity.clone();
        }
        let initial = current
            .trim()
            .parse::<f32>()
            .unwrap_or(1.0)
            .clamp(0.0, 1.0);
        let entity = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(1.0)
                .step(0.05)
                .default_value(SliderValue::Single(initial))
        });
        let sub = cx.subscribe_in(
            &entity,
            window,
            move |this, _, event: &SliderEvent, window, cx| {
                let SliderEvent::Change(val) = event else {
                    return;
                };
                let v = val.end().clamp(0.0, 1.0);
                if (v - 1.0).abs() < 0.001 {
                    this.set_node_attr(uid, "opacity", None, window, cx);
                } else {
                    let s = format!("{v:.2}")
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_owned();
                    this.set_node_attr(uid, "opacity", Some(&s), window, cx);
                }
            },
        );
        self.inspector_sliders.insert(map_key, (entity.clone(), sub));
        entity
    }

    pub fn ensure_dimension_input(
        &mut self,
        uid: u64,
        key: &str,
        current: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<InputState>, String) {
        let map_key = format!("{uid}::dim::{key}");
        let mode_key = format!("{uid}::{key}");
        let (parsed_num, parsed_mode) = parse_dimension_parts(current);
        let active_mode = self
            .inspector_dim_units
            .entry(mode_key.clone())
            .or_insert_with(|| parsed_mode.unwrap_or("auto").to_owned())
            .clone();

        if let Some((entity, _)) = self.inspector_inputs.get(&map_key) {
            return (entity.clone(), active_mode);
        }

        let placeholder = match active_mode.as_str() {
            "full" => "100%",
            "auto" => "auto",
            _ => "0",
        };
        let entity = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(parsed_num)
                .placeholder(placeholder)
        });
        let key_owned = key.to_owned();
        let mode_key_sub = mode_key.clone();
        let sub = cx.subscribe_in(&entity, window, move |this, state, event: &InputEvent, window, cx| {
            if !matches!(event, InputEvent::Change) {
                return;
            }
            let raw = state.read(cx).value().trim().to_owned();
            let lower = raw.to_ascii_lowercase();
            if raw.is_empty() {
                this.inspector_dim_units.insert(mode_key_sub.clone(), "auto".to_owned());
                this.set_node_attr(uid, &key_owned, None, window, cx);
                return;
            }
            if matches!(lower.as_str(), "auto" | "full") {
                this.inspector_dim_units.insert(mode_key_sub.clone(), lower.clone());
                this.set_node_attr(uid, &key_owned, Some(&lower), window, cx);
                return;
            }
            let (num_part, explicit_unit) = parse_dimension_parts(&raw);
            if let Some(unit) = explicit_unit {
                let target_unit: &'static str = if raw.trim().parse::<f32>().is_ok() {
                    match this.inspector_dim_units.get(&mode_key_sub).map(String::as_str) {
                        Some("%") => "%",
                        Some("rem") => "rem",
                        _ => "px",
                    }
                } else {
                    unit
                };
                this.inspector_dim_units
                    .insert(mode_key_sub.clone(), target_unit.to_owned());
                let formatted = format!("{num_part}{target_unit}");
                this.set_node_attr(uid, &key_owned, Some(&formatted), window, cx);
            }
        });
        self.inspector_inputs.insert(map_key, (entity.clone(), sub));
        (entity, active_mode)
    }

    pub fn apply_dimension_option(
        &mut self,
        uid: u64,
        key: &str,
        option: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let map_key = format!("{uid}::dim::{key}");
        let mode_key = format!("{uid}::{key}");

        let sync_input = |this: &Workbench, text: String, window: &mut Window, cx: &mut gpui_kit::App| {
            if let Some((entity, _)) = this.inspector_inputs.get(&map_key) {
                if entity.read(cx).value().as_ref() != text {
                    let entity = entity.clone();
                    window.defer(cx, move |window, cx| {
                        entity.update(cx, |s, cx| s.set_value(text, window, cx));
                    });
                }
            }
        };

        match option {
            "auto" | "full" => {
                self.inspector_dim_units.insert(mode_key, option.to_owned());
                sync_input(self, String::new(), window, cx);
                self.set_node_attr(uid, key, Some(option), window, cx);
            }
            "unset" => {
                self.inspector_dim_units.insert(mode_key, "auto".to_owned());
                sync_input(self, String::new(), window, cx);
                self.set_node_attr(uid, key, None, window, cx);
            }
            "50%" => {
                self.inspector_dim_units.insert(mode_key, "%".to_owned());
                sync_input(self, "50".to_owned(), window, cx);
                self.set_node_attr(uid, key, Some("50%"), window, cx);
            }
            unit @ ("px" | "%" | "rem") => {
                let current_num = self
                    .inspector_inputs
                    .get(&map_key)
                    .map(|(e, _)| parse_dimension_parts(&e.read(cx).value()).0)
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        self.runtime
                            .document
                            .find_by_uid(uid)
                            .and_then(|n| n.attr(key))
                            .map(|v| parse_dimension_parts(v).0)
                            .filter(|s| !s.is_empty())
                    })
                    .unwrap_or_else(|| match (key, unit) {
                        ("w", "px") => "240".to_owned(),
                        ("h", "px") => "120".to_owned(),
                        (_, "px") => "100".to_owned(),
                        (_, "%") => "50".to_owned(),
                        _ => "12".to_owned(),
                    });
                self.inspector_dim_units.insert(mode_key, unit.to_owned());
                sync_input(self, current_num.clone(), window, cx);
                let formatted = format!("{current_num}{unit}");
                self.set_node_attr(uid, key, Some(&formatted), window, cx);
            }
            _ => {}
        }
        cx.notify();
    }
}

pub fn parse_dimension_parts(raw: &str) -> (String, Option<&'static str>) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (String::new(), None);
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower == "auto" {
        return (String::new(), Some("auto"));
    }
    if lower == "full" {
        return (String::new(), Some("full"));
    }
    for (suffix, unit) in [("rem", "rem"), ("px", "px"), ("%", "%")] {
        if let Some(num) = lower.strip_suffix(suffix) {
            let num = num.trim();
            if num.parse::<f32>().is_ok() {
                return (num.to_owned(), Some(unit));
            }
        }
    }
    if trimmed.parse::<f32>().is_ok() {
        return (trimmed.to_owned(), Some("px"));
    }
    (trimmed.to_owned(), None)
}

struct PreviewEventBridge {
    workbench: gpui_kit::WeakEntity<Workbench>,
}

impl gxml_render::GxmlController for PreviewEventBridge {
    fn on_event(
        &mut self,
        event: &mut gxml_render::GxmlEventContext<'_>,
        window: &mut Window,
        cx: &mut gpui_kit::App,
    ) {
        let event_name = event.event_name.clone();
        let summary = format!(
            "Preview event: {} on #{} ({:?})",
            event.event_name, event.node_id, event.payload
        );
        let wb = self.workbench.clone();
        window.defer(cx, move |window, cx| {
            if let Some(wb) = wb.upgrade() {
                wb.update(cx, |this, cx| {
                    if event_name == "toggle_css_theme" {
                        let is_dark = this
                            .runtime
                            .document
                            .stylesheets
                            .iter()
                            .any(|s| s == "css_theming_dark.css");
                        let next = if is_dark {
                            "css_theming.css"
                        } else {
                            "css_theming_dark.css"
                        };
                        this.runtime.document.stylesheets = vec![next.to_owned()];
                        this.sync_editor_from_document(window, cx);
                        this.preview_status = Some(format!("Applied stylesheet: {next}"));
                    } else {
                        this.preview_status = Some(summary);
                    }
                    cx.notify();
                });
            }
        });
    }
}

impl Render for Workbench {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_dark = cx.theme().is_dark();
        let can_undo = self.history.can_undo();
        let can_redo = self.history.can_redo();
        let selected_node = self.runtime.document.find_by_uid(self.selected_uid).cloned();
        let is_root = self.selected_uid == self.runtime.document.root.uid;

        let title_bar = TitleBar::new()
            .child(
                h_flex()
                    .w_full()
                    .px_2()
                    .justify_between()
                    .items_center()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(div().text_sm().font_semibold().child("Kit Designer"))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(self.document_title()),
                            ),
                    )
                    .child(
                        div()
                            .on_mouse_down(gpui_kit::MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .child(
                                TabBar::new("center-mode-tabs")
                                    .segmented()
                                    .xsmall()
                                    .selected_index(self.center_mode.index())
                                    .child(Tab::new().label(tr("mode.design")))
                                    .child(Tab::new().label(tr("mode.split")))
                                    .child(Tab::new().label(tr("mode.xml")))
                                    .child(Tab::new().label(tr("mode.preview")))
                                    .on_click(cx.listener(|this, ix, _, cx| {
                                        this.center_mode = CenterMode::from_index(*ix);
                                        crate::logger::info(
                                            "ui",
                                            &format!(
                                                "Switched view_mode={}",
                                                this.center_mode.config_key()
                                            ),
                                        );
                                        this.save_config_if_enabled(cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .on_mouse_down(gpui_kit::MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .child(
                                Button::new("theme-toggle")
                                    .ghost()
                                    .xsmall()
                                    .icon(if is_dark { IconName::Sun } else { IconName::Moon })
                                    .label(if is_dark {
                                        tr("theme.light")
                                    } else {
                                        tr("theme.dark")
                                    })
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let next = if cx.theme().is_dark() {
                                            ThemeMode::Light
                                        } else {
                                            ThemeMode::Dark
                                        };
                                        Theme::change(next, Some(window), cx);
                                        crate::logger::info(
                                            "ui",
                                            &format!(
                                                "Switched theme={}",
                                                if matches!(next, ThemeMode::Dark) {
                                                    "dark"
                                                } else {
                                                    "light"
                                                }
                                            ),
                                        );
                                        this.save_config_if_enabled(cx);
                                        cx.notify();
                                    })),
                            ),
                    ),
            );

        let recent_items: Vec<(usize, String)> = self
            .recent_files
            .iter()
            .take(self.recent_files_limit)
            .enumerate()
            .map(|(index, path)| (index, format_recent_file_label(path)))
            .collect();
        let has_recent = !recent_items.is_empty();
        let open_dropdown = DropdownButton::new("tb-open-dropdown")
            .ghost()
            .xsmall()
            .button(
                Button::new("tb-open")
                    .ghost()
                    .xsmall()
                    .icon(IconName::FolderOpen)
                    .label(tr("tb.open"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.request_discard_or_run(
                            PendingDiscardAction::OpenFileDialog,
                            window,
                            cx,
                        );
                    })),
            )
            .dropdown_menu_with_anchor(Anchor::TopLeft, move |mut menu, _, _| {
                menu = menu.label(tr("tb.recent_files"));
                if recent_items.is_empty() {
                    menu = menu.menu_with_enable(
                        tr("tb.recent_empty"),
                        Box::new(OpenRecentFileAction { index: 0 }),
                        false,
                    );
                } else {
                    for (index, label) in &recent_items {
                        menu = menu.menu(
                            label.clone(),
                            Box::new(OpenRecentFileAction { index: *index }),
                        );
                    }
                }
                menu = menu.separator();
                menu = menu.menu(tr("tb.open_browse"), Box::new(OpenFileDialogAction));
                menu.menu_with_enable(
                    tr("tb.clear_recent"),
                    Box::new(ClearRecentFilesAction),
                    has_recent,
                )
            });

        let samples_btn = Button::new("toolbar-samples")
            .ghost()
            .xsmall()
            .label(tr("tb.samples"))
            .dropdown_caret(true)
            .dropdown_menu(|mut menu, _, _| {
                for (index, (label, _)) in SAMPLES.iter().enumerate() {
                    menu = menu.menu(*label, Box::new(LoadSampleAction { index }));
                }
                menu
            });

        let toolbar = Toolbar::new("main-toolbar")
            .small()
            .child(
                Button::new("tb-new")
                    .ghost()
                    .xsmall()
                    .icon(IconName::File)
                    .label(tr("tb.new"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.request_discard_or_run(PendingDiscardAction::NewDocument, window, cx);
                    })),
            )
            .content(open_dropdown)
            .child(
                Button::new("tb-save")
                    .ghost()
                    .xsmall()
                    .icon(AssetIconName::Save)
                    .label(tr("tb.save"))
                    .on_click(cx.listener(|this, _, window, cx| this.save_file(false, window, cx))),
            )
            .child(
                Button::new("tb-save-as")
                    .ghost()
                    .xsmall()
                    .label(tr("tb.save_as"))
                    .on_click(cx.listener(|this, _, window, cx| this.save_file(true, window, cx))),
            )
            .child(
                Button::new("tb-export-png")
                    .ghost()
                    .xsmall()
                    .icon(AssetIconName::ImageDown)
                    .label(tr("tb.export_png"))
                    .tooltip(if cfg!(target_os = "macos") {
                        format!("{} (⌘E)", tr("tb.export_png"))
                    } else {
                        format!("{} (Ctrl+E)", tr("tb.export_png"))
                    })
                    .on_click(cx.listener(|this, _, window, cx| this.export_png(window, cx))),
            )
            .content(samples_btn)
            .child(
                Button::new("tb-undo")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Undo)
                    .tooltip(if cfg!(target_os = "macos") {
                        format!("{} (⌘Z)", tr("tb.undo"))
                    } else {
                        format!("{} (Ctrl+Z)", tr("tb.undo"))
                    })
                    .disabled(!can_undo)
                    .on_click(cx.listener(|this, _, window, cx| this.undo(window, cx))),
            )
            .child(
                Button::new("tb-redo")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Redo)
                    .tooltip(if cfg!(target_os = "macos") {
                        format!("{} (⇧⌘Z)", tr("tb.redo"))
                    } else {
                        format!("{} (Ctrl+Y)", tr("tb.redo"))
                    })
                    .disabled(!can_redo)
                    .on_click(cx.listener(|this, _, window, cx| this.redo(window, cx))),
            )
            .child(
                Button::new("tb-prefs")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Settings)
                    .label(tr("tb.prefs"))
                    .tooltip(if cfg!(target_os = "macos") {
                        format!("{} (⌘,)", tr("prefs.title"))
                    } else {
                        format!("{} (Ctrl+,)", tr("prefs.title"))
                    })
                    .on_click(cx.listener(|this, _, window, cx| this.open_prefs(window, cx))),
            )
            .child(
                Button::new("tb-about")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Info)
                    .label(tr("tb.about"))
                    .tooltip(tr("about.title"))
                    .on_click(cx.listener(|this, _, window, cx| this.open_about(window, cx))),
            );

        let left_all_collapsed = self.library_collapsed && self.outline_collapsed;
        let palette_view = render_palette(
            &self.palette_filter,
            &self.collapsed_categories,
            self.library_collapsed,
            cx,
        );
        let hierarchy_view = render_hierarchy(
            &self.runtime.document,
            self.selected_uid,
            &self.focus_handle,
            self.outline_collapsed,
            &self.collapsed_outline_nodes,
            &self.outline_scroll_handle,
            cx,
        );

        let left_pane: Option<AnyElement> = if left_all_collapsed {
            None
        } else if !self.library_collapsed && !self.outline_collapsed {
            Some(
                v_resizable("left-split")
                    .child(resizable_panel().size(px(380.)).child(palette_view))
                    .child(resizable_panel().child(hierarchy_view))
                    .into_any_element(),
            )
        } else if self.library_collapsed {
            Some(
                v_flex()
                    .size_full()
                    .min_h_0()
                    .child(palette_view)
                    .child(div().flex_1().min_h_0().child(hierarchy_view))
                    .into_any_element(),
            )
        } else {
            Some(
                v_flex()
                    .size_full()
                    .min_h_0()
                    .child(div().flex_1().min_h_0().child(palette_view))
                    .child(hierarchy_view)
                    .into_any_element(),
            )
        };

        let center_pane: AnyElement = match self.center_mode {
            CenterMode::Design => render_canvas(
                &mut self.runtime,
                self.selected_uid,
                self.viewport,
                false,
                self.resize_session.as_ref(),
                &self.last_artboard_bounds,
                &self.focus_handle,
                window,
                cx,
            ),
            CenterMode::Preview => render_canvas(
                &mut self.runtime,
                self.selected_uid,
                self.viewport,
                true,
                None,
                &self.last_artboard_bounds,
                &self.focus_handle,
                window,
                cx,
            ),
            CenterMode::XmlSource => {
                render_xml_editor(&self.xml_editor, self.xml_error.as_deref(), cx)
            }
            CenterMode::Split => {
                let canvas = render_canvas(
                    &mut self.runtime,
                    self.selected_uid,
                    self.viewport,
                    false,
                    self.resize_session.as_ref(),
                    &self.last_artboard_bounds,
                    &self.focus_handle,
                    window,
                    cx,
                );
                let xml = render_xml_editor(&self.xml_editor, self.xml_error.as_deref(), cx);
                h_resizable("center-split")
                    .child(resizable_panel().child(canvas))
                    .child(resizable_panel().size(px(360.)).child(xml))
                    .into_any_element()
            }
        };

        let mut main_split = h_resizable(format!(
            "main-workspace-{}-{}",
            left_pane.is_some(),
            !self.inspector_collapsed
        ));
        if let Some(left) = left_pane {
            main_split = main_split.child(resizable_panel().size(px(260.)).child(left));
        }
        main_split = main_split.child(resizable_panel().child(center_pane));
        if !self.inspector_collapsed {
            let right_pane = render_inspector(
                self,
                selected_node.as_ref(),
                is_root,
                self.inspector_tab,
                window,
                cx,
            );
            main_split = main_split.child(resizable_panel().size(px(310.)).child(right_pane));
        }

        let workspace: AnyElement = if left_all_collapsed || self.inspector_collapsed {
            let mut row = h_flex().size_full().min_h_0();
            if left_all_collapsed {
                row = row.child(render_collapsed_left_rail(cx));
            }
            row = row.child(div().flex_1().min_w_0().h_full().child(main_split));
            if self.inspector_collapsed {
                row = row.child(render_collapsed_right_rail(cx));
            }
            row.into_any_element()
        } else {
            main_split.into_any_element()
        };

        let status_left = self.preview_status.clone().unwrap_or_else(|| {
            format!(
                "{} nodes · Selected: {}",
                node_count(&self.runtime.document.root),
                selected_node
                    .as_ref()
                    .map(GxmlNode::display_title)
                    .unwrap_or_else(|| "None".to_owned())
            )
        });
        let status_right = if let Some(err) = &self.xml_error {
            format!("XML Error: {err}")
        } else if let Some(css_err) = self.runtime.last_css_errors().first() {
            format!("CSS Error: {css_err}")
        } else {
            format!("gpui-kit 0.13.0 · {:?}", self.center_mode)
        };

        v_flex()
            .id("workbench-root")
            .track_focus(&self.focus_handle)
            .key_context(DESIGNER_KEY_CONTEXT)
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .on_action(cx.listener(|this, _: &UndoAction, window, cx| {
                this.undo(window, cx);
            }))
            .on_action(cx.listener(|this, _: &RedoAction, window, cx| {
                this.redo(window, cx);
            }))
            .on_action(cx.listener(|this, action: &DeleteNodeAction, window, cx| {
                this.dispatch_delete(action, window, cx);
            }))
            .on_action(cx.listener(|this, _: &DeleteSelectedAction, window, cx| {
                if !window.has_active_dialog(cx) {
                    let uid = this.selected_uid;
                    this.dispatch_delete(&DeleteNodeAction { uid }, window, cx);
                }
            }))
            .on_action(cx.listener(|this, action: &DuplicateNodeAction, window, cx| {
                this.dispatch_duplicate(action, window, cx);
            }))
            .on_action(cx.listener(|this, action: &WrapNodeAction, window, cx| {
                this.dispatch_wrap(action, window, cx);
            }))
            .on_action(cx.listener(|this, action: &MoveSiblingAction, window, cx| {
                this.dispatch_move_sibling(action, window, cx);
            }))
            .on_action(cx.listener(|this, action: &SetDimensionOptionAction, window, cx| {
                this.apply_dimension_option(action.uid, &action.key, &action.option, window, cx);
            }))
            .on_action(cx.listener(|this, action: &LoadSampleAction, window, cx| {
                this.request_discard_or_run(
                    PendingDiscardAction::LoadSample(action.index),
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &OpenFileDialogAction, window, cx| {
                this.request_discard_or_run(PendingDiscardAction::OpenFileDialog, window, cx);
            }))
            .on_action(cx.listener(|this, action: &OpenRecentFileAction, window, cx| {
                this.open_recent_file(action.index, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ClearRecentFilesAction, _, cx| {
                this.clear_recent_files(cx);
            }))
            .on_action(cx.listener(|this, _: &ExportPngAction, window, cx| {
                this.export_png(window, cx);
            }))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(MouseButton::Left) && this.resize_session.is_some()
                {
                    this.update_resize_drag(event.position);
                    cx.notify();
                }
            }))
            .capture_any_mouse_up(cx.listener(|this, event: &MouseUpEvent, window, cx| {
                if event.button == MouseButton::Left && this.resize_session.is_some() {
                    this.commit_resize_drag(window, cx);
                }
            }))
            .child(title_bar)
            .child(
                div()
                    .px_2()
                    .py_1()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(toolbar),
            )
            .child(div().flex_1().min_h_0().child(workspace))
            .child(StatusBar::new().left(status_left).right(status_right))
    }
}

impl Focusable for Workbench {
    fn focus_handle(&self, _cx: &gpui_kit::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn render_collapsed_left_rail(cx: &mut Context<Workbench>) -> AnyElement {
    v_flex()
        .id("collapsed-left-rail")
        .w(px(36.))
        .h_full()
        .py_2()
        .gap_2()
        .items_center()
        .border_r_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().background)
        .child(
            Button::new("btn-expand-library-rail")
                .ghost()
                .xsmall()
                .icon(AssetIconName::LayoutGrid)
                .tooltip("Expand Library")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_library_collapsed(cx);
                })),
        )
        .child(
            Button::new("btn-expand-outline-rail")
                .ghost()
                .xsmall()
                .icon(AssetIconName::List)
                .tooltip("Expand Outline")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_outline_collapsed(cx);
                })),
        )
        .into_any_element()
}

fn render_collapsed_right_rail(cx: &mut Context<Workbench>) -> AnyElement {
    v_flex()
        .id("collapsed-right-rail")
        .w(px(36.))
        .h_full()
        .py_2()
        .items_center()
        .border_l_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().background)
        .child(
            Button::new("btn-expand-inspector-rail")
                .ghost()
                .xsmall()
                .icon(IconName::ChevronLeft)
                .tooltip("Expand Property Panel")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_inspector_collapsed(cx);
                })),
        )
        .into_any_element()
}

#[derive(Clone, Debug, PartialEq, gpui_kit::Action)]
#[action(namespace = kit_designer, no_json)]
struct LoadSampleAction {
    index: usize,
}

#[derive(Clone, Debug, PartialEq, gpui_kit::Action)]
#[action(namespace = kit_designer, no_json)]
struct OpenRecentFileAction {
    index: usize,
}

fn format_recent_file_label(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_else(|| path.to_str().unwrap_or("file.gxml"));
    if let Some(parent_name) = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
    {
        format!("{name} — {parent_name}")
    } else {
        path.display().to_string()
    }
}

#[derive(Clone, Debug, PartialEq, gpui_kit::Action)]
#[action(namespace = kit_designer, no_json)]
pub struct SetDimensionOptionAction {
    pub uid: u64,
    pub key: String,
    pub option: String,
}

fn parse_alpha_pct(raw: &str) -> Option<u8> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(pct) = trimmed.strip_suffix('%') {
        let v = pct.trim().parse::<f32>().ok()?;
        return Some(v.round().clamp(0.0, 100.0) as u8);
    }
    let v = trimmed.parse::<f32>().ok()?;
    let pct = if trimmed.contains('.') || v <= 1.0 {
        v * 100.0
    } else {
        v
    };
    Some(pct.round().clamp(0.0, 100.0) as u8)
}

fn format_color_alpha(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Some((_, alpha_str)) = trimmed.rsplit_once('/')
        && let Some(pct) = parse_alpha_pct(alpha_str)
    {
        return format!("{pct}%");
    }
    "100%".to_owned()
}
