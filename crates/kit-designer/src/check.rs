use crate::catalog::{ComponentCatalog, catalog};
use gxml_render::GxmlNode;
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Default)]
pub struct CheckReport {
    pub node_count: usize,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl CheckReport {
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Returns whether a canonical tag name is a valid GXML component or structural sub-tag.
pub fn is_known_gxml_tag(canonical_tag: &str, catalog: &ComponentCatalog) -> bool {
    if catalog.components.contains_key(canonical_tag)
        || gxml_render::components::accepts_children(canonical_tag)
    {
        return true;
    }

    matches!(
        canonical_tag,
        "Item"
            | "Option"
            | "Point"
            | "Row"
            | "Col"
            | "Column"
            | "Cell"
            | "Head"
            | "Step"
            | "StepperItem"
            | "SidebarMenuItem"
            | "InputGroupText"
            | "DescriptionItem"
            | "BreadcrumbItem"
            | "MenuItem"
            | "CommandGroup"
            | "CommandItem"
            | "LineChart"
            | "BarChart"
            | "AreaChart"
            | "PieChart"
            | "TabItem"
            | "TabPanel"
            | "Panel"
            | "SettingSection"
            | "SettingPage"
            | "SettingGroup"
            | "SettingItem"
    )
}

fn accepts_declarative_children(canonical_tag: &str, catalog: &ComponentCatalog) -> bool {
    if gxml_render::components::accepts_children(canonical_tag) {
        return true;
    }
    if catalog
        .components
        .get(canonical_tag)
        .is_some_and(|spec| spec.accepts_children)
    {
        return true;
    }
    matches!(
        canonical_tag,
        "Select"
            | "Combobox"
            | "DataTable"
            | "Tree"
            | "List"
            | "Chart"
            | "LineChart"
            | "BarChart"
            | "AreaChart"
            | "PieChart"
            | "Command"
            | "CommandGroup"
            | "DropdownMenu"
            | "ContextMenu"
            | "Tooltip"
            | "Item"
            | "Row"
            | "Cell"
            | "Head"
            | "SidebarMenuItem"
    )
}

/// Validate a GXML source string against the XML parser and `gpui-kit` component catalog.
pub fn check_gxml_str(xml: &str) -> CheckReport {
    let mut report = CheckReport::default();
    let doc = match gxml_render::GxmlDocument::from_str(xml) {
        Ok(doc) => doc,
        Err(err) => {
            report.errors.push(format!("Parse error: {err}"));
            return report;
        }
    };

    let cat = catalog();
    let mut seen_ids = HashSet::new();
    let root_path = doc.root.canonical_tag().to_string();
    walk_node(&doc.root, &root_path, cat, &mut seen_ids, &mut report);
    report
}

/// Validate a `.gxml` file on disk.
pub fn check_gxml_file(path: &Path) -> CheckReport {
    match std::fs::read_to_string(path) {
        Ok(xml) => check_gxml_str(&xml),
        Err(err) => {
            let mut report = CheckReport::default();
            report
                .errors
                .push(format!("Failed to read {}: {err}", path.display()));
            report
        }
    }
}

fn walk_node(
    node: &GxmlNode,
    path: &str,
    cat: &ComponentCatalog,
    seen_ids: &mut HashSet<String>,
    report: &mut CheckReport,
) {
    report.node_count += 1;

    if let Some(id) = node.id() {
        let trimmed = id.trim();
        if trimmed.is_empty() {
            report
                .warnings
                .push(format!("{path}: empty `id` attribute"));
        } else if !seen_ids.insert(trimmed.to_string()) {
            report
                .errors
                .push(format!("{path}: duplicate `id=\"{trimmed}\"`"));
        }
    }

    let canonical = node.canonical_tag();
    if !is_known_gxml_tag(canonical, cat) {
        report
            .errors
            .push(format!("{path}: unknown GXML tag <{}>", node.tag));
    } else if !node.children.is_empty() && !accepts_declarative_children(canonical, cat) {
        report.warnings.push(format!(
            "{path}: <{}> does not accept child elements (found {})",
            node.tag,
            node.children.len()
        ));
    }

    for (idx, child) in node.children.iter().enumerate() {
        let child_path = format!("{path}/{0}[{idx}]", child.tag);
        walk_node(child, &child_path, cat, seen_ids, report);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_gxml_passes_check() {
        let xml = r#"
<Gxml version="1">
  <VStack id="root" p="16" gap="8">
    <Label id="title" text="Hello" />
    <Button id="ok_btn" label="OK" on_click="handle_ok" />
  </VStack>
</Gxml>
"#;
        let report = check_gxml_str(xml);
        assert!(report.is_ok(), "unexpected errors: {:?}", report.errors);
        assert_eq!(report.node_count, 3);
    }

    #[test]
    fn unknown_tag_fails_check() {
        let xml = r#"
<Gxml version="1">
  <VStack>
    <NonExistentWidget label="Oops" />
  </VStack>
</Gxml>
"#;
        let report = check_gxml_str(xml);
        assert!(!report.is_ok());
        assert!(report.errors.iter().any(|e| e.contains("NonExistentWidget")));
    }

    #[test]
    fn duplicate_id_fails_check() {
        let xml = r#"
<Gxml version="1">
  <VStack>
    <Button id="dup" label="A" />
    <Button id="dup" label="B" />
  </VStack>
</Gxml>
"#;
        let report = check_gxml_str(xml);
        assert!(!report.is_ok());
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.contains("duplicate `id=\"dup\"`"))
        );
    }

    #[test]
    fn invalid_xml_fails_check() {
        let xml = "<Gxml><VStack></HStack></Gxml>";
        let report = check_gxml_str(xml);
        assert!(!report.is_ok());
        assert!(report.errors.iter().any(|e| e.contains("Parse error")));
    }
}
