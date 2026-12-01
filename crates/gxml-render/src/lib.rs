//! GXML (GPUI Markup XML) render engine for `gpui-kit` 0.11.0.

pub mod ast;
pub mod components;
pub mod controller;
pub mod delegates;
pub mod error;
pub mod parser;
pub mod serializer;
pub mod state;
pub mod style;
pub mod view;

pub use ast::{GxmlAttr, GxmlDocument, GxmlNode};
pub use controller::{GxmlBindings, GxmlController, GxmlEventContext, GxmlEventPayload};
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
        <Clipboard value="hello" />
      </HStack>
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
      <Diff />
      <StatusBar left="Ready" right="v0.11.0" />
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
}
