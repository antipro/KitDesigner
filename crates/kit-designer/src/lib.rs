pub mod catalog;
pub mod check;
pub mod decorator;
pub mod document;
pub mod export;
pub mod file_assoc;
pub mod history;
pub mod i18n;
pub mod logger;
pub mod prefs;
pub mod ui;
pub mod upgrade;

struct AppWindowRegistry {
    workbench: Option<gpui_kit::WeakEntity<ui::Workbench>>,
    prefs_view: Option<gpui_kit::WeakEntity<ui::prefs::PrefsView>>,
    persist_config: bool,
    recent_files_limit: usize,
}

impl Default for AppWindowRegistry {
    fn default() -> Self {
        Self {
            workbench: None,
            prefs_view: None,
            persist_config: false,
            recent_files_limit: prefs::DEFAULT_RECENT_FILES_LIMIT,
        }
    }
}

impl gpui_kit::Global for AppWindowRegistry {}

pub fn register_workbench(
    workbench: gpui_kit::WeakEntity<ui::Workbench>,
    persist_config: bool,
    cx: &mut gpui_kit::App,
) {
    let reg = cx.default_global::<AppWindowRegistry>();
    reg.workbench = Some(workbench);
    reg.persist_config = persist_config;
}

pub fn set_registered_recent_limit(limit: usize, cx: &mut gpui_kit::App) {
    cx.default_global::<AppWindowRegistry>().recent_files_limit =
        limit.min(prefs::MAX_RECENT_FILES_LIMIT);
}

pub fn registered_recent_limit(cx: &gpui_kit::App) -> usize {
    cx.try_global::<AppWindowRegistry>()
        .map(|reg| reg.recent_files_limit)
        .unwrap_or(prefs::DEFAULT_RECENT_FILES_LIMIT)
}

pub fn open_upgrade_in_workbench(release: upgrade::ReleaseInfo, cx: &mut gpui_kit::App) {
    cx.defer(move |cx| {
        let Some(wb) = cx
            .try_global::<AppWindowRegistry>()
            .and_then(|reg| reg.workbench.clone())
            .and_then(|w| w.upgrade())
        else {
            return;
        };
        for handle in cx.windows() {
            if let Some(root_win) = handle.downcast::<gpui_kit::component::Root>() {
                let wb_clone = wb.clone();
                let release_clone = release.clone();
                let updated = root_win.update(cx, |_, window, cx| {
                    window.activate_window();
                    window.defer(cx, move |window, cx| {
                        wb_clone.update(cx, |this, cx| {
                            this.show_upgrade_release(release_clone, window, cx);
                        });
                    });
                });
                if updated.is_ok() {
                    return;
                }
            }
        }
    });
}

pub fn trigger_check_updates_in_workbench(cx: &mut gpui_kit::App) {
    cx.defer(move |cx| {
        let Some(wb) = cx
            .try_global::<AppWindowRegistry>()
            .and_then(|reg| reg.workbench.clone())
            .and_then(|w| w.upgrade())
        else {
            return;
        };
        for handle in cx.windows() {
            if let Some(root_win) = handle.downcast::<gpui_kit::component::Root>() {
                let wb_clone = wb.clone();
                let updated = root_win.update(cx, |_, window, cx| {
                    window.activate_window();
                    window.defer(cx, move |window, cx| {
                        wb_clone.update(cx, |this, cx| {
                            this.check_for_updates(true, window, cx);
                        });
                    });
                });
                if updated.is_ok() {
                    return;
                }
            }
        }
    });
}

pub fn open_about(cx: &mut gpui_kit::App) {
    cx.defer(move |cx| {
        let Some(wb) = cx
            .try_global::<AppWindowRegistry>()
            .and_then(|reg| reg.workbench.clone())
            .and_then(|w| w.upgrade())
        else {
            return;
        };
        for handle in cx.windows() {
            if let Some(root_win) = handle.downcast::<gpui_kit::component::Root>() {
                let wb_clone = wb.clone();
                let updated = root_win.update(cx, |_, window, cx| {
                    window.activate_window();
                    window.defer(cx, move |window, cx| {
                        wb_clone.update(cx, |this, cx| {
                            this.open_about(window, cx);
                        });
                    });
                });
                if updated.is_ok() {
                    return;
                }
            }
        }
    });
}

pub fn set_registered_prefs_view(
    view: Option<gpui_kit::WeakEntity<ui::prefs::PrefsView>>,
    cx: &mut gpui_kit::App,
) {
    cx.default_global::<AppWindowRegistry>().prefs_view = view;
}

pub fn open_prefs(cx: &mut gpui_kit::App) {
    cx.defer(move |cx| {
        let Some(wb) = cx
            .try_global::<AppWindowRegistry>()
            .and_then(|reg| reg.workbench.clone())
            .and_then(|w| w.upgrade())
        else {
            return;
        };
        for handle in cx.windows() {
            if let Some(root_win) = handle.downcast::<gpui_kit::component::Root>() {
                let wb_clone = wb.clone();
                let updated = root_win.update(cx, |_, window, cx| {
                    window.activate_window();
                    window.defer(cx, move |window, cx| {
                        wb_clone.update(cx, |this, cx| {
                            this.open_prefs(window, cx);
                        });
                    });
                });
                if updated.is_ok() {
                    return;
                }
            }
        }
    });
}

pub fn prefs_view(cx: &gpui_kit::App) -> Option<gpui_kit::Entity<ui::prefs::PrefsView>> {
    cx.try_global::<AppWindowRegistry>()
        .and_then(|reg| reg.prefs_view.as_ref())
        .and_then(|v| v.upgrade())
}

pub fn rebuild_menus(cx: &mut gpui_kit::App) {
    cx.set_menus([gpui_kit::Menu {
        name: i18n::tr("menu.app").into(),
        items: vec![
            gpui_kit::MenuItem::action(
                i18n::tr("about.title"),
                ui::workbench::OpenAboutAction,
            ),
            gpui_kit::MenuItem::action(
                "Check for Updates...",
                ui::workbench::CheckUpdatesAction,
            ),
            gpui_kit::MenuItem::separator(),
            gpui_kit::MenuItem::action(
                i18n::tr("menu.prefs"),
                ui::workbench::OpenPrefsAction,
            ),
            gpui_kit::MenuItem::separator(),
            gpui_kit::MenuItem::os_submenu(
                i18n::tr("menu.services"),
                gpui_kit::SystemMenuType::Services,
            ),
            gpui_kit::MenuItem::separator(),
            gpui_kit::MenuItem::action(
                i18n::tr("menu.quit"),
                ui::workbench::QuitAction,
            ),
        ],
        disabled: false,
    }]);
}

pub fn init(cx: &mut gpui_kit::App) {
    gpui_kit::init(cx);
    cx.default_global::<AppWindowRegistry>();
    ui::workbench::bind_keybindings(cx);
    cx.on_action(|_: &ui::workbench::OpenAboutAction, cx| open_about(cx));
    cx.on_action(|_: &ui::workbench::CheckUpdatesAction, cx| trigger_check_updates_in_workbench(cx));
    cx.on_action(|_: &ui::workbench::OpenPrefsAction, cx| open_prefs(cx));
    cx.on_action(|_: &ui::workbench::QuitAction, cx| cx.quit());
    rebuild_menus(cx);
}

#[cfg(test)]
mod tests {
    use super::{catalog, document, file_assoc, history, i18n, logger, prefs, ui};
    use gxml_render::{GxmlDocument, GxmlNode};
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AppContext as _, TestAppContext, WindowBounds, WindowOptions, px, size};

    #[test]
    fn catalog_loads_all_upgraded_0_12_0_specs() {
        let cat = catalog::catalog();
        assert_eq!(cat.api, "gpui-kit 0.12.0");
        assert_eq!(cat.components.len(), 99);
        assert!(!cat.components.contains_key("Chart"));
        for required in [
            "VStack",
            "HStack",
            "Button",
            "Input",
            "Select",
            "Breadcrumb",
            "Empty",
            "Table",
            "DataTable",
            "GridLayout",
            "LineChart",
            "BarChart",
            "AreaChart",
            "PieChart",
            "LiveRegion",
            "Settings",
            "SettingSection",
            "SettingPage",
            "SettingGroup",
            "SettingItem",
        ] {
            assert!(cat.components.contains_key(required), "missing {required}");
        }
        assert!(cat.components["LineChart"].attributes.iter().any(|a| a.key == "dot"));
        assert!(cat.components["BarChart"].attributes.iter().any(|a| a.key == "padding_inner"));
        assert!(cat.components["AreaChart"].attributes.iter().any(|a| a.key == "fill"));
        assert!(cat.components["PieChart"].attributes.iter().any(|a| a.key == "inner_radius"));
        for key in ["value", "label", "icon", "size", "anchor", "featured_colors"] {
            assert!(
                cat.components["ColorPicker"].attributes.iter().any(|a| a.key == key),
                "ColorPicker missing prop {key}"
            );
        }
        for key in [
            "title",
            "description",
            "trigger",
            "icon",
            "ok_text",
            "ok_variant",
            "cancel_text",
            "show_cancel",
            "close_button",
            "keyboard",
            "centered",
            "confirm",
        ] {
            assert!(
                cat.components["AlertDialog"].attributes.iter().any(|a| a.key == key),
                "AlertDialog missing prop {key}"
            );
        }
        for key in ["title", "description", "status", "progress", "tooltip", "axis"] {
            assert!(
                cat.components["Attachment"].attributes.iter().any(|a| a.key == key),
                "Attachment missing prop {key}"
            );
        }
        for (name, spec) in &cat.components {
            assert!(
                catalog::try_component_icon(name).is_some(),
                "missing dedicated component icon mapping for {name}"
            );
            assert!(
                spec.docs.starts_with("https://docs.rs/"),
                "expected docs.rs URL for {name}, got {}",
                spec.docs
            );
            for broken in [
                "struct.VStack.html",
                "struct.HStack.html",
                "/root/struct.Root.html",
                "/button/struct.ButtonIcon.html",
                "/time/struct.DatePicker.html",
                "/time/struct.TimeField.html",
                "/time/struct.Calendar.html",
                "gpui_kit/struct.Image.html",
            ] {
                assert!(
                    !spec.docs.contains(broken),
                    "component {name} still uses broken 404 docs path: {}",
                    spec.docs
                );
            }
        }
        assert_eq!(
            catalog::component_spec("VStack").map(|s| s.docs.as_str()),
            Some("https://docs.rs/gpui-component/0.12.0/gpui_component/fn.v_flex.html")
        );
    }

    fn lock_i18n_test() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
        LOCK.get_or_init(|| std::sync::Mutex::new(()))
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn tree_mutations_insert_wrap_duplicate_move_and_delete_safely() {
        let mut doc = GxmlDocument::default();
        let root_uid = doc.root.uid;

        let btn = catalog::create_default_node("Button");
        let btn_uid = document::insert_near_target(&mut doc, root_uid, btn);
        assert_eq!(doc.root.children.len(), 1);

        let dup_uid = document::duplicate_node(&mut doc, btn_uid).expect("duplicate succeeds");
        assert_eq!(doc.root.children.len(), 2);
        assert_ne!(btn_uid, dup_uid);

        let wrapped_uid = document::wrap_node(&mut doc, dup_uid, "HStack").expect("wrap succeeds");
        assert_eq!(doc.root.children[1].tag, "HStack");
        assert_eq!(doc.root.children[1].children[0].uid, dup_uid);

        assert!(!document::move_node(
            &mut doc,
            wrapped_uid,
            dup_uid,
            document::DropPosition::Inside
        ));

        let next = document::delete_node(&mut doc, wrapped_uid).expect("delete succeeds");
        assert_eq!(next, btn_uid);
        assert_eq!(doc.root.children.len(), 1);
    }

    #[test]
    fn history_tracks_undo_redo_and_dirty_state() {
        let mut doc = GxmlDocument::default();
        let mut hist = history::HistoryStack::new(&doc);
        assert!(!hist.is_dirty(&doc));

        let prev = doc.clone();
        let root_uid = doc.root.uid;
        document::insert_near_target(&mut doc, root_uid, GxmlNode::new("Button"));
        hist.push(prev);
        assert!(hist.is_dirty(&doc));
        assert!(hist.can_undo());

        doc = hist.undo(&doc).unwrap();
        assert!(!hist.is_dirty(&doc));
        assert!(hist.can_redo());

        doc = hist.redo(&doc).unwrap();
        assert!(hist.is_dirty(&doc));
        assert_eq!(doc.root.children.len(), 1);
    }

    #[gpui_kit::test]
    fn workbench_renders_design_split_xml_and_preview_modes_and_edits(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.load_sample(include_str!("../../../samples/login_form.gxml"), window, cx);
            });
            window.render_frame(cx);
        })
        .unwrap();

        // Insert a Button, switch through all center modes, edit property, undo/redo
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                let count_before = document::node_count(&wb.runtime.document.root);
                wb.insert_component("Button", window, cx);
                assert_eq!(document::node_count(&wb.runtime.document.root), count_before + 1);
                wb.set_node_attr(wb.selected_uid, "label", Some("Custom Button"), window, cx);
                assert!(wb.runtime.document.to_xml_string().contains("Custom Button"));

                wb.center_mode = ui::CenterMode::Split;
                cx.notify();
            });
            window.render_frame(cx);

            workbench.update(cx, |wb, cx| {
                wb.center_mode = ui::CenterMode::XmlSource;
                cx.notify();
            });
            window.render_frame(cx);

            workbench.update(cx, |wb, cx| {
                wb.center_mode = ui::CenterMode::Preview;
                cx.notify();
            });
            window.render_frame(cx);

            workbench.update(cx, |wb, cx| {
                wb.undo(window, cx);
                wb.undo(window, cx);
                assert!(!wb.runtime.document.to_xml_string().contains("Custom Button"));
                wb.redo(window, cx);
                wb.redo(window, cx);
                assert!(wb.runtime.document.to_xml_string().contains("Custom Button"));
            });
            window.render_frame(cx);
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn samples_all_parse_and_render_in_workbench_and_inspector_tabs(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let samples = [
            ("login_form.gxml", include_str!("../../../samples/login_form.gxml")),
            ("dashboard.gxml", include_str!("../../../samples/dashboard.gxml")),
            ("settings_panel.gxml", include_str!("../../../samples/settings_panel.gxml")),
            ("ide_workbench.gxml", include_str!("../../../samples/ide_workbench.gxml")),
            ("ai_chat_workspace.gxml", include_str!("../../../samples/ai_chat_workspace.gxml")),
            ("onboarding_wizard.gxml", include_str!("../../../samples/onboarding_wizard.gxml")),
            ("project_kanban_grid.gxml", include_str!("../../../samples/project_kanban_grid.gxml")),
            ("ecommerce_catalog.gxml", include_str!("../../../samples/ecommerce_catalog.gxml")),
            ("crm_directory.gxml", include_str!("../../../samples/crm_directory.gxml")),
            ("analytics_suite.gxml", include_str!("../../../samples/analytics_suite.gxml")),
        ];

        for (name, xml) in samples {
            let doc = GxmlDocument::from_str(xml)
                .unwrap_or_else(|e| panic!("failed to parse {name}: {e}"));
            assert!(
                document::node_count(&doc.root) >= 3,
                "expected sample {name} to have a populated component tree"
            );
        }

        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        cx.update_window(handle, |_, window, cx| {
            for (name, xml) in samples {
                workbench.update(cx, |wb, cx| {
                    wb.load_sample(xml, window, cx);
                    assert!(
                        wb.xml_error.is_none(),
                        "unexpected XML error loading {name}: {:?}",
                        wb.xml_error
                    );
                });
                for tab in [
                    ui::InspectorTab::Properties,
                    ui::InspectorTab::Layout,
                    ui::InspectorTab::Style,
                    ui::InspectorTab::Docs,
                ] {
                    workbench.update(cx, |wb, cx| {
                        wb.set_inspector_tab(tab);
                        cx.notify();
                    });
                    window.render_frame(cx);
                    workbench.read_with(cx, |wb, _| {
                        let unknown = wb.runtime.last_unknown_tags();
                        assert!(
                            unknown.is_empty(),
                            "sample {name} produced unknown GXML tags: {unknown:?}"
                        );
                    });
                }
            }
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn ai_chat_studio_renders_sidebar_and_chat_layout_cleanly(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        let xml = include_str!("../../../samples/ai_chat_workspace.gxml");
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.load_sample(xml, window, cx);
                assert!(wb.xml_error.is_none());
            });
            window.render_frame(cx);
        })
        .unwrap();

        let mut vcx = gpui_kit::VisualTestContext::from_window(handle, cx);
        let (sidebar_uid, main_uid, new_btn_uid, send_btn_uid) = cx.read(|cx| {
            let wb = workbench.read(cx);
            assert!(
                wb.runtime.last_unknown_tags().is_empty(),
                "AI Chat Studio must not emit unknown tags: {:?}",
                wb.runtime.last_unknown_tags()
            );
            (
                wb.runtime.document.find_by_id("chat_sidebar").unwrap().uid,
                wb.runtime.document.find_by_id("chat_main").unwrap().uid,
                wb.runtime.document.find_by_id("new_thread_btn").unwrap().uid,
                wb.runtime.document.find_by_id("send_btn").unwrap().uid,
            )
        });

        let sidebar_sel: &'static str = format!("designer-frame-{sidebar_uid}").leak();
        let main_sel: &'static str = format!("designer-frame-{main_uid}").leak();
        let new_btn_sel: &'static str = format!("designer-frame-{new_btn_uid}").leak();
        let send_btn_sel: &'static str = format!("designer-frame-{send_btn_uid}").leak();
        let sidebar_bounds = vcx
            .debug_bounds(sidebar_sel)
            .expect("chat_sidebar frame bounds");
        let main_bounds = vcx
            .debug_bounds(main_sel)
            .expect("chat_main frame bounds");
        let new_btn_bounds = vcx
            .debug_bounds(new_btn_sel)
            .expect("new_thread_btn frame bounds");
        let send_btn_bounds = vcx
            .debug_bounds(send_btn_sel)
            .expect("send_btn frame bounds");

        assert!(
            sidebar_bounds.size.width > px(200.) && sidebar_bounds.size.width <= px(260.),
            "sidebar width unexpected: {:?}",
            sidebar_bounds.size
        );
        assert!(
            main_bounds.origin.x >= sidebar_bounds.right() - px(2.),
            "chat_main ({:?}) should start to the right of sidebar ({:?})",
            main_bounds,
            sidebar_bounds
        );
        assert!(
            new_btn_bounds.right() <= sidebar_bounds.right() + px(2.)
                && new_btn_bounds.origin.y >= sidebar_bounds.origin.y,
            "new_thread_btn ({:?}) should stay inside sidebar header ({:?})",
            new_btn_bounds,
            sidebar_bounds
        );
        assert!(
            send_btn_bounds.right() <= main_bounds.right() + px(2.)
                && send_btn_bounds.bottom() <= main_bounds.bottom() + px(2.),
            "send_btn ({:?}) should stay inside chat_main ({:?})",
            send_btn_bounds,
            main_bounds
        );
    }

    #[gpui_kit::test]
    fn crm_directory_renders_without_overflow_or_clipping(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1280.), px(800.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        let xml = include_str!("../../../samples/crm_directory.gxml");
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.load_sample(xml, window, cx);
                assert!(wb.xml_error.is_none());
            });
            window.render_frame(cx);
        })
        .unwrap();

        let mut vcx = gpui_kit::VisualTestContext::from_window(handle, cx);
        let (root_uid, detail_uid, table_uid, cal_uid, alert_uid, list_uid, search_uid) =
            cx.read(|cx| {
            let wb = workbench.read(cx);
            assert!(
                wb.runtime.last_unknown_tags().is_empty(),
                "CRM Directory must not emit unknown tags: {:?}",
                wb.runtime.last_unknown_tags()
            );
            (
                wb.runtime.document.find_by_id("root").unwrap().uid,
                wb.runtime.document.find_by_id("crm_detail_body").unwrap().uid,
                wb.runtime.document.find_by_id("contracts_table").unwrap().uid,
                wb.runtime.document.find_by_id("renewal_cal").unwrap().uid,
                wb.runtime.document.find_by_id("crm_alert").unwrap().uid,
                wb.runtime.document.find_by_id("account_list").unwrap().uid,
                wb.runtime.document.find_by_id("crm_search").unwrap().uid,
            )
        });

        let root_sel: &'static str = format!("designer-frame-{root_uid}").leak();
        let detail_sel: &'static str = format!("designer-frame-{detail_uid}").leak();
        let table_sel: &'static str = format!("designer-frame-{table_uid}").leak();
        let cal_sel: &'static str = format!("designer-frame-{cal_uid}").leak();
        let alert_sel: &'static str = format!("designer-frame-{alert_uid}").leak();
        let list_sel: &'static str = format!("designer-frame-{list_uid}").leak();
        let search_sel: &'static str = format!("designer-frame-{search_uid}").leak();

        let root_b = vcx.debug_bounds(root_sel).expect("root bounds");
        let detail_b = vcx.debug_bounds(detail_sel).expect("detail body bounds");
        let table_b = vcx.debug_bounds(table_sel).expect("contracts_table bounds");
        let cal_b = vcx.debug_bounds(cal_sel).expect("renewal_cal bounds");
        let alert_b = vcx.debug_bounds(alert_sel).expect("crm_alert bounds");
        let list_b = vcx.debug_bounds(list_sel).expect("account_list bounds");
        let search_b = vcx.debug_bounds(search_sel).expect("crm_search bounds");

        assert!(
            list_b.size.width >= px(200.),
            "account_list sidebar ({:?}) should stay wide enough for company names",
            list_b
        );
        assert!(
            list_b.origin.y <= detail_b.origin.y + px(50.),
            "account_list sidebar ({:?}) should align near top of split panel ({:?}), not float vertically centered",
            list_b,
            detail_b
        );
        assert!(
            search_b.size.width >= px(165.),
            "crm_search input ({:?}) must not be crushed below 165px",
            search_b
        );

        assert!(
            detail_b.right() <= root_b.right() + px(2.),
            "detail panel ({:?}) overflows root ({:?})",
            detail_b,
            root_b
        );
        assert!(
            table_b.right() <= detail_b.right() + px(2.),
            "contracts_table ({:?}) overflows detail body ({:?})",
            table_b,
            detail_b
        );
        assert!(
            cal_b.right() <= detail_b.right() + px(2.) && cal_b.right() <= root_b.right() + px(2.),
            "calendar ({:?}) overflows container ({:?} / {:?})",
            cal_b,
            detail_b,
            root_b
        );
        assert!(
            alert_b.origin.x >= cal_b.right() - px(2.)
                && alert_b.right() <= detail_b.right() + px(2.),
            "crm_alert ({:?}) must sit beside calendar ({:?}) without overflowing detail ({:?})",
            alert_b,
            cal_b,
            detail_b
        );
    }

    #[gpui_kit::test]
    fn canvas_click_selects_nested_and_interactive_components(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.load_sample(include_str!("../../../samples/login_form.gxml"), window, cx);
            });
            window.render_frame(cx);
        })
        .unwrap();

        let find_path_and_uid = |doc: &GxmlDocument, id: &str| -> (String, u64) {
            fn walk(node: &GxmlNode, path: &str, id: &str) -> Option<(String, u64)> {
                if node.id() == Some(id) {
                    return Some((path.to_owned(), node.uid));
                }
                for (i, c) in node.children.iter().enumerate() {
                    if let Some(found) = walk(c, &format!("{path}.{i}"), id) {
                        return Some(found);
                    }
                }
                None
            }
            walk(&doc.root, "0", id).unwrap_or_else(|| panic!("missing sample node #{id}"))
        };

        let target_ids = [
            "subtitle",
            "email_input",
            "password_input",
            "env_select",
            "remember_chk",
            "cancel_btn",
            "submit_btn",
        ];

        for target_id in target_ids {
            let (path, expected_uid, select_entity_u64) = cx.read(|cx| {
                let wb = workbench.read(cx);
                let (path, uid) = find_path_and_uid(&wb.runtime.document, target_id);
                let sel_id = if target_id == "env_select" {
                    let sk = wb.runtime.document.find_by_uid(uid).unwrap().state_key(&path);
                    wb.runtime
                        .states
                        .selects
                        .get(&sk)
                        .map(|s| s.entity.entity_id().as_u64())
                } else {
                    None
                };
                (path, uid, sel_id)
            });

            cx.update_window(handle, |_, window, cx| {
                let elem_id = if let Some(eid) = select_entity_u64 {
                    gpui_kit::ElementId::NamedInteger("select".into(), eid)
                } else {
                    gpui_kit::ElementId::Name(format!("gxml-{path}-{expected_uid}").into())
                };
                window.click(elem_id, cx);
            })
            .unwrap();
            cx.run_until_parked();

            let actual_uid = cx.read(|cx| workbench.read(cx).selected_uid);
            assert_eq!(
                actual_uid, expected_uid,
                "clicking #{target_id} on canvas should select uid {expected_uid}, got {actual_uid}"
            );
        }

        // Also click container header (#login_card title above #subtitle) and outer #root padding.
        let (subtitle_path, subtitle_uid) = cx.read(|cx| {
            find_path_and_uid(&workbench.read(cx).runtime.document, "subtitle")
        });
        let login_card_uid = cx.read(|cx| {
            find_path_and_uid(&workbench.read(cx).runtime.document, "login_card").1
        });
        let root_uid = cx.read(|cx| workbench.read(cx).runtime.document.root.uid);

        let subtitle_origin = cx
            .update_window(handle, |_, window, _| {
                window
                    .find(gpui_kit::ElementId::Name(
                        format!("gxml-{subtitle_path}-{subtitle_uid}").into(),
                    ))
                    .bounds()
                    .origin
            })
            .unwrap();

        for (name, pos, expected_uid) in [
            (
                "login_card title",
                subtitle_origin + gpui_kit::point(px(20.), px(-28.)),
                login_card_uid,
            ),
            (
                "root empty background",
                subtitle_origin + gpui_kit::point(px(0.), px(-140.)),
                root_uid,
            ),
        ] {
            cx.update_window(handle, |_, window, cx| {
                let down = gpui_kit::MouseDownEvent {
                    button: gpui_kit::MouseButton::Left,
                    position: pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                };
                let up = gpui_kit::MouseUpEvent {
                    button: gpui_kit::MouseButton::Left,
                    position: pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                };
                window.dispatch_event(gpui_kit::PlatformInput::MouseDown(down), cx);
                window.dispatch_event(gpui_kit::PlatformInput::MouseUp(up), cx);
            })
            .unwrap();
            cx.run_until_parked();
            let actual_uid = cx.read(|cx| workbench.read(cx).selected_uid);
            assert_eq!(actual_uid, expected_uid, "clicking {name} should select uid {expected_uid}");
        }
    }

    #[gpui_kit::test]
    fn inspector_docs_link_opens_url_on_click(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        let expected_url = catalog::component_spec("Checkbox")
            .map(|s| s.docs.clone())
            .expect("Checkbox spec exists");

        // Verify the default-selected root <VStack> Docs link opens its valid v_flex URL
        let vstack_docs_url = catalog::component_spec("VStack")
            .map(|s| s.docs.clone())
            .expect("VStack spec exists");
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.set_inspector_tab(ui::InspectorTab::Docs);
                cx.notify();
            });
            window.render_frame(cx);
        })
        .unwrap();
        let vstack_link = gpui_kit::VisualTestContext::from_window(handle, cx)
            .debug_bounds("inspector-docs-link")
            .expect("root VStack docs link should have laid out bounds");
        let vstack_pos = vstack_link.center();
        cx.update_window(handle, |_, window, cx| {
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent {
                    button: gpui_kit::MouseButton::Left,
                    position: vstack_pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent {
                    button: gpui_kit::MouseButton::Left,
                    position: vstack_pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                }),
                cx,
            );
        })
        .unwrap();
        assert_eq!(cx.opened_url().as_deref(), Some(vstack_docs_url.as_str()));

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.load_sample(include_str!("../../../samples/login_form.gxml"), window, cx);
                let chk_uid = wb
                    .runtime
                    .document
                    .find_by_id("remember_chk")
                    .expect("remember_chk exists")
                    .uid;
                wb.select_uid(chk_uid, window, cx);
                wb.set_inspector_tab(ui::InspectorTab::Docs);
                cx.notify();
            });
            window.render_frame(cx);
        })
        .unwrap();

        let link_bounds = gpui_kit::VisualTestContext::from_window(handle, cx)
            .debug_bounds("inspector-docs-link")
            .expect("inspector docs link should have laid out bounds");

        let pos = link_bounds.center();
        cx.update_window(handle, |_, window, cx| {
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent {
                    button: gpui_kit::MouseButton::Left,
                    position: pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent {
                    button: gpui_kit::MouseButton::Left,
                    position: pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                }),
                cx,
            );
        })
        .unwrap();

        assert_eq!(cx.opened_url().as_deref(), Some(expected_url.as_str()));
    }

    #[gpui_kit::test]
    fn inspector_style_color_picker_syncs_attribute_and_pane(cx: &mut TestAppContext) {
        use gpui_kit::component::{Colorize as _, color_picker::ColorPickerEvent};

        cx.update(gpui_kit::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.set_inspector_tab(ui::InspectorTab::Style);
                cx.notify();
            });
            window.render_frame(cx);
        })
        .unwrap();

        let (root_uid, picker_entity, hex_input_entity) = cx
            .update_window(handle, |_, window, cx| {
                workbench.update(cx, |wb, cx| {
                    let uid = wb.runtime.document.root.uid;
                    let picker = wb.ensure_attr_color(uid, "bg", "$background", window, cx);
                    let input = wb.ensure_attr_input(uid, "bg", "$background", "#hex", window, cx);
                    (uid, picker, input)
                })
            })
            .unwrap();

        // Click the ColorPicker swatch trigger just to the left of the `bg` Input to open its color pane
        let input_bounds = gpui_kit::VisualTestContext::from_window(handle, cx)
            .debug_bounds("inspector-bg-color-input")
            .unwrap_or_else(|| {
                cx.update_window(handle, |_, window, _| {
                    window
                        .find(gpui_kit::ElementId::NamedInteger(
                            "input".into(),
                            hex_input_entity.entity_id().as_u64(),
                        ))
                        .bounds()
                })
                .unwrap()
            });
        let swatch_pos = gpui_kit::point(input_bounds.origin.x - px(14.), input_bounds.center().y);
        cx.update_window(handle, |_, window, cx| {
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent {
                    button: gpui_kit::MouseButton::Left,
                    position: swatch_pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent {
                    button: gpui_kit::MouseButton::Left,
                    position: swatch_pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                }),
                cx,
            );
            window.render_frame(cx);
        })
        .unwrap();

        // Selecting a hex color via ColorPickerEvent updates node `bg` and syncs the text input
        let picked_hsla = gpui_kit::rgb(0x113532).into();
        cx.update_window(handle, |_, window, cx| {
            picker_entity.update(cx, |state, cx| {
                state.set_value(picked_hsla, window, cx);
                cx.emit(ColorPickerEvent::Change(Some(picked_hsla)));
            });
        })
        .unwrap();
        cx.run_until_parked();

        let expected_hex = picked_hsla.to_hex();
        cx.read(|cx| {
            let wb = workbench.read(cx);
            assert_eq!(wb.runtime.document.root.attr("bg"), Some(expected_hex.as_str()));
            assert_eq!(hex_input_entity.read(cx).value().as_ref(), expected_hex);
        });

        // Setting `$primary` syncs both the text input and ColorPickerState swatch
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.set_node_attr(root_uid, "bg", Some("$primary"), window, cx);
            });
        })
        .unwrap();
        cx.run_until_parked();

        cx.read(|cx| {
            let wb = workbench.read(cx);
            assert_eq!(wb.runtime.document.root.attr("bg"), Some("$primary"));
            assert_eq!(hex_input_entity.read(cx).value().as_ref(), "$primary");
            assert!(picker_entity.read(cx).value().is_some());
        });
    }

    #[gpui_kit::test]
    fn inspector_layout_dimensions_apply_units_and_alternatives(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        let root_uid = cx.read(|cx| workbench.read(cx).runtime.document.root.uid);
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.set_inspector_tab(ui::InspectorTab::Layout);
                cx.notify();
            });
            window.render_frame(cx);
        })
        .unwrap();

        let (w_input, mode0) = cx
            .update_window(handle, |_, window, cx| {
                workbench.update(cx, |wb, cx| {
                    wb.ensure_dimension_input(root_uid, "w", "full", window, cx)
                })
            })
            .unwrap();
        assert_eq!(mode0, "full");

        // Typing a bare number defaults to explicit `px` unit
        cx.update_window(handle, |_, window, cx| {
            w_input.update(cx, |s, cx| {
                s.set_value("320", window, cx);
                cx.emit(gpui_kit::component::input::InputEvent::Change);
            });
        })
        .unwrap();
        cx.run_until_parked();
        assert_eq!(
            cx.read(|cx| workbench.read(cx).runtime.document.root.attr("w").map(str::to_owned)),
            Some("320px".to_owned())
        );

        // Switching unit to `%` converts the attribute and renders cleanly
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.apply_dimension_option(root_uid, "w", "%", window, cx);
            });
            window.render_frame(cx);
        })
        .unwrap();
        cx.run_until_parked();
        assert_eq!(
            cx.read(|cx| workbench.read(cx).runtime.document.root.attr("w").map(str::to_owned)),
            Some("320%".to_owned())
        );

        // Selecting `auto`, `50%`, `rem`, and `full` alternatives
        for (option, expected_attr) in [
            ("auto", Some("auto")),
            ("50%", Some("50%")),
            ("rem", Some("50rem")),
            ("full", Some("full")),
            ("unset", None),
        ] {
            cx.update_window(handle, |_, window, cx| {
                workbench.update(cx, |wb, cx| {
                    wb.apply_dimension_option(root_uid, "h", option, window, cx);
                });
                window.render_frame(cx);
            })
            .unwrap();
            cx.run_until_parked();
            assert_eq!(
                cx.read(|cx| workbench.read(cx).runtime.document.root.attr("h").map(str::to_owned)),
                expected_attr.map(str::to_owned),
                "dimension option {option}"
            );
        }
    }

    #[gpui_kit::test]
    fn workbench_keyboard_shortcuts_trigger_undo_and_redo(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        let root_uid = cx.read(|cx| workbench.read(cx).runtime.document.root.uid);
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.set_node_attr(root_uid, "bg", Some("#123456"), window, cx);
            });
            window.render_frame(cx);
        })
        .unwrap();
        assert_eq!(
            cx.read(|cx| workbench.read(cx).runtime.document.root.attr("bg").map(str::to_owned)),
            Some("#123456".to_owned())
        );

        let mut vcx = gpui_kit::VisualTestContext::from_window(handle, cx);
        #[cfg(target_os = "macos")]
        vcx.simulate_keystrokes("cmd-z");
        #[cfg(not(target_os = "macos"))]
        vcx.simulate_keystrokes("ctrl-z");

        assert_ne!(
            vcx.read(|cx| workbench.read(cx).runtime.document.root.attr("bg").map(str::to_owned)),
            Some("#123456".to_owned())
        );

        #[cfg(target_os = "macos")]
        vcx.simulate_keystrokes("cmd-shift-z");
        #[cfg(not(target_os = "macos"))]
        vcx.simulate_keystrokes("ctrl-shift-z");

        assert_eq!(
            vcx.read(|cx| workbench.read(cx).runtime.document.root.attr("bg").map(str::to_owned)),
            Some("#123456".to_owned())
        );
    }

    #[gpui_kit::test]
    fn workbench_delete_key_deletes_selected_component(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.load_sample(include_str!("../../../samples/login_form.gxml"), window, cx);
                let target_uid = wb
                    .runtime
                    .document
                    .find_by_id("env_select")
                    .expect("env_select exists")
                    .uid;
                wb.select_uid(target_uid, window, cx);
            });
            window.render_frame(cx);
        })
        .unwrap();

        let mut vcx = gpui_kit::VisualTestContext::from_window(handle, cx);
        vcx.simulate_keystrokes("backspace");
        assert!(
            vcx.read(|cx| workbench.read(cx).runtime.document.find_by_id("env_select").is_none()),
            "Backspace/Delete should delete the selected component"
        );

        #[cfg(target_os = "macos")]
        vcx.simulate_keystrokes("cmd-z");
        #[cfg(not(target_os = "macos"))]
        vcx.simulate_keystrokes("ctrl-z");

        assert!(
            vcx.read(|cx| workbench.read(cx).runtime.document.find_by_id("env_select").is_some()),
            "Undo should restore the deleted component"
        );

        vcx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                let target_uid = wb
                    .runtime
                    .document
                    .find_by_id("env_select")
                    .expect("env_select exists")
                    .uid;
                wb.select_uid(target_uid, window, cx);
            });
            window.render_frame(cx);
        })
        .unwrap();

        vcx.simulate_keystrokes("delete");
        assert!(
            vcx.read(|cx| workbench.read(cx).runtime.document.find_by_id("env_select").is_none()),
            "Forward delete should also delete the selected component"
        );
    }

    #[gpui_kit::test]
    fn long_breadcrumb_wraps_inside_canvas_without_overlapping_inspector(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1160.), px(820.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.load_sample(include_str!("../../../samples/login_form.gxml"), window, cx);
                let pw_uid = wb
                    .runtime
                    .document
                    .find_by_id("password_input")
                    .expect("password_input exists")
                    .uid;
                wb.select_uid(pw_uid, window, cx);
            });
            window.render_frame(cx);
        })
        .unwrap();

        let mut vcx = gpui_kit::VisualTestContext::from_window(handle, cx);
        let crumbs_bounds = vcx
            .debug_bounds("canvas-breadcrumb")
            .expect("canvas-breadcrumb bounds");
        let presets_bounds = vcx
            .debug_bounds("canvas-viewport-presets")
            .expect("canvas-viewport-presets bounds");
        let inspector_bounds = vcx
            .debug_bounds("inspector-panel")
            .expect("inspector-panel bounds");

        assert!(
            crumbs_bounds.right() <= presets_bounds.left() + px(1.),
            "breadcrumb ({crumbs_bounds:?}) must not overlap viewport presets ({presets_bounds:?})"
        );
        assert!(
            presets_bounds.right() <= inspector_bounds.left() + px(1.),
            "viewport presets ({presets_bounds:?}) must stay inside center pane, before inspector ({inspector_bounds:?})"
        );
    }

    #[gpui_kit::test]
    fn unsaved_changes_prompt_saves_or_discards_before_replacing_document(cx: &mut TestAppContext) {
        use gpui_kit::component::WindowExt as _;

        cx.update(crate::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        let temp_dir = std::env::temp_dir().join(format!("kit-designer-save-test-{}", std::process::id()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let file_path = temp_dir.join("test_save.gxml");
        let initial_xml = "<Gxml version=\"1\"><VStack id=\"root\"><Label label=\"Start\" /></VStack></Gxml>";
        std::fs::write(&file_path, initial_xml).unwrap();

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.load_file_path(file_path.clone(), window, cx);
                assert!(!wb.history.is_dirty(&wb.runtime.document));
                let root_uid = wb.runtime.document.root.uid;
                wb.set_node_attr(root_uid, "bg", Some("#112233"), window, cx);
                assert!(wb.history.is_dirty(&wb.runtime.document));
                wb.request_discard_or_run(ui::workbench::PendingDiscardAction::NewDocument, window, cx);
                assert!(window.has_active_dialog(cx), "expected save prompt dialog when dirty");
            });
            window.render_frame(cx);
        })
        .unwrap();

        // Click "Save" in the prompt -> writes updated XML to file_path and proceeds to NewDocument
        cx.update_window(handle, |_, window, cx| {
            window.click("unsaved-save", cx);
            window.render_frame(cx);
        })
        .unwrap();
        cx.run_until_parked();

        let saved_contents = std::fs::read_to_string(&file_path).unwrap();
        assert!(saved_contents.contains("#112233"), "expected saved file to contain #112233, got {saved_contents}");
        cx.read(|cx| {
            let wb = workbench.read(cx);
            assert!(wb.current_file.is_none(), "expected NewDocument to clear current_file");
            assert!(!wb.history.is_dirty(&wb.runtime.document));
        });

        // Dirty again -> click "Don't Save" -> discards changes and opens Dashboard sample
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                let root_uid = wb.runtime.document.root.uid;
                wb.set_node_attr(root_uid, "bg", Some("#445566"), window, cx);
                wb.request_discard_or_run(ui::workbench::PendingDiscardAction::LoadSample(1), window, cx);
                assert!(window.has_active_dialog(cx));
            });
            window.render_frame(cx);
        })
        .unwrap();

        cx.update_window(handle, |_, window, cx| {
            window.click("unsaved-discard", cx);
            window.render_frame(cx);
        })
        .unwrap();
        cx.run_until_parked();

        cx.read(|cx| {
            let wb = workbench.read(cx);
            assert!(wb.runtime.document.to_xml_string().contains("DashboardController"));
            assert!(!wb.history.is_dirty(&wb.runtime.document));
        });

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[gpui_kit::test]
    fn about_window_opens_renders_and_closes(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        cx.update_window(handle, |_, window, cx| {
            window.click("tb-about", cx);
        })
        .unwrap();

        assert_eq!(
            cx.windows().len(),
            1,
            "About should open as a modal dialog inside the workbench window"
        );

        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click("about-close", cx);
        })
        .unwrap();

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| wb.open_about(window, cx));
            window.render_frame(cx);
            window.click("about-close", cx);
        })
        .unwrap();
        assert_eq!(cx.windows().len(), 1);
    }

    #[gpui_kit::test]
    fn upgrade_dialog_ignores_outside_clicks_and_replaces_about_without_stacking(
        cx: &mut TestAppContext,
    ) {
        use gpui_kit::component::WindowExt as _;
        cx.update(crate::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        let release = crate::upgrade::ReleaseInfo {
            tag_name: "v9.9.9".to_owned(),
            name: "v9.9.9".to_owned(),
            body: "Test release notes".to_owned(),
            html_url: "https://github.com/antipro/KitDesigner/releases/tag/v9.9.9".to_owned(),
            asset: None,
        };

        // Open About, then trigger upgrade release — About should close and only 1 upgrade dialog opens.
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| wb.open_about(window, cx));
            window.render_frame(cx);
            assert!(window.has_active_dialog(cx));

            workbench.update(cx, |wb, cx| wb.show_upgrade_release(release.clone(), window, cx));
            window.render_frame(cx);
            assert!(window.has_active_dialog(cx));

            // Calling show_upgrade_release a second time must not stack a duplicate dialog.
            workbench.update(cx, |wb, cx| wb.show_upgrade_release(release.clone(), window, cx));
            window.render_frame(cx);
        })
        .unwrap();

        // Clicking outside the dialog (on the backdrop and titlebar area) must not dismiss it.
        let mut vcx = gpui_kit::VisualTestContext::from_window(handle.into(), cx);
        vcx.simulate_click(gpui_kit::point(px(40.), px(120.)), gpui_kit::Modifiers::default());
        vcx.simulate_click(gpui_kit::point(px(40.), px(16.)), gpui_kit::Modifiers::default());
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(
                window.has_active_dialog(cx),
                "upgrade dialog must stay open when clicking outside"
            );
            window.click("upgrade-later-btn", cx);
        })
        .unwrap();

        cx.background_executor.advance_clock(std::time::Duration::from_millis(500));
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(
                !window.has_active_dialog(cx),
                "closing the single upgrade dialog should leave no stacked dialogs"
            );
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn deleting_child_option_keeps_select_selected(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.load_sample(include_str!("../../../samples/login_form.gxml"), window, cx);
                let select_uid = wb
                    .runtime
                    .document
                    .find_by_id("env_select")
                    .expect("env_select exists")
                    .uid;
                wb.select_uid(select_uid, window, cx);
                let before_count = wb
                    .runtime
                    .document
                    .find_by_uid(select_uid)
                    .unwrap()
                    .children
                    .len();
                wb.add_structural_child(select_uid, "Item", window, cx);
                let new_item_uid = wb
                    .runtime
                    .document
                    .find_by_uid(select_uid)
                    .unwrap()
                    .children
                    .last()
                    .unwrap()
                    .uid;
                assert_eq!(wb.selected_uid, select_uid);

                wb.dispatch_delete(&crate::decorator::DeleteNodeAction { uid: new_item_uid }, window, cx);
                assert_eq!(
                    wb.selected_uid, select_uid,
                    "deleting an option child should keep Select selected"
                );
                assert_eq!(
                    wb.runtime
                        .document
                        .find_by_uid(select_uid)
                        .unwrap()
                        .children
                        .len(),
                    before_count
                );
            });
        })
        .unwrap();
    }

    #[test]
    fn i18n_covers_all_13_languages_and_all_translation_keys() {
        let expected_names = [
            "English",
            "Français",
            "Deutsch",
            "Español",
            "Italiano",
            "Português",
            "Русский",
            "العربية",
            "Türkçe",
            "日本語",
            "한국어",
            "简体中文",
            "繁體中文",
        ];
        assert_eq!(i18n::Language::ALL.len(), 13);
        assert_eq!(i18n::Language::from_code("zh_tw"), i18n::Language::ZhTw);
        assert_eq!(i18n::Language::from_code("zh-Hant"), i18n::Language::ZhTw);
        assert_eq!(
            i18n::Language::from_code("Traditional Chinese"),
            i18n::Language::ZhTw
        );
        assert_eq!(
            i18n::Language::from_code("chinese traditional"),
            i18n::Language::ZhTw
        );
        assert_eq!(i18n::Language::from_code("繁体中文"), i18n::Language::ZhTw);
        assert_eq!(i18n::Language::from_code("zh-Hans"), i18n::Language::ZhCn);
        let actual_names: Vec<&str> = i18n::Language::ALL
            .iter()
            .map(|l| l.native_name())
            .collect();
        assert_eq!(actual_names, expected_names);

        for &lang in i18n::Language::ALL {
            assert_eq!(i18n::Language::from_code(lang.code()), lang);
            assert_eq!(i18n::Language::from_code(lang.native_name()), lang);
            for key in [
                "mode.design",
                "mode.split",
                "mode.xml",
                "mode.preview",
                "theme.light",
                "theme.dark",
                "tb.new",
                "tb.open",
                "tb.recent_files",
                "tb.recent_empty",
                "tb.clear_recent",
                "tb.open_browse",
                "tb.save",
                "tb.save_as",
                "tb.samples",
                "tb.prefs",
                "tb.about",
                "tb.undo",
                "tb.redo",
                "palette.title",
                "hierarchy.title",
                "xml.title",
                "xml.format",
                "insp.empty",
                "insp.tab.props",
                "insp.tab.layout",
                "insp.tab.style",
                "insp.tab.docs",
                "insp.dimensions",
                "insp.spacing",
                "insp.flexbox",
                "insp.colors",
                "insp.width",
                "insp.height",
                "insp.bg",
                "insp.text_color",
                "insp.border_color",
                "insp.copy_attrs",
                "insp.copy_attrs.tip",
                "insp.paste_attrs",
                "insp.paste_attrs.empty_tip",
                "dialog.unsaved.title",
                "dialog.cancel",
                "dialog.dont_save",
                "about.title",
                "about.subtitle",
                "common.close",
                "prefs.title",
                "prefs.lang.section",
                "prefs.recent.section",
                "prefs.recent.limit_label",
                "prefs.lang.label",
                "prefs.assoc.section",
                "prefs.assoc.desc",
                "prefs.assoc.status",
                "prefs.assoc.registered",
                "prefs.assoc.not_registered",
                "prefs.assoc.register_btn",
                "prefs.assoc.unregister_btn",
                "menu.app",
                "menu.prefs",
                "menu.services",
                "menu.quit",
                "ctx.duplicate",
                "ctx.delete",
                "ctx.wrap_vstack",
                "ctx.wrap_hstack",
                "ctx.wrap_groupbox",
                "ctx.move_up",
                "ctx.move_down",
            ] {
                let translated = i18n::tr_lang(lang, key);
                assert_ne!(translated, "?", "missing key {key} for {lang:?}");
                assert!(!translated.is_empty(), "empty key {key} for {lang:?}");
            }
        }
    }

    #[test]
    fn prefs_roundtrip_and_cross_platform_file_association_manifests() {
        let app_dir = prefs::app_dir().expect("home dir should resolve");
        assert_eq!(app_dir.file_name().and_then(|n| n.to_str()), Some(".kit-designer"));
        assert_eq!(
            prefs::config_path().and_then(|p| p.file_name().map(|n| n.to_os_string())),
            Some("config.properties".into())
        );
        assert_eq!(
            prefs::log_file_path().and_then(|p| p.file_name().map(|n| n.to_os_string())),
            Some("kit-designer.log".into())
        );

        let temp_dir = std::env::temp_dir().join(format!(
            "kit_designer_prefs_test_{}",
            std::process::id()
        ));
        let cfg_file = temp_dir.join("config.properties");
        let legacy_json = temp_dir.join("prefs.json");
        let log_file = temp_dir.join("logs").join("kit-designer.log");
        let _ = std::fs::remove_dir_all(&temp_dir);

        // Legacy prefs.json migrates when config.properties does not exist yet.
        std::fs::create_dir_all(&temp_dir).unwrap();
        std::fs::write(&legacy_json, r#"{"language": "de"}"#).unwrap();
        let migrated = prefs::load_config_from(&cfg_file, Some(&legacy_json));
        assert_eq!(migrated.language, "de");
        assert_eq!(migrated.theme, "light");
        assert_eq!(migrated.view_mode, "design");

        // Saving full AppConfig in .properties format roundtrips all fields including backslashes.
        let mut custom = prefs::AppConfig {
            language: "zh-TW".to_owned(),
            theme: "dark".to_owned(),
            view_mode: "split".to_owned(),
            last_file: Some(r"C:\Projects\App\main_window.gxml".to_owned()),
            recent_files_limit: 4,
            recent_files: vec![
                r"C:\Projects\App\main_window.gxml".to_owned(),
                "/Users/dev/samples/dashboard.gxml".to_owned(),
            ],
            library_collapsed: true,
            outline_collapsed: false,
            inspector_collapsed: true,
        };
        prefs::save_config_to(&cfg_file, &custom).expect("save config.properties");
        let raw_props = std::fs::read_to_string(&cfg_file).unwrap();
        assert!(raw_props.contains("# Kit Designer configuration"));
        assert!(raw_props.contains("language=zh-TW"));
        assert!(raw_props.contains("theme=dark"));
        assert!(raw_props.contains("view_mode=split"));
        assert!(raw_props.contains("recent_files_limit=4"));
        assert!(raw_props.contains("library_collapsed=true"));
        assert!(raw_props.contains("outline_collapsed=false"));
        assert!(raw_props.contains("inspector_collapsed=true"));
        assert!(raw_props.contains("recent_file.0="));
        assert!(raw_props.contains("recent_file.1=/Users/dev/samples/dashboard.gxml"));

        let reloaded = prefs::load_config_from(&cfg_file, Some(&legacy_json));
        assert_eq!(reloaded, custom);

        // Recording duplicates moves existing path to index 0 and respects limit truncation.
        custom.record_recent_file("/Users/dev/samples/a.gxml");
        custom.record_recent_file("/Users/dev/samples/b.gxml");
        custom.record_recent_file("/Users/dev/samples/dashboard.gxml");
        assert_eq!(custom.recent_files.len(), 4);
        assert_eq!(custom.recent_files[0], "/Users/dev/samples/dashboard.gxml");
        custom.set_recent_files_limit(2);
        assert_eq!(custom.recent_files.len(), 2);
        assert_eq!(
            custom.recent_files,
            vec![
                "/Users/dev/samples/dashboard.gxml".to_owned(),
                "/Users/dev/samples/b.gxml".to_owned(),
            ]
        );

        // Updating only language preserves theme, view_mode, and last_file.
        prefs::save_language_to(&cfg_file, i18n::Language::Fr).expect("update language");
        let after_lang = prefs::load_config_from(&cfg_file, None);
        assert_eq!(after_lang.language, "fr");
        assert_eq!(after_lang.theme, "dark");
        assert_eq!(after_lang.view_mode, "split");
        assert_eq!(after_lang.last_file, custom.last_file);

        // Logger writes UTC ISO timestamps and strips embedded newlines safely.
        assert_eq!(logger::format_unix_millis_utc(0, 42), "1970-01-01T00:00:00.042Z");
        logger::write_log_to(&log_file, "INFO", "app", "Started\nok").expect("write log");
        logger::write_log_to(&log_file, "WARN", "file", "Missing sample").expect("append log");
        let log_contents = std::fs::read_to_string(&log_file).unwrap();
        assert!(log_contents.contains("[INFO] [app] Started ok"));
        assert!(log_contents.contains("[WARN] [file] Missing sample"));

        #[cfg(unix)]
        {
            let bundle_dir = temp_dir.join("Kit Designer.app");
            let dummy_exe = temp_dir.join("kit-designer");
            std::fs::write(&dummy_exe, b"bin").unwrap();
            let bundled_exe =
                file_assoc::prepare_macos_app_bundle(&bundle_dir, &dummy_exe).expect("bundle");
            assert_eq!(bundled_exe, bundle_dir.join("Contents/MacOS/kit-designer"));
            let info_plist =
                std::fs::read_to_string(bundle_dir.join("Contents/Info.plist")).unwrap();
            assert!(info_plist.contains("<string>Kit Designer</string>"));
            assert!(info_plist.contains("<key>CFBundleIconFile</key>"));
            assert!(info_plist.contains("<string>KitDesigner</string>"));
            assert!(bundle_dir
                .join("Contents/Resources/KitDesigner.icns")
                .is_file());
            assert!(bundle_dir
                .join("Contents/Resources/GxmlDocument.icns")
                .is_file());
        }

        let _ = std::fs::remove_dir_all(&temp_dir);

        let exe = std::path::Path::new("/opt/KitDesigner/kit-designer");
        let plist = file_assoc::macos_wrapper_plist(exe);
        assert!(plist.contains("com.kitdesigner.app"));
        assert!(plist.contains("<string>Kit Designer</string>"));
        assert!(plist.contains("<key>CFBundleIconFile</key>"));
        assert!(plist.contains("<string>KitDesigner</string>"));
        assert!(plist.contains("<key>CFBundleTypeIconFile</key>"));
        assert!(plist.contains("<string>GxmlDocument</string>"));
        assert!(plist.contains("<string>gxml</string>"));
        assert!(plist.contains("<string>kit-designer</string>"));

        let desktop = file_assoc::linux_desktop_entry(exe);
        assert!(desktop.contains("Name=Kit Designer"));
        assert!(desktop.contains("Icon=kit-designer"));
        assert!(desktop.contains("MimeType=application/x-gxml;"));
        assert!(desktop.contains("/opt/KitDesigner/kit-designer"));

        assert_eq!(i18n::tr_lang(i18n::Language::En, "menu.app"), "Kit Designer");
        assert_eq!(i18n::tr_lang(i18n::Language::En, "about.title"), "About Kit Designer");

        let mime = file_assoc::linux_mime_xml();
        assert!(mime.contains("*.gxml"));
        assert!(mime.contains("application/x-gxml"));

        let win_exe = std::path::Path::new(r"C:\Program Files\KitDesigner\kit-designer.exe");
        let reg_cmds = file_assoc::windows_reg_commands(win_exe);
        assert_eq!(reg_cmds.len(), 4);
        assert!(reg_cmds.iter().any(|c| c.iter().any(|a| a.contains(".gxml"))));
        assert!(reg_cmds
            .iter()
            .any(|c| c.iter().any(|a| a.contains("kit-designer.exe") && a.contains("%1"))));
        assert!(reg_cmds
            .iter()
            .any(|c| c.iter().any(|a| a.contains("kit-designer.exe\",1"))));
    }

    #[gpui_kit::test]
    fn prefs_window_opens_lists_13_languages_and_switches_i18n(cx: &mut TestAppContext) {
        use gpui_kit::component::WindowExt as _;
        let _lang_guard = lock_i18n_test();
        cx.update(|cx| {
            i18n::set_language(i18n::Language::En);
            crate::init(cx);
        });
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        cx.update_window(handle, |_, window, cx| {
            window.click("tb-prefs", cx);
        })
        .unwrap();

        assert_eq!(
            cx.windows().len(),
            1,
            "Preferences should open as a modal dialog inside the workbench window"
        );

        let prefs_view = cx
            .read(|cx| crate::prefs_view(cx))
            .expect("prefs_view should be tracked");

        // Clicking outside the modal (backdrop / titlebar area) must not dismiss Preferences.
        let mut vcx = gpui_kit::VisualTestContext::from_window(handle.into(), cx);
        vcx.simulate_click(gpui_kit::point(px(40.), px(120.)), gpui_kit::Modifiers::default());
        vcx.simulate_click(gpui_kit::point(px(40.), px(16.)), gpui_kit::Modifiers::default());

        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(
                window.has_active_dialog(cx),
                "Preferences modal must remain open when clicking outside"
            );
            // Click the language Select trigger so the full 13-language popup is exercised in render.
            window.within("prefs-lang-host").click("input", cx);
            window.render_frame(cx);

            prefs_view.update(cx, |view, cx| {
                view.set_persist_on_change(false);
                assert_eq!(view.selected_language(cx), Some(i18n::Language::En));

                view.select_language(i18n::Language::ZhTw, window, cx);
                assert_eq!(view.selected_language(cx), Some(i18n::Language::ZhTw));
                assert_eq!(i18n::tr("tb.save"), "儲存");
                assert_eq!(i18n::tr("prefs.lang.label"), "語言");

                view.select_language(i18n::Language::ZhCn, window, cx);
                assert_eq!(view.selected_language(cx), Some(i18n::Language::ZhCn));
                assert_eq!(i18n::tr("tb.save"), "保存");

                view.select_language(i18n::Language::Ja, window, cx);
                assert_eq!(view.selected_language(cx), Some(i18n::Language::Ja));
            });
            window.render_frame(cx);
        })
        .unwrap();

        assert_eq!(i18n::current_language(), i18n::Language::Ja);
        assert_eq!(i18n::tr("tb.save"), "保存");

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.load_sample(include_str!("../../../samples/login_form.gxml"), window, cx);
            });
            window.render_frame(cx);
            prefs_view.update(cx, |view, cx| {
                view.select_language(i18n::Language::En, window, cx);
            });
            window.click("prefs-close", cx);
        })
        .unwrap();

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| wb.open_prefs(window, cx));
            window.render_frame(cx);
            assert!(window.has_active_dialog(cx));
        })
        .unwrap();
        assert_eq!(cx.windows().len(), 1);
        cx.update(|_| {
            i18n::set_language(i18n::Language::En);
        });
    }

    #[gpui_kit::test]
    fn workbench_applies_and_snapshots_startup_config(cx: &mut TestAppContext) {
        use gpui_kit::component::ActiveTheme as _;
        let _lang_guard = lock_i18n_test();

        cx.update(|cx| {
            i18n::set_language(i18n::Language::En);
            crate::init(cx);
        });
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1200.), px(800.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        let temp_dir = std::env::temp_dir().join(format!(
            "kit_designer_startup_cfg_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let sample_gxml = temp_dir.join("restored.gxml");
        std::fs::write(
            &sample_gxml,
            r#"<Gxml><VStack id="restored_root"><Label id="lbl" text="Restored!" /></VStack></Gxml>"#,
        )
        .unwrap();

        let startup = prefs::AppConfig {
            language: "en".to_owned(),
            theme: "dark".to_owned(),
            view_mode: "split".to_owned(),
            last_file: Some(sample_gxml.display().to_string()),
            library_collapsed: true,
            outline_collapsed: true,
            inspector_collapsed: true,
            ..prefs::AppConfig::default()
        };

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.apply_startup_config(&startup, true, window, cx);
                assert_eq!(wb.center_mode, ui::CenterMode::Split);
                assert!(cx.theme().is_dark());
                assert!(wb.runtime.document.to_xml_string().contains("restored_root"));
                assert!(wb.library_collapsed);
                assert!(wb.outline_collapsed);
                assert!(wb.inspector_collapsed);

                let snap = wb.current_config(cx);
                assert_eq!(snap.theme, "dark");
                assert_eq!(snap.view_mode, "split");
                assert_eq!(snap.last_file.as_deref(), Some(sample_gxml.to_str().unwrap()));
                assert!(snap.library_collapsed);
                assert!(snap.outline_collapsed);
                assert!(snap.inspector_collapsed);
            });
            window.render_frame(cx);
        })
        .unwrap();

        // Expanding panels via the collapsed rail / header buttons restores them and updates current_config.
        for rail_btn in [
            "btn-expand-library-rail",
            "btn-collapse-outline",
            "btn-expand-inspector-rail",
        ] {
            cx.update_window(handle, |_, window, cx| {
                window.click(gpui_kit::ElementId::Name(rail_btn.into()), cx);
            })
            .unwrap();
            cx.run_until_parked();
        }
        cx.read(|cx| {
            let wb = workbench.read(cx);
            assert!(!wb.library_collapsed);
            assert!(!wb.outline_collapsed);
            assert!(!wb.inspector_collapsed);
        });

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[gpui_kit::test]
    fn mac_menus_register_about_and_prefs_and_global_actions_work_from_any_window(
        cx: &mut TestAppContext,
    ) {
        let _lang_guard = lock_i18n_test();
        cx.update(|cx| {
            i18n::set_language(i18n::Language::En);
            crate::init(cx);
        });

        let menus = cx
            .update(|cx| cx.get_menus())
            .expect("app menus should be configured");
        assert_eq!(menus.len(), 1);
        assert_eq!(menus[0].name.as_ref(), "Kit Designer");
        let item_names: Vec<String> = menus[0]
            .items
            .iter()
            .filter_map(|item| match item {
                gpui_kit::OwnedMenuItem::Action { name, .. } => Some(name.to_string()),
                _ => None,
            })
            .collect();
        assert!(item_names.contains(&"About Kit Designer".to_owned()));
        assert!(item_names.contains(&"Preferences…".to_owned()));
        assert!(item_names.contains(&"Quit Kit Designer".to_owned()));

        let (handle, _) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1200.), px(800.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        // Dispatch About from Workbench -> opens modal About dialog inside Workbench.
        cx.update_window(handle, |_, window, cx| {
            window.dispatch_action(Box::new(ui::workbench::OpenAboutAction), cx);
        })
        .unwrap();
        assert_eq!(cx.windows().len(), 1);
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            window.click("about-close", cx);
        })
        .unwrap();

        // Dispatch Prefs from Workbench -> opens modal Preferences dialog inside Workbench.
        cx.update_window(handle, |_, window, cx| {
            window.dispatch_action(Box::new(ui::workbench::OpenPrefsAction), cx);
        })
        .unwrap();
        assert_eq!(cx.windows().len(), 1);
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click("prefs-close", cx);
        })
        .unwrap();
    }

    #[test]
    fn copy_and_paste_matched_attrs_filters_by_target_schema_and_aliases() {
        let mut src_btn = GxmlNode::new("Button")
            .with_attr("id", "src_btn")
            .with_attr("label", "Save")
            .with_attr("variant", "primary")
            .with_attr("size", "large")
            .with_attr("outline", "true")
            .with_attr("icon", "Check")
            .with_attr("disabled", "true")
            .with_attr("w", "220px")
            .with_attr("p", "12")
            .with_attr("bg", "$primary");

        let copied = catalog::capture_node_attrs(&src_btn);
        assert!(copied.attrs.iter().all(|(k, _)| k != "id"));
        assert_eq!(copied.source_tag, "Button");

        // Pasting onto Input applies matching props (size, disabled) and all layout/style attrs,
        // removes conflicting dimension alias `width`, and skips Button-only attrs.
        let mut target_input = GxmlNode::new("Input")
            .with_attr("id", "email_in")
            .with_attr("width", "120px")
            .with_attr("placeholder", "Email");
        let report_in = catalog::apply_matched_attrs(&mut target_input, &copied);
        assert_eq!(target_input.id(), Some("email_in"));
        assert_eq!(target_input.attr("placeholder"), Some("Email"));
        assert_eq!(target_input.attr("size"), Some("large"));
        assert_eq!(target_input.attr("disabled"), Some("true"));
        assert_eq!(target_input.attr("w"), Some("220px"));
        assert_eq!(target_input.attr("width"), None);
        assert_eq!(target_input.attr("p"), Some("12"));
        assert_eq!(target_input.attr("bg"), Some("$primary"));
        assert_eq!(target_input.attr("variant"), None);
        assert_eq!(target_input.attr("outline"), None);
        assert_eq!(target_input.attr("icon"), None);
        assert_eq!(target_input.attr("label"), None);
        assert!(report_in.skipped.contains(&"variant".to_owned()));
        assert!(report_in.skipped.contains(&"icon".to_owned()));

        // Pasting onto GroupBox skips variant="primary" (GroupBox variant only allows normal|outline|fill)
        let mut target_group = GxmlNode::new("GroupBox")
            .with_attr("id", "card_box")
            .with_attr("variant", "outline");
        let report_gb = catalog::apply_matched_attrs(&mut target_group, &copied);
        assert_eq!(target_group.attr("variant"), Some("outline"));
        assert_eq!(target_group.attr("w"), Some("220px"));
        assert_eq!(target_group.attr("bg"), Some("$primary"));
        assert!(report_gb.skipped.contains(&"variant".to_owned()));

        // Same-tag paste applies all copied attributes (excluding id).
        src_btn.set_attr("custom_note", "keep_on_same_tag");
        let same_copied = catalog::capture_node_attrs(&src_btn);
        let mut target_btn = GxmlNode::new("Button").with_attr("id", "dst_btn");
        catalog::apply_matched_attrs(&mut target_btn, &same_copied);
        assert_eq!(target_btn.id(), Some("dst_btn"));
        assert_eq!(target_btn.attr("variant"), Some("primary"));
        assert_eq!(target_btn.attr("icon"), Some("Check"));
        assert_eq!(target_btn.attr("custom_note"), Some("keep_on_same_tag"));
    }

    #[gpui_kit::test]
    fn inspector_copy_and_paste_matched_buttons_apply_props_layout_style(cx: &mut TestAppContext) {
        let _lang_guard = lock_i18n_test();
        cx.update(|cx| {
            i18n::set_language(i18n::Language::En);
            crate::init(cx);
        });
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        let sample_xml = r##"<Gxml version="1">
  <VStack id="root" w="full" h="full" p="16" gap="12">
    <Button id="src_btn" label="Apply" variant="danger" size="large" w="240px" p="10" bg="#334455" />
    <Input id="dst_input" placeholder="Your email" />
  </VStack>
</Gxml>"##;

        let (btn_uid, input_uid) = cx
            .update_window(handle, |_, window, cx| {
                let ids = workbench.update(cx, |wb, cx| {
                    wb.load_sample(sample_xml, window, cx);
                    let btn = wb.runtime.document.find_by_id("src_btn").unwrap().uid;
                    let inp = wb.runtime.document.find_by_id("dst_input").unwrap().uid;
                    wb.select_uid(btn, window, cx);
                    (btn, inp)
                });
                window.render_frame(cx);
                ids
            })
            .unwrap();

        cx.update_window(handle, |_, window, cx| {
            window.click(format!("insp-copy-attrs-{btn_uid}"), cx);
            workbench.update(cx, |wb, cx| {
                assert!(wb.copied_attrs().is_some());
                wb.select_uid(input_uid, window, cx);
            });
            window.render_frame(cx);
        })
        .unwrap();

        cx.update_window(handle, |_, window, cx| {
            window.click(format!("insp-paste-attrs-{input_uid}"), cx);
            window.render_frame(cx);
        })
        .unwrap();

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                let dst = wb.runtime.document.find_by_id("dst_input").unwrap();
                assert_eq!(dst.attr("size"), Some("large"));
                assert_eq!(dst.attr("w"), Some("240px"));
                assert_eq!(dst.attr("p"), Some("10"));
                assert_eq!(dst.attr("bg"), Some("#334455"));
                assert_eq!(dst.attr("variant"), None, "Button-only variant should not paste onto Input");
                assert_eq!(dst.attr("label"), None, "Button-only label should not paste onto Input");
                assert_eq!(dst.attr("placeholder"), Some("Your email"));

                // Undo cleanly reverts pasted attributes.
                wb.undo(window, cx);
                let reverted = wb.runtime.document.find_by_id("dst_input").unwrap();
                assert_eq!(reverted.attr("bg"), None);
                assert_eq!(reverted.attr("w"), None);
            });
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn context_menu_right_click_duplicates_and_deletes_in_workbench_and_outline(
        cx: &mut TestAppContext,
    ) {
        let _lang_guard = lock_i18n_test();
        cx.update(|cx| {
            i18n::set_language(i18n::Language::En);
            crate::init(cx);
        });
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        let sample_xml = r##"<Gxml version="1">
  <VStack id="root" w="full" h="full" p="16" gap="12">
    <GroupBox id="box_wrap" title="Section">
      <Button id="ctx_btn" label="Action" />
    </GroupBox>
  </VStack>
</Gxml>"##;

        let btn_uid = cx
            .update_window(handle, |_, window, cx| {
                let uid = workbench.update(cx, |wb, cx| {
                    wb.load_sample(sample_xml, window, cx);
                    wb.runtime.document.find_by_id("ctx_btn").unwrap().uid
                });
                window.render_frame(cx);
                uid
            })
            .unwrap();

        // 1. Right-click component on the Workbench canvas -> open ContextMenu -> click Duplicate (index 0).
        let frame_sel: &'static str = format!("designer-frame-{btn_uid}").leak();
        let canvas_bounds = gpui_kit::VisualTestContext::from_window(handle, cx)
            .debug_bounds(frame_sel)
            .expect("canvas frame bounds");
        let canvas_pos = canvas_bounds.center();
        cx.update_window(handle, |_, window, cx| {
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent {
                    button: gpui_kit::MouseButton::Right,
                    position: canvas_pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent {
                    button: gpui_kit::MouseButton::Right,
                    position: canvas_pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                }),
                cx,
            );
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window
                .within("popup-menu")
                .click(gpui_kit::ElementId::Integer(0), cx);
        })
        .unwrap();
        cx.run_until_parked();

        cx.read(|cx| {
            let wb = workbench.read(cx);
            let group = wb.runtime.document.find_by_id("box_wrap").unwrap();
            assert_eq!(
                group.children.len(),
                2,
                "Duplicate from canvas context menu should duplicate <Button>"
            );
        });

        // 2. Right-click container <GroupBox> padding/frame on the Canvas -> ContextMenu opens -> dismiss cleanly.
        let group_uid = cx
            .read(|cx| workbench.read(cx).runtime.document.find_by_id("box_wrap").unwrap().uid);
        let group_sel: &'static str = format!("designer-frame-{group_uid}").leak();
        let group_bounds = gpui_kit::VisualTestContext::from_window(handle, cx)
            .debug_bounds(group_sel)
            .expect("groupbox canvas frame bounds");
        let group_edge_pos = gpui_kit::point(group_bounds.origin.x + px(8.), group_bounds.origin.y + px(8.));
        cx.update_window(handle, |_, window, cx| {
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent {
                    button: gpui_kit::MouseButton::Right,
                    position: group_edge_pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent {
                    button: gpui_kit::MouseButton::Right,
                    position: group_edge_pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                }),
                cx,
            );
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(
                !window.find_all("popup-menu").is_empty(),
                "right-clicking container <GroupBox> on canvas should open context menu"
            );
            window
                .within("popup-menu")
                .click(gpui_kit::ElementId::Integer(0), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.read(|cx| {
            let wb = workbench.read(cx);
            assert_eq!(
                wb.runtime.document.root.children.len(),
                2,
                "Duplicate from container canvas context menu should duplicate <GroupBox>"
            );
        });

        // 3. Right-click original component row in the Outline -> open ContextMenu -> click Delete (index 9).
        let outline_sel: &'static str = format!("outline-row-{btn_uid}").leak();
        let outline_bounds = gpui_kit::VisualTestContext::from_window(handle, cx)
            .debug_bounds(outline_sel)
            .expect("outline row bounds");
        let outline_pos = outline_bounds.center();
        cx.update_window(handle, |_, window, cx| {
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent {
                    button: gpui_kit::MouseButton::Right,
                    position: outline_pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent {
                    button: gpui_kit::MouseButton::Right,
                    position: outline_pos,
                    modifiers: gpui_kit::Modifiers::default(),
                    click_count: 1,
                }),
                cx,
            );
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window
                .within("popup-menu")
                .click(gpui_kit::ElementId::Integer(9), cx);
        })
        .unwrap();
        cx.run_until_parked();

        cx.read(|cx| {
            let wb = workbench.read(cx);
            let group = wb.runtime.document.find_by_id("box_wrap").unwrap();
            assert_eq!(
                group.children.len(),
                1,
                "Delete from outline context menu should remove right-clicked <Button>"
            );
            assert!(
                wb.runtime.document.find_by_id("ctx_btn").is_none(),
                "original ctx_btn should have been deleted"
            );
        });
    }

    #[gpui_kit::test]
    fn open_dropdown_lists_recent_files_and_prefs_updates_limit(cx: &mut TestAppContext) {
        let _lang_guard = lock_i18n_test();
        cx.update(|cx| {
            i18n::set_language(i18n::Language::En);
            crate::init(cx);
        });
        let (handle, workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1200.), px(800.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        let temp_dir = std::env::temp_dir().join(format!(
            "kit_designer_recent_files_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let files: Vec<std::path::PathBuf> = ["alpha.gxml", "beta.gxml", "gamma.gxml", "delta.gxml"]
            .into_iter()
            .map(|name| {
                let path = temp_dir.join(name);
                std::fs::write(
                    &path,
                    format!(r#"<Gxml><VStack id="root"><Label id="lbl" text="{name}" /></VStack></Gxml>"#),
                )
                .unwrap();
                path
            })
            .collect();

        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                for p in &files {
                    wb.load_file_path(p.clone(), window, cx);
                }
                assert_eq!(wb.recent_files_limit, prefs::DEFAULT_RECENT_FILES_LIMIT);
                assert_eq!(
                    wb.recent_files,
                    vec![
                        files[3].clone(),
                        files[2].clone(),
                        files[1].clone(),
                        files[0].clone(),
                    ]
                );
            });
            window.render_frame(cx);
        })
        .unwrap();

        // Open Preferences modal dialog and reduce the recent-files limit to 2 using stepper & setter.
        cx.update_window(handle, |_, window, cx| {
            window.click("tb-prefs", cx);
        })
        .unwrap();
        assert_eq!(cx.windows().len(), 1);
        let prefs_view = cx.read(|cx| crate::prefs_view(cx)).expect("prefs_view tracked");

        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            prefs_view.update(cx, |view, cx| {
                view.set_persist_on_change(false);
                assert_eq!(view.recent_files_limit(), prefs::DEFAULT_RECENT_FILES_LIMIT);
                view.set_recent_files_limit(3, window, cx);
            });
            window.click("prefs-recent-dec", cx);
            window.render_frame(cx);
        })
        .unwrap();

        cx.read(|cx| {
            assert_eq!(prefs_view.read(cx).recent_files_limit(), 2);
            let wb = workbench.read(cx);
            assert_eq!(wb.recent_files_limit, 2);
            assert_eq!(wb.recent_files, vec![files[3].clone(), files[2].clone()]);
        });

        cx.update_window(handle, |_, window, cx| {
            window.click("prefs-close", cx);
        })
        .unwrap();

        // Click the Open split-button caret ("popup" inside "tb-open-dropdown") and open the 2nd recent file (gamma.gxml at menu index 2).
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.within("tb-open-dropdown").click("popup", cx);
        })
        .unwrap();
        cx.run_until_parked();

        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(
                !window.find_all("popup-menu").is_empty(),
                "clicking Open dropdown caret should display Recent Files popup menu"
            );
            window
                .within("popup-menu")
                .click(gpui_kit::ElementId::Integer(2), cx);
        })
        .unwrap();
        cx.run_until_parked();

        cx.read(|cx| {
            let wb = workbench.read(cx);
            assert_eq!(wb.current_file.as_ref(), Some(&files[2]));
            assert_eq!(wb.recent_files, vec![files[2].clone(), files[3].clone()]);
        });

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[gpui_kit::test]
    fn export_png_button_and_artboard_bounds_work_across_viewports(
        cx: &mut gpui_kit::TestAppContext,
    ) {
        let _lang_guard = lock_i18n_test();
        cx.update(|cx| {
            i18n::set_language(i18n::Language::En);
            crate::init(cx);
        });
        let (handle, workbench) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                            None,
                            size(px(1440.), px(900.)),
                            cx,
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
                )
            })
            .expect("workbench window");
        cx.run_until_parked();

        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let save_as_nodes = window.find_all("tb-save-as");
            let export_nodes = window.find_all("tb-export-png");
            let samples_nodes = window.find_all("toolbar-samples");
            assert!(!save_as_nodes.is_empty());
            assert!(
                !export_nodes.is_empty(),
                "Export PNG button should render in the main toolbar"
            );
            assert!(!samples_nodes.is_empty());
            let save_as_bounds = save_as_nodes[0].bounds();
            let export_bounds = export_nodes[0].bounds();
            let samples_bounds = samples_nodes[0].bounds();
            assert!(
                save_as_bounds.right() <= export_bounds.left() + px(1.),
                "Save As ({save_as_bounds:?}) must not overlap Export PNG ({export_bounds:?})"
            );
            assert!(
                export_bounds.right() <= samples_bounds.left() + px(1.),
                "Export PNG ({export_bounds:?}) should sit before Samples ({samples_bounds:?})"
            );
        })
        .unwrap();

        let responsive_bounds = cx.read(|cx| workbench.read(cx).last_artboard_bounds.get());
        let rb = responsive_bounds.expect("responsive artboard bounds recorded via prepaint");
        assert!(rb.size.width > px(300.) && rb.size.height > px(300.));

        workbench.update(cx, |this, cx| {
            this.set_viewport(crate::ui::ViewportPreset::Desktop);
            cx.notify();
        });
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.load_sample(include_str!("../../../samples/login_form.gxml"), window, cx);
            });
            window.render_frame(cx);
        })
        .unwrap();

        cx.read(|cx| {
            let wb = workbench.read(cx);
            assert_eq!(
                crate::export::resolve_export_size(wb.viewport, wb.last_artboard_bounds.get()),
                size(px(1280.), px(800.))
            );
        });
    }

    #[gpui_kit::test]
    fn layout_regressions_and_xml_highlighting_work(cx: &mut gpui_kit::TestAppContext) {
        let _lang_guard = lock_i18n_test();
        cx.update(|cx| {
            i18n::set_language(i18n::Language::En);
            crate::init(cx);
        });
        let (handle, workbench) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                            None,
                            size(px(1440.), px(900.)),
                            cx,
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
                )
            })
            .expect("workbench window");
        cx.run_until_parked();

        // 1. Analytics Suite: Design vs Preview Select vertical alignment & size
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |this, cx| {
                this.load_sample(
                    include_str!("../../../samples/analytics_suite.gxml"),
                    window,
                    cx,
                );
            });
            window.render_frame(cx);
        })
        .unwrap();
        let mut vcx = gpui_kit::VisualTestContext::from_window(handle, cx);
        let design_bounds = vcx
            .debug_bounds("window_range")
            .expect("window_range should render in Design mode");

        workbench.update(cx, |this, cx| {
            this.center_mode = ui::CenterMode::Preview;
            cx.notify();
        });
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();
        let preview_bounds = vcx
            .debug_bounds("window_range")
            .expect("window_range should render in Preview mode");
        assert!(
            (preview_bounds.origin.y - design_bounds.origin.y).abs() <= px(2.0),
            "Select y mismatch: design={design_bounds:?}, preview={preview_bounds:?}"
        );
        assert!(
            (preview_bounds.size.height - design_bounds.size.height).abs() <= px(2.0),
            "Select height mismatch: design={design_bounds:?}, preview={preview_bounds:?}"
        );

        // 2. Settings Panel: Slider & Combobox preserve explicit widths in Preview mode
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |this, cx| {
                this.load_sample(
                    include_str!("../../../samples/settings_panel.gxml"),
                    window,
                    cx,
                );
            });
            window.render_frame(cx);
        })
        .unwrap();
        let slider_bounds = vcx
            .debug_bounds("scale_slider")
            .expect("scale_slider should render");
        let combo_bounds = vcx
            .debug_bounds("lang_combo")
            .expect("lang_combo should render");
        assert!(
            slider_bounds.size.width >= px(180.),
            "Slider should keep ~200px width, got {slider_bounds:?}"
        );
        assert!(
            combo_bounds.size.width <= px(240.),
            "Combobox should keep ~200px width, got {combo_bounds:?}"
        );

        // 3. CRM Directory: Design mode keeps Inspector visible inside the 1440px window
        let mut crm_root_uid = 0u64;
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |this, cx| {
                this.center_mode = ui::CenterMode::Design;
                this.load_sample(
                    include_str!("../../../samples/crm_directory.gxml"),
                    window,
                    cx,
                );
                crm_root_uid = this.runtime.document.root.uid;
            });
            window.render_frame(cx);
            let copy_id = format!("insp-copy-attrs-{crm_root_uid}");
            let btns = window.find_all(gpui_kit::ElementId::Name(copy_id.clone().into()));
            assert!(!btns.is_empty(), "Inspector button {copy_id} should render");
            let b = btns[0].bounds();
            assert!(
                b.right() <= px(1442.) && b.origin.x >= px(1000.),
                "CRM Design mode should keep Inspector visible on the right of 1440px window: {b:?}"
            );
        })
        .unwrap();

        // 4. XML Editor mode renders cleanly with XML syntax highlighting enabled
        workbench.update(cx, |this, cx| {
            this.center_mode = ui::CenterMode::XmlSource;
            cx.notify();
        });
        cx.update_window(handle, |_, window, cx| {
            workbench.update(cx, |wb, cx| {
                wb.load_sample(include_str!("../../../samples/login_form.gxml"), window, cx);
            });
            window.render_frame(cx);
        })
        .unwrap();

        // 5. IDE Workbench: Design vs Preview keeps BUILD OUTPUT at the same bottom position
        fn find_id_path(node: &GxmlNode, target: &str, path: &str) -> Option<(String, u64)> {
            if node.id() == Some(target) {
                return Some((path.to_owned(), node.uid));
            }
            for (idx, child) in node.children.iter().enumerate() {
                if let Some(found) = find_id_path(child, target, &format!("{path}.{idx}")) {
                    return Some(found);
                }
            }
            None
        }
        let (bp_path, bp_uid) = cx
            .update_window(handle, |_, window, cx| {
                workbench.update(cx, |this, cx| {
                    this.center_mode = ui::CenterMode::Design;
                    this.load_sample(
                        include_str!("../../../samples/ide_workbench.gxml"),
                        window,
                        cx,
                    );
                });
                window.render_frame(cx);
                find_id_path(&workbench.read(cx).runtime.document.root, "build_progress", "0")
                    .expect("build_progress in ide_workbench")
            })
            .unwrap();
        let bp_elem = gpui_kit::ElementId::Name(format!("gxml-{bp_path}-{bp_uid}").into());
        let ide_design_bounds = cx
            .update_window(handle, |_, window, _| window.find(bp_elem.clone()).bounds())
            .unwrap();

        workbench.update(cx, |this, cx| {
            this.center_mode = ui::CenterMode::Preview;
            cx.notify();
        });
        let ide_preview_bounds = cx
            .update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.find(bp_elem).bounds()
            })
            .unwrap();
        assert!(
            (ide_preview_bounds.origin.y - ide_design_bounds.origin.y).abs() <= px(2.0),
            "IDE BUILD OUTPUT y mismatch: design={ide_design_bounds:?}, preview={ide_preview_bounds:?}"
        );
    }

    #[gpui_kit::test]
    fn theme_toggle_button_switches_light_and_dark_modes(cx: &mut TestAppContext) {
        use gpui_kit::component::ActiveTheme as _;
        cx.update(crate::init);
        let (handle, _workbench) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1400.), px(880.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ui::Workbench::new(window, cx)),
            )
            .expect("open workbench window")
        });

        let was_dark = cx.read(|cx| cx.theme().is_dark());
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click("theme-toggle", cx);
            window.render_frame(cx);
        })
        .unwrap();
        let is_dark_after = cx.read(|cx| cx.theme().is_dark());
        assert_ne!(was_dark, is_dark_after, "theme-toggle should switch theme mode");

        cx.update_window(handle, |_, window, cx| {
            window.click("theme-toggle", cx);
            window.render_frame(cx);
        })
        .unwrap();
        let is_dark_restored = cx.read(|cx| cx.theme().is_dark());
        assert_eq!(was_dark, is_dark_restored, "second click should restore theme mode");
    }
}
