use super::schema::{ComponentType, CrossAxisAlignment, FlexDirection, MainAxisAlignment, Node};
use serde::{Deserialize, Serialize};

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
    let mut source = String::from(
        "use gpui::{InteractiveElement, ParentElement, Styled};\n\npub fn design() -> impl gpui::IntoElement {\n",
    );
    write_node(root, 1, &mut source)?;
    source.push_str("\n}\n");
    let syntax = syn::parse_file(&source).map_err(|error| error.to_string())?;
    Ok(prettyplease::unparse(&syntax))
}

/// Parses the GPUI expression tree emitted by this editor. Legacy schema comments remain importable.
pub fn parse_rust_source(source: &str) -> Result<Node, String> {
    let file = syn::parse_file(source).map_err(|error| format!("Invalid Rust source: {error}"))?;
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
    if public_functions.len() != 1 || public_functions[0].sig.ident != "design" {
        return Err("Expected exactly one public function named `design`.".to_owned());
    }

    let design_fn = public_functions[0];
    let expression = design_fn
        .block
        .stmts
        .last()
        .and_then(|statement| match statement {
            syn::Stmt::Expr(expression, _) => Some(expression),
            _ => None,
        })
        .ok_or_else(|| {
            "The `design` function has no returned GPUI layout expression.".to_owned()
        })?;

    let parse_error = match parse_node_expression(expression, None) {
        Ok(node) => return Ok(node),
        Err(error) => error,
    };

    // Compatibility with files created before expression-tree import was implemented.
    let legacy_json = source
        .lines()
        .find_map(|line| line.trim().strip_prefix(LEGACY_METADATA_PREFIX))
        .ok_or_else(|| format!("Could not parse the GPUI layout expression: {parse_error}"))?;
    let legacy: Node = serde_json::from_str(legacy_json)
        .map_err(|error| format!("Invalid legacy Kit Designer schema: {error}"))?;
    parse_node_expression(expression, Some(&legacy)).map_err(|error| {
        format!("Could not reverse-parse the legacy GPUI layout expression: {error}")
    })
}

fn write_node(node: &Node, depth: usize, out: &mut String) -> Result<(), String> {
    use std::fmt::Write as _;
    let indent = "    ".repeat(depth);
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
            write!(
                out,
                "{indent}gpui_component::alert::Alert::info({}, \"Your changes have been saved.\")",
                rust_string(&node.id)
            )
            .unwrap();
        }
        _ => write!(out, "{indent}gpui::div().id({})", rust_string(&node.id)).unwrap(),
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
        write!(out, ".label({})", rust_string(display_label)).unwrap();
    } else if matches!(node.component_type, ComponentType::Text)
        || matches!(node.component_type, ComponentType::CatalogComponent)
            && node.props.component_name.as_deref() != Some("Alert")
    {
        // Stateful Kit controls need an owning Entity, which this stateless function
        // cannot create. Their fallback is an ordinary labeled GPUI div, not metadata.
        write!(out, ".child({})", rust_string(display_label)).unwrap();
    }
    for child in &node.children {
        out.push_str("\n.child(\n");
        write_node(child, depth + 1, out)?;
        out.push_str("\n)");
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

fn parse_node_expression(expression: &syn::Expr, hint: Option<&Node>) -> Result<Node, String> {
    let calls = method_calls(expression)?;
    let (constructor, constructor_id) = node_constructor(expression)?;
    let element_id = calls
        .iter()
        .find(|(method, _)| *method == "id")
        .and_then(|(_, args)| args.first())
        .and_then(string_literal)
        .or(constructor_id)
        .ok_or_else(|| "A GPUI node is missing an ID.".to_owned())?;
    let marker = element_id
        .strip_prefix(NODE_ID_PREFIX)
        .map(|marker_json| {
            serde_json::from_str::<NodeMarker>(marker_json)
                .map_err(|error| format!("Invalid Kit Designer node marker: {error}"))
        })
        .transpose()?;
    let hint = hint.and_then(|root| {
        find_hint_node(
            root,
            marker
                .as_ref()
                .map_or(element_id.as_str(), |value| value.id.as_str()),
        )
    });
    let component_type = marker
        .as_ref()
        .map(|value| value.component_type.clone())
        .or_else(|| match constructor {
            "Button" => Some(ComponentType::Button),
            "Alert" => Some(ComponentType::CatalogComponent),
            _ => None,
        })
        .or_else(|| hint.map(|node| node.component_type.clone()))
        .unwrap_or_else(|| infer_component_type(&element_id, &calls));
    let id = marker
        .as_ref()
        .map(|value| value.id.clone())
        .or_else(|| hint.map(|node| node.id.clone()))
        .unwrap_or(element_id);
    let mut node = hint
        .cloned()
        .unwrap_or_else(|| Node::new(id.clone(), component_type.clone()));
    node.id = id;
    node.component_type = component_type;
    node.props.component_name = marker
        .as_ref()
        .and_then(|value| value.component_name.clone())
        .or_else(|| hint.and_then(|node| node.props.component_name.clone()))
        .or_else(|| (constructor == "Alert").then(|| "Alert".to_owned()));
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
            "justify_start" => node.props.justify_content = Some(MainAxisAlignment::Start),
            "justify_center" => node.props.justify_content = Some(MainAxisAlignment::Center),
            "justify_end" => node.props.justify_content = Some(MainAxisAlignment::End),
            "justify_between" => node.props.justify_content = Some(MainAxisAlignment::Between),
            "items_start" => node.props.align_items = Some(CrossAxisAlignment::Start),
            "items_center" => node.props.align_items = Some(CrossAxisAlignment::Center),
            "items_end" => node.props.align_items = Some(CrossAxisAlignment::End),
            "items_stretch" => node.props.align_items = Some(CrossAxisAlignment::Stretch),
            "bg" => node.props.bg_color = args.first().and_then(color_in_call),
            "text_color" => node.props.text_color = args.first().and_then(color_in_call),
            "border_1" => node.props.border_width = Some(1.),
            "border_color" => node.props.border_color = args.first().and_then(color_in_call),
            "label" if matches!(node.component_type, ComponentType::Button) => {
                node.props.label = args.first().and_then(string_literal);
            }
            "child" => {
                let Some(child) = args.first() else {
                    continue;
                };
                if matches!(node.component_type, ComponentType::Button)
                    && button_label(child).is_some()
                {
                    node.props.label = button_label(child);
                } else if let Some(child_id) = element_id_for_expression(child) {
                    let child_hint = hint.and_then(|parent| find_hint_node(parent, &child_id));
                    children.push(parse_node_expression(child, child_hint)?);
                } else {
                    node.props.label = string_literal(child);
                }
            }
            _ => {}
        }
    }
    if matches!(node.component_type, ComponentType::CatalogComponent) {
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
                && module == "alert"
                && component == "Alert"
                && matches!(
                    constructor.as_str(),
                    "info" | "success" | "warning" | "error" | "new"
                ) =>
        {
            Ok(("Alert", call.args.first().and_then(string_literal)))
        }
        _ => Err(format!(
            "Unsupported GPUI constructor `{}`.",
            segments.join("::")
        )),
    }
}

fn infer_component_type(id: &str, calls: &[MethodCall<'_>]) -> ComponentType {
    if id == "root" {
        return ComponentType::Container;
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
        if let Some(label) = string_literal(child) {
            if is_catalog_label(&label) {
                return ComponentType::CatalogComponent;
            }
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
            | "DataTable"
            | "DescriptionList"
            | "Dialog"
            | "Dock"
            | "DropdownButton"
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
            | "Notification"
            | "Pagination"
            | "Popover"
            | "Progress"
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
    call.args.first().and_then(number_literal)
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

    #[test]
    fn generated_expression_tree_round_trips_structure_and_properties() {
        let mut div = Node::new("panel", ComponentType::Div);
        div.props.width = Some(340.);
        div.props.height = Some(252.);
        div.props.flex_direction = Some(FlexDirection::Row);
        div.props.gap = Some(12.);
        let mut textarea = Node::catalog_component("field", "Textarea");
        textarea.props.width = Some(240.);
        div.children.push(textarea);
        div.children.push(Node::button("submit", "Save"));
        let design = Node::container("root", vec![div]);

        let source = generate_rust_source(&design).unwrap();
        assert!(!source.contains("kit-designer-schema:"));
        assert!(!source.contains("//"));
        let restored = parse_rust_source(&source).unwrap();
        let panel = &restored.children[0];
        assert_eq!(panel.id, "panel");
        assert_eq!(panel.props.width, Some(340.));
        assert!(matches!(
            panel.props.flex_direction,
            Some(FlexDirection::Row)
        ));
        assert_eq!(
            panel.children[0].props.component_name.as_deref(),
            Some("Textarea")
        );
        assert_eq!(panel.children[1].props.label.as_deref(), Some("Save"));

        // Import follows the GPUI expression itself, not a serialized schema copy.
        let edited_source = source.replace(".w(gpui::px(340))", ".w(gpui::px(510))");
        let edited = parse_rust_source(&edited_source).unwrap();
        assert_eq!(edited.children[0].props.width, Some(510.));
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
