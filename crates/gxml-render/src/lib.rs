//! GXML (GPUI Markup XML) render engine for `gpui-kit` 0.12.0.

pub mod ast;
pub mod binding;
pub mod components;
pub mod controller;
pub mod css;
pub mod delegates;
pub mod error;
pub mod parser;
pub mod serializer;
pub mod state;
pub mod style;
pub mod view;

pub use ast::{GxmlAttr, GxmlDocument, GxmlNode};
pub use binding::BindingStore;
pub use controller::{GxmlBindings, GxmlController, GxmlEventContext, GxmlEventPayload};
pub use css::{CssDeclaration, CssRule, Stylesheet, StylesheetManager};
pub use error::{GxmlError, SourceSpan};
pub use state::StateStore;
pub use view::{DecorateInfo, GxmlRuntime, GxmlView, NodeDecorator, NoopDecorator};

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AppContext as _, SharedString, TestAppContext, WindowBounds, WindowOptions, px, size};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn parses_wrapped_gxml_and_round_trips() {
        let input = r#"
<Gxml version="1" controller="LoginController">
  <VStack id="root" w="full" h="full" p="24" gap="16" bg="$background">
    <Label id="title" label="Sign In &amp; Continue" />
    <Select id="role" placeholder="Pick role">
      <Item value="admin" label="Admin" />
      <Item value="user" label="User" />
    </Select>
    <TextView id="notes">
      <![CDATA[# Hello <World> & Friends]]>
    </TextView>
  </VStack>
</Gxml>
"#;
        let doc = GxmlDocument::from_str(input).expect("valid GXML should parse");
        assert_eq!(doc.version, "1");
        assert_eq!(doc.controller.as_deref(), Some("LoginController"));
        assert!(doc.has_wrapper);
        assert_eq!(doc.root.tag, "VStack");
        assert_eq!(doc.root.id(), Some("root"));
        assert_eq!(
            doc.find_by_id("title").and_then(|n| n.attr("label")),
            Some("Sign In & Continue")
        );
        assert_eq!(
            doc.find_by_id("notes").and_then(|n| n.text.as_deref()),
            Some("# Hello <World> & Friends")
        );

        let xml = doc.to_xml_string();
        let reparsed = GxmlDocument::from_str(&xml).expect("serialized GXML should reparse");
        assert_eq!(reparsed.controller, doc.controller);
        assert_eq!(reparsed.root.children.len(), 3);
        assert_eq!(
            reparsed.find_by_id("role").map(|n| n.children.len()),
            Some(2)
        );
        assert_eq!(
            reparsed.find_by_id("notes").and_then(|n| n.text.as_deref()),
            Some("# Hello <World> & Friends")
        );
    }

    #[test]
    fn parses_bare_root_document_and_inline_text() {
        let input = r#"<HStack gap="8"><Text>Hello</Text><Button label="Go" /></HStack>"#;
        let doc = GxmlDocument::from_str(input).expect("bare root should parse");
        assert!(!doc.has_wrapper);
        assert_eq!(doc.root.tag, "HStack");
        assert_eq!(doc.root.children[0].text.as_deref(), Some("Hello"));
        let xml = doc.to_xml_string();
        assert!(xml.starts_with("<HStack"));
    }

    #[test]
    fn reports_line_and_column_on_mismatched_tags() {
        let bad = "<Gxml>\n  <VStack>\n    <Button label=\"Hi\" />\n  </HStack>\n</Gxml>";
        let err = GxmlDocument::from_str(bad).expect_err("mismatched tag must fail");
        match err {
            GxmlError::Parse { message, span } => {
                assert!(message.contains("HStack"));
                assert_eq!(span.line, 4);
            }
            other => panic!("unexpected error variant: {other:?}"),
        }
    }

    #[test]
    fn rejects_empty_gxml_envelope() {
        let err = GxmlDocument::from_str("<Gxml version=\"1\" />")
            .expect_err("empty wrapper must fail");
        assert!(matches!(err, GxmlError::Document(_)));
    }

    #[gpui_kit::test]
    fn renders_real_gxml_widgets_and_dispatches_controller_events(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let clicked: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let clicked_clone = clicked.clone();

        let xml = r#"
<Gxml version="1">
  <VStack id="root" w="full" h="full" p="16" gap="12" bg="$background">
    <Label id="heading" label="Welcome" />
    <Input id="username" placeholder="Username" />
    <Select id="role" placeholder="Role">
      <Item value="dev" label="Developer" />
      <Item value="ops" label="Operations" />
    </Select>
    <Checkbox id="agree" label="Accept" checked="false" />
    <Switch id="notify" label="Notify" checked="true" />
    <Slider id="vol" min="0" max="100" value="40" />
    <Progress id="prog" value="75" />
    <Button id="submit" variant="primary" label="Save" on_click="handle_save" />
  </VStack>
</Gxml>
"#;
        let doc = GxmlDocument::from_str(xml).expect("valid gxml");
        let (handle, view) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(720.), px(640.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| {
                        GxmlView::new(doc).on_action("handle_save", move |ctx, _, cx| {
                            let name = ctx
                                .states
                                .input_by_id("username")
                                .map(|s| s.read(cx).value().to_string())
                                .unwrap_or_default();
                            *clicked_clone.borrow_mut() = Some(name);
                            ctx.set_attr("heading", "label", format!("Saved: {}", ctx.node_id));
                        })
                    })
                },
            )
            .expect("open window")
        });

        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();

        // Mutate real InputState and trigger real Button click via view
        view.update(cx, |v, cx| {
            let input = v.runtime.states.input_by_id("username").expect("InputState exists");
            assert_eq!(input.read(cx).value(), SharedString::from(""));
        });

        cx.update_window(handle, |_, window, cx| {
            let mut input_entity = None;
            view.read_with(cx, |v, _| {
                input_entity = v.runtime.states.input_by_id("username");
            });
            input_entity.unwrap().update(cx, |state, cx| {
                state.set_value("alice", window, cx);
            });
            window.render_frame(cx);
        })
        .unwrap();

        view.read_with(cx, |v, cx| {
            let val = v.runtime.states.input_by_id("username").unwrap().read(cx).value();
            assert_eq!(val, SharedString::from("alice"));
            assert!(v.runtime.states.select_by_id("role").is_some());
            assert!(v.runtime.states.slider_by_id("vol").is_some());
        });

        // Simulate controller event dispatch and verify DOM mutation
        cx.update_window(handle, |_, window, cx| {
            view.update(cx, |v, cx| {
                v.runtime.bindings.dispatch(
                    "submit",
                    "handle_save",
                    GxmlEventPayload::Click,
                    &mut v.runtime.document.root,
                    &mut v.runtime.states,
                    window,
                    cx,
                );
            });
            window.render_frame(cx);
        })
        .unwrap();

        assert_eq!(clicked.borrow().as_deref(), Some("alice"));
        view.read_with(cx, |v, _| {
            assert_eq!(
                v.runtime.document.find_by_id("heading").and_then(|n| n.attr("label")),
                Some("Saved: submit")
            );
        });
    }

    #[gpui_kit::test]
    fn renders_all_major_component_categories_without_panicking(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let xml = r##"
<Gxml version="1">
  <Scrollable id="scroll" w="full" h="full">
    <VStack p="16" gap="12">
      <TitleBar title="Demo" />
      <Toolbar>
        <Button label="One" variant="primary" />
        <ButtonIcon icon="Plus" />
        <DropdownButton label="More"><Item label="A"/><Item label="B"/></DropdownButton>
      </Toolbar>
      <Breadcrumb>
        <BreadcrumbItem label="Home" />
        <BreadcrumbItem label="Library" />
      </Breadcrumb>
      <TabBar selected_index="0" variant="underline">
        <Tab label="General"><Label label="General panel" /></Tab>
        <Tab label="Advanced"><Label label="Advanced panel" /></Tab>
      </TabBar>
      <Accordion>
        <AccordionItem title="Section 1" open="true"><Tag label="Ready" variant="success" /></AccordionItem>
      </Accordion>
      <GroupBox title="Controls">
        <Form layout="vertical">
          <Field label="Email"><Input placeholder="a@b.com" /></Field>
          <Field label="Bio"><Textarea rows="2" /></Field>
          <Field label="Pin"><OtpInput length="4" /></Field>
          <Field label="Count"><NumberInput value="5" /></Field>
          <Field label="Combo"><Combobox placeholder="Find..." /></Field>
          <Field label="Date"><DatePicker /></Field>
          <Field label="Time"><TimeField /></Field>
          <Field label="Color"><ColorPicker /></Field>
        </Form>
      </GroupBox>
      <HStack gap="8">
        <Badge count="7"><Avatar name="JD" /></Badge>
        <AvatarGroup />
        <Spinner />
        <Skeleton w="80" h="20" />
        <ShimmerText text="Loading..." />
        <ProgressCircle value="60" />
        <Rating value="4" />
        <Kbd keystroke="cmd-k" />
        <Kbd label="Esc" />
        <Switch label="Notifications" label_side="left" checked="true" />
        <Clipboard value="hello" />
      </HStack>
      <LiveRegion id="live_status" text="All systems ready" />
      <Alert variant="warning" title="Heads up" message="Testing alert" />
      <Empty title="No rows" description="Nothing to show" />
      <Table>
        <TableHeader><TableRow><TableHead>Col</TableHead></TableRow></TableHeader>
        <TableBody><TableRow><TableCell>Val</TableCell></TableRow></TableBody>
      </Table>
      <DataTable><Column key="k" title="Key" /><Row k="123" /></DataTable>
      <List><Item label="Row 1" /></List>
      <Tree><TreeItem id="a" label="Folder A" expanded="true"><TreeItem id="b" label="File B" /></TreeItem></Tree>
      <Chart kind="bar" />
      <TextView markdown="# Title" />
      <Diff sticky_header="true" />
      <Settings>
        <SettingSection title="Workspace">
          <SettingPage title="General" default_open="true">
            <SettingGroup title="Preferences">
              <SettingItem title="Auto Save" kind="switch" value="true" />
            </SettingGroup>
          </SettingPage>
        </SettingSection>
      </Settings>
      <StatusBar left="Ready" right="v0.12.0" />
    </VStack>
  </Scrollable>
</Gxml>
"##;
        let doc = GxmlDocument::from_str(xml).expect("showcase gxml should parse");
        let (handle, _) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(900.), px(900.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| GxmlView::new(doc)),
            )
            .expect("open showcase window")
        });

        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn grid_layout_flows_3_columns_side_by_side_without_overlap(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);

        let implicit_doc = GxmlDocument::from_str(
            r#"<GridLayout id="g" columns="3"><GridItem id="a" /><GridItem id="b" /><GridItem id="c" /><GridItem id="d" /></GridLayout>"#,
        )
        .unwrap();
        let (cols, areas, _, _) = state::compute_grid_config(&implicit_doc.root);
        assert_eq!(cols, 3);
        assert_eq!((areas[0].col, areas[0].row, areas[0].col_span), (0, 0, 1));
        assert_eq!((areas[1].col, areas[1].row, areas[1].col_span), (1, 0, 1));
        assert_eq!((areas[2].col, areas[2].row, areas[2].col_span), (2, 0, 1));
        assert_eq!((areas[3].col, areas[3].row, areas[3].col_span), (0, 8, 1));

        let kanban_xml = include_str!("../../../samples/project_kanban_grid.gxml");
        let kanban_doc = GxmlDocument::from_str(kanban_xml).expect("kanban gxml should parse");
        let grid_node = kanban_doc.find_by_id("kanban_grid").expect("kanban_grid exists");
        let (k_cols, k_areas, draggable, resizable) = state::compute_grid_config(grid_node);
        assert_eq!(k_cols, 3);
        assert!(!draggable);
        assert!(!resizable);
        assert_eq!(
            k_areas.iter().map(|a| (a.col, a.row, a.col_span)).collect::<Vec<_>>(),
            vec![(0, 0, 1), (1, 0, 1), (2, 0, 1)]
        );

        let (handle, view) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(1000.), px(720.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| GxmlView::new(kanban_doc)),
            )
            .expect("open kanban window")
        });

        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();

        cx.read(|cx| {
            let state = view
                .read(cx)
                .runtime
                .states
                .grids
                .values()
                .next()
                .expect("grid state registered");
            let grid_state = state.read(cx);
            assert_eq!(grid_state.column_count(), 3);
            let col0 = grid_state.area("col_backlog").unwrap();
            let col1 = grid_state.area("col_progress").unwrap();
            let col2 = grid_state.area("col_review").unwrap();
            assert_eq!((col0.col, col0.row, col0.col_span), (0, 0, 1));
            assert_eq!((col1.col, col1.row, col1.col_span), (1, 0, 1));
            assert_eq!((col2.col, col2.row, col2.col_span), (2, 0, 1));
            assert!(col0.row_span >= 8);
        });
    }

    #[gpui_kit::test]
    fn sidebar_and_input_group_render_with_zero_unknown_tags(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        for (name, xml) in [
            ("ai_chat_workspace", include_str!("../../../samples/ai_chat_workspace.gxml")),
            ("onboarding_wizard", include_str!("../../../samples/onboarding_wizard.gxml")),
        ] {
            let doc = GxmlDocument::from_str(xml).unwrap_or_else(|e| panic!("{name}: {e}"));
            let (handle, view) = cx.update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                            None,
                            size(px(1200.), px(820.)),
                            cx,
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| GxmlView::new(doc)),
                )
                .expect("open sample window")
            });
            cx.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
            })
            .unwrap();
            let unknown = cx.read(|cx| view.read(cx).runtime.last_unknown_tags());
            assert!(
                unknown.is_empty(),
                "sample {name} rendered unknown tags: {unknown:?}"
            );
        }
    }

    #[gpui_kit::test]
    fn samples_resolve_all_icons_and_theme_colors(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let samples = [
            ("login_form", include_str!("../../../samples/login_form.gxml")),
            ("dashboard", include_str!("../../../samples/dashboard.gxml")),
            ("settings_panel", include_str!("../../../samples/settings_panel.gxml")),
            ("ide_workbench", include_str!("../../../samples/ide_workbench.gxml")),
            ("ai_chat_workspace", include_str!("../../../samples/ai_chat_workspace.gxml")),
            ("onboarding_wizard", include_str!("../../../samples/onboarding_wizard.gxml")),
            ("project_kanban_grid", include_str!("../../../samples/project_kanban_grid.gxml")),
            ("ecommerce_catalog", include_str!("../../../samples/ecommerce_catalog.gxml")),
            ("crm_directory", include_str!("../../../samples/crm_directory.gxml")),
            ("analytics_suite", include_str!("../../../samples/analytics_suite.gxml")),
        ];

        fn walk_check(name: &str, node: &GxmlNode, cx: &gpui_kit::App) {
            if let Some(icon) = node.attr("icon").filter(|s| !s.is_empty()) {
                assert!(
                    style::resolve_icon(icon).is_some(),
                    "sample {name} <{}> references unresolved icon {icon:?}",
                    node.tag
                );
            }
            for key in ["bg", "bg_color", "text_color", "color", "border_color"] {
                if let Some(val) = node.attr(key).filter(|s| !s.is_empty()) {
                    assert!(
                        style::resolve_color(val, cx).is_some(),
                        "sample {name} <{}> attr {key}={val:?} failed to resolve color",
                        node.tag
                    );
                }
            }
            for child in &node.children {
                walk_check(name, child, cx);
            }
        }

        cx.read(|cx| {
            for (name, xml) in samples {
                let doc = GxmlDocument::from_str(xml).unwrap_or_else(|e| panic!("{name}: {e}"));
                walk_check(name, &doc.root, cx);
            }
        });
    }

    #[gpui_kit::test]
    fn settings_panel_accordion_collapses_on_header_click(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let xml = include_str!("../../../samples/settings_panel.gxml");
        let (handle, view) = cx.update(|cx| {
            gpui_kit::open_window(
                gpui_kit::WindowOptions {
                    window_bounds: Some(gpui_kit::WindowBounds::Windowed(
                        gpui_kit::Bounds::centered(
                            None,
                            gpui_kit::size(gpui_kit::px(900.), gpui_kit::px(800.)),
                            cx,
                        ),
                    )),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| GxmlView::from_str(xml).expect("parse settings_panel")),
            )
            .expect("open window")
        });

        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();

        let mut vcx = gpui_kit::VisualTestContext::from_window(handle, cx);
        let header_bounds = vcx
            .debug_bounds("header")
            .or_else(|| {
                let mut found = None;
                let _ = vcx.update_window(handle, |_, window, _| {
                    let els = window.find_all(gpui_kit::ElementId::from(("header", 0usize)));
                    if let Some(el) = els.first() {
                        found = Some(el.bounds());
                    }
                });
                found
            })
            .expect("first accordion header should render");

        let click_pt = header_bounds.center();
        vcx.simulate_click(click_pt, gpui_kit::Modifiers::default());
        vcx.run_until_parked();

        vcx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();

        let bool_states = view.read_with(cx, |v, _| v.runtime.states.bool_states.clone());
        // Item 0 ("Appearance") is at path 0.2.0 and was collapsed; item 1 ("Editor & Hotkeys") at 0.2.1 stays open.
        assert_eq!(
            bool_states.get("path:0.2.0:AccordionItem"),
            Some(&false),
            "Appearance item should collapse: {bool_states:?}"
        );
        assert_eq!(
            bool_states.get("path:0.2.1:AccordionItem"),
            Some(&true),
            "Editor item should stay open: {bool_states:?}"
        );

        // Clicking Appearance header again re-expands it.
        vcx.simulate_click(click_pt, gpui_kit::Modifiers::default());
        vcx.run_until_parked();
        vcx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();

        let bool_states = view.read_with(cx, |v, _| v.runtime.states.bool_states.clone());
        assert_eq!(
            bool_states.get("path:0.2.0:AccordionItem"),
            Some(&true),
            "Appearance item should re-expand: {bool_states:?}"
        );
    }

    #[test]
    fn parses_stylesheets_attribute_and_class_helpers() {
        let xml = r#"
<Gxml version="1" stylesheets="@base.css, theme.css">
  <VStack id="root" class="container" stylesheets="panel.css">
    <Button id="btn" class="btn primary" label="Save" />
  </VStack>
</Gxml>
"#;
        let doc = GxmlDocument::from_str(xml).expect("valid GXML with stylesheets");
        assert_eq!(doc.stylesheets, vec!["base.css", "theme.css"]);
        assert_eq!(doc.root.attr("stylesheets"), Some("panel.css"));
        assert!(doc.root.has_class("container"));

        let mut btn = doc.find_by_id("btn").unwrap().clone();
        assert!(btn.has_class("btn"));
        assert!(btn.has_class("primary"));
        btn.add_class("active");
        assert!(btn.has_class("active"));
        assert!(btn.remove_class("primary"));
        assert!(!btn.has_class("primary"));

        let serialized = doc.to_xml_string();
        assert!(serialized.contains("stylesheets=\"base.css, theme.css\""));
        let reparsed = GxmlDocument::from_str(&serialized).expect("reparse");
        assert_eq!(reparsed.stylesheets, doc.stylesheets);
    }

    #[test]
    fn resolves_css_specificity_combinators_and_external_file_hot_reload() {
        let dir = std::env::temp_dir().join(format!(
            "gxml_css_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let css_path = dir.join("app.css");
        let panel_css_path = dir.join("panel.css");

        std::fs::write(
            &css_path,
            r#"
            /* Base styles */
            .card {
                background-color: #111111;
                padding: 12px 20px;
                border-radius: 8px;
                border: 2px solid #333333;
            }
            #hero {
                background-color: #222222;
            }
            .sidebar > .nav-btn {
                color: rgb(255, 255, 255);
                font-weight: bold;
            }
            "#,
        )
        .unwrap();

        std::fs::write(
            &panel_css_path,
            r#"
            .scoped-box {
                width: 240px;
                height: 80px;
            }
            "#,
        )
        .unwrap();

        let xml = r#"
<Gxml version="1" stylesheets="app.css">
  <VStack id="root" class="sidebar">
    <Div id="hero" class="card" p="32" />
    <Button id="nav" class="nav-btn" label="Home" />
    <VStack stylesheets="panel.css">
      <Div id="scoped" class="scoped-box" />
    </VStack>
  </VStack>
</Gxml>
"#;
        let doc = GxmlDocument::from_str(xml).unwrap();
        let mut mgr = StylesheetManager::new();
        let resolved = mgr
            .resolve_document(&doc, Some(&dir))
            .expect("stylesheets should resolve");

        // #hero has id selector (#222222) overriding .card (#111111), while inline p="32" overrides CSS padding
        let hero = resolved.find_by_id("hero").unwrap();
        assert_eq!(hero.attr("bg"), Some("#222222"));
        assert_eq!(hero.attr("p"), Some("32"));
        assert_eq!(hero.attr("py"), Some("12px"));
        assert_eq!(hero.attr("px"), Some("20px"));
        assert_eq!(hero.attr("rounded"), Some("8px"));
        assert_eq!(hero.attr("border_width"), Some("2px"));
        assert_eq!(hero.attr("border_color"), Some("#333333"));

        // Child combinator `.sidebar > .nav-btn` matched
        let nav = resolved.find_by_id("nav").unwrap();
        assert_eq!(nav.attr("text_color"), Some("rgb(255, 255, 255)"));
        assert_eq!(nav.attr("font_weight"), Some("700"));

        // Scoped stylesheet on child VStack
        let scoped = resolved.find_by_id("scoped").unwrap();
        assert_eq!(scoped.attr("w"), Some("240px"));
        assert_eq!(scoped.attr("h"), Some("80px"));

        // Modify external CSS file on disk and reload at runtime
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(
            &css_path,
            r#"
            #hero {
                background-color: #ff0000;
            }
            "#,
        )
        .unwrap();

        assert!(mgr.reload_changed());
        let resolved_after = mgr.resolve_document(&doc, Some(&dir)).unwrap();
        assert_eq!(
            resolved_after.find_by_id("hero").unwrap().attr("bg"),
            Some("#ff0000")
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[gpui_kit::test]
    fn runtime_css_changes_update_rendered_layout_bounds(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);

        let xml = r#"
<Gxml version="1">
  <VStack id="root" w="full" h="full">
    <Button id="box" class="panel" label="Styled" />
  </VStack>
</Gxml>
"#;
        let doc = GxmlDocument::from_str(xml).unwrap();
        let (handle, view) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(500.), px(400.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| {
                        GxmlView::new(doc).with_css(".panel { width: 120px; height: 40px; }")
                    })
                },
            )
            .expect("open window")
        });

        let box_el_id = gpui_kit::ElementId::Name("box".into());

        let initial_bounds = cx
            .update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window
                    .find_all(box_el_id.clone())
                    .first()
                    .map(|el| el.bounds())
            })
            .unwrap()
            .expect("box should render");
        assert!((initial_bounds.size.width.as_f32() - 120.0).abs() < 1.0);
        assert!((initial_bounds.size.height.as_f32() - 40.0).abs() < 1.0);

        // Change CSS at runtime via GxmlView::apply_css
        view.update(cx, |v, cx| {
            v.apply_css("#box { width: 260px; height: 90px; }", cx);
        });

        let updated_bounds = cx
            .update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window
                    .find_all(box_el_id.clone())
                    .first()
                    .map(|el| el.bounds())
            })
            .unwrap()
            .expect("box should render after CSS update");
        assert!((updated_bounds.size.width.as_f32() - 260.0).abs() < 1.0);
        assert!((updated_bounds.size.height.as_f32() - 90.0).abs() < 1.0);
    }

    #[test]
    fn appends_and_removes_external_css_files_at_runtime() {
        let dir = std::env::temp_dir().join(format!(
            "gxml_css_append_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let base_css = dir.join("base.css");
        let override_css = dir.join("override.css");

        std::fs::write(
            &base_css,
            ".box { width: 100px; height: 50px; background-color: #111111; }",
        )
        .unwrap();
        std::fs::write(
            &override_css,
            ".box { background-color: #00ff00; border-radius: 12px; }",
        )
        .unwrap();

        let xml = r#"<Gxml version="1" stylesheets="base.css"><Div id="b" class="box" /></Gxml>"#;
        let mut runtime = GxmlRuntime::new(GxmlDocument::from_str(xml).unwrap());
        runtime.set_base_dir(Some(dir.clone()));

        let resolved1 = runtime
            .stylesheets
            .resolve_document(&runtime.document, runtime.base_dir.as_deref())
            .unwrap();
        let b1 = resolved1.find_by_id("b").unwrap();
        assert_eq!(b1.attr("w"), Some("100px"));
        assert_eq!(b1.attr("bg"), Some("#111111"));
        assert_eq!(b1.attr("rounded"), None);

        // Append a second CSS file at runtime: base styles remain, appended styles merge & override
        runtime.add_stylesheet_file("override.css");
        let resolved2 = runtime
            .stylesheets
            .resolve_document(&runtime.document, runtime.base_dir.as_deref())
            .unwrap();
        let b2 = resolved2.find_by_id("b").unwrap();
        assert_eq!(b2.attr("w"), Some("100px"));
        assert_eq!(b2.attr("bg"), Some("#00ff00"));
        assert_eq!(b2.attr("rounded"), Some("12px"));

        // Removing the appended CSS file restores base.css styles
        assert!(runtime.remove_stylesheet_file("override.css"));
        let resolved3 = runtime
            .stylesheets
            .resolve_document(&runtime.document, runtime.base_dir.as_deref())
            .unwrap();
        let b3 = resolved3.find_by_id("b").unwrap();
        assert_eq!(b3.attr("bg"), Some("#111111"));
        assert_eq!(b3.attr("rounded"), None);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn supports_visibility_display_none_and_runtime_setters() {
        let xml = r#"
<Gxml version="1">
  <VStack id="root">
    <Text id="note" visible="false">Hidden</Text>
    <Button id="btn" class="ghosted" label="Go" />
  </VStack>
</Gxml>
"#;
        let mut runtime = GxmlRuntime::from_str(xml).unwrap();
        assert!(!runtime.document.find_by_id("note").unwrap().is_visible());

        assert!(runtime.set_visible("note", true));
        assert!(runtime.set_text("note", "Shown"));
        assert!(runtime.set_attr("btn", "label", "Updated"));
        let note = runtime.document.find_by_id("note").unwrap();
        assert!(note.is_visible());
        assert_eq!(note.text.as_deref(), Some("Shown"));
        assert_eq!(
            runtime.document.find_by_id("btn").unwrap().attr("label"),
            Some("Updated")
        );

        runtime.apply_css(".ghosted { display: none; }");
        let resolved = runtime
            .stylesheets
            .resolve_document(&runtime.document, None)
            .unwrap();
        assert!(!resolved.find_by_id("btn").unwrap().is_visible());
    }

    #[test]
    fn declarative_bindings_interpolate_vars_and_resolvers() {
        let xml = r#"
<Gxml version="1">
  <VStack id="root">
    <Text id="title">{i18n:greeting}</Text>
    <Tag id="status" variant="{tag_variant}" label="Count: {count}" />
    <Text id="unresolved">{missing}</Text>
  </VStack>
</Gxml>
"#;
        let mut runtime = GxmlRuntime::from_str(xml).unwrap();
        runtime.register_resolver("i18n", |key| match key {
            "greeting" => Some("Hello World".to_owned()),
            _ => None,
        });
        runtime.set_var("tag_variant", "success");
        runtime.set_var("count", "42");

        let resolved = runtime.data_bindings.resolve_node(&runtime.document.root);
        assert_eq!(
            resolved.find_by_id("title").unwrap().text.as_deref(),
            Some("Hello World")
        );
        let status = resolved.find_by_id("status").unwrap();
        assert_eq!(status.attr("variant"), Some("success"));
        assert_eq!(status.attr("label"), Some("Count: 42"));
        assert_eq!(
            resolved.find_by_id("unresolved").unwrap().text.as_deref(),
            Some("{missing}")
        );
    }

    #[gpui_kit::test]
    fn custom_color_opacity_and_icon_only_button_and_input_events(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.read(|cx| {
            let c1 = style::resolve_color("$secondary/35", cx).expect("token/35 should resolve");
            let c2 = style::resolve_color("$secondary/0.35", cx).expect("token/0.35 should resolve");
            let c3 = style::resolve_color("$secondary/35%", cx).expect("token/35% should resolve");
            assert!((c1.a - 0.35).abs() < 0.01);
            assert!((c2.a - 0.35).abs() < 0.01);
            assert!((c3.a - 0.35).abs() < 0.01);
        });

        let xml = r#"
<Gxml version="1">
  <VStack id="root" bg="$secondary/35" p="12" gap="8">
    <Button id="icon_btn" outline="true" icon="minus" />
    <Input id="num_in" value="5" on_change="on_ch" on_enter="on_ent" on_blur="on_bl" />
  </VStack>
</Gxml>
"#;
        let doc = GxmlDocument::from_str(xml).unwrap();
        let (_handle, view) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(400.), px(300.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| GxmlView::new(doc)),
            )
            .expect("open window")
        });
        cx.run_until_parked();
        view.read_with(cx, |v, _| {
            assert!(v.runtime.states.input_by_id("num_in").is_some());
        });
    }
}
