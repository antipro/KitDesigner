use super::schema::{ComponentType, CrossAxisAlignment, FlexDirection, MainAxisAlignment, Node};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

// Import compatibility only. The generator never writes these old embedded IDs.
const NODE_ID_PREFIX: &str = "__kit_designer_node__";
const LEGACY_METADATA_PREFIX: &str = "// kit-designer-schema: ";

#[derive(Serialize, Deserialize)]
struct NodeMarker {
    id: String,
    component_type: ComponentType,
    component_name: Option<String>,
}

/// Generates a single public GPUI layout function. Opening the result parses this expression tree.
pub fn generate_rust_source(root: &Node) -> Result<String, String> {
    use std::fmt::Write as _;
    let mut stateful_inputs = Vec::new();
    collect_stateful_inputs(root, &mut stateful_inputs);
    let fields: HashMap<String, String> = stateful_inputs
        .iter()
        .enumerate()
        .map(|(index, node)| {
            let prefix = node
                .props
                .component_name
                .as_deref()
                .unwrap_or("input")
                .to_lowercase();
            (node.id.clone(), format!("{prefix}_{}", index + 1))
        })
        .collect();
    let mut source = String::from(
        "use gpui::{ParentElement, Styled};\nuse gpui_component::{Disableable, Selectable, Sizable};\nuse gpui_component::button::ButtonVariants as _;\n\n",
    );
    if fields.is_empty() {
        source.push_str("pub fn design() -> impl gpui::IntoElement {\n");
        write_node(root, 1, &fields, &mut source)?;
        source.push_str("\n}\n");
    } else {
        source.push_str("use gpui::AppContext as _;\n\npub struct Design {\n");
        for node in &stateful_inputs {
            let state_type = if node.props.component_name.as_deref() == Some("Textarea") {
                "TextareaState"
            } else {
                "InputState"
            };
            source.push_str(&format!(
                "    {}: gpui::Entity<gpui_component::input::{state_type}>,\n",
                fields[&node.id]
            ));
        }
        source.push_str("}\n\nimpl Design {\n    pub fn new(window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> Self {\n        Self {\n");
        for node in &stateful_inputs {
            let id = &node.id;
            let state_type = if node.props.component_name.as_deref() == Some("Textarea") {
                "TextareaState"
            } else {
                "InputState"
            };
            write!(
                source,
                "            {}: cx.new(|cx| gpui_component::input::{state_type}::new(window, cx)",
                fields[id]
            )
            .unwrap();
            if let Some(value) = node
                .props
                .component_attributes
                .get("placeholder")
                .and_then(serde_json::Value::as_str)
            {
                write!(source, ".placeholder({})", rust_string(value)).unwrap();
            }
            if let Some(value) = node
                .props
                .component_attributes
                .get("value")
                .and_then(serde_json::Value::as_str)
            {
                write!(source, ".default_value({})", rust_string(value)).unwrap();
            }
            if state_type == "TextareaState"
                && let Some(value) = node
                    .props
                    .component_attributes
                    .get("rows")
                    .and_then(serde_json::Value::as_u64)
            {
                write!(source, ".rows({value})").unwrap();
            }
            source.push_str("),\n");
        }
        source.push_str("        }\n    }\n}\n\nimpl gpui::Render for Design {\n    fn render(&mut self, _window: &mut gpui::Window, _cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {\n");
        write_node(root, 2, &fields, &mut source)?;
        source.push_str("\n    }\n}\n");
    }
    let syntax = syn::parse_file(&source).map_err(|error| error.to_string())?;
    Ok(prettyplease::unparse(&syntax))
}

fn collect_stateful_inputs<'a>(node: &'a Node, result: &mut Vec<&'a Node>) {
    if node.component_type == ComponentType::CatalogComponent
        && matches!(
            node.props.component_name.as_deref(),
            Some("Input" | "Textarea")
        )
    {
        result.push(node);
    }
    for child in &node.children {
        collect_stateful_inputs(child, result);
    }
}

/// Parses the GPUI expression tree emitted by this editor. Legacy schema comments remain importable.
pub fn parse_rust_source(source: &str) -> Result<Node, String> {
    let file = syn::parse_file(source).map_err(|error| format!("Invalid Rust source: {error}"))?;
    let input_state_configs = stateful_input_initializers(&file);
    let public_functions: Vec<_> = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Fn(function) if matches!(function.vis, syn::Visibility::Public(_)) => {
                Some(function)
            }
            _ => None,
        })
        .collect();
    let public_designs: Vec<_> = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Struct(value)
                if matches!(value.vis, syn::Visibility::Public(_)) && value.ident == "Design" =>
            {
                Some(value)
            }
            _ => None,
        })
        .collect();
    let block = if public_functions.len() == 1
        && public_functions[0].sig.ident == "design"
        && public_designs.is_empty()
    {
        &public_functions[0].block
    } else if public_functions.is_empty() && public_designs.len() == 1 {
        let render = file.items.iter().find_map(|item| {
            let syn::Item::Impl(item) = item else {
                return None;
            };
            let (_, trait_path, _) = item.trait_.as_ref()?;
            if !trait_path.is_ident("Render") && trait_path.segments.last()?.ident != "Render" {
                return None;
            }
            let syn::Type::Path(ty) = item.self_ty.as_ref() else {
                return None;
            };
            if ty.path.segments.last()?.ident != "Design" {
                return None;
            }
            item.items.iter().find_map(|item| match item {
                syn::ImplItem::Fn(method) if method.sig.ident == "render" => Some(&method.block),
                _ => None,
            })
        });
        render
            .ok_or_else(|| "Public `Design` needs a `Render::render` implementation.".to_owned())?
    } else {
        return Err(
            "Expected one public `design` function or one public `Design` view struct.".to_owned(),
        );
    };
    let expression = block
        .stmts
        .last()
        .and_then(|statement| match statement {
            syn::Stmt::Expr(expression, _) => Some(expression),
            _ => None,
        })
        .ok_or_else(|| {
            "The `design` function has no returned GPUI layout expression.".to_owned()
        })?;

    let parse_error = match parse_node_expression(expression, None, true) {
        Ok(mut node) => {
            let mut configs = input_state_configs.clone().into_iter();
            apply_stateful_input_configs(&mut node, &mut configs);
            assign_missing_ids(&mut node);
            return Ok(node);
        }
        Err(error) => error,
    };

    // Compatibility with files created before expression-tree import was implemented.
    let legacy_json = source
        .lines()
        .find_map(|line| line.trim().strip_prefix(LEGACY_METADATA_PREFIX))
        .ok_or_else(|| format!("Could not parse the GPUI layout expression: {parse_error}"))?;
    let legacy: Node = serde_json::from_str(legacy_json)
        .map_err(|error| format!("Invalid legacy Kit Designer schema: {error}"))?;
    let mut node = parse_node_expression(expression, Some(&legacy), true).map_err(|error| {
        format!("Could not reverse-parse the legacy GPUI layout expression: {error}")
    })?;
    let mut configs = input_state_configs.into_iter();
    apply_stateful_input_configs(&mut node, &mut configs);
    assign_missing_ids(&mut node);
    Ok(node)
}

fn stateful_input_initializers(file: &syn::File) -> Vec<BTreeMap<String, serde_json::Value>> {
    for item in &file.items {
        let syn::Item::Impl(item) = item else {
            continue;
        };
        let syn::Type::Path(self_type) = item.self_ty.as_ref() else {
            continue;
        };
        if self_type
            .path
            .segments
            .last()
            .is_none_or(|segment| segment.ident != "Design")
        {
            continue;
        }
        for method in &item.items {
            let syn::ImplItem::Fn(method) = method else {
                continue;
            };
            if method.sig.ident != "new" {
                continue;
            }
            let Some(syn::Stmt::Expr(syn::Expr::Struct(initializers), _)) =
                method.block.stmts.last()
            else {
                continue;
            };
            let mut result = Vec::new();
            for field in &initializers.fields {
                let syn::Expr::MethodCall(new_call) = &field.expr else {
                    continue;
                };
                if new_call.method != "new" {
                    continue;
                }
                let Some(syn::Expr::Closure(closure)) = new_call.args.first() else {
                    continue;
                };
                let body = expression_tail(&closure.body);
                let Some(state_type) = expression_constructor_name(body) else {
                    continue;
                };
                if !matches!(state_type.as_str(), "InputState" | "TextareaState") {
                    continue;
                }
                let mut values = BTreeMap::new();
                if let Ok(calls) = method_calls(body) {
                    for (builder, args) in calls {
                        match builder.to_string().as_str() {
                            "placeholder" | "default_value" => {
                                if let Some(value) = args.first().and_then(string_literal) {
                                    let key = if builder == "placeholder" {
                                        "placeholder"
                                    } else {
                                        "value"
                                    };
                                    values.insert(key.to_owned(), serde_json::Value::String(value));
                                }
                            }
                            "rows" if state_type == "TextareaState" => {
                                if let Some(value) = args.first().and_then(number_literal) {
                                    values
                                        .insert("rows".to_owned(), serde_json::json!(value as u64));
                                }
                            }
                            _ => {}
                        }
                    }
                }
                result.push(values);
            }
            return result;
        }
    }
    Vec::new()
}

fn apply_stateful_input_configs(
    node: &mut Node,
    configs: &mut impl Iterator<Item = BTreeMap<String, serde_json::Value>>,
) {
    if node.component_type == ComponentType::CatalogComponent
        && matches!(
            node.props.component_name.as_deref(),
            Some("Input" | "Textarea")
        )
    {
        if let Some(values) = configs.next() {
            node.props.component_attributes.extend(values);
        }
    }
    for child in &mut node.children {
        apply_stateful_input_configs(child, configs);
    }
}

fn expression_constructor_name(expression: &syn::Expr) -> Option<String> {
    let mut base = expression_tail(expression);
    while let syn::Expr::MethodCall(call) = base {
        base = &call.receiver;
        base = expression_tail(base);
    }
    let syn::Expr::Call(call) = base else {
        return None;
    };
    let syn::Expr::Path(path) = call.func.as_ref() else {
        return None;
    };
    let segments = &path.path.segments;
    let index = if segments
        .last()
        .is_some_and(|segment| segment.ident == "new")
    {
        segments.len().checked_sub(2)?
    } else {
        segments.len().checked_sub(1)?
    };
    segments
        .iter()
        .nth(index)
        .map(|segment| segment.ident.to_string())
}

fn expression_tail(mut expression: &syn::Expr) -> &syn::Expr {
    while let syn::Expr::Block(block) = expression {
        let Some(syn::Stmt::Expr(inner, _)) = block.block.stmts.last() else {
            break;
        };
        expression = inner;
    }
    expression
}

fn write_node(
    node: &Node,
    depth: usize,
    fields: &HashMap<String, String>,
    out: &mut String,
) -> Result<(), String> {
    use std::fmt::Write as _;
    let indent = "    ".repeat(depth);
    validate_component_attributes(node)?;
    match &node.component_type {
        ComponentType::Button => write!(
            out,
            "{indent}gpui_component::button::Button::new({})",
            rust_string(&node.id)
        )
        .unwrap(),
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Alert") =>
        {
            let variant = node
                .props
                .component_attributes
                .get("variant")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("info");
            let constructor = match variant {
                "success" => "success",
                "warning" => "warning",
                "error" => "error",
                _ => "info",
            };
            let message = node
                .props
                .component_attributes
                .get("message")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("Your changes have been saved.");
            write!(
                out,
                "{indent}gpui_component::alert::Alert::{constructor}({}, {})",
                rust_string(&node.id),
                rust_string(message)
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Avatar") =>
        {
            write!(
                out,
                "{indent}gpui_component::avatar::Avatar::new().name(\"Jane Doe\")"
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Input") =>
        {
            let field = fields
                .get(&node.id)
                .ok_or_else(|| format!("Missing Input state for {}", node.id))?;
            write!(
                out,
                "{indent}gpui_component::input::Input::new(&self.{field})"
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Textarea") =>
        {
            let field = fields
                .get(&node.id)
                .ok_or_else(|| format!("Missing Textarea state for {}", node.id))?;
            write!(
                out,
                "{indent}gpui_component::input::Textarea::new(&self.{field})"
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Checkbox") =>
        {
            write!(
                out,
                "{indent}gpui_component::checkbox::Checkbox::new({})",
                rust_string(&node.id)
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Radio") =>
        {
            write!(
                out,
                "{indent}gpui_component::radio::Radio::new({})",
                rust_string(&node.id)
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Switch") =>
        {
            write!(
                out,
                "{indent}gpui_component::switch::Switch::new({})",
                rust_string(&node.id)
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Toggle") =>
        {
            write!(
                out,
                "{indent}gpui_component::button::Toggle::new({})",
                rust_string(&node.id)
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("DropdownButton") =>
        {
            write!(
                out,
                "{indent}gpui_component::button::DropdownButton::new({})\n{indent}    .button(gpui_component::button::Button::new({}).label(\"Options\"))",
                rust_string(&node.id),
                rust_string(&format!("{}-action", node.id))
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Progress") =>
        {
            write!(
                out,
                "{indent}gpui_component::progress::Progress::new({})",
                rust_string(&node.id)
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Rating") =>
        {
            write!(
                out,
                "{indent}gpui_component::rating::Rating::new({})",
                rust_string(&node.id)
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Badge") =>
        {
            write!(out, "{indent}gpui_component::badge::Badge::new()").unwrap();
        }
        ComponentType::CatalogComponent if node.props.component_name.as_deref() == Some("Icon") => {
            let icon = node
                .props
                .component_attributes
                .get("icon")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("CircleCheck");
            if !matches!(
                icon,
                "CircleCheck"
                    | "Plus"
                    | "Search"
                    | "Folder"
                    | "File"
                    | "Play"
                    | "ChevronDown"
                    | "Loader"
            ) {
                return Err(format!("Unsupported Icon name `{icon}`."));
            }
            write!(
                out,
                "{indent}gpui_component::Icon::new(gpui_component::IconName::{icon})"
            )
            .unwrap();
        }
        ComponentType::CatalogComponent if node.props.component_name.as_deref() == Some("Kbd") => {
            let keystroke = node
                .props
                .component_attributes
                .get("keystroke")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("cmd-s");
            write!(
                out,
                "{indent}gpui_component::kbd::Kbd::new(gpui::Keystroke::parse({}).expect(\"valid keystroke\"))",
                rust_string(keystroke)
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Label") =>
        {
            let label = node
                .props
                .component_attributes
                .get("label")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("Form label");
            write!(
                out,
                "{indent}gpui_component::label::Label::new({})",
                rust_string(label)
            )
            .unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Skeleton") =>
        {
            write!(out, "{indent}gpui_component::skeleton::Skeleton::new()").unwrap();
        }
        ComponentType::CatalogComponent
            if node.props.component_name.as_deref() == Some("Spinner") =>
        {
            write!(out, "{indent}gpui_component::spinner::Spinner::new()").unwrap();
        }
        ComponentType::CatalogComponent if node.props.component_name.as_deref() == Some("Tag") => {
            write!(out, "{indent}gpui_component::tag::Tag::new()").unwrap();
        }
        ComponentType::CatalogComponent => {
            return Err(format!(
                "Cannot export {} ({}): a real GPUI component constructor and possibly retained state are required; exporting a placeholder Div would be incorrect.",
                node.id,
                node.props.component_name.as_deref().unwrap_or("unknown")
            ));
        }
        _ => write!(out, "{indent}gpui::div()").unwrap(),
    }

    for (method, value) in [
        ("w", node.props.width),
        ("h", node.props.height),
        ("p", node.props.padding),
        ("m", node.props.margin),
        ("gap", node.props.gap),
    ] {
        if let Some(value) = value {
            write!(out, ".{method}(gpui::px({value}))").unwrap();
        }
    }
    write_extended_style(node, out)?;
    if let Some(color) = node.props.bg_color {
        write!(out, ".bg(gpui::rgb(0x{color:06x}))").unwrap();
    }
    if let Some(color) = node.props.text_color {
        write!(out, ".text_color(gpui::rgb(0x{color:06x}))").unwrap();
    }
    if node.props.border_width.is_some_and(|value| value > 0.) {
        out.push_str(".border_1()");
    }
    if let Some(color) = node.props.border_color {
        write!(out, ".border_color(gpui::rgb(0x{color:06x}))").unwrap();
    }

    let is_layout = is_layout_node(node);
    if is_layout {
        out.push_str(".flex()");
        if matches!(node.props.flex_direction, Some(FlexDirection::Row)) {
            out.push_str(".flex_row()");
        } else if matches!(node.props.flex_direction, Some(FlexDirection::Column)) {
            out.push_str(".flex_col()");
        }
        match node.props.justify_content {
            Some(MainAxisAlignment::Start) => out.push_str(".justify_start()"),
            Some(MainAxisAlignment::Center) => out.push_str(".justify_center()"),
            Some(MainAxisAlignment::End) => out.push_str(".justify_end()"),
            Some(MainAxisAlignment::Between) => out.push_str(".justify_between()"),
            None => {}
        }
        match node.props.align_items {
            Some(CrossAxisAlignment::Start) => out.push_str(".items_start()"),
            Some(CrossAxisAlignment::Center) => out.push_str(".items_center()"),
            Some(CrossAxisAlignment::End) => out.push_str(".items_end()"),
            Some(CrossAxisAlignment::Stretch) => out.push_str(".items_stretch()"),
            None => {}
        }
    }

    let display_label = node
        .props
        .label
        .as_deref()
        .or(node.props.component_name.as_deref())
        .unwrap_or(match node.component_type {
            ComponentType::Container => "Container",
            ComponentType::Div => "Div",
            ComponentType::Button => "Button",
            ComponentType::Text => "Text",
            ComponentType::CatalogComponent => "Component",
        });
    if matches!(node.component_type, ComponentType::Button) {
        let label = node
            .props
            .component_attributes
            .get("label")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(display_label);
        write!(out, ".label({})", rust_string(label)).unwrap();
        write_button_attributes(node, out)?;
    } else if matches!(node.component_type, ComponentType::Text) {
        write!(out, ".child({})", rust_string(display_label)).unwrap();
    } else if matches!(node.component_type, ComponentType::CatalogComponent) {
        write_catalog_attributes(node, out)?;
        write_catalog_shortcuts(node, out)?;
    }
    for child in &node.children {
        out.push_str("\n.child(\n");
        write_node(child, depth + 1, fields, out)?;
        out.push_str("\n)");
    }
    Ok(())
}

fn validate_component_attributes(node: &Node) -> Result<(), String> {
    let name = node
        .props
        .component_name
        .as_deref()
        .unwrap_or(match node.component_type {
            ComponentType::Button => "Button",
            ComponentType::Text => "Text",
            ComponentType::Div => "Div",
            ComponentType::Container => "Container",
            ComponentType::CatalogComponent => "Component",
        });
    let style = [
        "min_width",
        "max_width",
        "min_height",
        "max_height",
        "font_size",
        "font_family",
        "font_weight",
        "font_style",
        "line_height",
        "text_decoration",
        "text_align",
        "border_radius",
    ];
    let supported: &[&str] = match name {
        "Button" => &[
            "label",
            "variant",
            "size",
            "outline",
            "rounded",
            "compact",
            "disabled",
            "loading",
            "selected",
            "tooltip",
            "icon",
            "accessibility_label",
            "accessibility_id",
            "tab_index",
            "tab_stop",
            "dropdown_caret",
            "toggled",
            "content_align_x",
            "content_align_y",
        ],
        "Alert" => &["title", "message", "variant", "visible", "banner"],
        "Avatar" => &["name", "src", "size"],
        "Icon" => &["icon", "path"],
        "Kbd" => &["keystroke", "appearance", "outline"],
        "Label" => &["label", "secondary", "masked", "highlights"],
        "Input" => &["placeholder", "value", "disabled", "readonly", "cleanable"],
        "Textarea" => &["placeholder", "rows", "value", "disabled", "readonly"],
        "Checkbox" | "Radio" | "Switch" => &["label", "checked", "disabled"],
        "Toggle" => &["label", "checked", "disabled", "size", "icon", "tooltip"],
        "Progress" => &["value"],
        "Rating" => &["value", "max", "size", "disabled", "color"],
        "Badge" => &["count", "max", "size", "color", "icon", "dot"],
        "Skeleton" => &["secondary"],
        "Spinner" => &["size", "color", "icon"],
        "Tag" => &["variant", "outline", "rounded_full"],
        _ => &[],
    };
    if let Some(unknown) = node
        .props
        .component_attributes
        .keys()
        .find(|key| !style.contains(&key.as_str()) && !supported.contains(&key.as_str()))
    {
        return Err(format!(
            "Cannot export `{name}` property `{unknown}` yet; the component JSON retains it, but no verified Rust builder mapping is registered."
        ));
    }
    Ok(())
}

fn write_catalog_attributes(node: &Node, out: &mut String) -> Result<(), String> {
    use std::fmt::Write as _;
    let attrs = &node.props.component_attributes;
    let name = node.props.component_name.as_deref().unwrap_or_default();
    let string = |key: &str| attrs.get(key).and_then(serde_json::Value::as_str);
    let boolean = |key: &str| attrs.get(key).and_then(serde_json::Value::as_bool);
    let number = |key: &str| attrs.get(key).and_then(serde_json::Value::as_f64);
    match name {
        "Alert" => {
            for (key, method) in [("title", "title"), ("message", "message")] {
                if let Some(value) = string(key) {
                    if key == "message" {
                        // Alert message belongs to the constructor. The generation branch emits it there.
                        continue;
                    }
                    write!(out, ".{method}({})", rust_string(value)).unwrap();
                }
            }
            if let Some(value) = boolean("visible") {
                write!(out, ".visible({value})").unwrap();
            }
            if boolean("banner") == Some(true) {
                out.push_str(".banner()");
            }
        }
        "Avatar" => {
            if let Some(value) = string("name") {
                write!(out, ".name({})", rust_string(value)).unwrap();
            }
            if let Some(value) = string("src") {
                write!(out, ".src({})", rust_string(value)).unwrap();
            }
            if let Some(value) = string("size") {
                let size = match value {
                    "xsmall" => "XSmall",
                    "small" => "Small",
                    "large" => "Large",
                    _ => "Medium",
                };
                write!(out, ".with_size(gpui_component::Size::{size})").unwrap();
            }
        }
        "Checkbox" | "Radio" | "Switch" => {
            for (key, method) in [
                ("checked", "checked"),
                ("disabled", "disabled"),
                ("label", "label"),
            ] {
                if key == "label" {
                    if let Some(value) = string(key) {
                        write!(out, ".{method}({})", rust_string(value)).unwrap();
                    }
                } else if let Some(value) = boolean(key) {
                    write!(out, ".{method}({value})").unwrap();
                }
            }
        }
        "Toggle" => {
            write!(
                out,
                ".label({})",
                rust_string(string("label").unwrap_or("Bold"))
            )
            .unwrap();
            for key in ["checked", "disabled"] {
                if let Some(value) = boolean(key) {
                    write!(out, ".{key}({value})").unwrap();
                }
            }
            if let Some(value) = string("size") {
                let size = match value {
                    "xsmall" => "XSmall",
                    "small" => "Small",
                    "large" => "Large",
                    _ => "Medium",
                };
                write!(out, ".with_size(gpui_component::Size::{size})").unwrap();
            }
            if let Some(value) = string("icon") {
                if !matches!(
                    value,
                    "CircleCheck"
                        | "Plus"
                        | "Search"
                        | "Folder"
                        | "File"
                        | "Play"
                        | "ChevronDown"
                        | "Loader"
                ) {
                    return Err(format!("Unsupported Toggle icon `{value}`."));
                }
                write!(out, ".icon(gpui_component::IconName::{value})").unwrap();
            }
            if let Some(value) = string("tooltip") {
                write!(out, ".tooltip({})", rust_string(value)).unwrap();
            }
        }
        "Progress" => {
            if let Some(value) = number("value") {
                write!(out, ".value({value})").unwrap();
            }
        }
        "Rating" => {
            if let Some(value) = number("max") {
                write!(out, ".max({})", value.max(1.) as usize).unwrap();
            }
            if let Some(value) = number("value") {
                write!(out, ".value({})", value.max(0.) as usize).unwrap();
            }
            if let Some(value) = string("size") {
                let size = match value {
                    "xsmall" => "XSmall",
                    "small" => "Small",
                    "large" => "Large",
                    _ => "Medium",
                };
                write!(out, ".with_size(gpui_component::Size::{size})").unwrap();
            }
            if let Some(value) = boolean("disabled") {
                write!(out, ".disabled({value})").unwrap();
            }
            if let Some(value) = component_color(attrs.get("color")) {
                write!(out, ".color(gpui::rgb(0x{value:06x}))").unwrap();
            }
        }
        "Badge" => {
            if let Some(value) = number("count") {
                write!(out, ".count({})", value.max(0.) as usize).unwrap();
            }
            if let Some(value) = number("max") {
                write!(out, ".max({})", value.max(0.) as usize).unwrap();
            }
            if let Some(value) = string("size") {
                let size = match value {
                    "xsmall" => "XSmall",
                    "small" => "Small",
                    "large" => "Large",
                    _ => "Medium",
                };
                write!(out, ".with_size(gpui_component::Size::{size})").unwrap();
            }
            if let Some(value) = component_color(attrs.get("color")) {
                write!(out, ".color(gpui::rgb(0x{value:06x}))").unwrap();
            }
            if let Some(value) = string("icon") {
                if !matches!(
                    value,
                    "CircleCheck"
                        | "Plus"
                        | "Search"
                        | "Folder"
                        | "File"
                        | "Play"
                        | "ChevronDown"
                        | "Loader"
                ) {
                    return Err(format!("Unsupported Badge icon `{value}`."));
                }
                write!(out, ".icon(gpui_component::IconName::{value})").unwrap();
            }
        }
        "Icon" => {
            if let Some(value) = string("path") {
                write!(out, ".path({})", rust_string(value)).unwrap();
            }
        }
        "Kbd" => {
            if let Some(value) = boolean("appearance") {
                write!(out, ".appearance({value})").unwrap();
            }
        }
        "Label" => {
            if let Some(value) = string("secondary") {
                write!(out, ".secondary({})", rust_string(value)).unwrap();
            }
            if let Some(value) = boolean("masked") {
                write!(out, ".masked({value})").unwrap();
            }
            if let Some(value) = string("highlights") {
                write!(out, ".highlights({})", rust_string(value)).unwrap();
            }
        }
        "Spinner" => {
            if let Some(value) = string("size") {
                let size = match value {
                    "xsmall" => "XSmall",
                    "small" => "Small",
                    "large" => "Large",
                    _ => "Medium",
                };
                write!(out, ".with_size(gpui_component::Size::{size})").unwrap();
            }
            if let Some(value) = component_color(attrs.get("color")) {
                write!(out, ".color(gpui::rgb(0x{value:06x}).into())").unwrap();
            }
            if let Some(value) = string("icon") {
                write!(
                    out,
                    ".icon(gpui_component::Icon::default().path({}))",
                    rust_string(value)
                )
                .unwrap();
            }
        }
        "Tag" => {
            if let Some(value) = string("variant") {
                let variant = match value {
                    "secondary" => "Secondary",
                    "danger" => "Danger",
                    "success" => "Success",
                    "warning" => "Warning",
                    "info" => "Info",
                    _ => "Primary",
                };
                write!(
                    out,
                    ".with_variant(gpui_component::tag::TagVariant::{variant})"
                )
                .unwrap();
            }
        }
        "Skeleton" => {}
        "Textarea" => {
            for key in ["disabled", "readonly"] {
                if let Some(value) = boolean(key) {
                    write!(out, ".{key}({value})").unwrap();
                }
            }
        }
        "Input" => {
            for key in ["disabled", "readonly", "cleanable"] {
                if let Some(value) = boolean(key) {
                    write!(out, ".{key}({value})").unwrap();
                }
            }
        }
        _ => {
            if !attrs.is_empty() {
                return Err(format!(
                    "Cannot export component-specific properties for {name} yet."
                ));
            }
        }
    }
    Ok(())
}

fn write_catalog_shortcuts(node: &Node, out: &mut String) -> Result<(), String> {
    use std::fmt::Write as _;

    let Some(name) = node.props.component_name.as_deref() else {
        return Ok(());
    };
    let Some(spec) = super::component_specs::component_spec(name) else {
        return Ok(());
    };
    for shortcut in &spec.shortcuts {
        if !editable_component_shortcut(name, &shortcut.key)
            || node
                .props
                .component_attributes
                .get(&shortcut.key)
                .and_then(serde_json::Value::as_bool)
                != Some(true)
        {
            continue;
        }
        if shortcut.rust_method.is_empty() {
            return Err(format!(
                "Cannot export `{name}` shortcut `{}` without a Rust builder mapping.",
                shortcut.key
            ));
        }
        write!(out, ".{}()", shortcut.rust_method).unwrap();
    }
    Ok(())
}

fn editable_component_shortcut(name: &str, key: &str) -> bool {
    matches!(
        (name, key),
        ("Skeleton", "secondary")
            | ("Tag", "outline" | "rounded_full")
            | ("Kbd", "outline")
            | ("Badge", "dot")
    )
}

fn component_color(value: Option<&serde_json::Value>) -> Option<u32> {
    value
        .and_then(serde_json::Value::as_u64)
        .and_then(|color| u32::try_from(color).ok())
        .or_else(|| {
            value
                .and_then(serde_json::Value::as_str)
                .and_then(|value| u32::from_str_radix(value.trim_start_matches('#'), 16).ok())
        })
}

fn write_extended_style(node: &Node, out: &mut String) -> Result<(), String> {
    use std::fmt::Write as _;
    let attrs = &node.props.component_attributes;
    for (key, method) in [
        ("min_width", "min_w"),
        ("max_width", "max_w"),
        ("min_height", "min_h"),
        ("max_height", "max_h"),
        ("font_size", "text_size"),
        ("line_height", "line_height"),
        ("border_radius", "rounded"),
    ] {
        if let Some(value) = attrs.get(key).and_then(serde_json::Value::as_f64) {
            write!(out, ".{method}(gpui::px({value}))").unwrap();
        }
    }
    if let Some(value) = attrs.get("font_family").and_then(serde_json::Value::as_str) {
        write!(out, ".font_family({})", rust_string(value)).unwrap();
    }
    if let Some(value) = attrs.get("font_weight").and_then(serde_json::Value::as_f64) {
        write!(out, ".font_weight(gpui::FontWeight({value}))").unwrap();
    }
    match attrs.get("font_style").and_then(serde_json::Value::as_str) {
        Some("italic") => out.push_str(".italic()"),
        Some("normal") => out.push_str(".not_italic()"),
        _ => {}
    }
    match attrs
        .get("text_decoration")
        .and_then(serde_json::Value::as_str)
    {
        Some("underline") => out.push_str(".underline()"),
        Some("line_through") => out.push_str(".line_through()"),
        Some("none") => out.push_str(".text_decoration_none()"),
        _ => {}
    }
    if let Some(value) = attrs.get("text_align").and_then(serde_json::Value::as_str) {
        let variant = match value {
            "center" => "Center",
            "right" => "Right",
            _ => "Left",
        };
        write!(out, ".text_align(gpui::TextAlign::{variant})").unwrap();
    }
    Ok(())
}

fn write_button_attributes(node: &Node, out: &mut String) -> Result<(), String> {
    use std::fmt::Write as _;
    let attrs = &node.props.component_attributes;
    if let Some(value) = attrs.get("variant").and_then(serde_json::Value::as_str) {
        let variant = match value {
            "primary" => Some("Primary"),
            "secondary" => Some("Secondary"),
            "danger" => Some("Danger"),
            "info" => Some("Info"),
            "success" => Some("Success"),
            "warning" => Some("Warning"),
            "ghost" => Some("Ghost"),
            "link" => Some("Link"),
            "text" => Some("Text"),
            "default" => None,
            _ => return Err(format!("Unsupported Button variant `{value}`.")),
        };
        if let Some(variant) = variant {
            write!(
                out,
                ".with_variant(gpui_component::button::ButtonVariant::{variant})"
            )
            .unwrap();
        }
    }
    if let Some(value) = attrs.get("size").and_then(serde_json::Value::as_str) {
        let size = match value {
            "xsmall" => "XSmall",
            "small" => "Small",
            "large" => "Large",
            "medium" => "Medium",
            _ => return Err(format!("Unsupported Button size `{value}`.")),
        };
        write!(out, ".with_size(gpui_component::Size::{size})").unwrap();
    }
    if let Some(value) = attrs.get("rounded").and_then(serde_json::Value::as_str) {
        let rounded = match value {
            "none" => "None",
            "small" => "Small",
            "large" => "Large",
            "medium" => "Medium",
            _ => return Err(format!("Unsupported Button corner preset `{value}`.")),
        };
        write!(
            out,
            ".rounded(gpui_component::button::ButtonRounded::{rounded})"
        )
        .unwrap();
    }
    if attrs.get("outline").and_then(serde_json::Value::as_bool) == Some(true) {
        out.push_str(".outline()");
    }
    if attrs.get("compact").and_then(serde_json::Value::as_bool) == Some(true) {
        out.push_str(".compact()");
    }
    for (key, method) in [
        ("disabled", "disabled"),
        ("loading", "loading"),
        ("selected", "selected"),
        ("tab_stop", "tab_stop"),
        ("dropdown_caret", "dropdown_caret"),
        ("toggled", "toggled"),
    ] {
        if let Some(value) = attrs.get(key).and_then(serde_json::Value::as_bool) {
            write!(out, ".{method}({value})").unwrap();
        }
    }
    for (key, method) in [
        ("tooltip", "tooltip"),
        ("accessibility_label", "accessibility_label"),
        ("accessibility_id", "accessibility_id"),
    ] {
        if let Some(value) = attrs.get(key).and_then(serde_json::Value::as_str) {
            if !value.is_empty() {
                write!(out, ".{method}({})", rust_string(value)).unwrap();
            }
        }
    }
    if let Some(value) = attrs.get("tab_index").and_then(serde_json::Value::as_i64) {
        write!(out, ".tab_index({value})").unwrap();
    }
    if let Some(value) = attrs.get("icon").and_then(serde_json::Value::as_str) {
        let icon = match value {
            "CircleCheck" | "Plus" | "Search" | "Folder" | "File" | "Play" | "ChevronDown" => value,
            _ => return Err(format!("Unsupported Button icon `{value}`.")),
        };
        write!(out, ".icon(gpui_component::IconName::{icon})").unwrap();
    }
    let horizontal = match attrs
        .get("content_align_x")
        .and_then(serde_json::Value::as_str)
    {
        Some("start") => Some("justify_start"),
        Some("center") => Some("justify_center"),
        Some("end") => Some("justify_end"),
        Some("between") => Some("justify_between"),
        _ => None,
    };
    if let Some(method) = horizontal {
        write!(out, ".{method}()").unwrap();
    }
    let vertical = match attrs
        .get("content_align_y")
        .and_then(serde_json::Value::as_str)
    {
        Some("start") => Some("items_start"),
        Some("center") => Some("items_center"),
        Some("end") => Some("items_end"),
        Some("stretch") => Some("items_stretch"),
        _ => None,
    };
    if let Some(method) = vertical {
        write!(out, ".{method}()").unwrap();
    }
    Ok(())
}

fn is_layout_node(node: &Node) -> bool {
    matches!(
        node.component_type,
        ComponentType::Container | ComponentType::Div
    ) || node.props.component_name.as_deref().is_some_and(|name| {
        matches!(
            name,
            "Div" | "GroupBox" | "Form" | "Scrollable" | "Resizable"
        )
    })
}

fn parse_node_expression(
    expression: &syn::Expr,
    hint: Option<&Node>,
    is_root: bool,
) -> Result<Node, String> {
    let calls = method_calls(expression)?;
    let (constructor, constructor_id) = node_constructor(expression)?;
    let element_id = calls
        .iter()
        .find(|(method, _)| *method == "id")
        .and_then(|(_, args)| args.first())
        .and_then(string_literal)
        .or(constructor_id);
    let marker = element_id
        .as_deref()
        .and_then(|id| id.strip_prefix(NODE_ID_PREFIX))
        .map(|marker_json| {
            serde_json::from_str::<NodeMarker>(marker_json)
                .map_err(|error| format!("Invalid Kit Designer node marker: {error}"))
        })
        .transpose()?;
    let hint = hint.and_then(|root| {
        marker
            .as_ref()
            .map(|value| value.id.as_str())
            .or(element_id.as_deref())
            .and_then(|id| find_hint_node(root, id))
            .or_else(|| is_root.then_some(root))
    });
    let component_type = marker
        .as_ref()
        .map(|value| value.component_type.clone())
        .or_else(|| match constructor {
            "Button" => Some(ComponentType::Button),
            "Alert" | "Avatar" | "Input" | "Textarea" | "Checkbox" | "Radio" | "Switch"
            | "Toggle" | "DropdownButton" | "Progress" | "Rating" | "Badge" | "Icon" | "Kbd"
            | "Label" | "Skeleton" | "Spinner" | "Tag" => Some(ComponentType::CatalogComponent),
            _ => None,
        })
        .or_else(|| hint.map(|node| node.component_type.clone()))
        .unwrap_or_else(|| infer_component_type(is_root, element_id.is_some(), &calls));
    let id = marker
        .as_ref()
        .map(|value| value.id.clone())
        .or_else(|| hint.map(|node| node.id.clone()))
        .or(element_id)
        .unwrap_or_default();
    let mut node = hint
        .cloned()
        .unwrap_or_else(|| Node::new(id.clone(), component_type.clone()));
    node.id = id;
    node.component_type = component_type;
    node.props.component_name = marker
        .as_ref()
        .and_then(|value| value.component_name.clone())
        .or_else(|| hint.and_then(|node| node.props.component_name.clone()))
        .or_else(|| {
            matches!(
                constructor,
                "Alert"
                    | "Avatar"
                    | "Input"
                    | "Textarea"
                    | "Checkbox"
                    | "Radio"
                    | "Switch"
                    | "Toggle"
                    | "DropdownButton"
                    | "Progress"
                    | "Rating"
                    | "Badge"
                    | "Icon"
                    | "Kbd"
                    | "Label"
                    | "Skeleton"
                    | "Spinner"
                    | "Tag"
            )
            .then(|| constructor.to_owned())
        });
    node.children.clear();
    node.props.width = None;
    node.props.height = None;
    node.props.padding = None;
    node.props.margin = None;
    node.props.flex_direction = None;
    node.props.justify_content = None;
    node.props.align_items = None;
    node.props.gap = None;
    node.props.bg_color = None;
    node.props.text_color = None;
    node.props.border_width = None;
    node.props.border_color = None;
    node.props.label = None;
    if matches!(node.component_type, ComponentType::Button) {
        node.props.component_attributes.clear();
    }
    let mut layout = false;
    let mut children = Vec::new();
    for (method, args) in &calls {
        match method.to_string().as_str() {
            "w" => node.props.width = args.first().and_then(number_in_call),
            "h" => node.props.height = args.first().and_then(number_in_call),
            "p" => node.props.padding = args.first().and_then(number_in_call),
            "m" => node.props.margin = args.first().and_then(number_in_call),
            "gap" => node.props.gap = args.first().and_then(number_in_call),
            "flex" => layout = true,
            "flex_row" => node.props.flex_direction = Some(FlexDirection::Row),
            "flex_col" => node.props.flex_direction = Some(FlexDirection::Column),
            "justify_start" | "justify_center" | "justify_end" | "justify_between"
                if matches!(node.component_type, ComponentType::Button) =>
            {
                let value = method.to_string().trim_start_matches("justify_").to_owned();
                node.props.component_attributes.insert(
                    "content_align_x".to_owned(),
                    serde_json::Value::String(value),
                );
            }
            "justify_start" => node.props.justify_content = Some(MainAxisAlignment::Start),
            "justify_center" => node.props.justify_content = Some(MainAxisAlignment::Center),
            "justify_end" => node.props.justify_content = Some(MainAxisAlignment::End),
            "justify_between" => node.props.justify_content = Some(MainAxisAlignment::Between),
            "items_start" | "items_center" | "items_end" | "items_stretch"
                if matches!(node.component_type, ComponentType::Button) =>
            {
                let value = method.to_string().trim_start_matches("items_").to_owned();
                node.props.component_attributes.insert(
                    "content_align_y".to_owned(),
                    serde_json::Value::String(value),
                );
            }
            "items_start" => node.props.align_items = Some(CrossAxisAlignment::Start),
            "items_center" => node.props.align_items = Some(CrossAxisAlignment::Center),
            "items_end" => node.props.align_items = Some(CrossAxisAlignment::End),
            "items_stretch" => node.props.align_items = Some(CrossAxisAlignment::Stretch),
            "bg" => node.props.bg_color = args.first().and_then(color_in_call),
            "text_color" => node.props.text_color = args.first().and_then(color_in_call),
            "border_1" => node.props.border_width = Some(1.),
            "border_color" => node.props.border_color = args.first().and_then(color_in_call),
            "min_w" => set_numeric_attribute(&mut node, "min_width", args.first()),
            "max_w" => set_numeric_attribute(&mut node, "max_width", args.first()),
            "min_h" => set_numeric_attribute(&mut node, "min_height", args.first()),
            "max_h" => set_numeric_attribute(&mut node, "max_height", args.first()),
            "text_size" => set_numeric_attribute(&mut node, "font_size", args.first()),
            "line_height" => set_numeric_attribute(&mut node, "line_height", args.first()),
            "font_weight" => set_numeric_attribute(&mut node, "font_weight", args.first()),
            "font_family" => set_string_attribute(&mut node, "font_family", args.first()),
            "text_align" => set_path_attribute(&mut node, "text_align", args.first()),
            "italic" => {
                node.props.component_attributes.insert(
                    "font_style".to_owned(),
                    serde_json::Value::String("italic".to_owned()),
                );
            }
            "not_italic" => {
                node.props.component_attributes.insert(
                    "font_style".to_owned(),
                    serde_json::Value::String("normal".to_owned()),
                );
            }
            "underline" | "line_through" | "text_decoration_none" => {
                let method_name = method.to_string();
                let value = match method_name.as_str() {
                    "text_decoration_none" => "none",
                    other => other,
                };
                node.props.component_attributes.insert(
                    "text_decoration".to_owned(),
                    serde_json::Value::String(value.to_owned()),
                );
            }
            "rounded" => {
                if args.first().and_then(number_in_call).is_some() {
                    set_numeric_attribute(&mut node, "border_radius", args.first());
                } else if let Some(value) = args.first().and_then(path_variant) {
                    node.props.component_attributes.insert(
                        "rounded".to_owned(),
                        serde_json::Value::String(value.to_ascii_lowercase()),
                    );
                }
            }
            "label" if matches!(node.component_type, ComponentType::Button) => {
                node.props.label = args.first().and_then(string_literal);
            }
            "with_variant" => set_path_attribute(&mut node, "variant", args.first()),
            "primary" | "secondary" | "danger" | "info" | "success" | "warning" | "ghost"
            | "link" | "text"
                if matches!(node.component_type, ComponentType::Button) =>
            {
                node.props.component_attributes.insert(
                    "variant".to_owned(),
                    serde_json::Value::String(method.to_string()),
                );
            }
            "with_size" => set_path_attribute(&mut node, "size", args.first()),
            "xsmall" | "small" | "large"
                if matches!(node.component_type, ComponentType::Button) =>
            {
                node.props.component_attributes.insert(
                    "size".to_owned(),
                    serde_json::Value::String(method.to_string()),
                );
            }
            "outline" | "compact" if matches!(node.component_type, ComponentType::Button) => {
                node.props
                    .component_attributes
                    .insert(method.to_string(), serde_json::Value::Bool(true));
            }
            "disabled" | "loading" | "selected" | "tab_stop" | "dropdown_caret" | "toggled"
                if matches!(node.component_type, ComponentType::Button) =>
            {
                set_boolean_attribute(&mut node, &method.to_string(), args.first());
            }
            "tooltip" | "accessibility_label" | "accessibility_id"
                if matches!(node.component_type, ComponentType::Button) =>
            {
                set_string_attribute(&mut node, &method.to_string(), args.first());
            }
            "tooltip"
                if node.props.component_name.as_deref() == Some("Toggle")
                    && matches!(node.component_type, ComponentType::CatalogComponent) =>
            {
                set_string_attribute(&mut node, "tooltip", args.first());
            }
            "tab_index" if matches!(node.component_type, ComponentType::Button) => {
                if let Some(value) = args.first().and_then(number_literal) {
                    node.props
                        .component_attributes
                        .insert("tab_index".to_owned(), serde_json::json!(value as i64));
                }
            }
            "icon" if matches!(node.component_type, ComponentType::Button) => {
                set_path_attribute(&mut node, "icon", args.first());
            }
            "checked" | "disabled" | "readonly" | "cleanable" | "masked" | "appearance"
                if matches!(node.component_type, ComponentType::CatalogComponent) =>
            {
                set_boolean_attribute(&mut node, &method.to_string(), args.first());
            }
            "label" if matches!(node.component_type, ComponentType::CatalogComponent) => {
                set_string_attribute(&mut node, "label", args.first());
            }
            "title" | "name" | "src" | "highlights"
                if matches!(node.component_type, ComponentType::CatalogComponent) =>
            {
                set_string_attribute(&mut node, &method.to_string(), args.first());
            }
            "secondary"
                if node.props.component_name.as_deref() == Some("Label")
                    && matches!(node.component_type, ComponentType::CatalogComponent) =>
            {
                set_string_attribute(&mut node, "secondary", args.first());
            }
            "visible" | "banner"
                if matches!(node.component_type, ComponentType::CatalogComponent) =>
            {
                set_boolean_attribute(&mut node, &method.to_string(), args.first());
            }
            "value"
                if node.props.component_name.as_deref() == Some("Rating")
                    && matches!(node.component_type, ComponentType::CatalogComponent) =>
            {
                if let Some(value) = args.first().and_then(number_in_call) {
                    node.props
                        .component_attributes
                        .insert("value".to_owned(), serde_json::json!(value.max(0.) as u64));
                }
            }
            "value" if matches!(node.component_type, ComponentType::CatalogComponent) => {
                set_numeric_attribute(&mut node, &method.to_string(), args.first());
            }
            "count" if matches!(node.component_type, ComponentType::CatalogComponent) => {
                if let Some(value) = args.first().and_then(number_in_call) {
                    node.props
                        .component_attributes
                        .insert("count".to_owned(), serde_json::json!(value.max(0.) as u64));
                }
            }
            "max"
                if matches!(
                    node.props.component_name.as_deref(),
                    Some("Badge" | "Rating")
                ) && matches!(node.component_type, ComponentType::CatalogComponent) =>
            {
                if let Some(value) = args.first().and_then(number_in_call) {
                    let minimum = if node.props.component_name.as_deref() == Some("Rating") {
                        1.
                    } else {
                        0.
                    };
                    node.props.component_attributes.insert(
                        "max".to_owned(),
                        serde_json::json!(value.max(minimum) as u64),
                    );
                }
            }
            "color"
                if matches!(
                    node.props.component_name.as_deref(),
                    Some("Spinner" | "Badge" | "Rating")
                ) && matches!(node.component_type, ComponentType::CatalogComponent) =>
            {
                if let Some(value) = args.first().and_then(color_in_call) {
                    node.props.component_attributes.insert(
                        "color".to_owned(),
                        serde_json::Value::String(format!("#{value:06X}")),
                    );
                }
            }
            "icon"
                if node.props.component_name.as_deref() == Some("Spinner")
                    && matches!(node.component_type, ComponentType::CatalogComponent) =>
            {
                if let Some(value) = args
                    .first()
                    .and_then(|expression| method_string_argument(expression, "path"))
                {
                    node.props
                        .component_attributes
                        .insert("icon".to_owned(), serde_json::Value::String(value));
                }
            }
            "icon"
                if node.props.component_name.as_deref() == Some("Toggle")
                    && matches!(node.component_type, ComponentType::CatalogComponent) =>
            {
                set_path_attribute(&mut node, "icon", args.first());
            }
            "icon"
                if node.props.component_name.as_deref() == Some("Badge")
                    && matches!(node.component_type, ComponentType::CatalogComponent) =>
            {
                set_path_attribute(&mut node, "icon", args.first());
            }
            "path"
                if node.props.component_name.as_deref() == Some("Icon")
                    && matches!(node.component_type, ComponentType::CatalogComponent) =>
            {
                set_string_attribute(&mut node, "path", args.first());
            }
            "child" => {
                let Some(child) = args.first() else {
                    continue;
                };
                if matches!(node.component_type, ComponentType::Button)
                    && button_label(child).is_some()
                {
                    node.props.label = button_label(child);
                } else if node_constructor(child).is_ok() {
                    let child_hint = element_id_for_expression(child)
                        .and_then(|id| hint.and_then(|parent| find_hint_node(parent, &id)));
                    children.push(parse_node_expression(child, child_hint, false)?);
                } else {
                    node.props.label = Some(string_literal(child).ok_or_else(|| {
                        format!("Unsupported child expression in GPUI node `{}`.", node.id)
                    })?);
                }
            }
            _ => parse_component_shortcut(&mut node, &method.to_string()),
        }
    }
    if matches!(node.component_type, ComponentType::CatalogComponent) {
        if node.props.component_name.as_deref() == Some("Icon")
            && let Some(icon) = constructor_argument(expression, 0).and_then(path_variant)
        {
            node.props
                .component_attributes
                .insert("icon".to_owned(), serde_json::Value::String(icon));
        }
        if node.props.component_name.as_deref() == Some("Label")
            && let Some(label) = constructor_argument(expression, 0).and_then(string_literal)
        {
            node.props
                .component_attributes
                .insert("label".to_owned(), serde_json::Value::String(label));
        }
        if node.props.component_name.as_deref() == Some("Kbd")
            && let Some(keystroke) = constructor_argument(expression, 0)
                .and_then(|value| nested_function_string_argument(value, "parse"))
        {
            node.props
                .component_attributes
                .insert("keystroke".to_owned(), serde_json::Value::String(keystroke));
        }
        if node.props.component_name.as_deref() == Some("Alert") {
            if let Some(variant) = constructor_function_name(expression) {
                if matches!(variant.as_str(), "info" | "success" | "warning" | "error") {
                    node.props
                        .component_attributes
                        .insert("variant".to_owned(), serde_json::Value::String(variant));
                }
            }
            if let Some(message) = constructor_argument(expression, 1).and_then(string_literal) {
                node.props
                    .component_attributes
                    .insert("message".to_owned(), serde_json::Value::String(message));
            }
        }
        let component_name = node
            .props
            .label
            .clone()
            .or_else(|| node.props.component_name.clone());
        node.props.component_name = component_name.clone();
        node.props.label = component_name;
    }
    let _ = layout;
    node.children = children;
    Ok(node)
}

fn set_numeric_attribute(node: &mut Node, key: &str, expression: Option<&syn::Expr>) {
    if let Some(value) = expression.and_then(number_in_call) {
        node.props
            .component_attributes
            .insert(key.to_owned(), serde_json::json!(value));
    }
}

fn set_string_attribute(node: &mut Node, key: &str, expression: Option<&syn::Expr>) {
    if let Some(value) = expression.and_then(string_literal) {
        node.props
            .component_attributes
            .insert(key.to_owned(), serde_json::Value::String(value));
    }
}

fn set_boolean_attribute(node: &mut Node, key: &str, expression: Option<&syn::Expr>) {
    let Some(syn::Expr::Lit(value)) = expression else {
        return;
    };
    if let syn::Lit::Bool(value) = &value.lit {
        node.props
            .component_attributes
            .insert(key.to_owned(), serde_json::Value::Bool(value.value));
    }
}

fn parse_component_shortcut(node: &mut Node, method: &str) {
    if !matches!(node.component_type, ComponentType::CatalogComponent) {
        return;
    }
    let Some(name) = node.props.component_name.as_deref() else {
        return;
    };
    let Some(spec) = super::component_specs::component_spec(name) else {
        return;
    };
    let Some(shortcut) = spec.shortcuts.iter().find(|shortcut| {
        editable_component_shortcut(name, &shortcut.key) && shortcut.rust_method == method
    }) else {
        return;
    };
    let value = shortcut
        .value
        .as_ref()
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(true);
    node.props
        .component_attributes
        .insert(shortcut.key.clone(), serde_json::Value::Bool(value));
}

fn path_variant(expression: &syn::Expr) -> Option<String> {
    let syn::Expr::Path(path) = expression else {
        return None;
    };
    path.path
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
}

fn set_path_attribute(node: &mut Node, key: &str, expression: Option<&syn::Expr>) {
    let Some(value) = expression.and_then(path_variant) else {
        return;
    };
    let value = if key == "icon" {
        value
    } else {
        value.to_ascii_lowercase()
    };
    node.props
        .component_attributes
        .insert(key.to_owned(), serde_json::Value::String(value));
}

fn constructor_function_name(expression: &syn::Expr) -> Option<String> {
    let mut base = expression;
    while let syn::Expr::MethodCall(call) = base {
        base = &call.receiver;
    }
    let syn::Expr::Call(call) = base else {
        return None;
    };
    let syn::Expr::Path(path) = call.func.as_ref() else {
        return None;
    };
    path.path
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
}

fn constructor_argument(expression: &syn::Expr, index: usize) -> Option<&syn::Expr> {
    let mut base = expression;
    while let syn::Expr::MethodCall(call) = base {
        base = &call.receiver;
    }
    let syn::Expr::Call(call) = base else {
        return None;
    };
    call.args.iter().nth(index)
}

fn nested_function_string_argument(expression: &syn::Expr, function: &str) -> Option<String> {
    match expression {
        syn::Expr::Call(call) => {
            if let syn::Expr::Path(path) = call.func.as_ref()
                && path.path.segments.last()?.ident == function
            {
                return call.args.first().and_then(string_literal);
            }
            call.args
                .iter()
                .find_map(|argument| nested_function_string_argument(argument, function))
        }
        syn::Expr::MethodCall(call) => nested_function_string_argument(&call.receiver, function)
            .or_else(|| {
                call.args
                    .iter()
                    .find_map(|argument| nested_function_string_argument(argument, function))
            }),
        syn::Expr::Paren(paren) => nested_function_string_argument(&paren.expr, function),
        syn::Expr::Group(group) => nested_function_string_argument(&group.expr, function),
        _ => None,
    }
}

fn method_string_argument(expression: &syn::Expr, wanted_method: &str) -> Option<String> {
    method_calls(expression)
        .ok()?
        .iter()
        .find_map(|(method, args)| {
            (*method == wanted_method)
                .then(|| args.first().and_then(string_literal))
                .flatten()
        })
}

fn node_constructor(expression: &syn::Expr) -> Result<(&str, Option<String>), String> {
    let mut base = expression;
    while let syn::Expr::MethodCall(call) = base {
        base = &call.receiver;
    }
    let syn::Expr::Call(call) = base else {
        return Err("Expected a GPUI component constructor.".to_owned());
    };
    let syn::Expr::Path(path) = call.func.as_ref() else {
        return Err("Expected a GPUI component path.".to_owned());
    };
    let segments: Vec<_> = path
        .path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    match segments.as_slice() {
        [gpui, div] if gpui == "gpui" && div == "div" => Ok(("div", None)),
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "button"
                && component == "Button"
                && constructor == "new" =>
        {
            Ok(("Button", call.args.first().and_then(string_literal)))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "button"
                && component == "DropdownButton"
                && constructor == "new" =>
        {
            Ok(("DropdownButton", call.args.first().and_then(string_literal)))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "alert"
                && component == "Alert"
                && matches!(
                    constructor.as_str(),
                    "info" | "success" | "warning" | "error" | "new"
                ) =>
        {
            Ok(("Alert", call.args.first().and_then(string_literal)))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "avatar"
                && component == "Avatar"
                && constructor == "new" =>
        {
            Ok(("Avatar", None))
        }
        [gpui_component, component, constructor]
            if gpui_component == "gpui_component"
                && component == "Icon"
                && constructor == "new" =>
        {
            Ok(("Icon", None))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "label"
                && component == "Label"
                && constructor == "new" =>
        {
            Ok(("Label", None))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "kbd"
                && component == "Kbd"
                && constructor == "new" =>
        {
            Ok(("Kbd", None))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "input"
                && component == "Input"
                && constructor == "new" =>
        {
            Ok(("Input", None))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "input"
                && component == "Textarea"
                && constructor == "new" =>
        {
            Ok(("Textarea", None))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "checkbox"
                && component == "Checkbox"
                && constructor == "new" =>
        {
            Ok(("Checkbox", call.args.first().and_then(string_literal)))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "radio"
                && component == "Radio"
                && constructor == "new" =>
        {
            Ok(("Radio", call.args.first().and_then(string_literal)))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "switch"
                && component == "Switch"
                && constructor == "new" =>
        {
            Ok(("Switch", call.args.first().and_then(string_literal)))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "button"
                && component == "Toggle"
                && constructor == "new" =>
        {
            Ok(("Toggle", call.args.first().and_then(string_literal)))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "progress"
                && component == "Progress"
                && constructor == "new" =>
        {
            Ok(("Progress", call.args.first().and_then(string_literal)))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "rating"
                && component == "Rating"
                && constructor == "new" =>
        {
            Ok(("Rating", call.args.first().and_then(string_literal)))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "badge"
                && component == "Badge"
                && constructor == "new" =>
        {
            Ok(("Badge", None))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "skeleton"
                && component == "Skeleton"
                && constructor == "new" =>
        {
            Ok(("Skeleton", None))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "spinner"
                && component == "Spinner"
                && constructor == "new" =>
        {
            Ok(("Spinner", None))
        }
        [gpui_component, module, component, constructor]
            if gpui_component == "gpui_component"
                && module == "tag"
                && component == "Tag"
                && constructor == "new" =>
        {
            Ok(("Tag", None))
        }
        _ => Err(format!(
            "Unsupported GPUI constructor `{}`.",
            segments.join("::")
        )),
    }
}

fn infer_component_type(is_root: bool, has_id: bool, calls: &[MethodCall<'_>]) -> ComponentType {
    if is_root {
        return ComponentType::Container;
    }
    if has_id
        && calls.iter().any(|(method, args)| {
            *method == "child"
                && args
                    .first()
                    .and_then(string_literal)
                    .is_some_and(|value| is_catalog_label(&value))
        })
    {
        return ComponentType::CatalogComponent;
    }
    if calls.iter().any(|(method, _)| *method == "flex") {
        return ComponentType::Div;
    }
    for (method, args) in calls {
        if *method != "child" {
            continue;
        }
        let Some(child) = args.first() else {
            continue;
        };
        if button_label(child).is_some() {
            return ComponentType::Button;
        }
    }
    ComponentType::Text
}

fn is_catalog_label(label: &str) -> bool {
    matches!(
        label,
        "Accordion"
            | "Alert"
            | "Attachment"
            | "Avatar"
            | "Badge"
            | "Bubble"
            | "Calendar"
            | "Carousel"
            | "Checkbox"
            | "Chart"
            | "Collapsible"
            | "Combobox"
            | "Command"
            | "ColorPicker"
            | "DataTable"
            | "DatePicker"
            | "DescriptionList"
            | "Dialog"
            | "Dock"
            | "DropdownButton"
            | "Editor"
            | "Form"
            | "GroupBox"
            | "Icon"
            | "Image"
            | "Input"
            | "Input Field"
            | "Kbd"
            | "Label"
            | "List"
            | "Marker"
            | "Menu"
            | "Message"
            | "MessageScroller"
            | "Notification"
            | "NumberInput"
            | "OtpInput"
            | "Pagination"
            | "Popover"
            | "Progress"
            | "Questionnaire"
            | "Radio"
            | "Rating"
            | "Resizable"
            | "Root"
            | "Scrollable"
            | "Select"
            | "Settings"
            | "Sheet"
            | "Shimmer"
            | "Sidebar"
            | "Skeleton"
            | "Slider"
            | "Spinner"
            | "StatusBar"
            | "Stepper"
            | "Switch"
            | "Tab"
            | "Tabs"
            | "Tag"
            | "TextArea"
            | "Textarea"
            | "TextView"
            | "Theme"
            | "TimeField"
            | "Toggle"
            | "Toolbar"
            | "Tooltip"
            | "Tree"
            | "VirtualList"
    )
}

type MethodCall<'a> = (
    &'a syn::Ident,
    &'a syn::punctuated::Punctuated<syn::Expr, syn::Token![,]>,
);

fn method_calls(expression: &syn::Expr) -> Result<Vec<MethodCall<'_>>, String> {
    let mut current = expression;
    let mut calls = Vec::new();
    while let syn::Expr::MethodCall(call) = current {
        calls.push((&call.method, &call.args));
        current = &call.receiver;
    }
    if !matches!(current, syn::Expr::Call(_)) {
        return Err("Expected a GPUI builder expression.".to_owned());
    }
    calls.reverse();
    Ok(calls)
}

fn element_id_for_expression(expression: &syn::Expr) -> Option<String> {
    let (_, constructor_id) = node_constructor(expression).ok()?;
    method_calls(expression)
        .ok()?
        .iter()
        .find_map(|(method, args)| {
            (*method == "id")
                .then(|| args.first().and_then(string_literal))
                .flatten()
        })
        .or(constructor_id)
}

fn find_hint_node<'a>(root: &'a Node, id: &str) -> Option<&'a Node> {
    if root.id == id {
        return Some(root);
    }
    root.children
        .iter()
        .find_map(|child| find_hint_node(child, id))
}

fn assign_missing_ids(root: &mut Node) {
    use std::collections::HashSet;
    fn collect(node: &Node, ids: &mut HashSet<String>) {
        if !node.id.is_empty() {
            ids.insert(node.id.clone());
        }
        for child in &node.children {
            collect(child, ids);
        }
    }
    fn assign(node: &mut Node, ids: &mut HashSet<String>, next: &mut usize) {
        if node.id.is_empty() {
            loop {
                let candidate = format!("node-{next}");
                *next += 1;
                if ids.insert(candidate.clone()) {
                    node.id = candidate;
                    break;
                }
            }
        }
        for child in &mut node.children {
            assign(child, ids, next);
        }
    }
    if root.id.is_empty() {
        root.id = "root".to_owned();
    }
    let mut ids = HashSet::new();
    collect(root, &mut ids);
    assign(root, &mut ids, &mut 1);
}

fn string_literal(expression: &syn::Expr) -> Option<String> {
    let syn::Expr::Lit(value) = expression else {
        return None;
    };
    let syn::Lit::Str(value) = &value.lit else {
        return None;
    };
    Some(value.value())
}

fn number_in_call(expression: &syn::Expr) -> Option<f32> {
    let syn::Expr::Call(call) = expression else {
        return number_literal(expression);
    };
    call.args.first().and_then(number_in_call)
}

fn number_literal(expression: &syn::Expr) -> Option<f32> {
    match expression {
        syn::Expr::Lit(value) => match &value.lit {
            syn::Lit::Float(value) => value.base10_parse().ok(),
            syn::Lit::Int(value) => value.base10_parse::<f32>().ok(),
            _ => None,
        },
        syn::Expr::Unary(value) if matches!(value.op, syn::UnOp::Neg(_)) => {
            number_literal(&value.expr).map(|value| -value)
        }
        _ => None,
    }
}

fn color_in_call(expression: &syn::Expr) -> Option<u32> {
    if let syn::Expr::MethodCall(call) = expression
        && call.method == "into"
    {
        return color_in_call(&call.receiver);
    }
    let syn::Expr::Call(call) = expression else {
        return None;
    };
    call.args.first().and_then(|expression| match expression {
        syn::Expr::Lit(value) => match &value.lit {
            syn::Lit::Int(value) => value.base10_parse().ok(),
            _ => None,
        },
        _ => None,
    })
}

fn button_label(expression: &syn::Expr) -> Option<String> {
    method_calls(expression)
        .ok()?
        .iter()
        .find_map(|(method, args)| {
            (*method == "label")
                .then(|| args.first().and_then(string_literal))
                .flatten()
        })
}

fn rust_string(value: &str) -> String {
    format!("{:?}", value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(dead_code)]
    fn direct_components_compile() -> impl gpui::IntoElement {
        use gpui::{ParentElement, Styled};
        gpui::div()
            .flex()
            .child(
                gpui_component::button::Button::new("submit")
                    .w(gpui::px(120.))
                    .label("Save"),
            )
            .child(gpui_component::alert::Alert::info("notice", "Saved").w(gpui::px(320.)))
    }

    #[allow(dead_code)]
    fn configured_button_api_compiles() -> impl gpui::IntoElement {
        use gpui::Styled;
        use gpui_component::button::ButtonVariants as _;
        use gpui_component::{Disableable, Selectable, Sizable};
        gpui_component::button::Button::new("configured")
            .label("Save")
            .with_variant(gpui_component::button::ButtonVariant::Warning)
            .with_size(gpui_component::Size::Large)
            .text_align(gpui::TextAlign::Right)
            .text_size(gpui::px(18.))
            .font_weight(gpui::FontWeight::BOLD)
            .italic()
            .underline()
            .line_height(gpui::px(22.))
            .justify_end()
            .items_start()
            .font_family("Inter")
            .rounded(gpui_component::button::ButtonRounded::Large)
            .outline()
            .compact()
            .disabled(true)
            .loading(false)
            .selected(true)
            .tooltip("Save the design")
            .accessibility_label("Save design")
            .accessibility_id("save-design")
            .tab_index(2)
            .tab_stop(true)
            .dropdown_caret(true)
            .toggled(true)
            .icon(gpui_component::IconName::Plus)
    }

    #[allow(dead_code)]
    fn configured_decorative_component_apis_compile() -> impl gpui::IntoElement {
        use gpui::{ParentElement, Styled, rgb};
        use gpui_component::{Disableable, Sizable, Size};
        gpui::div()
            .child(
                gpui_component::skeleton::Skeleton::new()
                    .secondary()
                    .w(gpui::px(180.)),
            )
            .child(
                gpui_component::spinner::Spinner::new()
                    .with_size(Size::Large)
                    .icon(gpui_component::Icon::default().path("icons/loader.svg"))
                    .color(rgb(0x336699).into()),
            )
            .child(
                gpui_component::tag::Tag::new()
                    .with_variant(gpui_component::tag::TagVariant::Warning)
                    .outline()
                    .rounded_full()
                    .child("Design"),
            )
            .child(
                gpui_component::button::Toggle::new("toggle")
                    .label("Bold")
                    .checked(true)
                    .disabled(false)
                    .with_size(Size::Small)
                    .icon(gpui_component::IconName::Plus)
                    .tooltip("Toggle bold formatting"),
            )
    }

    #[allow(dead_code)]
    fn configured_icon_and_label_apis_compile() -> impl gpui::IntoElement {
        use gpui::ParentElement;
        gpui::div()
            .child(
                gpui_component::Icon::new(gpui_component::IconName::Search)
                    .path("icons/search.svg"),
            )
            .child(
                gpui_component::label::Label::new("Status")
                    .secondary("Ready")
                    .masked(false)
                    .highlights("Sta"),
            )
    }

    #[allow(dead_code)]
    fn configured_kbd_api_compiles() -> impl gpui::IntoElement {
        gpui_component::kbd::Kbd::new(gpui::Keystroke::parse("ctrl-k").expect("valid keystroke"))
            .appearance(false)
            .outline()
    }

    #[allow(dead_code)]
    fn configured_badge_api_compiles() -> impl gpui::IntoElement {
        use gpui::rgb;
        use gpui_component::{Sizable, Size};
        gpui_component::badge::Badge::new()
            .count(12)
            .max(99)
            .with_size(Size::Large)
            .color(rgb(0x336699))
            .icon(gpui_component::IconName::Plus)
            .dot()
    }

    #[allow(dead_code)]
    fn configured_rating_api_compiles() -> impl gpui::IntoElement {
        use gpui::rgb;
        use gpui_component::Size;
        gpui_component::rating::Rating::new("rating")
            .max(10)
            .value(8)
            .with_size(Size::Large)
            .disabled(true)
            .color(rgb(0xFFAA00))
    }

    #[allow(dead_code)]
    struct StatefulDesignProbe {
        textarea: gpui::Entity<gpui_component::input::TextareaState>,
    }
    #[allow(dead_code)]
    impl StatefulDesignProbe {
        fn new(window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> Self {
            use gpui::AppContext as _;
            Self {
                textarea: cx.new(|cx| gpui_component::input::TextareaState::new(window, cx)),
            }
        }
    }
    impl gpui::Render for StatefulDesignProbe {
        fn render(
            &mut self,
            _: &mut gpui::Window,
            _: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            use gpui::{ParentElement, Styled};
            gpui::div()
                .child(gpui_component::input::Textarea::new(&self.textarea).w(gpui::px(240.)))
                .child(gpui_component::avatar::Avatar::new().name("Jane Doe"))
        }
    }

    #[test]
    fn generated_expression_tree_round_trips_structure_and_properties() {
        let mut div = Node::new("panel", ComponentType::Div);
        div.props.width = Some(340.);
        div.props.height = Some(252.);
        div.props.flex_direction = Some(FlexDirection::Row);
        div.props.gap = Some(12.);
        let mut text = Node::text("field", "Hello");
        text.props.width = Some(240.);
        div.children.push(text);
        div.children.push(Node::button("submit", "Save"));
        div.children
            .push(Node::catalog_component("notice", "Alert"));
        let design = Node::container("root", vec![div]);

        let source = generate_rust_source(&design).unwrap();
        assert!(!source.contains("kit-designer-schema:"));
        assert!(!source.contains("//"));
        assert!(!source.contains("__kit_designer_node__"));
        assert!(!source.contains(".id("));
        assert_eq!(source.matches("gpui::div()").count(), 3);
        assert!(source.contains("gpui_component::button::Button::new(\"submit\")"));
        assert!(source.contains("gpui_component::alert::Alert::info("));
        let restored = parse_rust_source(&source).unwrap();
        let panel = &restored.children[0];
        assert_eq!(panel.id, "node-1");
        assert_eq!(panel.props.width, Some(340.));
        assert!(matches!(
            panel.props.flex_direction,
            Some(FlexDirection::Row)
        ));
        assert_eq!(panel.children[0].props.label.as_deref(), Some("Hello"));
        assert_eq!(panel.children[1].props.label.as_deref(), Some("Save"));
        assert_eq!(
            panel.children[2].props.component_name.as_deref(),
            Some("Alert")
        );

        // Import follows the GPUI expression itself, not a serialized schema copy.
        let edited_source = source.replace(".w(gpui::px(340))", ".w(gpui::px(510))");
        let edited = parse_rust_source(&edited_source).unwrap();
        assert_eq!(edited.children[0].props.width, Some(510.));
    }

    #[test]
    fn button_properties_are_emitted_and_reverse_parsed_without_metadata() {
        let mut button = Node::button("save", "Save");
        for (key, value) in [
            ("variant", serde_json::json!("warning")),
            ("size", serde_json::json!("large")),
            ("rounded", serde_json::json!("small")),
            ("outline", serde_json::json!(true)),
            ("compact", serde_json::json!(true)),
            ("disabled", serde_json::json!(true)),
            ("loading", serde_json::json!(false)),
            ("selected", serde_json::json!(true)),
            ("tooltip", serde_json::json!("Save the design")),
            ("icon", serde_json::json!("Plus")),
            ("tab_index", serde_json::json!(2)),
            ("tab_stop", serde_json::json!(true)),
            ("dropdown_caret", serde_json::json!(true)),
            ("toggled", serde_json::json!(true)),
            ("font_size", serde_json::json!(18.0)),
            ("font_family", serde_json::json!("Inter")),
            ("text_align", serde_json::json!("right")),
            ("font_weight", serde_json::json!(700)),
            ("font_style", serde_json::json!("italic")),
            ("line_height", serde_json::json!(22.0)),
            ("text_decoration", serde_json::json!("underline")),
            ("content_align_x", serde_json::json!("end")),
            ("content_align_y", serde_json::json!("start")),
        ] {
            button
                .props
                .component_attributes
                .insert(key.to_owned(), value);
        }
        button.props.text_color = Some(0x112233);
        let source = generate_rust_source(&Node::container("root", vec![button])).unwrap();
        for expected in [
            "ButtonVariant::Warning",
            "Size::Large",
            "TextAlign::Right",
            "text_size(gpui::px(18))",
            "font_family(\"Inter\")",
            "FontWeight(700)",
            ".italic()",
            ".underline()",
            ".line_height(gpui::px(22))",
            ".justify_end()",
            ".items_start()",
            ".disabled(true)",
            ".tooltip(\"Save the design\")",
            ".icon(gpui_component::IconName::Plus)",
        ] {
            assert!(
                source.contains(expected),
                "missing {expected} in:\n{source}"
            );
        }
        assert!(!source.contains("kit-designer-schema:"));
        assert!(!source.contains("__kit_designer_node__"));
        assert_eq!(
            source
                .matches("gpui_component::button::Button::new")
                .count(),
            1
        );
        let restored = parse_rust_source(&source).unwrap();
        let button = &restored.children[0];
        assert_eq!(button.props.label.as_deref(), Some("Save"));
        assert_eq!(button.props.text_color, Some(0x112233));
        assert_eq!(button.props.component_attributes["variant"], "warning");
        assert_eq!(button.props.component_attributes["size"], "large");
        assert_eq!(button.props.component_attributes["rounded"], "small");
        assert_eq!(button.props.component_attributes["font_size"], 18.0);
        assert_eq!(button.props.component_attributes["font_weight"], 700.0);
        assert_eq!(button.props.component_attributes["font_style"], "italic");
        assert_eq!(
            button.props.component_attributes["text_decoration"],
            "underline"
        );
        assert_eq!(button.props.component_attributes["text_align"], "right");
        assert_eq!(button.props.component_attributes["content_align_x"], "end");
        assert_eq!(
            button.props.component_attributes["content_align_y"],
            "start"
        );
        assert_eq!(button.props.component_attributes["disabled"], true);
        assert_eq!(button.props.component_attributes["icon"], "Plus");
    }

    #[test]
    fn alert_and_avatar_attributes_round_trip_through_native_builders() {
        let mut alert = Node::catalog_component("alert", "Alert");
        alert.props.component_attributes.extend([
            ("variant".to_owned(), serde_json::json!("warning")),
            (
                "message".to_owned(),
                serde_json::json!("Disk is almost full"),
            ),
            ("title".to_owned(), serde_json::json!("Storage")),
            ("visible".to_owned(), serde_json::json!(true)),
            ("banner".to_owned(), serde_json::json!(true)),
        ]);
        let mut avatar = Node::catalog_component("avatar", "Avatar");
        avatar.props.component_attributes.extend([
            ("name".to_owned(), serde_json::json!("Jane Doe")),
            ("src".to_owned(), serde_json::json!("avatar.png")),
            ("size".to_owned(), serde_json::json!("large")),
        ]);
        let source = generate_rust_source(&Node::container("root", vec![alert, avatar])).unwrap();
        assert!(source.contains("alert::Alert::warning(\"alert\", \"Disk is almost full\")"));
        assert!(source.contains("avatar::Avatar::new()"));
        assert!(source.contains(".name(\"Jane Doe\")"));
        assert!(source.contains(".src(\"avatar.png\")"));
        assert!(source.contains("gpui_component::Size::Large"));
        let restored = parse_rust_source(&source).unwrap();
        assert_eq!(
            restored.children[0].props.component_attributes["variant"],
            "warning"
        );
        assert_eq!(
            restored.children[0].props.component_attributes["message"],
            "Disk is almost full"
        );
        assert_eq!(
            restored.children[0].props.component_attributes["title"],
            "Storage"
        );
        assert_eq!(
            restored.children[1].props.component_attributes["name"],
            "Jane Doe"
        );
        assert_eq!(
            restored.children[1].props.component_attributes["size"],
            "large"
        );
    }

    #[test]
    fn skeleton_spinner_and_tag_properties_round_trip_through_native_builders() {
        let mut skeleton = Node::catalog_component("skeleton", "Skeleton");
        skeleton
            .props
            .component_attributes
            .insert("secondary".to_owned(), serde_json::json!(true));

        let mut spinner = Node::catalog_component("spinner", "Spinner");
        spinner.props.component_attributes.extend([
            ("size".to_owned(), serde_json::json!("large")),
            ("color".to_owned(), serde_json::json!("#336699")),
            ("icon".to_owned(), serde_json::json!("icons/loader.svg")),
        ]);

        let mut tag = Node::catalog_component("tag", "Tag");
        tag.props.component_attributes.extend([
            ("variant".to_owned(), serde_json::json!("warning")),
            ("outline".to_owned(), serde_json::json!(true)),
            ("rounded_full".to_owned(), serde_json::json!(true)),
        ]);

        let source =
            generate_rust_source(&Node::container("root", vec![skeleton, spinner, tag])).unwrap();
        for expected in [
            "gpui_component::skeleton::Skeleton::new().secondary()",
            "gpui_component::spinner::Spinner::new()",
            ".with_size(gpui_component::Size::Large)",
            ".icon(gpui_component::Icon::default().path(\"icons/loader.svg\"))",
            ".color(gpui::rgb(0x336699).into())",
            "gpui_component::tag::Tag::new()",
            "TagVariant::Warning",
            ".outline()",
            ".rounded_full()",
        ] {
            assert!(
                source.contains(expected),
                "missing {expected} in:\n{source}"
            );
        }

        let restored = parse_rust_source(&source).unwrap();
        assert_eq!(
            restored.children[0].props.component_name.as_deref(),
            Some("Skeleton")
        );
        assert_eq!(
            restored.children[0].props.component_attributes["secondary"],
            true
        );
        assert_eq!(
            restored.children[1].props.component_name.as_deref(),
            Some("Spinner")
        );
        assert_eq!(
            restored.children[1].props.component_attributes["size"],
            "large"
        );
        assert_eq!(
            restored.children[1].props.component_attributes["color"],
            "#336699"
        );
        assert_eq!(
            restored.children[1].props.component_attributes["icon"],
            "icons/loader.svg"
        );
        assert_eq!(
            restored.children[2].props.component_name.as_deref(),
            Some("Tag")
        );
        assert_eq!(
            restored.children[2].props.component_attributes["variant"],
            "warning"
        );
        assert_eq!(
            restored.children[2].props.component_attributes["outline"],
            true
        );
        assert_eq!(
            restored.children[2].props.component_attributes["rounded_full"],
            true
        );
    }

    #[test]
    fn icon_and_label_properties_round_trip_through_native_builders() {
        let mut icon = Node::catalog_component("icon", "Icon");
        icon.props.component_attributes.extend([
            ("icon".to_owned(), serde_json::json!("Search")),
            ("path".to_owned(), serde_json::json!("icons/search.svg")),
        ]);

        let mut label = Node::catalog_component("label", "Label");
        label.props.component_attributes.extend([
            ("label".to_owned(), serde_json::json!("Status")),
            ("secondary".to_owned(), serde_json::json!("Ready")),
            ("masked".to_owned(), serde_json::json!(true)),
            ("highlights".to_owned(), serde_json::json!("Sta")),
        ]);

        let source = generate_rust_source(&Node::container("root", vec![icon, label])).unwrap();
        for expected in [
            "gpui_component::Icon::new(gpui_component::IconName::Search)",
            ".path(\"icons/search.svg\")",
            "label::Label::new(\"Status\")",
            ".secondary(\"Ready\")",
            ".masked(true)",
            ".highlights(\"Sta\")",
        ] {
            assert!(
                source.contains(expected),
                "missing {expected} in:\n{source}"
            );
        }

        let restored = parse_rust_source(&source).unwrap();
        assert_eq!(
            restored.children[0].props.component_name.as_deref(),
            Some("Icon")
        );
        assert_eq!(
            restored.children[0].props.component_attributes["icon"],
            "Search"
        );
        assert_eq!(
            restored.children[0].props.component_attributes["path"],
            "icons/search.svg"
        );
        assert_eq!(
            restored.children[1].props.component_name.as_deref(),
            Some("Label")
        );
        assert_eq!(
            restored.children[1].props.component_attributes["label"],
            "Status"
        );
        assert_eq!(
            restored.children[1].props.component_attributes["secondary"],
            "Ready"
        );
        assert_eq!(
            restored.children[1].props.component_attributes["masked"],
            true
        );
        assert_eq!(
            restored.children[1].props.component_attributes["highlights"],
            "Sta"
        );
    }

    #[test]
    fn kbd_properties_round_trip_through_native_builders() {
        let mut kbd = Node::catalog_component("kbd", "Kbd");
        kbd.props.component_attributes.extend([
            ("keystroke".to_owned(), serde_json::json!("ctrl-k")),
            ("appearance".to_owned(), serde_json::json!(false)),
            ("outline".to_owned(), serde_json::json!(true)),
        ]);

        let source = generate_rust_source(&Node::container("root", vec![kbd])).unwrap();
        for expected in [
            "gpui_component::kbd::Kbd::new(",
            "gpui::Keystroke::parse(\"ctrl-k\").expect(\"valid keystroke\")",
            ".appearance(false)",
            ".outline()",
        ] {
            assert!(
                source.contains(expected),
                "missing {expected} in:\n{source}"
            );
        }
        let restored = parse_rust_source(&source).unwrap();
        let restored = &restored.children[0];
        assert_eq!(restored.props.component_name.as_deref(), Some("Kbd"));
        assert_eq!(restored.props.component_attributes["keystroke"], "ctrl-k");
        assert_eq!(restored.props.component_attributes["appearance"], false);
        assert_eq!(restored.props.component_attributes["outline"], true);
    }

    #[test]
    fn rating_properties_round_trip_through_native_builders() {
        let mut rating = Node::catalog_component("rating", "Rating");
        rating.props.component_attributes.extend([
            ("value".to_owned(), serde_json::json!(8)),
            ("max".to_owned(), serde_json::json!(10)),
            ("size".to_owned(), serde_json::json!("large")),
            ("disabled".to_owned(), serde_json::json!(true)),
            ("color".to_owned(), serde_json::json!("#FFAA00")),
        ]);
        let source = generate_rust_source(&Node::container("root", vec![rating])).unwrap();
        for expected in [
            "gpui_component::rating::Rating::new(\"rating\")",
            ".max(10)",
            ".value(8)",
            ".with_size(gpui_component::Size::Large)",
            ".disabled(true)",
            ".color(gpui::rgb(0xffaa00))",
        ] {
            assert!(
                source.contains(expected),
                "missing {expected} in:\n{source}"
            );
        }
        let restored = parse_rust_source(&source).unwrap();
        let restored = &restored.children[0];
        assert_eq!(restored.id, "rating");
        assert_eq!(restored.props.component_name.as_deref(), Some("Rating"));
        assert_eq!(restored.props.component_attributes["value"], 8);
        assert_eq!(restored.props.component_attributes["max"], 10);
        assert_eq!(restored.props.component_attributes["size"], "large");
        assert_eq!(restored.props.component_attributes["disabled"], true);
        assert_eq!(restored.props.component_attributes["color"], "#FFAA00");
    }

    #[test]
    fn toggle_properties_round_trip_through_native_builders() {
        let mut toggle = Node::catalog_component("toggle", "Toggle");
        toggle.props.component_attributes.extend([
            ("label".to_owned(), serde_json::json!("Italic")),
            ("checked".to_owned(), serde_json::json!(true)),
            ("disabled".to_owned(), serde_json::json!(true)),
            ("size".to_owned(), serde_json::json!("large")),
            ("icon".to_owned(), serde_json::json!("Plus")),
            (
                "tooltip".to_owned(),
                serde_json::json!("Toggle italic formatting"),
            ),
        ]);

        let source = generate_rust_source(&Node::container("root", vec![toggle])).unwrap();
        for expected in [
            "gpui_component::button::Toggle::new(\"toggle\")",
            ".label(\"Italic\")",
            ".checked(true)",
            ".disabled(true)",
            ".with_size(gpui_component::Size::Large)",
            ".icon(gpui_component::IconName::Plus)",
            ".tooltip(\"Toggle italic formatting\")",
        ] {
            assert!(
                source.contains(expected),
                "missing {expected} in:\n{source}"
            );
        }

        let restored = parse_rust_source(&source).unwrap();
        let restored = &restored.children[0];
        assert_eq!(restored.id, "toggle");
        assert_eq!(restored.props.component_name.as_deref(), Some("Toggle"));
        assert_eq!(restored.props.component_attributes["label"], "Italic");
        assert_eq!(restored.props.component_attributes["checked"], true);
        assert_eq!(restored.props.component_attributes["disabled"], true);
        assert_eq!(restored.props.component_attributes["size"], "large");
        assert_eq!(restored.props.component_attributes["icon"], "Plus");
        assert_eq!(
            restored.props.component_attributes["tooltip"],
            "Toggle italic formatting"
        );
    }

    #[test]
    fn dropdown_button_uses_its_native_constructor_and_keeps_its_id() {
        let mut dropdown = Node::catalog_component("dropdown", "DropdownButton");
        dropdown.props.width = Some(192.);

        let source = generate_rust_source(&Node::container("root", vec![dropdown])).unwrap();
        assert!(source.contains("gpui_component::button::DropdownButton::new(\"dropdown\")"));
        assert!(source.contains(
            ".button(gpui_component::button::Button::new(\"dropdown-action\").label(\"Options\"))"
        ));

        let restored = parse_rust_source(&source).unwrap();
        let restored = &restored.children[0];
        assert_eq!(restored.id, "dropdown");
        assert_eq!(
            restored.props.component_name.as_deref(),
            Some("DropdownButton")
        );
        assert_eq!(restored.props.width, Some(192.));
    }

    #[test]
    fn pasted_design_source_with_textarea_state_is_importable() {
        let source = r##"use gpui::{ParentElement, Styled};
use gpui_component::{Disableable, Selectable, Sizable};
use gpui_component::button::ButtonVariants as _;
use gpui::AppContext as _;
pub struct Design { textarea_1: gpui::Entity<gpui_component::input::TextareaState> }
impl Design { pub fn new(window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> Self {
    Self { textarea_1: cx.new(|cx| gpui_component::input::TextareaState::new(window, cx).placeholder("Enter text…").default_value("").rows(3)) }
} }
impl gpui::Render for Design { fn render(&mut self, _window: &mut gpui::Window, _cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
    gpui::div().w(gpui::px(480)).h(gpui::px(160)).p(gpui::px(8)).m(gpui::px(0)).gap(gpui::px(12)).flex().flex_col()
        .child(gpui::div().w(gpui::px(371)).h(gpui::px(436)).p(gpui::px(8)).m(gpui::px(0)).gap(gpui::px(12)).font_weight(gpui::FontWeight(400)).flex().flex_col()
            .child(gpui_component::input::Textarea::new(&self.textarea_1).w(gpui::px(240)).h(gpui::px(64)).p(gpui::px(8)).m(gpui::px(0)).gap(gpui::px(12)).font_weight(gpui::FontWeight(400)))
            .child(gpui_component::button::Button::new("node-3").w(gpui::px(120)).h(gpui::px(36)).p(gpui::px(8)).m(gpui::px(0)).gap(gpui::px(12)).font_weight(gpui::FontWeight(400)).label("Button").tab_index(0)))
} }
"##;
        parse_rust_source(source).unwrap_or_else(|error| panic!("{error}"));
    }

    #[test]
    fn basic_stateful_catalog_controls_round_trip_component_properties() {
        let mut checkbox = Node::catalog_component("accept", "Checkbox");
        checkbox.props.component_attributes.extend([
            ("label".to_owned(), serde_json::json!("Accept terms")),
            ("checked".to_owned(), serde_json::json!(true)),
            ("disabled".to_owned(), serde_json::json!(true)),
        ]);
        let mut radio = Node::catalog_component("option", "Radio");
        radio.props.component_attributes.extend([
            ("label".to_owned(), serde_json::json!("Option B")),
            ("checked".to_owned(), serde_json::json!(true)),
            ("disabled".to_owned(), serde_json::json!(false)),
        ]);
        let mut switch = Node::catalog_component("enabled", "Switch");
        switch.props.component_attributes.extend([
            ("label".to_owned(), serde_json::json!("Enabled")),
            ("checked".to_owned(), serde_json::json!(true)),
        ]);
        let mut progress = Node::catalog_component("upload", "Progress");
        progress
            .props
            .component_attributes
            .insert("value".to_owned(), serde_json::json!(42.5));
        let mut badge = Node::catalog_component("unread", "Badge");
        badge.props.component_attributes.extend([
            ("count".to_owned(), serde_json::json!(12)),
            ("max".to_owned(), serde_json::json!(40)),
            ("size".to_owned(), serde_json::json!("large")),
            ("color".to_owned(), serde_json::json!("#336699")),
            ("icon".to_owned(), serde_json::json!("Plus")),
            ("dot".to_owned(), serde_json::json!(true)),
        ]);

        let source = generate_rust_source(&Node::container(
            "root",
            vec![checkbox, radio, switch, progress, badge],
        ))
        .unwrap();
        for constructor in [
            "checkbox::Checkbox::new(\"accept\")",
            "radio::Radio::new(\"option\")",
            "switch::Switch::new(\"enabled\")",
            "progress::Progress::new(\"upload\")",
            "badge::Badge::new()",
        ] {
            assert!(
                source.contains(constructor),
                "missing {constructor}:\n{source}"
            );
        }
        for builder in [
            ".count(12)",
            ".max(40)",
            ".with_size(gpui_component::Size::Large)",
            ".color(gpui::rgb(0x336699))",
            ".icon(gpui_component::IconName::Plus)",
            ".dot()",
        ] {
            assert!(source.contains(builder), "missing {builder}:\n{source}");
        }
        let restored = parse_rust_source(&source).unwrap();
        assert_eq!(
            restored.children[0].props.component_attributes["checked"],
            true
        );
        assert_eq!(
            restored.children[0].props.component_attributes["label"],
            "Accept terms"
        );
        assert_eq!(
            restored.children[1].props.component_attributes["label"],
            "Option B"
        );
        assert_eq!(
            restored.children[2].props.component_attributes["checked"],
            true
        );
        assert_eq!(
            restored.children[3].props.component_attributes["value"],
            42.5
        );
        assert_eq!(restored.children[4].props.component_attributes["count"], 12);
        assert_eq!(restored.children[4].props.component_attributes["max"], 40);
        assert_eq!(
            restored.children[4].props.component_attributes["size"],
            "large"
        );
        assert_eq!(
            restored.children[4].props.component_attributes["color"],
            "#336699"
        );
        assert_eq!(
            restored.children[4].props.component_attributes["icon"],
            "Plus"
        );
        assert_eq!(restored.children[4].props.component_attributes["dot"], true);
    }

    #[test]
    fn stateful_textarea_and_direct_components_round_trip_without_metadata() {
        let mut design = Node::container(
            "root",
            vec![Node::container(
                "panel",
                vec![
                    Node::catalog_component("field", "Textarea"),
                    Node::button("submit", "Save"),
                    Node::catalog_component("notice", "Alert"),
                    Node::catalog_component("portrait", "Avatar"),
                ],
            )],
        );
        design.children[0].children[0].props.width = Some(240.);
        design.children[0].children[0]
            .props
            .component_attributes
            .extend([
                ("placeholder".to_owned(), serde_json::json!("Add a note")),
                ("value".to_owned(), serde_json::json!("Ready for review")),
                ("rows".to_owned(), serde_json::json!(5)),
                ("disabled".to_owned(), serde_json::json!(true)),
                ("readonly".to_owned(), serde_json::json!(false)),
            ]);
        let source = generate_rust_source(&design).unwrap();
        assert!(source.contains("pub struct Design"));
        assert!(source.contains("impl gpui::Render for Design"));
        assert!(source.contains("TextareaState::new(window, cx)"));
        assert!(source.contains(".placeholder(\"Add a note\")"));
        assert!(source.contains(".default_value(\"Ready for review\")"));
        assert!(source.contains(".rows(5)"), "{source}");
        assert!(source.contains(".disabled(true)"));
        assert!(source.contains("Textarea::new(&self.textarea_1)"));
        assert!(source.contains("Avatar::new().name(\"Jane Doe\")"));
        assert!(!source.contains("pub fn design()"));
        assert!(!source.contains("__kit_designer_node__"));
        assert!(!source.contains("//"));
        assert_eq!(source.matches("gpui::div()").count(), 2);
        let restored = parse_rust_source(&source).unwrap();
        let children = &restored.children[0].children;
        assert_eq!(
            children
                .iter()
                .map(|node| node.props.component_name.as_deref())
                .collect::<Vec<_>>(),
            vec![Some("Textarea"), None, Some("Alert"), Some("Avatar")]
        );
        assert_eq!(children[1].props.label.as_deref(), Some("Save"));
        assert_eq!(
            children[0].props.component_attributes["placeholder"],
            "Add a note"
        );
        assert_eq!(
            children[0].props.component_attributes["value"],
            "Ready for review"
        );
        assert_eq!(children[0].props.component_attributes["rows"], 5);
        assert_eq!(children[0].props.component_attributes["disabled"], true);
        let edited = source.replace(".w(gpui::px(240))", ".w(gpui::px(310))");
        assert_eq!(
            parse_rust_source(&edited).unwrap().children[0].children[0]
                .props
                .width,
            Some(310.)
        );
    }

    #[test]
    fn input_state_properties_round_trip_through_public_state_initializers() {
        let mut input = Node::catalog_component("search", "Input");
        input.props.component_attributes.extend([
            ("placeholder".to_owned(), serde_json::json!("Search items")),
            ("value".to_owned(), serde_json::json!("GPUI")),
            ("disabled".to_owned(), serde_json::json!(true)),
            ("readonly".to_owned(), serde_json::json!(false)),
            ("cleanable".to_owned(), serde_json::json!(true)),
        ]);
        let source = generate_rust_source(&Node::container("root", vec![input])).unwrap();
        assert!(source.contains("Entity<gpui_component::input::InputState>"));
        assert!(source.contains("InputState::new(window, cx)"));
        assert!(source.contains(".placeholder(\"Search items\")"));
        assert!(source.contains(".default_value(\"GPUI\")"));
        assert!(source.contains("Input::new(&self.input_1)"), "{source}");
        assert!(source.contains(".disabled(true)"), "{source}");
        assert!(source.contains(".readonly(false)"), "{source}");
        assert!(source.contains(".cleanable(true)"), "{source}");
        let restored = parse_rust_source(&source).unwrap();
        assert_eq!(
            restored.children[0].props.component_name.as_deref(),
            Some("Input")
        );
        assert_eq!(
            restored.children[0].props.component_attributes["placeholder"],
            "Search items"
        );
        assert_eq!(
            restored.children[0].props.component_attributes["value"],
            "GPUI"
        );
        assert_eq!(
            restored.children[0].props.component_attributes["disabled"],
            true
        );
        assert_eq!(
            restored.children[0].props.component_attributes["cleanable"],
            true
        );
    }

    #[test]
    fn plain_text_equal_to_a_component_name_stays_text() {
        let design = Node::container("root", vec![Node::text("title", "Alert")]);
        let source = generate_rust_source(&design).unwrap();
        let restored = parse_rust_source(&source).unwrap();
        assert_eq!(restored.children[0].component_type, ComponentType::Text);
        assert_eq!(restored.children[0].props.label.as_deref(), Some("Alert"));
    }

    #[test]
    fn rejects_unmanaged_or_multiple_public_functions() {
        assert!(parse_rust_source("pub fn design() {}\npub fn other() {}\n").is_err());
    }

    #[test]
    fn imports_legacy_comment_metadata() {
        let source = r#"// kit-designer-schema: {"id":"root","component_type":"container","children":[{"id":"panel","component_type":"div","props":{"width":340.0,"height":252.0},"children":[{"id":"title","component_type":"text","props":{"label":"Old"}}]}]}
pub fn design() -> impl gpui::IntoElement {
    gpui::div().id("root").flex().flex_col()
        .child(gpui::div().id("panel").w(gpui::px(510)).h(gpui::px(252)).flex().flex_col()
            .child(gpui::div().id("title").child("Edited")))
}
"#;
        let restored = parse_rust_source(source).unwrap();
        assert_eq!(restored.id, "root");
        assert_eq!(restored.children[0].props.width, Some(510.));
        assert_eq!(
            restored.children[0].children[0].props.label.as_deref(),
            Some("Edited")
        );
    }

    #[test]
    fn imports_plain_gpui_builder_without_any_schema_comment() {
        let source = r#"/// Generated by Kit Designer.
pub fn design() -> impl gpui::IntoElement {
    gpui::div().id("root").flex().flex_col().child(
        gpui::div()
            .id("node-1")
            .w(gpui::px(510))
            .h(gpui::px(252))
            .flex()
            .flex_col()
            .child(gpui::div().id("node-2").child("Textarea"))
            .child(
                gpui::div()
                    .id("node-3")
                    .child(gpui_component::button::Button::new("node-3").label("Button")),
            ),
    )
}
"#;
        let restored = parse_rust_source(source).unwrap();
        let div = &restored.children[0];
        assert_eq!(div.component_type, ComponentType::Div);
        assert_eq!(div.props.width, Some(510.));
        assert_eq!(
            div.children[0].props.component_name.as_deref(),
            Some("Textarea")
        );
        assert_eq!(div.children[1].component_type, ComponentType::Button);
    }

    #[test]
    fn opens_reported_design_on_windows_sized_main_thread_stack() {
        let source = r#"/// Generated by Kit Designer.
pub fn design() -> impl gpui::IntoElement {
    gpui::div().id("root").flex().flex_col().child(
        gpui::div()
            .id("node-1")
            .w(gpui::px(340))
            .h(gpui::px(252))
            .flex()
            .flex_col()
            .child(gpui::div().id("node-2").child("Textarea"))
            .child(
                gpui::div()
                    .id("node-3")
                    .child(gpui_component::button::Button::new("node-3").label("Button")),
            ),
    )
}
"#;
        std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(move || {
                let design = parse_rust_source(source).expect("plain GPUI source should import");
                assert_eq!(design.children[0].children.len(), 2);
                assert_eq!(design.children[0].props.width, Some(340.));
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
