use gxml_render::{GxmlNode, ast::canonical_tag_name};
use gpui_kit::assets::IconName as AssetIconName;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

const COMPONENT_SPECS_JSON: &str = include_str!("../../../assets/component-properties.json");

pub const CATEGORY_ORDER: &[&str] = &[
    "Layout",
    "Basic",
    "Form",
    "Navigation",
    "Feedback",
    "Advanced",
];

#[derive(Debug, Deserialize)]
pub struct ComponentCatalog {
    pub version: u32,
    pub api: String,
    pub components: BTreeMap<String, ComponentSpec>,
}

#[derive(Debug, Deserialize)]
pub struct ComponentSpec {
    pub name: String,
    pub xml_tag: String,
    pub category: String,
    #[serde(rename = "crate")]
    pub crate_name: String,
    pub docs: String,
    pub constructor: String,
    pub available_in_0_12_0: bool,
    pub accepts_children: bool,
    #[serde(default)]
    pub child_tags: Vec<String>,
    pub state_model: String,
    #[serde(default)]
    pub attributes: Vec<PropertyDef>,
    #[serde(default)]
    pub shortcuts: Vec<ShortcutDef>,
    #[serde(default)]
    pub api_attributes: Vec<PropertyDef>,
    #[serde(default)]
    pub callbacks: Vec<CallbackDef>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PropertyDef {
    pub key: String,
    pub label: String,
    #[serde(rename = "type")]
    pub value_type: String,
    #[serde(default)]
    pub default: Option<Value>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub rust: String,
    #[serde(default)]
    pub rust_method: String,
    #[serde(default)]
    pub rust_type: String,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub step: Option<f64>,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub editor: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct ShortcutDef {
    pub key: String,
    pub label: String,
    #[serde(rename = "type", default)]
    pub value_type: String,
    #[serde(default)]
    pub value: Option<Value>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub rust_method: String,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Deserialize)]
pub struct CallbackDef {
    pub method: String,
    #[serde(default)]
    pub description: String,
}

static CATALOG: OnceLock<ComponentCatalog> = OnceLock::new();

/// Returns a dedicated `gpui-kit-assets` icon for every component tag in the catalog.
pub fn component_icon(tag: &str) -> AssetIconName {
    try_component_icon(tag).unwrap_or(AssetIconName::Square)
}

/// Maps known GXML component and structural child tags to explicit `AssetIconName` variants.
pub fn try_component_icon(tag: &str) -> Option<AssetIconName> {
    let icon = match canonical_tag_name(tag).as_ref() {
        // Layout
        "Accordion" | "AccordionItem" => AssetIconName::ChevronsUpDown,
        "Collapsible" => AssetIconName::ChevronDown,
        "DescriptionList" => AssetIconName::List,
        "Div" => AssetIconName::Square,
        "Empty" => AssetIconName::Inbox,
        "GridLayout" => AssetIconName::LayoutGrid,
        "GroupBox" => AssetIconName::Box,
        "HStack" => AssetIconName::Columns2,
        "Resizable" | "ResizablePanel" => AssetIconName::Columns3,
        "Root" => AssetIconName::AppWindow,
        "Scrollable" => AssetIconName::Scroll,
        "Separator" => AssetIconName::Minus,
        "VStack" => AssetIconName::Rows3,
        "Theme" => AssetIconName::PaintBucket,
        "Dock" => AssetIconName::LayoutDashboard,

        // Basic
        "Avatar" => AssetIconName::CircleUser,
        "AvatarGroup" => AssetIconName::Users,
        "Badge" => AssetIconName::Badge,
        "Button" => AssetIconName::MousePointerClick,
        "ButtonGroup" => AssetIconName::RectangleHorizontal,
        "ButtonIcon" => AssetIconName::SquareMousePointer,
        "Clipboard" => AssetIconName::ClipboardCopy,
        "DropdownButton" => AssetIconName::SquareChevronDown,
        "Icon" => AssetIconName::Star,
        "Image" => AssetIconName::Image,
        "Kbd" => AssetIconName::Keyboard,
        "Label" => AssetIconName::Type,
        "Link" => AssetIconName::Link,
        "Progress" => AssetIconName::Gauge,
        "ProgressCircle" => AssetIconName::LoaderCircle,
        "Rating" => AssetIconName::Star,
        "ShimmerText" => AssetIconName::Sparkles,
        "Skeleton" => AssetIconName::RectangleHorizontal,
        "Spinner" => AssetIconName::Loader,
        "Tag" => AssetIconName::Tag,
        "Text" => AssetIconName::TextAlignStart,
        "TextView" => AssetIconName::FileText,
        "Toggle" => AssetIconName::ToggleLeft,
        "ToggleGroup" => AssetIconName::Tags,

        // Form
        "Calendar" => AssetIconName::Calendar,
        "Checkbox" => AssetIconName::SquareCheck,
        "ColorPicker" => AssetIconName::Palette,
        "Combobox" => AssetIconName::ListFilter,
        "DatePicker" => AssetIconName::CalendarDays,
        "Editor" => AssetIconName::FileCode,
        "Field" => AssetIconName::ListChecks,
        "Form" => AssetIconName::ClipboardList,
        "Input" => AssetIconName::TextCursorInput,
        "InputGroup" | "InputGroupAddon" | "InputGroupText" => AssetIconName::Brackets,
        "NumberInput" => AssetIconName::Hash,
        "OtpInput" => AssetIconName::KeyRound,
        "Radio" => AssetIconName::CircleDot,
        "RadioGroup" => AssetIconName::SquareDot,
        "Select" => AssetIconName::ChevronsUpDown,
        "Slider" => AssetIconName::SlidersHorizontal,
        "Switch" => AssetIconName::ToggleRight,
        "Textarea" => AssetIconName::ScrollText,
        "TimeField" => AssetIconName::Clock,

        // Navigation
        "Breadcrumb" | "BreadcrumbItem" => AssetIconName::ChevronsRight,
        "Command" => AssetIconName::Terminal,
        "Menu" | "MenuItem" => AssetIconName::Menu,
        "Pagination" => AssetIconName::Ellipsis,
        "Sidebar" | "SidebarHeader" | "SidebarFooter" | "SidebarGroup" | "SidebarMenu"
        | "SidebarMenuItem" => AssetIconName::PanelLeft,
        "StatusBar" => AssetIconName::PanelBottom,
        "Stepper" | "StepperItem" => AssetIconName::ListOrdered,
        "TabBar" | "Tab" => AssetIconName::NotebookTabs,
        "TitleBar" => AssetIconName::PanelTop,
        "Toolbar" => AssetIconName::Wrench,

        // Feedback / Overlay
        "Alert" => AssetIconName::TriangleAlert,
        "AlertDialog" => AssetIconName::OctagonAlert,
        "Dialog" => AssetIconName::AppWindow,
        "HoverCard" => AssetIconName::SquareStack,
        "LiveRegion" => AssetIconName::BellRing,
        "Marker" => AssetIconName::MapPin,
        "Notification" => AssetIconName::Bell,
        "Popover" | "Sheet" => AssetIconName::PanelRight,
        "Tooltip" => AssetIconName::MessageSquareText,

        // Data / Advanced / Chat
        "Attachment" => AssetIconName::Paperclip,
        "Bubble" => AssetIconName::MessageCircle,
        "Carousel" => AssetIconName::GalleryHorizontal,
        "Chart" | "LineChart" | "BarChart" | "AreaChart" | "PieChart" | "Point" => {
            AssetIconName::ChartBar
        }
        "DataTable" => AssetIconName::Table2,
        "Diff" => AssetIconName::GitCompare,
        "List" | "Item" => AssetIconName::List,
        "Message" => AssetIconName::MessageSquare,
        "MessageScroller" => AssetIconName::MessagesSquare,
        "Questionnaire" => AssetIconName::ClipboardList,
        "Settings" | "SettingSection" | "SettingPage" | "SettingGroup" | "SettingItem" => {
            AssetIconName::Settings
        }
        "Table" | "Column" | "Row" => AssetIconName::Table,
        "Tree" => AssetIconName::FolderTree,
        "VirtualList" => AssetIconName::Rows2,

        _ => return None,
    };
    Some(icon)
}

pub fn catalog() -> &'static ComponentCatalog {
    CATALOG.get_or_init(|| {
        serde_json::from_str(COMPONENT_SPECS_JSON)
            .expect("assets/component-properties.json must be valid JSON")
    })
}

pub fn component_spec(name: &str) -> Option<&'static ComponentSpec> {
    let canonical = gxml_render::ast::canonical_tag_name(name);
    catalog().components.get(canonical)
}

/// Create a starter `GxmlNode` with sensible defaults and sample structural children.
pub fn create_default_node(name: &str) -> GxmlNode {
    let canonical = gxml_render::ast::canonical_tag_name(name);
    let mut node = GxmlNode::new(canonical);

    match canonical {
        "VStack" | "HStack" | "Div" => {
            node.set_attr("gap", "12");
            node.set_attr("p", "12");
            node.set_attr("w", "280");
            node.set_attr("h", "140");
            node.set_attr("border_width", "1");
            node.set_attr("border_color", "$border");
            node.set_attr("rounded", "md");
        }
        "GroupBox" => {
            node.set_attr("title", "Section");
            node.set_attr("w", "320");
        }
        "Scrollable" => {
            node.set_attr("w", "320");
            node.set_attr("h", "200");
            node.set_attr("gap", "8");
        }
        "Collapsible" => {
            node.set_attr("title", "More Details");
            node.set_attr("open", "true");
            node.children.push(GxmlNode::new("Label").with_attr("label", "Collapsible body"));
        }
        "Button" => {
            node.set_attr("label", "Button");
            node.set_attr("variant", "primary");
        }
        "ButtonIcon" => {
            node.set_attr("icon", "Plus");
            node.set_attr("variant", "secondary");
        }
        "ButtonGroup" => {
            node.set_attr("outline", "true");
            node.children.push(GxmlNode::new("Button").with_attr("label", "Left"));
            node.children.push(GxmlNode::new("Button").with_attr("label", "Right"));
        }
        "DropdownButton" => {
            node.set_attr("label", "Actions");
            node.children.push(GxmlNode::new("Item").with_attr("label", "Edit"));
            node.children.push(GxmlNode::new("Item").with_attr("label", "Delete"));
        }
        "Toggle" => {
            node.set_attr("label", "Toggle");
            node.set_attr("variant", "outline");
        }
        "ToggleGroup" => {
            node.set_attr("segmented", "true");
            node.children.push(GxmlNode::new("Toggle").with_attr("label", "Day"));
            node.children.push(GxmlNode::new("Toggle").with_attr("label", "Week"));
        }
        "Label" => node.set_attr("label", "Label"),
        "Text" => node.text = Some("Text".to_owned()),
        "Link" => {
            node.set_attr("label", "Open documentation");
            node.set_attr("href", "https://gpui-kit.com");
        }
        "Icon" => node.set_attr("icon", "Sparkles"),
        "Badge" => node.set_attr("count", "3"),
        "Tag" => {
            node.set_attr("label", "Badge Tag");
            node.set_attr("variant", "info");
        }
        "Kbd" => node.set_attr("keystroke", "cmd-k"),
        "Avatar" => node.set_attr("name", "Alex Morgan"),
        "ShimmerText" => node.set_attr("text", "Generating layout…"),
        "Progress" | "ProgressCircle" => node.set_attr("value", "65"),
        "Rating" => node.set_attr("value", "4"),
        "Clipboard" => {
            node.set_attr("value", "cargo add gpui-kit");
            node.set_attr("label", "Copy command");
        }
        "Checkbox" => node.set_attr("label", "Accept terms"),
        "Switch" => node.set_attr("label", "Enable notifications"),
        "Radio" => node.set_attr("label", "Option A"),
        "RadioGroup" => {
            node.children.push(GxmlNode::new("Radio").with_attr("label", "Option A"));
            node.children.push(GxmlNode::new("Radio").with_attr("label", "Option B"));
        }
        "Slider" => {
            node.set_attr("min", "0");
            node.set_attr("max", "100");
            node.set_attr("value", "50");
        }
        "Input" => {
            node.set_attr("placeholder", "Enter text…");
            node.set_attr("w", "240");
        }
        "Textarea" => {
            node.set_attr("placeholder", "Enter multi-line notes…");
            node.set_attr("rows", "3");
            node.set_attr("w", "280");
        }
        "Editor" => {
            node.set_attr("language", "rust");
            node.set_attr("value", "fn main() {\n    println!(\"gpui-kit\");\n}");
        }
        "NumberInput" => {
            node.set_attr("value", "1");
            node.set_attr("w", "160");
        }
        "OtpInput" => node.set_attr("length", "6"),
        "InputGroup" => {
            node.set_attr("w", "280");
            node.children.push(GxmlNode::new("Text").with_text("https://"));
            node.children.push(GxmlNode::new("Input").with_attr("placeholder", "example.com"));
        }
        "Select" | "Combobox" => {
            node.set_attr("placeholder", "Choose an option…");
            node.set_attr("w", "220");
            node.children
                .push(GxmlNode::new("Item").with_attr("value", "one").with_attr("label", "Option 1"));
            node.children
                .push(GxmlNode::new("Item").with_attr("value", "two").with_attr("label", "Option 2"));
        }
        "Form" => {
            node.set_attr("layout", "vertical");
            node.set_attr("w", "320");
            let mut field = GxmlNode::new("Field").with_attr("label", "Name");
            field.children.push(GxmlNode::new("Input").with_attr("placeholder", "Your name"));
            node.children.push(field);
        }
        "Field" => {
            node.set_attr("label", "Field Label");
            node.children.push(GxmlNode::new("Input").with_attr("placeholder", "Value"));
        }
        "Accordion" => {
            node.set_attr("w", "320");
            let mut item = GxmlNode::new("AccordionItem")
                .with_attr("title", "General")
                .with_attr("open", "true");
            item.children.push(GxmlNode::new("Label").with_attr("label", "Section content"));
            node.children.push(item);
        }
        "TabBar" => {
            node.set_attr("variant", "underline");
            node.set_attr("selected_index", "0");
            node.children.push(GxmlNode::new("Tab").with_attr("label", "Overview"));
            node.children.push(GxmlNode::new("Tab").with_attr("label", "Settings"));
        }
        "Breadcrumb" => {
            node.children.push(GxmlNode::new("BreadcrumbItem").with_attr("label", "Home"));
            node.children.push(GxmlNode::new("BreadcrumbItem").with_attr("label", "Workspace"));
        }
        "Pagination" => {
            node.set_attr("current_page", "1");
            node.set_attr("total_pages", "5");
        }
        "Stepper" => {
            node.set_attr("selected_index", "1");
            node.children.push(GxmlNode::new("StepperItem").with_attr("label", "Step 1"));
            node.children.push(GxmlNode::new("StepperItem").with_attr("label", "Step 2"));
            node.children.push(GxmlNode::new("StepperItem").with_attr("label", "Step 3"));
        }
        "Alert" => {
            node.set_attr("variant", "info");
            node.set_attr("title", "Information");
            node.set_attr("message", "Everything is running smoothly.");
        }
        "LiveRegion" => {
            node.set_attr("text", "Status updated");
        }
        "Empty" => {
            node.set_attr("title", "No Items");
            node.set_attr("description", "Drag components here to get started.");
        }
        "DataTable" => {
            node.children.push(
                GxmlNode::new("Column")
                    .with_attr("key", "name")
                    .with_attr("title", "Name")
                    .with_attr("width", "160"),
            );
            node.children.push(
                GxmlNode::new("Column")
                    .with_attr("key", "role")
                    .with_attr("title", "Role")
                    .with_attr("width", "120"),
            );
            node.children.push(
                GxmlNode::new("Row")
                    .with_attr("name", "Alice")
                    .with_attr("role", "Admin"),
            );
        }
        "List" => {
            node.children.push(GxmlNode::new("Item").with_attr("label", "First Item"));
            node.children.push(GxmlNode::new("Item").with_attr("label", "Second Item"));
        }
        "Tree" => {
            let mut folder = GxmlNode::new("TreeItem")
                .with_attr("id", "src")
                .with_attr("label", "src")
                .with_attr("expanded", "true");
            folder.children.push(
                GxmlNode::new("TreeItem")
                    .with_attr("id", "main")
                    .with_attr("label", "main.rs"),
            );
            node.children.push(folder);
        }
        "Settings" => {
            let mut item = GxmlNode::new("SettingItem")
                .with_attr("title", "Enable notifications")
                .with_attr("kind", "switch")
                .with_attr("value", "true");
            item.set_attr("description", "Show desktop alerts for updates.");
            let mut group = GxmlNode::new("SettingGroup").with_attr("title", "Preferences");
            group.children.push(item);
            let mut page = GxmlNode::new("SettingPage")
                .with_attr("title", "General")
                .with_attr("default_open", "true");
            page.children.push(group);
            node.children.push(page);
        }
        "SettingSection" => {
            node.set_attr("title", "General");
            let mut group = GxmlNode::new("SettingGroup").with_attr("title", "Preferences");
            group.children.push(
                GxmlNode::new("SettingItem")
                    .with_attr("title", "Option")
                    .with_attr("kind", "switch")
                    .with_attr("value", "true"),
            );
            let mut page = GxmlNode::new("SettingPage")
                .with_attr("title", "General")
                .with_attr("default_open", "true");
            page.children.push(group);
            node.children.push(page);
        }
        "SettingPage" => {
            node.set_attr("title", "General");
            let mut group = GxmlNode::new("SettingGroup").with_attr("title", "Preferences");
            group.children.push(
                GxmlNode::new("SettingItem")
                    .with_attr("title", "Option")
                    .with_attr("kind", "switch")
                    .with_attr("value", "true"),
            );
            node.children.push(group);
        }
        "SettingGroup" => {
            node.set_attr("title", "Preferences");
            node.children.push(
                GxmlNode::new("SettingItem")
                    .with_attr("title", "Option")
                    .with_attr("kind", "switch")
                    .with_attr("value", "true"),
            );
        }
        "SettingItem" => {
            node.set_attr("title", "Option");
            node.set_attr("kind", "switch");
            node.set_attr("value", "true");
        }
        "TextView" => {
            node.set_attr("markdown", "### Heading\n\nRich **Markdown** block.");
        }
        "Chart" | "LineChart" | "BarChart" | "AreaChart" | "PieChart" => {
            if node.tag == "Chart" {
                node.set_attr("kind", "line");
            }
            node.children.push(GxmlNode::new("Point").with_attr("x", "Mon").with_attr("y", "24"));
            node.children.push(GxmlNode::new("Point").with_attr("x", "Tue").with_attr("y", "58"));
            node.children.push(GxmlNode::new("Point").with_attr("x", "Wed").with_attr("y", "45"));
            node.children.push(GxmlNode::new("Point").with_attr("x", "Thu").with_attr("y", "82"));
        }
        _ => {}
    }

    node
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopiedAttributes {
    pub source_tag: String,
    pub attrs: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PasteAttrsReport {
    pub applied: Vec<String>,
    pub skipped: Vec<String>,
}

const SHARED_LAYOUT_STYLE_ALIAS_GROUPS: &[&[&str]] = &[
    &["w", "width"],
    &["h", "height"],
    &["min_w", "min_width"],
    &["max_w", "max_width"],
    &["min_h", "min_height"],
    &["max_h", "max_height"],
    &["p", "padding"],
    &["px"],
    &["py"],
    &["pt"],
    &["pb"],
    &["pl"],
    &["pr"],
    &["m", "margin"],
    &["mt"],
    &["mb"],
    &["ml"],
    &["mr"],
    &["gap", "spacing"],
    &["flex_1"],
    &["flex_none"],
    &["flex_shrink_0"],
    &["flex_grow"],
    &["flex_wrap", "wrap"],
    &["flex_direction", "direction"],
    &["justify", "justify_content"],
    &["items", "align_items"],
    &["overflow"],
    &["bg", "bg_color"],
    &["text_color", "color"],
    &["border_width", "border"],
    &["border_color"],
    &["rounded", "border_radius"],
    &["shadow"],
    &["opacity"],
    &["text_size", "font_size"],
    &["font_family"],
    &["font_weight"],
    &["line_height"],
    &["font_style"],
    &["text_decoration"],
    &["text_align"],
];

fn shared_alias_group(key: &str) -> Option<&'static [&'static str]> {
    let lower = key.trim().to_ascii_lowercase();
    SHARED_LAYOUT_STYLE_ALIAS_GROUPS
        .iter()
        .copied()
        .find(|group| group.iter().any(|&alias| alias == lower))
}

/// Captures existing properties, layouts, and style attributes from `node` (excluding `id`).
pub fn capture_node_attrs(node: &GxmlNode) -> CopiedAttributes {
    let attrs = node
        .attrs
        .iter()
        .filter(|a| !a.key.eq_ignore_ascii_case("id") && !a.value.is_empty())
        .map(|a| (a.key.clone(), a.value.clone()))
        .collect();
    CopiedAttributes {
        source_tag: canonical_tag_name(&node.tag).to_owned(),
        attrs,
    }
}

/// Returns `true` if attribute `(key, value)` from `source_tag` can be applied cleanly to `target_tag`.
pub fn attr_matches_target(source_tag: &str, key: &str, value: &str, target_tag: &str) -> bool {
    if key.eq_ignore_ascii_case("id") || value.is_empty() {
        return false;
    }
    if shared_alias_group(key).is_some() {
        return true;
    }
    let src = canonical_tag_name(source_tag);
    let dst = canonical_tag_name(target_tag);
    if src == dst {
        return true;
    }
    let Some(spec) = component_spec(dst) else {
        return false;
    };
    let lower = key.trim().to_ascii_lowercase();
    spec.attributes
        .iter()
        .chain(spec.api_attributes.iter())
        .find(|def| def.key.eq_ignore_ascii_case(&lower))
        .is_some_and(|def| {
            def.options.is_empty()
                || def
                    .options
                    .iter()
                    .any(|opt| opt.eq_ignore_ascii_case(value.trim()))
        })
}

/// Applies all matching attributes from `copied` onto `target`, leaving incompatible attributes untouched.
pub fn apply_matched_attrs(target: &mut GxmlNode, copied: &CopiedAttributes) -> PasteAttrsReport {
    let mut report = PasteAttrsReport::default();
    let target_tag = target.tag.clone();
    for (key, value) in &copied.attrs {
        if attr_matches_target(&copied.source_tag, key, value, &target_tag) {
            if let Some(aliases) = shared_alias_group(key) {
                for &alias in aliases {
                    if !alias.eq_ignore_ascii_case(key) {
                        target.remove_attr(alias);
                    }
                }
            }
            target.set_attr(key, value);
            report.applied.push(key.clone());
        } else {
            report.skipped.push(key.clone());
        }
    }
    report
}
