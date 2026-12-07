use crate::catalog::{PropertyDef, component_icon, component_spec};
use crate::decorator::{DeleteNodeAction, DuplicateNodeAction, WrapNodeAction};
use crate::i18n::tr;
use crate::ui::InspectorTab;
use crate::ui::workbench::{SetDimensionOptionAction, Workbench};
use gxml_render::GxmlNode;
use gpui_kit::assets::IconName as AssetIconName;
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex,
    v_flex,
    button::{Button, ButtonVariants as _},
    color_picker::ColorPicker,
    slider::Slider,
    combobox::Combobox,
    input::Input,
    link::Link,
    scroll::ScrollableElement as _,
    switch::Switch,
    tab::{Tab, TabBar},
};
use gpui_kit::{
    Anchor, AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    Styled as _, Window, div, px,
};

pub fn render_inspector(
    wb: &mut Workbench,
    node: Option<&GxmlNode>,
    is_root: bool,
    tab: InspectorTab,
    window: &mut Window,
    cx: &mut Context<Workbench>,
) -> AnyElement {
    let panel_bar = h_flex()
        .w_full()
        .px_2p5()
        .py_1p5()
        .justify_between()
        .items_center()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(cx.theme().muted_foreground)
                .child("PROPERTIES"),
        )
        .child(
            Button::new("btn-collapse-inspector")
                .ghost()
                .xsmall()
                .icon(IconName::ChevronRight)
                .tooltip("Collapse Property Panel")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_inspector_collapsed(cx);
                })),
        );

    let Some(node) = node.cloned() else {
        return v_flex()
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .debug_selector(|| "inspector-panel".to_owned())
            .child(panel_bar)
            .child(
                v_flex()
                    .flex_1()
                    .p_4()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(tr("insp.empty")),
                    ),
            )
            .into_any_element();
    };

    let uid = node.uid;
    let spec = component_spec(&node.tag);
    let id_input = wb.ensure_attr_input(
        uid,
        "id",
        node.id().unwrap_or(""),
        "Optional id...",
        window,
        cx,
    );
    let class_input = wb.ensure_attr_input(
        uid,
        "class",
        node.attr("class").unwrap_or(""),
        "CSS classes (e.g. btn primary)...",
        window,
        cx,
    );

    let copy_paste_row = {
        let copied_opt = wb.copied_attrs().cloned();
        let has_copied = copied_opt.is_some();
        let paste_label = if let Some(ref c) = copied_opt {
            format!("{} (<{}>)", tr("insp.paste_attrs"), c.source_tag)
        } else {
            tr("insp.paste_attrs").to_owned()
        };
        let paste_tip = if let Some(ref c) = copied_opt {
            format!("Apply {} attr(s) from <{}> if matched", c.attrs.len(), c.source_tag)
        } else {
            tr("insp.paste_attrs.empty_tip").to_owned()
        };
        h_flex()
            .w_full()
            .gap_1()
            .items_center()
            .child(
                Button::new(format!("insp-copy-attrs-{uid}"))
                    .outline()
                    .xsmall()
                    .icon(IconName::Copy)
                    .label(tr("insp.copy_attrs"))
                    .tooltip(tr("insp.copy_attrs.tip"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.copy_node_attrs(uid, cx);
                    })),
            )
            .child(
                Button::new(format!("insp-paste-attrs-{uid}"))
                    .outline()
                    .xsmall()
                    .icon(AssetIconName::Replace)
                    .label(paste_label)
                    .disabled(!has_copied)
                    .tooltip(paste_tip)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.paste_matched_attrs(uid, window, cx);
                    })),
            )
    };

    let header = v_flex()
        .w_full()
        .gap_2()
        .p_2p5()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    h_flex()
                        .gap_1p5()
                        .items_center()
                        .child(
                            Icon::new(component_icon(&node.tag))
                                .xsmall()
                                .text_color(cx.theme().muted_foreground),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .child(format!("<{}>", node.tag)),
                        ),
                )
                .child(if is_root {
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("Root")
                        .into_any_element()
                } else {
                    h_flex()
                        .gap_1()
                        .child(
                            Button::new(format!("insp-dup-{uid}"))
                                .ghost()
                                .xsmall()
                                .icon(IconName::Copy)
                                .tooltip("Duplicate")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.dispatch_duplicate(&DuplicateNodeAction { uid }, window, cx);
                                })),
                        )
                        .child(
                            Button::new(format!("insp-wrap-{uid}"))
                                .ghost()
                                .xsmall()
                                .label("Wrap")
                                .tooltip("Wrap in VStack")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.dispatch_wrap(
                                        &WrapNodeAction {
                                            uid,
                                            wrapper: "VStack".to_owned(),
                                        },
                                        window,
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            Button::new(format!("insp-del-{uid}"))
                                .ghost()
                                .xsmall()
                                .icon(IconName::Delete)
                                .tooltip("Delete")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.dispatch_delete(&DeleteNodeAction { uid }, window, cx);
                                })),
                        )
                        .into_any_element()
                }),
        )
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(56.))
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("id"),
                )
                .child(div().flex_1().child(Input::new(&id_input).xsmall())),
        )
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(56.))
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("class"),
                )
                .child(div().flex_1().child(Input::new(&class_input).xsmall())),
        )
        .child(copy_paste_row);

    let tabs = TabBar::new("inspector-tabs")
        .segmented()
        .xsmall()
        .selected_index(tab.index())
        .child(Tab::new().label(tr("insp.tab.props")))
        .child(Tab::new().label(tr("insp.tab.layout")))
        .child(Tab::new().label(tr("insp.tab.style")))
        .child(Tab::new().label(tr("insp.tab.docs")))
        .on_click(cx.listener(|this, ix, _, cx| {
            this.set_inspector_tab(InspectorTab::from_index(*ix));
            cx.notify();
        }));

    let body: Vec<AnyElement> = match tab {
        InspectorTab::Properties => build_properties_tab(wb, &node, spec, window, cx),
        InspectorTab::Layout => build_layout_tab(wb, &node, window, cx),
        InspectorTab::Style => build_style_tab(wb, &node, window, cx),
        InspectorTab::Docs => build_docs_tab(&node, spec, cx),
    };

    v_flex()
        .size_full()
        .min_w_0()
        .min_h_0()
        .overflow_hidden()
        .debug_selector(|| "inspector-panel".to_owned())
        .child(panel_bar)
        .child(header)
        .child(div().px_2().py_1p5().border_b_1().border_color(cx.theme().border).child(tabs))
        .child(
            v_flex()
                .id("inspector-scroll")
                .flex_1()
                .min_h_0()
                .p_2p5()
                .gap_2p5()
                .children(body)
                .overflow_y_scrollbar(),
        )
        .into_any_element()
}

fn section_title(label: &str, cx: &gpui_kit::App) -> AnyElement {
    div()
        .pt_1()
        .text_xs()
        .font_semibold()
        .text_color(cx.theme().muted_foreground)
        .child(label.to_owned())
        .into_any_element()
}

fn prop_row(label: &str, control: impl IntoElement, cx: &gpui_kit::App) -> AnyElement {
    h_flex()
        .w_full()
        .gap_2()
        .items_center()
        .justify_between()
        .child(
            div()
                .w(px(108.))
                .flex_shrink_0()
                .text_xs()
                .truncate()
                .text_color(cx.theme().foreground)
                .child(label.to_owned()),
        )
        .child(div().flex_1().min_w_0().child(control))
        .into_any_element()
}

fn build_properties_tab(
    wb: &mut Workbench,
    node: &GxmlNode,
    spec: Option<&crate::catalog::ComponentSpec>,
    window: &mut Window,
    cx: &mut Context<Workbench>,
) -> Vec<AnyElement> {
    let mut rows = Vec::new();
    let uid = node.uid;

    if node.canonical_tag() == "Text" || node.text.is_some() {
        let txt_input = wb.ensure_text_content_input(
            uid,
            node.text.as_deref().unwrap_or(""),
            window,
            cx,
        );
        rows.push(prop_row("Inner text", Input::new(&txt_input).xsmall(), cx));
    }

    if let Some(spec) = spec {
        let mut current_group = String::new();
        for def in &spec.attributes {
            if matches!(def.group.as_str(), "Layout" | "Style" | "Typography") {
                continue;
            }
            if def.group != current_group {
                current_group = def.group.clone();
                rows.push(section_title(&current_group, cx));
            }
            rows.push(render_property_control(wb, node, def, window, cx));
        }

        if !spec.child_tags.is_empty() {
            rows.push(section_title("CHILD ITEMS", cx));
            for (idx, child) in node.children.iter().enumerate() {
                let c_uid = child.uid;
                let attr_key = if child.attr("title").is_some() {
                    "title"
                } else {
                    "label"
                };
                let val = child.attr(attr_key).unwrap_or(&child.tag);
                let input = wb.ensure_attr_input(c_uid, attr_key, val, &child.tag, window, cx);
                let mut row = h_flex()
                    .w_full()
                    .gap_1()
                    .items_center()
                    .child(
                        Button::new(format!("child-sel-{c_uid}"))
                            .ghost()
                            .xsmall()
                            .label(format!("#{}", idx + 1))
                            .tooltip("Select child")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.select_uid(c_uid, window, cx);
                            })),
                    )
                    .child(div().flex_1().child(Input::new(&input).xsmall()));
                if child.tag.eq_ignore_ascii_case("AccordionItem") {
                    let open_checked = child.attr_bool(&["open"]).unwrap_or(idx == 0);
                    row = row.child(
                        Switch::new(format!("child-open-{c_uid}"))
                            .checked(open_checked)
                            .xsmall()
                            .on_click(cx.listener(move |this, next, window, cx| {
                                this.set_node_attr(
                                    c_uid,
                                    "open",
                                    Some(if *next { "true" } else { "false" }),
                                    window,
                                    cx,
                                );
                            })),
                    );
                }
                rows.push(
                    row.child(
                        Button::new(format!("child-del-{c_uid}"))
                            .ghost()
                            .xsmall()
                            .icon(IconName::Delete)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dispatch_delete(&DeleteNodeAction { uid: c_uid }, window, cx);
                            })),
                    )
                    .into_any_element(),
                );
            }
            let first_child_tag = spec.child_tags[0].clone();
            rows.push(
                Button::new(format!("add-child-{uid}"))
                    .xsmall()
                    .outline()
                    .icon(IconName::Plus)
                    .label(format!("Add <{first_child_tag}>"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.add_structural_child(uid, &first_child_tag, window, cx);
                    }))
                    .into_any_element(),
            );
        }
    } else {
        add_subcomponent_properties(wb, node, &mut rows, window, cx);
    }

    if rows.is_empty() {
        rows.push(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child("No component-specific properties. Use Layout or Style tabs.")
                .into_any_element(),
        );
    }
    rows
}

fn push_text_prop(
    wb: &mut Workbench,
    node: &GxmlNode,
    rows: &mut Vec<AnyElement>,
    label: &str,
    key: &'static str,
    aliases: &[&str],
    placeholder: &str,
    window: &mut Window,
    cx: &mut Context<Workbench>,
) {
    let val = node.attr_any(aliases).unwrap_or("");
    let input = wb.ensure_attr_input(node.uid, key, val, placeholder, window, cx);
    rows.push(prop_row(label, Input::new(&input).xsmall(), cx));
}

fn push_bool_prop(
    node: &GxmlNode,
    rows: &mut Vec<AnyElement>,
    label: &str,
    key: &'static str,
    default: bool,
    cx: &mut Context<Workbench>,
) {
    let uid = node.uid;
    let checked = node.attr_bool(&[key]).unwrap_or(default);
    rows.push(prop_row(
        label,
        Switch::new(format!("prop-sw-{uid}-{key}"))
            .checked(checked)
            .xsmall()
            .on_click(cx.listener(move |this, next, window, cx| {
                this.set_node_attr(
                    uid,
                    key,
                    Some(if *next { "true" } else { "false" }),
                    window,
                    cx,
                );
            })),
        cx,
    ));
}

fn push_icon_prop(
    wb: &mut Workbench,
    node: &GxmlNode,
    rows: &mut Vec<AnyElement>,
    window: &mut Window,
    cx: &mut Context<Workbench>,
) {
    let icon_opts = component_spec("Button")
        .and_then(|s| s.attributes.iter().find(|a| a.key == "icon"))
        .map(|a| a.options.as_slice())
        .unwrap_or(&[]);
    let combo = wb.ensure_attr_combo(
        node.uid,
        "icon",
        icon_opts,
        node.attr("icon").unwrap_or(""),
        window,
        cx,
    );
    rows.push(prop_row(
        "Icon",
        Combobox::new(&combo).xsmall().cleanable(true),
        cx,
    ));
}

fn add_subcomponent_properties(
    wb: &mut Workbench,
    node: &GxmlNode,
    rows: &mut Vec<AnyElement>,
    window: &mut Window,
    cx: &mut Context<Workbench>,
) {
    match node.canonical_tag() {
        "AccordionItem" => {
            rows.push(section_title("PROPERTIES", cx));
            push_text_prop(wb, node, rows, "Title", "title", &["title", "label"], "Section", window, cx);
            push_bool_prop(node, rows, "Open", "open", false, cx);
            push_bool_prop(node, rows, "Disabled", "disabled", false, cx);
        }
        "Tab" => {
            rows.push(section_title("PROPERTIES", cx));
            push_text_prop(wb, node, rows, "Label", "label", &["label", "title"], "Tab", window, cx);
            push_icon_prop(wb, node, rows, window, cx);
            push_bool_prop(node, rows, "Disabled", "disabled", false, cx);
        }
        "BreadcrumbItem" => {
            rows.push(section_title("PROPERTIES", cx));
            push_text_prop(wb, node, rows, "Label", "label", &["label", "title"], "Item", window, cx);
            push_bool_prop(node, rows, "Disabled", "disabled", false, cx);
            push_text_prop(wb, node, rows, "On Click", "on_click", &["on_click"], "handler", window, cx);
        }
        "StepperItem" => {
            rows.push(section_title("PROPERTIES", cx));
            push_text_prop(wb, node, rows, "Label", "label", &["label", "title"], "Step", window, cx);
            push_icon_prop(wb, node, rows, window, cx);
            push_bool_prop(node, rows, "Disabled", "disabled", false, cx);
        }
        "Item" => {
            rows.push(section_title("PROPERTIES", cx));
            push_text_prop(wb, node, rows, "Label", "label", &["label", "title"], "Option", window, cx);
            push_text_prop(wb, node, rows, "Value", "value", &["value"], "value", window, cx);
            push_icon_prop(wb, node, rows, window, cx);
            push_bool_prop(node, rows, "Expanded", "expanded", false, cx);
            push_bool_prop(node, rows, "Disabled", "disabled", false, cx);
        }
        "TreeItem" => {
            rows.push(section_title("PROPERTIES", cx));
            push_text_prop(wb, node, rows, "Label", "label", &["label", "title"], "Node", window, cx);
            push_bool_prop(node, rows, "Expanded", "expanded", false, cx);
            push_bool_prop(node, rows, "Disabled", "disabled", false, cx);
        }
        "Group" => {
            rows.push(section_title("PROPERTIES", cx));
            push_text_prop(wb, node, rows, "Label", "label", &["label", "title"], "Group", window, cx);
        }
        "ResizablePanel" => {
            rows.push(section_title("PROPERTIES", cx));
            push_text_prop(wb, node, rows, "Size", "size", &["size", "w", "width"], "auto", window, cx);
            push_bool_prop(node, rows, "Fixed", "fixed", false, cx);
        }
        "DescriptionItem" => {
            rows.push(section_title("PROPERTIES", cx));
            push_text_prop(wb, node, rows, "Label", "label", &["label", "title"], "Key", window, cx);
            push_text_prop(wb, node, rows, "Value", "value", &["value"], "Value", window, cx);
            push_text_prop(wb, node, rows, "Span", "span", &["span"], "1", window, cx);
        }
        "Column" => {
            rows.push(section_title("PROPERTIES", cx));
            push_text_prop(wb, node, rows, "Key", "key", &["key"], "col", window, cx);
            push_text_prop(wb, node, rows, "Title", "title", &["title", "label"], "Column", window, cx);
            push_text_prop(wb, node, rows, "Width", "width", &["width", "w"], "120", window, cx);
        }
        "Row" => {
            if !node.attrs.is_empty() {
                rows.push(section_title("CELL VALUES", cx));
                let uid = node.uid;
                for attr in node.attrs.clone() {
                    let input = wb.ensure_attr_input(uid, &attr.key, &attr.value, "", window, cx);
                    rows.push(prop_row(&attr.key, Input::new(&input).xsmall(), cx));
                }
            }
        }
        "EmptyTitle" | "EmptyDescription" | "TableHead" | "TableCell" | "TableCaption" => {
            if node.text.is_none() {
                rows.push(section_title("PROPERTIES", cx));
                push_text_prop(wb, node, rows, "Label", "label", &["label", "title", "value"], "Text", window, cx);
            }
        }
        _ => {}
    }
}

fn build_layout_tab(
    wb: &mut Workbench,
    node: &GxmlNode,
    window: &mut Window,
    cx: &mut Context<Workbench>,
) -> Vec<AnyElement> {
    let mut rows = Vec::new();
    let uid = node.uid;

    rows.push(section_title(tr("insp.dimensions"), cx));
    for (label, keys, canonical, show_quick_alts) in [
        (tr("insp.width"), &["w", "width"][..], "w", true),
        (tr("insp.height"), &["h", "height"][..], "h", true),
        ("Min width", &["min_w", "min_width"][..], "min_w", false),
        ("Max width", &["max_w", "max_width"][..], "max_w", false),
        ("Min height", &["min_h", "min_height"][..], "min_h", false),
        ("Max height", &["max_h", "max_height"][..], "max_h", false),
    ] {
        let cur = node.attr_any(keys).unwrap_or("");
        let (input, mode) = wb.ensure_dimension_input(uid, canonical, cur, window, cx);
        let key_menu = canonical.to_owned();
        let unit_btn = Button::new(format!("dim-unit-{uid}-{canonical}"))
            .xsmall()
            .outline()
            .label(mode)
            .dropdown_caret(true)
            .dropdown_menu_with_anchor(Anchor::TopRight, move |mut menu, _, _| {
                for (entry_label, opt) in [
                    ("px (Pixels)", "px"),
                    ("% (Percent)", "%"),
                    ("rem (Root em)", "rem"),
                ] {
                    menu = menu.menu(
                        entry_label,
                        Box::new(SetDimensionOptionAction {
                            uid,
                            key: key_menu.clone(),
                            option: opt.to_owned(),
                        }),
                    );
                }
                menu = menu.separator();
                for (entry_label, opt) in [("auto", "auto"), ("full (100%)", "full"), ("50%", "50%")] {
                    menu = menu.menu(
                        entry_label,
                        Box::new(SetDimensionOptionAction {
                            uid,
                            key: key_menu.clone(),
                            option: opt.to_owned(),
                        }),
                    );
                }
                menu.separator().menu(
                    "Unset",
                    Box::new(SetDimensionOptionAction {
                        uid,
                        key: key_menu.clone(),
                        option: "unset".to_owned(),
                    }),
                )
            });

        rows.push(prop_row(
            label,
            h_flex()
                .w_full()
                .gap_1()
                .items_center()
                .child(div().flex_1().min_w_0().child(Input::new(&input).xsmall()))
                .child(unit_btn),
            cx,
        ));

        if show_quick_alts {
            rows.push(
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .gap_1()
                    .pl(px(116.))
                    .children(["auto", "full", "50%", "unset"].into_iter().map(|opt| {
                        let btn_label = if opt == "unset" { "clear" } else { opt };
                        Button::new(format!("dim-alt-{uid}-{canonical}-{opt}"))
                            .xsmall()
                            .ghost()
                            .label(btn_label)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.apply_dimension_option(uid, canonical, opt, window, cx);
                            }))
                    }))
                    .into_any_element(),
            );
        }
    }

    rows.push(section_title(tr("insp.spacing"), cx));
    for (label, keys, canonical) in [
        ("Padding", &["p", "padding"][..], "p"),
        ("Padding X", &["px"][..], "px"),
        ("Padding Y", &["py"][..], "py"),
        ("Margin", &["m", "margin"][..], "m"),
        ("Gap", &["gap", "spacing"][..], "gap"),
    ] {
        let cur = node.attr_any(keys).unwrap_or("");
        let input = wb.ensure_attr_input(uid, canonical, cur, "0", window, cx);
        rows.push(prop_row(label, Input::new(&input).xsmall(), cx));
    }

    rows.push(section_title(tr("insp.flexbox"), cx));
    for (label, key, options) in [
        ("Direction", "flex_direction", vec!["col", "row"]),
        ("Justify", "justify", vec!["start", "center", "end", "between", "around"]),
        ("Align items", "items", vec!["start", "center", "end", "stretch"]),
        ("Overflow", "overflow", vec!["visible", "hidden"]),
    ] {
        let opts: Vec<String> = options.into_iter().map(str::to_owned).collect();
        let cur = node.attr(key).unwrap_or("");
        let combo = wb.ensure_attr_combo(uid, key, &opts, cur, window, cx);
        rows.push(prop_row(label, Combobox::new(&combo).xsmall(), cx));
    }

    let flex1 = node.attr_bool(&["flex_1"]).unwrap_or(false);
    rows.push(prop_row(
        "Flex grow (flex_1)",
        Switch::new(format!("sw-flex1-{uid}"))
            .checked(flex1)
            .xsmall()
            .on_click(cx.listener(move |this, next, window, cx| {
                this.set_node_attr(uid, "flex_1", if *next { Some("true") } else { None }, window, cx);
            })),
        cx,
    ));

    rows
}

fn color_row(
    wb: &mut Workbench,
    uid: u64,
    label: &str,
    canonical: &str,
    current: &str,
    window: &mut Window,
    cx: &mut Context<Workbench>,
) -> AnyElement {
    let input = wb.ensure_attr_input(uid, canonical, current, "#hex or $token/35", window, cx);
    let alpha_input = wb.ensure_color_alpha_input(uid, canonical, current, window, cx);
    let picker = wb.ensure_attr_color(uid, canonical, current, window, cx);
    prop_row(
        label,
        h_flex()
            .w_full()
            .gap_1()
            .items_center()
            .child(
                ColorPicker::new(&picker)
                    .xsmall()
                    .anchor(Anchor::TopRight),
            )
            .child(div().flex_1().min_w_0().child(Input::new(&input).xsmall()))
            .child(div().w(px(50.)).flex_shrink_0().child(Input::new(&alpha_input).xsmall())),
        cx,
    )
}

fn build_style_tab(
    wb: &mut Workbench,
    node: &GxmlNode,
    window: &mut Window,
    cx: &mut Context<Workbench>,
) -> Vec<AnyElement> {
    let mut rows = Vec::new();
    let uid = node.uid;

    rows.push(section_title("CSS Stylesheets", cx));
    let sheets_input = wb.ensure_attr_input(
        uid,
        "stylesheets",
        node.attr("stylesheets").unwrap_or(""),
        "e.g. styles.css, theme.css",
        window,
        cx,
    );
    rows.push(prop_row(
        "stylesheets",
        h_flex()
            .gap_1()
            .w_full()
            .child(div().flex_1().child(Input::new(&sheets_input).xsmall()))
            .child(
                Button::new(format!("reload-css-{uid}"))
                    .xsmall()
                    .ghost()
                    .label("Reload")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.runtime.reload_stylesheets();
                        cx.notify();
                    })),
            ),
        cx,
    ));

    rows.push(section_title(tr("insp.colors"), cx));
    for (label, keys, canonical) in [
        (tr("insp.bg"), &["bg", "bg_color"][..], "bg"),
        (tr("insp.text_color"), &["text_color", "color"][..], "text_color"),
        (tr("insp.border_color"), &["border_color"][..], "border_color"),
    ] {
        let cur = node.attr_any(keys).unwrap_or("");
        rows.push(color_row(wb, uid, label, canonical, cur, window, cx));
        rows.push(
            h_flex()
                .w_full()
                .flex_wrap()
                .gap_1()
                .pl(px(116.))
                .children(["$background", "$card", "$primary", "$muted", "$border", "$foreground"].into_iter().map(|tok| {
                    Button::new(format!("tok-{uid}-{canonical}-{tok}"))
                        .xsmall()
                        .ghost()
                        .label(tok)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.set_node_attr(uid, canonical, Some(tok), window, cx);
                        }))
                }))
                .into_any_element(),
        );
    }

    rows.push(section_title("BORDER & EFFECTS", cx));
    {
        let cur = node.attr_any(&["border_width", "border"]).unwrap_or("");
        let input = wb.ensure_attr_input(uid, "border_width", cur, "px", window, cx);
        rows.push(prop_row("Border width", Input::new(&input).xsmall(), cx));
    }

    let radius_opts: Vec<String> = [
        "none", "xs", "sm", "md", "lg", "xl", "full", "4px", "8px", "12px", "16px", "24px",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let radius_combo = wb.ensure_attr_combo(
        uid,
        "rounded",
        &radius_opts,
        node.attr_any(&["rounded", "border_radius"]).unwrap_or(""),
        window,
        cx,
    );
    rows.push(prop_row("Radius", Combobox::new(&radius_combo).xsmall(), cx));

    {
        let cur = node.attr("opacity").unwrap_or("");
        let input = wb.ensure_attr_input(uid, "opacity", cur, "0.0 - 1.0", window, cx);
        let slider = wb.ensure_opacity_slider(uid, cur, window, cx);
        rows.push(prop_row(
            "Opacity",
            h_flex()
                .w_full()
                .gap_2()
                .items_center()
                .child(div().flex_1().min_w_0().child(Slider::new(&slider)))
                .child(div().w(px(58.)).flex_shrink_0().child(Input::new(&input).xsmall())),
            cx,
        ));
    }

    let shadow_opts: Vec<String> = ["none", "sm", "md", "lg"].into_iter().map(str::to_owned).collect();
    let shadow_combo = wb.ensure_attr_combo(
        uid,
        "shadow",
        &shadow_opts,
        node.attr("shadow").unwrap_or(""),
        window,
        cx,
    );
    rows.push(prop_row("Shadow", Combobox::new(&shadow_combo).xsmall(), cx));

    rows.push(section_title("TYPOGRAPHY", cx));
    {
        let cur = node.attr_any(&["text_size", "font_size"]).unwrap_or("");
        let input = wb.ensure_attr_input(uid, "text_size", cur, "px", window, cx);
        rows.push(prop_row("Text size", Input::new(&input).xsmall(), cx));
    }

    let font_weight_opts: Vec<String> = [
        "100", "200", "300", "400", "500", "600", "700", "800", "900",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let font_weight_combo = wb.ensure_attr_combo(
        uid,
        "font_weight",
        &font_weight_opts,
        node.attr("font_weight").unwrap_or(""),
        window,
        cx,
    );
    rows.push(prop_row(
        "Font weight",
        Combobox::new(&font_weight_combo).xsmall(),
        cx,
    ));

    let font_family_opts = cached_system_font_families(cx);
    let font_family_combo = wb.ensure_attr_combo(
        uid,
        "font_family",
        font_family_opts,
        node.attr("font_family").unwrap_or(""),
        window,
        cx,
    );
    rows.push(prop_row(
        "Font family",
        Combobox::new(&font_family_combo).xsmall(),
        cx,
    ));

    for (label, key, opts) in [
        ("Font style", "font_style", vec!["normal", "italic"]),
        ("Text align", "text_align", vec!["left", "center", "right"]),
        ("Decoration", "text_decoration", vec!["none", "underline", "line_through"]),
    ] {
        let opts: Vec<String> = opts.into_iter().map(str::to_owned).collect();
        let combo = wb.ensure_attr_combo(uid, key, &opts, node.attr(key).unwrap_or(""), window, cx);
        rows.push(prop_row(label, Combobox::new(&combo).xsmall(), cx));
    }

    rows
}

fn build_docs_tab(
    node: &GxmlNode,
    spec: Option<&crate::catalog::ComponentSpec>,
    cx: &gpui_kit::App,
) -> Vec<AnyElement> {
    let mut rows = Vec::new();
    if let Some(spec) = spec {
        rows.push(section_title("GPUI-KIT 0.12.0 API", cx));
        rows.push(
            div()
                .p_2()
                .rounded(cx.theme().radius)
                .bg(cx.theme().muted)
                .text_xs()
                .child(format!(
                    "Constructor: {}\nState model: {}\nCategory: {}",
                    spec.constructor, spec.state_model, spec.category
                ))
                .into_any_element(),
        );
        let docs_url = spec.docs.clone();
        if docs_url.starts_with("http://") || docs_url.starts_with("https://") {
            rows.push(
                Link::new(format!("docs-link-{}", node.uid))
                    .href(docs_url.clone())
                    .w_full()
                    .min_w_0()
                    .text_xs()
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .debug_selector(|| "inspector-docs-link".to_owned())
                            .child(docs_url),
                    )
                    .into_any_element(),
            );
        } else if !docs_url.is_empty() {
            rows.push(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(docs_url)
                    .into_any_element(),
            );
        }
        if !spec.callbacks.is_empty() {
            rows.push(section_title("SUPPORTED CALLBACKS", cx));
            for cb in &spec.callbacks {
                rows.push(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("• {}: {}", cb.method, cb.description))
                        .into_any_element(),
                );
            }
        }
    }

    rows.push(section_title("RAW XML ATTRIBUTES", cx));
    if node.attrs.is_empty() {
        rows.push(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child("(no attributes set)")
                .into_any_element(),
        );
    } else {
        for attr in &node.attrs {
            rows.push(
                h_flex()
                    .justify_between()
                    .text_xs()
                    .child(div().font_semibold().child(attr.key.clone()))
                    .child(div().text_color(cx.theme().muted_foreground).child(attr.value.clone()))
                    .into_any_element(),
            );
        }
    }
    rows
}

fn render_property_control(
    wb: &mut Workbench,
    node: &GxmlNode,
    def: &PropertyDef,
    window: &mut Window,
    cx: &mut Context<Workbench>,
) -> AnyElement {
    let uid = node.uid;
    let key = def.key.clone();

    if def.value_type == "boolean" {
        let default_bool = def.default.as_ref().and_then(|v| v.as_bool()).unwrap_or(false);
        let checked = node.attr_bool(&[&key]).unwrap_or(default_bool);
        return prop_row(
            &def.label,
            Switch::new(format!("prop-sw-{uid}-{key}"))
                .checked(checked)
                .xsmall()
                .on_click(cx.listener(move |this, next, window, cx| {
                    this.set_node_attr(uid, &key, Some(if *next { "true" } else { "false" }), window, cx);
                })),
            cx,
        );
    }

    if def.value_type == "color" {
        let current = node.attr(&key).unwrap_or("");
        return color_row(wb, uid, &def.label, &key, current, window, cx);
    }

    if !def.options.is_empty() {
        let current = node.attr(&key).unwrap_or("");
        let combo = wb.ensure_attr_combo(uid, &key, &def.options, current, window, cx);
        return prop_row(&def.label, Combobox::new(&combo).xsmall().cleanable(true), cx);
    }

    let current = node.attr(&key).unwrap_or("");
    let ph = def
        .default
        .as_ref()
        .map(|v| match v {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        })
        .unwrap_or_default();
    let input = wb.ensure_attr_input(uid, &key, current, &ph, window, cx);
    prop_row(&def.label, Input::new(&input).xsmall(), cx)
}

fn cached_system_font_families(cx: &gpui_kit::App) -> &'static [String] {
    static FONT_FAMILIES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    FONT_FAMILIES.get_or_init(|| {
        let mut names = cx.text_system().all_font_names();
        names.sort_by_key(|a| a.to_ascii_lowercase());
        names.dedup();
        if names.is_empty() {
            names.extend(
                [
                    "Inter",
                    "SF Pro Text",
                    "Segoe UI",
                    "Roboto",
                    "Helvetica Neue",
                    "Arial",
                    "JetBrains Mono",
                    "Consolas",
                    "Menlo",
                ]
                .into_iter()
                .map(str::to_owned),
            );
        }
        names
    })
}
