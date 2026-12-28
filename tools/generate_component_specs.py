"""Generate Kit Designer component metadata JSON from gpui-kit 1.1.0 sources.

The output is checked in under assets/components/ and assets/component-properties.json
and consumed by the designer at runtime. Run with:
    python3 tools/generate_component_specs.py
after updating gpui-kit or adding component metadata.
"""

from __future__ import annotations

import json
import os
import re
import tarfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CARGO_HOME = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
CRATES_CACHE = ROOT / ".cache/crates-io"
COMPONENT_CANDIDATES = sorted((CARGO_HOME / "registry/src").glob("*/gpui-component-1.1.0/src"))
BASE_CANDIDATES = sorted((CARGO_HOME / "registry/src").glob("*/gpui-base-1.1.0/src"))
ASSETS_CANDIDATES = sorted((CARGO_HOME / "registry/src").glob("*/gpui-kit-assets-1.1.0"))


def fetch_crate_src(crate_name: str, version: str = "1.1.0") -> Path:
    dest_root = CRATES_CACHE / f"{crate_name}-{version}"
    src_dir = dest_root / "src"
    if src_dir.exists():
        return src_dir
    CRATES_CACHE.mkdir(parents=True, exist_ok=True)
    url = f"https://crates.io/api/v1/crates/{crate_name}/{version}/download"
    req = urllib.request.Request(url, headers={"User-Agent": "KitDesigner-SpecGen/1.0"})
    archive_path = CRATES_CACHE / f"{crate_name}-{version}.crate"
    with urllib.request.urlopen(req, timeout=30) as resp:
        archive_path.write_bytes(resp.read())
    with tarfile.open(archive_path, "r:gz") as tf:
        tf.extractall(CRATES_CACHE)
    return src_dir


COMPONENT_SRC = (
    COMPONENT_CANDIDATES[0]
    if COMPONENT_CANDIDATES
    else CARGO_HOME / "registry/src/gpui-component-1.1.0/src"
)
BASE_SRC = (
    BASE_CANDIDATES[0]
    if BASE_CANDIDATES
    else CARGO_HOME / "registry/src/gpui-base-1.1.0/src"
)
ASSETS_PKG = ASSETS_CANDIDATES[0] if ASSETS_CANDIDATES else None

OUT_DIR = ROOT / "assets/components"
INDEX = ROOT / "assets/component-properties.json"

GROUPS = {
    "Layout": [
        "Div",
        "VStack",
        "HStack",
        "GroupBox",
        "Collapsible",
        "Scrollable",
        "Resizable",
        "GridLayout",
        "Separator",
        "DescriptionList",
        "Empty",
        "Theme",
        "Root",
    ],
    "Basic": [
        "Button",
        "ButtonGroup",
        "ButtonIcon",
        "DropdownButton",
        "Toggle",
        "ToggleGroup",
        "Label",
        "Text",
        "Link",
        "Icon",
        "Image",
        "Badge",
        "Tag",
        "Kbd",
        "Avatar",
        "AvatarGroup",
        "Spinner",
        "Skeleton",
        "ShimmerText",
        "Progress",
        "ProgressCircle",
        "Rating",
        "Clipboard",
        "Checkbox",
        "Radio",
        "RadioGroup",
        "Switch",
        "Slider",
    ],
    "Form": [
        "Input",
        "Textarea",
        "Editor",
        "NumberInput",
        "OtpInput",
        "InputGroup",
        "Select",
        "Combobox",
        "DatePicker",
        "TimeField",
        "Calendar",
        "ColorPicker",
        "Form",
        "Field",
    ],
    "Navigation": [
        "Accordion",
        "TabBar",
        "Breadcrumb",
        "Pagination",
        "Stepper",
        "Sidebar",
        "Toolbar",
        "TitleBar",
        "StatusBar",
        "Menu",
    ],
    "Feedback": [
        "Alert",
        "Tooltip",
        "Popover",
        "HoverCard",
        "Dialog",
        "AlertDialog",
        "Sheet",
        "Notification",
        "Bubble",
        "Message",
        "MessageScroller",
        "Attachment",
        "Marker",
        "LiveRegion",
    ],
    "Advanced": [
        "Table",
        "DataTable",
        "List",
        "Tree",
        "TextView",
        "LineChart",
        "BarChart",
        "AreaChart",
        "PieChart",
        "Carousel",
        "Command",
        "Diff",
        "Dock",
        "Settings",
        "SettingSection",
        "SettingPage",
        "SettingGroup",
        "SettingItem",
        "Questionnaire",
        "VirtualList",
    ],
}

ALIASES = {
    "Button": ("button/button.rs", "Button"),
    "ButtonGroup": ("button/button_group.rs", "ButtonGroup"),
    "ButtonIcon": ("button/button_icon.rs", "ButtonIcon"),
    "DropdownButton": ("button/dropdown_button.rs", "DropdownButton"),
    "Toggle": ("button/toggle.rs", "Toggle"),
    "ToggleGroup": ("button/toggle.rs", "ToggleGroup"),
    "Avatar": ("avatar/avatar.rs", "Avatar"),
    "AvatarGroup": ("avatar/avatar_group.rs", "AvatarGroup"),
    "Progress": ("progress/progress.rs", "Progress"),
    "ProgressCircle": ("progress/progress_circle.rs", "ProgressCircle"),
    "RadioGroup": ("radio.rs", "RadioGroup"),
    "DatePicker": ("time/date_picker.rs", "DatePicker"),
    "TimeField": ("time/time_field.rs", "TimeField"),
    "Calendar": ("time/calendar.rs", "Calendar"),
    "Table": ("table/table.rs", "Table"),
    "DataTable": ("table/data_table.rs", "DataTable"),
    "TabBar": ("tab/tab_bar.rs", "TabBar"),
    "Form": ("form/form.rs", "Form"),
    "Field": ("form/field.rs", "Field"),
    "Input": ("input/input.rs", "Input"),
    "Textarea": ("input/textarea.rs", "Textarea"),
    "Editor": ("input/editor.rs", "Editor"),
    "NumberInput": ("input/number_input.rs", "NumberInput"),
    "OtpInput": ("input/otp_input.rs", "OtpInput"),
    "InputGroup": ("input/group.rs", "InputGroup"),
    "GroupBox": ("group_box.rs", "GroupBox"),
    "DescriptionList": ("description_list.rs", "DescriptionList"),
    "StatusBar": ("status_bar.rs", "StatusBar"),
    "TitleBar": ("title_bar.rs", "TitleBar"),
    "MessageScroller": ("message_scroller.rs", "MessageScroller"),
    "Questionnaire": ("questionnaire/components.rs", "Questionnaire"),
    "Resizable": ("resizable.rs", "ResizablePanelGroup"),
    "Scrollable": ("scroll/scrollable.rs", "Scrollable"),
    "Dock": ("dock/mod.rs", "DockArea"),
    "Dialog": ("dialog/dialog.rs", "Dialog"),
    "AlertDialog": ("dialog/alert_dialog.rs", "AlertDialog"),
    "Icon": ("icon.rs", "Icon"),
    "Kbd": ("kbd.rs", "Kbd"),
    "Label": ("label.rs", "Label"),
    "Link": ("link.rs", "Link"),
    "Marker": ("marker.rs", "Marker"),
    "LiveRegion": ("live_region.rs", "LiveRegion"),
    "Popover": ("popover.rs", "Popover"),
    "HoverCard": ("hover_card.rs", "HoverCard"),
    "Sheet": ("sheet.rs", "Sheet"),
    "Sidebar": ("sidebar/mod.rs", "Sidebar"),
    "Toolbar": ("toolbar.rs", "Toolbar"),
    "VirtualList": ("virtual_list.rs", "VirtualList"),
    "Command": ("command/command.rs", "Command"),
    "Settings": ("setting/settings.rs", "Settings"),
    "SettingSection": ("setting/settings.rs", "SettingSection"),
    "SettingPage": ("setting/page.rs", "SettingPage"),
    "SettingGroup": ("setting/group.rs", "SettingGroup"),
    "SettingItem": ("setting/item.rs", "SettingItem"),
    "Menu": ("menu/popup_menu.rs", "PopupMenu"),
    "List": ("list/list.rs", "List"),
    "Tree": ("tree.rs", "Tree"),
    "LineChart": ("chart/line_chart.rs", "LineChart"),
    "BarChart": ("chart/bar_chart.rs", "BarChart"),
    "AreaChart": ("chart/area_chart.rs", "AreaChart"),
    "PieChart": ("chart/pie_chart.rs", "PieChart"),
    "Carousel": ("carousel/carousel.rs", "Carousel"),
    "TextView": ("text/compat.rs", "TextView"),
    "ShimmerText": ("shimmer.rs", "ShimmerText"),
    "Stepper": ("stepper/stepper.rs", "Stepper"),
    "Diff": ("diff/mod.rs", "Diff"),
    "GridLayout": ("grid_layout.rs", "GridLayout"),
    "Tooltip": ("tooltip.rs", "Tooltip"),
    "Breadcrumb": ("breadcrumb.rs", "Breadcrumb"),
    "Empty": ("empty.rs", "Empty"),
    "Clipboard": ("clipboard.rs", "Clipboard"),
    "Separator": ("separator.rs", "Separator"),
}

PUBLIC_REEXPORTS = {"Dock", "Resizable", "VirtualList", "GridLayout", "Root", "Theme"}
GPUI_PRIMITIVES = {"Div", "VStack", "HStack", "Text", "Image"}

CONTAINERS = {
    "Div",
    "VStack",
    "HStack",
    "GroupBox",
    "Collapsible",
    "Scrollable",
    "Resizable",
    "GridLayout",
    "Form",
    "Field",
    "Accordion",
    "TabBar",
    "Breadcrumb",
    "Stepper",
    "Sidebar",
    "Toolbar",
    "TitleBar",
    "StatusBar",
    "ButtonGroup",
    "ToggleGroup",
    "RadioGroup",
    "InputGroup",
    "AvatarGroup",
    "DescriptionList",
    "Empty",
    "Table",
    "Dialog",
    "AlertDialog",
    "Popover",
    "HoverCard",
    "Sheet",
    "Notification",
    "Bubble",
    "Message",
    "Root",
    "Theme",
    "Carousel",
    "LineChart",
    "BarChart",
    "AreaChart",
    "PieChart",
    "Settings",
    "SettingSection",
    "SettingPage",
    "SettingGroup",
}

CHILD_TAGS = {
    "Select": ["Item", "Group"],
    "Combobox": ["Item", "Group"],
    "TabBar": ["Tab"],
    "Accordion": ["AccordionItem"],
    "Breadcrumb": ["BreadcrumbItem"],
    "RadioGroup": ["Radio"],
    "ButtonGroup": ["Button"],
    "ToggleGroup": ["Toggle"],
    "InputGroup": ["Input", "Button", "Text", "Icon"],
    "AvatarGroup": ["Avatar"],
    "DescriptionList": ["DescriptionItem"],
    "Stepper": ["StepperItem"],
    "Table": ["TableHeader", "TableBody", "TableFooter", "TableRow", "TableHead", "TableCell", "TableCaption"],
    "DataTable": ["Column", "Row"],
    "List": ["Item"],
    "Tree": ["TreeItem"],
    "Resizable": ["ResizablePanel"],
    "GridLayout": ["GridItem"],
    "Empty": ["EmptyHeader", "EmptyTitle", "EmptyDescription", "EmptyContent"],
    "Form": ["Field"],
    "Popover": ["Trigger", "Content"],
    "HoverCard": ["Trigger", "Content"],
    "Collapsible": ["Trigger", "Content"],
    "StatusBar": ["Left", "Right"],
    "LineChart": ["Point"],
    "BarChart": ["Point"],
    "AreaChart": ["Point"],
    "PieChart": ["Point"],
    "Settings": ["SettingPage", "SettingSection"],
    "SettingSection": ["SettingPage"],
    "SettingPage": ["SettingGroup"],
    "SettingGroup": ["SettingItem"],
}

RETAINED_STATE = {
    "Input",
    "Textarea",
    "Editor",
    "NumberInput",
    "OtpInput",
    "Select",
    "Combobox",
    "Slider",
    "DatePicker",
    "TimeField",
    "Calendar",
    "ColorPicker",
    "Carousel",
    "Command",
    "List",
    "DataTable",
    "Dock",
    "Tree",
    "VirtualList",
    "Diff",
    "GridLayout",
    "MessageScroller",
    "Questionnaire",
}

DEFAULT_ICONS = [
    "CircleCheck",
    "Plus",
    "Search",
    "Folder",
    "File",
    "Play",
    "ChevronDown",
    "ChevronRight",
    "Info",
    "AlertTriangle",
    "Settings",
    "Trash",
    "Copy",
    "Check",
    "X",
    "Loader",
]


def load_icon_names() -> list[str]:
    if ASSETS_PKG is None:
        return DEFAULT_ICONS
    default_file = ASSETS_PKG / "default-icons.txt"
    if not default_file.exists():
        return DEFAULT_ICONS
    names = []
    for line in default_file.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line:
            continue
        stem = Path(line).stem
        variant = "".join(
            part[0].upper() + part[1:].lower()
            for part in re.split(r"[-_.]", stem)
            if part
        )
        if variant:
            names.append(variant)
    return sorted(dict.fromkeys(names)) or DEFAULT_ICONS


ICON_OPTIONS = load_icon_names()

COMMON = [
    {"key": "width", "label": "Width", "type": "string", "default": None, "group": "Layout", "storage": "attribute", "rust": ".w(...)"},
    {"key": "height", "label": "Height", "type": "string", "default": None, "group": "Layout", "storage": "attribute", "rust": ".h(...)"},
    {"key": "min_width", "label": "Min width", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "attribute", "rust": ".min_w(px(value))"},
    {"key": "max_width", "label": "Max width", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "attribute", "rust": ".max_w(px(value))"},
    {"key": "min_height", "label": "Min height", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "attribute", "rust": ".min_h(px(value))"},
    {"key": "max_height", "label": "Max height", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "attribute", "rust": ".max_h(px(value))"},
    {"key": "padding", "label": "Padding", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "attribute", "rust": ".p(px(value))"},
    {"key": "margin", "label": "Margin", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "attribute", "rust": ".m(px(value))"},
    {"key": "gap", "label": "Gap", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "attribute", "rust": ".gap(px(value))"},
    {"key": "flex_direction", "label": "Flex direction", "type": "enum", "default": None, "options": ["col", "row"], "group": "Layout", "storage": "attribute", "rust": ".flex_col() / .flex_row()"},
    {"key": "justify", "label": "Justify content", "type": "enum", "default": None, "options": ["start", "center", "end", "between", "around"], "group": "Layout", "storage": "attribute", "rust": ".justify_*()"},
    {"key": "items", "label": "Align items", "type": "enum", "default": None, "options": ["start", "center", "end", "stretch"], "group": "Layout", "storage": "attribute", "rust": ".items_*()"},
    {"key": "flex_1", "label": "Flex grow (flex_1)", "type": "boolean", "default": False, "group": "Layout", "storage": "attribute", "rust": ".flex_1()"},
    {"key": "font_size", "label": "Font size", "type": "number", "default": None, "unit": "px", "group": "Typography", "storage": "attribute", "rust": ".text_size(px(value))"},
    {"key": "font_family", "label": "Font family", "type": "string", "default": None, "group": "Typography", "storage": "attribute", "rust": ".font_family(value)"},
    {"key": "font_weight", "label": "Font weight", "type": "number", "default": None, "min": 100, "max": 900, "step": 100, "group": "Typography", "storage": "attribute", "rust": ".font_weight(FontWeight(value))"},
    {"key": "font_style", "label": "Font style", "type": "enum", "default": "normal", "options": ["normal", "italic"], "group": "Typography", "storage": "attribute", "rust": ".italic() / .not_italic()"},
    {"key": "text_decoration", "label": "Text decoration", "type": "enum", "default": "none", "options": ["none", "underline", "line_through"], "group": "Typography", "storage": "attribute", "rust": ".underline() / .line_through()"},
    {"key": "text_align", "label": "Text alignment", "type": "enum", "default": "left", "options": ["left", "center", "right"], "group": "Typography", "storage": "attribute", "rust": ".text_align(...)"},
    {"key": "text_color", "label": "Text color", "type": "color", "default": None, "group": "Style", "storage": "attribute", "rust": ".text_color(color)"},
    {"key": "bg_color", "label": "Background", "type": "color", "default": None, "group": "Style", "storage": "attribute", "rust": ".bg(color)"},
    {"key": "border_width", "label": "Border width", "type": "number", "default": None, "unit": "px", "group": "Style", "storage": "attribute", "rust": ".border(px(value))"},
    {"key": "border_color", "label": "Border color", "type": "color", "default": None, "group": "Style", "storage": "attribute", "rust": ".border_color(color)"},
    {"key": "border_radius", "label": "Border radius", "type": "number", "default": None, "unit": "px", "group": "Style", "storage": "attribute", "rust": ".rounded(px(value))"},
    {"key": "opacity", "label": "Opacity", "type": "number", "default": None, "min": 0.0, "max": 1.0, "step": 0.05, "group": "Style", "storage": "attribute", "rust": ".opacity(value)"},
    {"key": "shadow", "label": "Shadow", "type": "enum", "default": None, "options": ["none", "sm", "md", "lg"], "group": "Style", "storage": "attribute", "rust": ".shadow_*()"},
]

SPECIAL_ATTRIBUTES = {
    "Text": [
        {"key": "text", "label": "Text content", "type": "string", "default": "Text", "group": "Content", "storage": "attribute", "rust": ".child(value)"},
    ],
    "Image": [
        {"key": "src", "label": "Image source / path", "type": "string", "default": "", "group": "Content", "storage": "attribute", "rust": "img(src)"},
    ],
    "Button": [
        {"key": "label", "label": "Label", "type": "string", "default": "Button", "group": "Content", "storage": "attribute", "rust": ".label(value)"},
        {"key": "variant", "label": "Variant", "type": "enum", "default": "default", "options": ["default", "primary", "secondary", "danger", "info", "success", "warning", "ghost", "link", "text"], "group": "Appearance", "storage": "attribute", "rust": ".with_variant(ButtonVariant::...)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(Size::...)"},
        {"key": "outline", "label": "Outline", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".outline()"},
        {"key": "rounded", "label": "Button corners", "type": "enum", "default": "medium", "options": ["none", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".rounded(ButtonRounded::...)"},
        {"key": "compact", "label": "Compact", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".compact()"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "loading", "label": "Loading", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".loading(value)"},
        {"key": "selected", "label": "Selected", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".selected(value)"},
        {"key": "dropdown_caret", "label": "Dropdown caret", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".dropdown_caret(value)"},
        {"key": "tooltip", "label": "Tooltip", "type": "string", "default": None, "group": "Behavior", "storage": "attribute", "rust": ".tooltip(value)"},
        {"key": "icon", "label": "Icon", "type": "enum", "default": None, "options": ICON_OPTIONS, "group": "Content", "storage": "attribute", "rust": ".icon(IconName::...)"},
        {"key": "on_click", "label": "On click handler", "type": "string", "default": None, "group": "Events", "storage": "attribute", "rust": ".on_click(...)"},
    ],
    "ButtonGroup": [
        {"key": "layout", "label": "Orientation", "type": "enum", "default": "horizontal", "options": ["horizontal", "vertical"], "group": "Appearance", "storage": "attribute", "rust": ".layout(...)"},
        {"key": "outline", "label": "Outline", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".outline()"},
        {"key": "compact", "label": "Compact", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".compact()"},
        {"key": "multiple", "label": "Multiple selection", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".multiple(value)"},
    ],
    "ButtonIcon": [
        {"key": "icon", "label": "Icon", "type": "enum", "default": "Plus", "options": ICON_OPTIONS, "group": "Content", "storage": "attribute", "rust": "ButtonIcon::new(...)"},
        {"key": "variant", "label": "Variant", "type": "enum", "default": "default", "options": ["default", "primary", "secondary", "danger", "ghost"], "group": "Appearance", "storage": "attribute", "rust": ".with_variant(...)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "on_click", "label": "On click handler", "type": "string", "default": None, "group": "Events", "storage": "attribute", "rust": ".on_click(...)"},
    ],
    "DropdownButton": [
        {"key": "label", "label": "Label", "type": "string", "default": "Actions", "group": "Content", "storage": "attribute", "rust": ".button(Button::new(...).label(value))"},
        {"key": "variant", "label": "Variant", "type": "enum", "default": "default", "options": ["default", "primary", "secondary", "danger", "ghost"], "group": "Appearance", "storage": "attribute", "rust": ".with_variant(...)"},
        {"key": "outline", "label": "Outline", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".outline()"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
    ],
    "Link": [
        {"key": "label", "label": "Label", "type": "string", "default": "Learn more", "group": "Content", "storage": "attribute", "rust": ".child(value)"},
        {"key": "href", "label": "URL (href)", "type": "string", "default": "https://gpui-kit.com", "group": "Content", "storage": "attribute", "rust": ".href(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "on_click", "label": "On click handler", "type": "string", "default": None, "group": "Events", "storage": "attribute", "rust": ".on_click(...)"},
    ],
    "Clipboard": [
        {"key": "value", "label": "Copy value", "type": "string", "default": "cargo add gpui-kit", "group": "Content", "storage": "attribute", "rust": ".value(value)"},
        {"key": "label", "label": "Label", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": ".label(value)"},
        {"key": "tooltip", "label": "Tooltip", "type": "string", "default": "Copy", "group": "Behavior", "storage": "attribute", "rust": ".tooltip(value)"},
    ],
    "Alert": [
        {"key": "title", "label": "Title", "type": "string", "default": "Notice", "group": "Content", "storage": "attribute", "rust": ".title(value)"},
        {"key": "message", "label": "Message", "type": "string", "default": "Your changes have been saved.", "group": "Content", "storage": "attribute", "rust": "Alert::new(id, value)"},
        {"key": "variant", "label": "Variant", "type": "enum", "default": "info", "options": ["default", "info", "success", "warning", "error"], "group": "Appearance", "storage": "attribute", "rust": ".with_variant(AlertVariant::...)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "banner", "label": "Banner", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".banner()"},
        {"key": "visible", "label": "Visible", "type": "boolean", "default": True, "group": "Behavior", "storage": "attribute", "rust": ".visible(value)"},
    ],
    "Avatar": [
        {"key": "name", "label": "Name / initials", "type": "string", "default": "Jane Doe", "group": "Content", "storage": "attribute", "rust": ".name(value)"},
        {"key": "src", "label": "Image source", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": ".src(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
    ],
    "Checkbox": [
        {"key": "label", "label": "Label", "type": "string", "default": "Accept terms", "group": "Content", "storage": "attribute", "rust": ".label(value)"},
        {"key": "checked", "label": "Checked", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".checked(value)"},
        {"key": "indeterminate", "label": "Indeterminate", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".indeterminate(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "on_change", "label": "On change handler", "type": "string", "default": None, "group": "Events", "storage": "attribute", "rust": ".on_change(...)"},
    ],
    "Badge": [
        {"key": "count", "label": "Count", "type": "integer", "default": 3, "group": "Content", "storage": "attribute", "rust": ".count(value)"},
        {"key": "max", "label": "Max count", "type": "integer", "default": 99, "min": 0, "group": "Content", "storage": "attribute", "rust": ".max(value)"},
        {"key": "dot", "label": "Dot only", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".dot()"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "color", "label": "Badge color", "type": "color", "default": None, "group": "Appearance", "storage": "attribute", "rust": ".color(...)"},
        {"key": "icon", "label": "Icon", "type": "enum", "default": None, "options": ICON_OPTIONS, "group": "Content", "storage": "attribute", "rust": ".icon(IconName::...)"},
    ],
    "Rating": [
        {"key": "value", "label": "Rating", "type": "integer", "default": 4, "min": 0, "group": "Content", "storage": "attribute", "rust": ".value(value)"},
        {"key": "max", "label": "Max stars", "type": "integer", "default": 5, "min": 1, "group": "Content", "storage": "attribute", "rust": ".max(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "color", "label": "Active color", "type": "color", "default": None, "group": "Appearance", "storage": "attribute", "rust": ".color(...)"},
        {"key": "on_click", "label": "On click handler", "type": "string", "default": None, "group": "Events", "storage": "attribute", "rust": ".on_click(...)"},
    ],
    "Progress": [
        {"key": "value", "label": "Value (%)", "type": "number", "default": 68, "min": 0, "max": 100, "step": 1, "unit": "%", "group": "Content", "storage": "attribute", "rust": ".value(value)"},
        {"key": "loading", "label": "Indeterminate loading", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".loading(value)"},
        {"key": "color", "label": "Bar color", "type": "color", "default": None, "group": "Appearance", "storage": "attribute", "rust": ".color(...)"},
    ],
    "ProgressCircle": [
        {"key": "value", "label": "Value (%)", "type": "number", "default": 68, "min": 0, "max": 100, "step": 1, "unit": "%", "group": "Content", "storage": "attribute", "rust": ".value(value)"},
        {"key": "loading", "label": "Indeterminate loading", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".loading(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "color", "label": "Color", "type": "color", "default": None, "group": "Appearance", "storage": "attribute", "rust": ".color(...)"},
    ],
    "Switch": [
        {"key": "label", "label": "Label", "type": "string", "default": "Enabled", "group": "Content", "storage": "attribute", "rust": ".label(value)"},
        {"key": "label_side", "label": "Label side", "type": "enum", "default": "right", "options": ["left", "right"], "group": "Appearance", "storage": "attribute", "rust": ".label_side(Side::...)"},
        {"key": "checked", "label": "Checked", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".checked(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "on_change", "label": "On change handler", "type": "string", "default": None, "group": "Events", "storage": "attribute", "rust": ".on_change(...)"},
    ],
    "Toggle": [
        {"key": "label", "label": "Label", "type": "string", "default": "Bold", "group": "Content", "storage": "attribute", "rust": ".label(value)"},
        {"key": "checked", "label": "Pressed", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".checked(value)"},
        {"key": "variant", "label": "Variant", "type": "enum", "default": "ghost", "options": ["ghost", "outline"], "group": "Appearance", "storage": "attribute", "rust": ".with_variant(ToggleVariant::...)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "icon", "label": "Icon", "type": "enum", "default": None, "options": ICON_OPTIONS, "group": "Content", "storage": "attribute", "rust": ".icon(IconName::...)"},
        {"key": "tooltip", "label": "Tooltip", "type": "string", "default": None, "group": "Behavior", "storage": "attribute", "rust": ".tooltip(value)"},
    ],
    "ToggleGroup": [
        {"key": "single", "label": "Single select", "type": "boolean", "default": True, "group": "Behavior", "storage": "attribute", "rust": ".single(value)"},
        {"key": "segmented", "label": "Segmented style", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".segmented(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
    ],
    "Radio": [
        {"key": "label", "label": "Label", "type": "string", "default": "Option A", "group": "Content", "storage": "attribute", "rust": ".label(value)"},
        {"key": "checked", "label": "Checked", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".checked(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
    ],
    "RadioGroup": [
        {"key": "layout", "label": "Orientation", "type": "enum", "default": "vertical", "options": ["vertical", "horizontal"], "group": "Layout", "storage": "attribute", "rust": ".layout(...)"},
        {"key": "selected_index", "label": "Selected index", "type": "integer", "default": 0, "min": 0, "group": "Behavior", "storage": "attribute", "rust": ".selected_index(Some(value))"},
        {"key": "on_click", "label": "On change handler", "type": "string", "default": None, "group": "Events", "storage": "attribute", "rust": ".on_click(...)"},
    ],
    "Slider": [
        {"key": "min", "label": "Min", "type": "number", "default": 0, "group": "Content", "storage": "attribute", "rust": "SliderState::min(value)"},
        {"key": "max", "label": "Max", "type": "number", "default": 100, "group": "Content", "storage": "attribute", "rust": "SliderState::max(value)"},
        {"key": "step", "label": "Step", "type": "number", "default": 1, "group": "Content", "storage": "attribute", "rust": "SliderState::step(value)"},
        {"key": "value", "label": "Default value", "type": "number", "default": 50, "group": "Content", "storage": "attribute", "rust": "SliderState::default_value(value)"},
        {"key": "axis", "label": "Orientation", "type": "enum", "default": "horizontal", "options": ["horizontal", "vertical"], "group": "Layout", "storage": "attribute", "rust": ".horizontal() / .vertical()"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
    ],
    "Input": [
        {"key": "placeholder", "label": "Placeholder", "type": "string", "default": "Enter text…", "group": "Content", "storage": "attribute", "rust": "InputState::placeholder(value)"},
        {"key": "value", "label": "Default value", "type": "string", "default": "", "group": "Content", "storage": "attribute", "rust": "InputState::default_value(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "cleanable", "label": "Clear button", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".cleanable(value)"},
        {"key": "mask_toggle", "label": "Password mask toggle", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".mask_toggle()"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "appearance", "label": "Show frame", "type": "boolean", "default": True, "group": "Appearance", "storage": "attribute", "rust": ".appearance(value)"},
        {"key": "on_change", "label": "On change handler", "type": "string", "default": None, "group": "Events", "storage": "attribute", "rust": "subscribe(InputEvent::Change)"},
    ],
    "Textarea": [
        {"key": "placeholder", "label": "Placeholder", "type": "string", "default": "Enter text…", "group": "Content", "storage": "attribute", "rust": "TextareaState::placeholder(value)"},
        {"key": "value", "label": "Default value", "type": "string", "default": "", "group": "Content", "storage": "attribute", "rust": "TextareaState::default_value(value)"},
        {"key": "rows", "label": "Rows", "type": "integer", "default": 4, "min": 1, "max": 30, "group": "Layout", "storage": "attribute", "rust": "TextareaState::rows(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "readonly", "label": "Read only", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".readonly(value)"},
    ],
    "Editor": [
        {"key": "value", "label": "Default code/text", "type": "string", "default": "// code", "group": "Content", "storage": "attribute", "rust": "EditorState::default_value(value)"},
        {"key": "language", "label": "Language", "type": "string", "default": "rust", "group": "Content", "storage": "attribute", "rust": "EditorState::language(value)"},
        {"key": "line_number", "label": "Show line numbers", "type": "boolean", "default": True, "group": "Appearance", "storage": "attribute", "rust": "EditorState::line_number(value)"},
    ],
    "NumberInput": [
        {"key": "placeholder", "label": "Placeholder", "type": "string", "default": "0", "group": "Content", "storage": "attribute", "rust": "InputState::placeholder(value)"},
        {"key": "value", "label": "Default value", "type": "string", "default": "0", "group": "Content", "storage": "attribute", "rust": "InputState::default_value(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
    ],
    "OtpInput": [
        {"key": "length", "label": "Digits", "type": "integer", "default": 6, "min": 2, "max": 12, "group": "Content", "storage": "attribute", "rust": "OtpState::new(length, window, cx)"},
        {"key": "value", "label": "Default value", "type": "string", "default": "", "group": "Content", "storage": "attribute", "rust": "OtpState::default_value(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
    ],
    "Select": [
        {"key": "placeholder", "label": "Placeholder", "type": "string", "default": "Select an option…", "group": "Content", "storage": "attribute", "rust": ".placeholder(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "cleanable", "label": "Clearable", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".cleanable(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "on_select", "label": "On select handler", "type": "string", "default": None, "group": "Events", "storage": "attribute", "rust": "subscribe(SelectEvent::Confirm)"},
    ],
    "Combobox": [
        {"key": "placeholder", "label": "Placeholder", "type": "string", "default": "Search or select…", "group": "Content", "storage": "attribute", "rust": ".placeholder(value)"},
        {"key": "search_placeholder", "label": "Search placeholder", "type": "string", "default": "Search…", "group": "Content", "storage": "attribute", "rust": ".search_placeholder(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
    ],
    "Spinner": [
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "color", "label": "Color", "type": "color", "default": None, "group": "Appearance", "storage": "attribute", "rust": ".color(...)"},
        {"key": "icon", "label": "Icon", "type": "enum", "default": None, "options": ICON_OPTIONS, "group": "Content", "storage": "attribute", "rust": ".icon(IconName::...)"},
    ],
    "Skeleton": [
        {"key": "secondary", "label": "Secondary tone", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".secondary()"},
    ],
    "ShimmerText": [
        {"key": "text", "label": "Text", "type": "string", "default": "Thinking…", "group": "Content", "storage": "attribute", "rust": "ShimmerText::new(value)"},
        {"key": "reverse", "label": "Reverse", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".reverse(value)"},
    ],
    "Tag": [
        {"key": "label", "label": "Label", "type": "string", "default": "Tag", "group": "Content", "storage": "attribute", "rust": ".child(value)"},
        {"key": "variant", "label": "Variant", "type": "enum", "default": "primary", "options": ["primary", "secondary", "danger", "success", "warning", "info"], "group": "Appearance", "storage": "attribute", "rust": ".with_variant(TagVariant::...)"},
        {"key": "outline", "label": "Outline", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".outline()"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
    ],
    "Label": [
        {"key": "label", "label": "Text", "type": "string", "default": "Label", "group": "Content", "storage": "attribute", "rust": "Label::new(value)"},
        {"key": "secondary", "label": "Secondary text", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": ".secondary(value)"},
        {"key": "masked", "label": "Masked", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".masked(value)"},
        {"key": "highlights", "label": "Highlight text", "type": "string", "default": None, "group": "Appearance", "storage": "attribute", "rust": ".highlights(value)"},
        {"key": "selectable", "label": "Selectable", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".selectable(value)"},
    ],
    "Icon": [
        {"key": "icon", "label": "Icon name", "type": "enum", "default": "CircleCheck", "options": ICON_OPTIONS, "group": "Content", "storage": "attribute", "rust": "Icon::new(IconName::...)"},
        {"key": "path", "label": "Asset path", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": ".path(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
    ],
    "Kbd": [
        {"key": "keystroke", "label": "Keystroke", "type": "string", "default": "cmd-s", "group": "Content", "storage": "attribute", "rust": "Kbd::new(Keystroke::parse(value)?)"},
        {"key": "label", "label": "Label", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": "Kbd::label(value)"},
        {"key": "appearance", "label": "Keycap frame", "type": "boolean", "default": True, "group": "Appearance", "storage": "attribute", "rust": ".appearance(value)"},
        {"key": "outline", "label": "Outline", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".outline(value)"},
    ],
    "Separator": [
        {"key": "orientation", "label": "Orientation", "type": "enum", "default": "horizontal", "options": ["horizontal", "vertical"], "group": "Layout", "storage": "attribute", "rust": "Separator::horizontal() / ::vertical()"},
        {"key": "dashed", "label": "Dashed", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".dashed()"},
        {"key": "label", "label": "Label", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": ".label(value)"},
        {"key": "color", "label": "Line color", "type": "color", "default": None, "group": "Appearance", "storage": "attribute", "rust": ".color(...)"},
    ],
    "GroupBox": [
        {"key": "title", "label": "Title", "type": "string", "default": "Group", "group": "Content", "storage": "attribute", "rust": ".title(value)"},
        {"key": "variant", "label": "Variant", "type": "enum", "default": "normal", "options": ["normal", "outline", "fill"], "group": "Appearance", "storage": "attribute", "rust": ".with_variant(...)"},
    ],
    "TabBar": [
        {"key": "variant", "label": "Variant", "type": "enum", "default": "tab", "options": ["tab", "pill", "outline", "segmented", "underline", "folder"], "group": "Appearance", "storage": "attribute", "rust": ".with_variant(TabVariant::...)"},
        {"key": "selected_index", "label": "Selected index", "type": "integer", "default": 0, "min": 0, "group": "Behavior", "storage": "attribute", "rust": ".selected_index(Some(value))"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "menu", "label": "Overflow menu", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".menu(value)"},
        {"key": "on_reorder", "label": "On reorder handler", "type": "string", "default": None, "group": "Events", "storage": "attribute", "rust": ".on_reorder(...)"},
    ],
    "Accordion": [
        {"key": "multiple", "label": "Allow multiple open", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".multiple(value)"},
        {"key": "bordered", "label": "Bordered", "type": "boolean", "default": True, "group": "Appearance", "storage": "attribute", "rust": ".bordered(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
    ],
    "Collapsible": [
        {"key": "title", "label": "Summary / title", "type": "string", "default": "Details", "group": "Content", "storage": "attribute", "rust": "..."},
        {"key": "open", "label": "Open", "type": "boolean", "default": True, "group": "Behavior", "storage": "attribute", "rust": ".open(value)"},
    ],
    "Empty": [
        {"key": "title", "label": "Title", "type": "string", "default": "Nothing here yet", "group": "Content", "storage": "attribute", "rust": "EmptyTitle::new(value)"},
        {"key": "description", "label": "Description", "type": "string", "default": "Add items or adjust your filters.", "group": "Content", "storage": "attribute", "rust": "EmptyDescription::new(value)"},
        {"key": "icon", "label": "Icon", "type": "enum", "default": "Inbox", "options": ICON_OPTIONS, "group": "Content", "storage": "attribute", "rust": "EmptyMedia::new()"},
    ],
    "Form": [
        {"key": "layout", "label": "Layout", "type": "enum", "default": "vertical", "options": ["vertical", "horizontal"], "group": "Layout", "storage": "attribute", "rust": ".vertical() / .horizontal()"},
        {"key": "columns", "label": "Columns", "type": "integer", "default": 1, "min": 1, "max": 6, "group": "Layout", "storage": "attribute", "rust": ".columns(value)"},
    ],
    "Field": [
        {"key": "label", "label": "Field label", "type": "string", "default": "Field", "group": "Content", "storage": "attribute", "rust": ".label(value)"},
        {"key": "description", "label": "Helper text", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": ".description(value)"},
        {"key": "required", "label": "Required", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".required(value)"},
    ],
    "Pagination": [
        {"key": "current_page", "label": "Current page", "type": "integer", "default": 1, "min": 1, "group": "Content", "storage": "attribute", "rust": ".current_page(value)"},
        {"key": "total_pages", "label": "Total pages", "type": "integer", "default": 10, "min": 1, "group": "Content", "storage": "attribute", "rust": ".total_pages(value)"},
        {"key": "compact", "label": "Compact", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".compact()"},
    ],
    "Stepper": [
        {"key": "selected_index", "label": "Active step", "type": "integer", "default": 0, "min": 0, "group": "Behavior", "storage": "attribute", "rust": ".selected_index(value)"},
        {"key": "layout", "label": "Orientation", "type": "enum", "default": "horizontal", "options": ["horizontal", "vertical"], "group": "Layout", "storage": "attribute", "rust": ".layout(...)"},
        {"key": "text_center", "label": "Center labels", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".text_center(value)"},
    ],
    "TextView": [
        {"key": "markdown", "label": "Markdown text", "type": "string", "default": "# Heading\n\nRich **markdown** content.", "group": "Content", "storage": "attribute", "rust": "TextView::markdown(id, value)"},
        {"key": "selectable", "label": "Selectable", "type": "boolean", "default": True, "group": "Behavior", "storage": "attribute", "rust": ".selectable(value)"},
    ],
    "TitleBar": [
        {"key": "title", "label": "Window title", "type": "string", "default": "Application", "group": "Content", "storage": "attribute", "rust": ".child(value)"},
        {"key": "window_controls", "label": "Window controls", "type": "boolean", "default": True, "group": "Appearance", "storage": "attribute", "rust": ".window_controls(value)"},
    ],
    "Sidebar": [
        {"key": "side", "label": "Side", "type": "enum", "default": "left", "options": ["left", "right"], "group": "Layout", "storage": "attribute", "rust": ".side(Side::...)"},
        {"key": "collapsed", "label": "Collapsed", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".collapsed(value)"},
        {"key": "collapsible", "label": "Collapsible", "type": "boolean", "default": True, "group": "Behavior", "storage": "attribute", "rust": ".collapsible(value)"},
    ],
    "LineChart": [
        {"key": "color", "label": "Stroke color", "type": "color", "default": None, "group": "Component", "storage": "attribute", "rust_method": "stroke"},
        {"key": "curve", "label": "Curve", "type": "enum", "default": "linear", "options": ["linear", "natural", "step_after"], "group": "Component", "storage": "attribute", "rust_method": "curve"},
        {"key": "dot", "label": "Show dots", "type": "boolean", "default": False, "group": "Component", "storage": "attribute", "rust_method": "dot"},
        {"key": "x_axis", "label": "X axis", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "x_axis"},
        {"key": "y_axis", "label": "Y axis", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "y_axis"},
        {"key": "grid", "label": "Show grid", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "grid"},
        {"key": "grid_dashed", "label": "Dashed grid", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "grid_dashed"},
        {"key": "tick_margin", "label": "Tick margin", "type": "number", "default": 1, "group": "Component", "storage": "attribute", "rust_method": "tick_margin"},
        {"key": "interactive", "label": "Interactive", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "interactive"},
    ],
    "BarChart": [
        {"key": "color", "label": "Fill color", "type": "color", "default": None, "group": "Component", "storage": "attribute", "rust_method": "fill"},
        {"key": "label_axis", "label": "Label axis", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "label_axis"},
        {"key": "value_axis", "label": "Value axis", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "value_axis"},
        {"key": "grid", "label": "Show grid", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "grid"},
        {"key": "grid_dashed", "label": "Dashed grid", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "grid_dashed"},
        {"key": "tick_margin", "label": "Tick margin", "type": "number", "default": 1, "group": "Component", "storage": "attribute", "rust_method": "tick_margin"},
        {"key": "padding_inner", "label": "Inner padding", "type": "number", "default": None, "group": "Component", "storage": "attribute", "rust_method": "padding_inner"},
        {"key": "padding_outer", "label": "Outer padding", "type": "number", "default": None, "group": "Component", "storage": "attribute", "rust_method": "padding_outer"},
        {"key": "min_length", "label": "Min bar length", "type": "number", "default": None, "group": "Component", "storage": "attribute", "rust_method": "min_length"},
        {"key": "interactive", "label": "Interactive", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "interactive"},
    ],
    "AreaChart": [
        {"key": "color", "label": "Stroke color", "type": "color", "default": None, "group": "Component", "storage": "attribute", "rust_method": "stroke"},
        {"key": "fill", "label": "Fill color", "type": "color", "default": None, "group": "Component", "storage": "attribute", "rust_method": "fill"},
        {"key": "curve", "label": "Curve", "type": "enum", "default": "linear", "options": ["linear", "natural", "step_after"], "group": "Component", "storage": "attribute", "rust_method": "curve"},
        {"key": "x_axis", "label": "X axis", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "x_axis"},
        {"key": "y_axis", "label": "Y axis", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "y_axis"},
        {"key": "grid", "label": "Show grid", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "grid"},
        {"key": "grid_dashed", "label": "Dashed grid", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "grid_dashed"},
        {"key": "tick_margin", "label": "Tick margin", "type": "number", "default": 1, "group": "Component", "storage": "attribute", "rust_method": "tick_margin"},
        {"key": "interactive", "label": "Interactive", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "interactive"},
    ],
    "PieChart": [
        {"key": "color", "label": "Slice color", "type": "color", "default": None, "group": "Component", "storage": "attribute", "rust_method": "color"},
        {"key": "inner_radius", "label": "Inner radius", "type": "number", "default": None, "group": "Component", "storage": "attribute", "rust_method": "inner_radius"},
        {"key": "outer_radius", "label": "Outer radius", "type": "number", "default": None, "group": "Component", "storage": "attribute", "rust_method": "outer_radius"},
        {"key": "pad_angle", "label": "Pad angle", "type": "number", "default": None, "group": "Component", "storage": "attribute", "rust_method": "pad_angle"},
        {"key": "label_gap", "label": "Label gap", "type": "number", "default": None, "group": "Component", "storage": "attribute", "rust_method": "label_gap"},
        {"key": "interactive", "label": "Interactive", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "interactive"},
    ],
    "ColorPicker": [
        {"key": "value", "label": "Value", "type": "color", "default": None, "group": "Component", "storage": "attribute", "rust_method": "default_value"},
        {"key": "label", "label": "Label", "type": "string", "default": None, "group": "Component", "storage": "attribute", "rust_method": "label"},
        {"key": "icon", "label": "Icon", "type": "icon", "default": None, "group": "Component", "storage": "attribute", "rust_method": "icon"},
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Component", "storage": "attribute", "rust_method": "with_size"},
        {"key": "anchor", "label": "Anchor", "type": "enum", "default": "top_left", "options": ["top_left", "top_right", "bottom_left", "bottom_right"], "group": "Component", "storage": "attribute", "rust_method": "anchor"},
        {"key": "featured_colors", "label": "Featured colors", "type": "string", "default": None, "group": "Component", "storage": "attribute", "rust_method": "featured_colors"},
    ],
    "AlertDialog": [
        {"key": "title", "label": "Title", "type": "string", "default": "Are you sure?", "group": "Component", "storage": "attribute", "rust_method": "title"},
        {"key": "description", "label": "Description", "type": "string", "default": None, "group": "Component", "storage": "attribute", "rust_method": "description"},
        {"key": "trigger", "label": "Trigger label", "type": "string", "default": "Delete…", "group": "Component", "storage": "attribute", "rust_method": "trigger"},
        {"key": "icon", "label": "Icon", "type": "icon", "default": None, "group": "Component", "storage": "attribute", "rust_method": "icon"},
        {"key": "ok_text", "label": "OK text", "type": "string", "default": "OK", "group": "Component", "storage": "attribute", "rust_method": "ok_text"},
        {"key": "ok_variant", "label": "OK variant", "type": "enum", "default": "primary", "options": ["primary", "secondary", "danger", "warning", "success", "info", "ghost", "link", "text"], "group": "Component", "storage": "attribute", "rust_method": "ok_variant"},
        {"key": "cancel_text", "label": "Cancel text", "type": "string", "default": "Cancel", "group": "Component", "storage": "attribute", "rust_method": "cancel_text"},
        {"key": "show_cancel", "label": "Show cancel", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "show_cancel"},
        {"key": "close_button", "label": "Close button", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "close_button"},
        {"key": "keyboard", "label": "Escape to close", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "keyboard"},
        {"key": "centered", "label": "Centered", "type": "boolean", "default": False, "group": "Component", "storage": "attribute", "rust_method": "centered"},
        {"key": "confirm", "label": "Confirm mode", "type": "boolean", "default": False, "group": "Component", "storage": "attribute", "rust_method": "confirm"},
    ],
    "Attachment": [
        {"key": "title", "label": "Title", "type": "string", "default": "design.gxml", "group": "Component", "storage": "attribute", "rust_method": "content"},
        {"key": "description", "label": "Description", "type": "string", "default": "4.2 KB", "group": "Component", "storage": "attribute", "rust_method": "content"},
        {"key": "status", "label": "Status", "type": "enum", "default": "complete", "options": ["pending", "uploading", "processing", "complete", "failed"], "group": "Component", "storage": "attribute", "rust_method": "status"},
        {"key": "progress", "label": "Progress", "type": "number", "default": None, "group": "Component", "storage": "attribute", "rust_method": "progress"},
        {"key": "tooltip", "label": "Tooltip", "type": "string", "default": None, "group": "Component", "storage": "attribute", "rust_method": "tooltip"},
        {"key": "axis", "label": "Axis", "type": "enum", "default": "horizontal", "options": ["horizontal", "vertical"], "group": "Component", "storage": "attribute", "rust_method": "axis"},
    ],
    "LiveRegion": [
        {"key": "text", "label": "Announcement text", "type": "string", "default": "Status updated", "group": "Content", "storage": "attribute", "rust": "LiveRegion::new(id, value)"},
        {"key": "assertive", "label": "Assertive", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".assertive()"},
    ],
    "Command": [
        {"key": "placeholder", "label": "Placeholder", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": ".placeholder(value)"},
        {"key": "aria_label", "label": "Aria label", "type": "string", "default": None, "group": "Behavior", "storage": "attribute", "rust": ".aria_label(value)"},
    ],
    "Diff": [
        {"key": "sticky_header", "label": "Sticky header", "type": "boolean", "default": True, "group": "Behavior", "storage": "attribute", "rust": ".sticky_header(value)"},
        {"key": "horizontal_scrollbar_mode", "label": "H scrollbar mode", "type": "enum", "default": "scrolling", "options": ["scrolling", "hover", "always"], "group": "Appearance", "storage": "attribute", "rust": ".horizontal_scrollbar_mode(ScrollbarMode::...)"},
    ],
    "Settings": [
        {"key": "sidebar_width", "label": "Sidebar width", "type": "number", "default": 220, "group": "Component", "storage": "attribute", "rust_method": "sidebar_width"},
        {"key": "group_variant", "label": "Group variant", "type": "enum", "default": "outline", "options": ["normal", "outline", "fill"], "group": "Component", "storage": "attribute", "rust_method": "with_group_variant"},
    ],
    "SettingSection": [
        {"key": "title", "label": "Heading", "type": "string", "default": "Section", "group": "Content", "storage": "attribute", "rust": "SettingSection::new(value)"},
    ],
    "SettingPage": [
        {"key": "title", "label": "Title", "type": "string", "default": "General", "group": "Component", "storage": "attribute", "rust_method": "title"},
        {"key": "description", "label": "Description", "type": "string", "default": None, "group": "Component", "storage": "attribute", "rust_method": "description"},
        {"key": "icon", "label": "Icon", "type": "icon", "default": None, "group": "Component", "storage": "attribute", "rust_method": "icon"},
        {"key": "default_open", "label": "Default open", "type": "boolean", "default": False, "group": "Component", "storage": "attribute", "rust_method": "default_open"},
        {"key": "resettable", "label": "Resettable", "type": "boolean", "default": True, "group": "Component", "storage": "attribute", "rust_method": "resettable"},
    ],
    "SettingGroup": [
        {"key": "title", "label": "Title", "type": "string", "default": "General", "group": "Component", "storage": "attribute", "rust_method": "title"},
        {"key": "description", "label": "Description", "type": "string", "default": None, "group": "Component", "storage": "attribute", "rust_method": "description"},
        {"key": "variant", "label": "Variant", "type": "enum", "default": None, "options": ["normal", "outline", "fill"], "group": "Component", "storage": "attribute", "rust_method": "variant"},
    ],
    "SettingItem": [
        {"key": "title", "label": "Title", "type": "string", "default": "Option", "group": "Component", "storage": "attribute", "rust_method": "title"},
        {"key": "description", "label": "Description", "type": "string", "default": None, "group": "Component", "storage": "attribute", "rust_method": "description"},
        {"key": "kind", "label": "Field kind", "type": "enum", "default": "switch", "options": ["switch", "checkbox", "input", "number", "dropdown"], "group": "Component", "storage": "attribute", "rust_method": "field"},
        {"key": "value", "label": "Value", "type": "string", "default": "true", "group": "Component", "storage": "attribute", "rust_method": "value"},
        {"key": "options", "label": "Dropdown options", "type": "string", "default": None, "group": "Component", "storage": "attribute", "rust_method": "options"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Component", "storage": "attribute", "rust_method": "disabled"},
        {"key": "layout", "label": "Layout", "type": "enum", "default": "horizontal", "options": ["horizontal", "vertical"], "group": "Component", "storage": "attribute", "rust_method": "layout"},
    ],
    "DataTable": [
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "multiple", "label": "Multiple selection", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": "TableState::multiple(value)"},
    ],
    "List": [
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "multiple", "label": "Multiple selection", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": "ListState::multiple(value)"},
    ],
    "Tree": [
        {"key": "multiple", "label": "Multiple selection", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": "TreeState::multiple(value)"},
    ],
    "DatePicker": [
        {"key": "size", "label": "Size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(...)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "accessibility_label", "label": "Accessibility label", "type": "string", "default": None, "group": "Behavior", "storage": "attribute", "rust": ".accessibility_label(value)"},
    ],
}


def matching_delimiter(text: str, start: int, opening: str, closing: str) -> int:
    depth = 0
    quote = None
    escaped = False
    for index in range(start, len(text)):
        char = text[index]
        if quote:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == quote:
                quote = None
            continue
        if char in ('"', "'"):
            if char == "'" and index + 1 < len(text) and text[index + 1].isalpha():
                continue
            quote = char
        elif char == opening:
            depth += 1
        elif char == closing:
            depth -= 1
            if depth == 0:
                return index
    return len(text) - 1


def split_top_level(text: str) -> list[str]:
    parts = []
    start = 0
    stack = []
    quote = None
    escaped = False
    pairs = {"(": ")", "[": "]", "{": "}"}
    for index, char in enumerate(text):
        if quote:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == quote:
                quote = None
            continue
        if char in ('"', "'"):
            if char == "'" and index + 1 < len(text) and text[index + 1].isalpha():
                continue
            quote = char
        elif char in pairs:
            stack.append(pairs[char])
        elif stack and char == stack[-1]:
            stack.pop()
        elif char == "," and not stack:
            parts.append(text[start:index].strip())
            start = index + 1
    tail = text[start:].strip()
    if tail:
        parts.append(tail)
    return parts


def rust_type_kind(rust_type: str) -> str:
    value = re.sub(r"\s+", "", rust_type)
    if "bool" in value:
        return "boolean"
    if any(t in value for t in ("f32", "f64", "u8", "u16", "u32", "u64", "usize", "isize", "Pixels")):
        return "number"
    if any(t in value for t in ("String", "SharedString", "str")) or "implInto<" in value:
        return "string"
    if any(t in value for t in ("Color", "Hsla")):
        return "color"
    if "Fn(" in value or "FnMut(" in value or "FnOnce(" in value or "Action" in value:
        return "callback"
    if any(t in value for t in ("Element", "AnyView", "Entity<", "Vec<", "implIntoIterator")):
        return "content"
    if "Option<" in value:
        return "optional"
    return "enum_or_custom"


def label_from_doc(doc: str, fallback: str) -> str:
    return doc.split(".", 1)[0].strip() if doc.strip() else fallback.replace("_", " ").capitalize()


def extract_api(path: str, type_name: str, sources: dict[str, str], enums: dict[str, list[str]]):
    text = sources.get(path, "")
    methods = []
    callbacks = []
    for impl in re.finditer(r"\bimpl\b", text):
        brace = text.find("{", impl.end())
        if brace < 0:
            continue
        header = text[impl.start():brace]
        inherent_header = re.match(
            r"impl\s*(?:<[^{}]*>\s*)?" + re.escape(type_name) + r"(?:\s*<[^{}]*>)?(?=\s|$)",
            header,
            re.S,
        )
        if not inherent_header:
            continue
        body_end = matching_delimiter(text, brace, "{", "}")
        body = text[brace + 1:body_end]
        for method in re.finditer(r"\bpub\s+fn\s+([A-Za-z0-9_]+)\s*(?:<[^>{}]*>)?\s*\(", body):
            name = method.group(1)
            args_start = body.find("(", method.start())
            args_end = matching_delimiter(body, args_start, "(", ")")
            args = split_top_level(body[args_start + 1:args_end])
            if name in {"new", "default", "render", "into_element", "into_any_element"}:
                continue
            doc_prefix = body[:method.start()]
            doc_lines = []
            for line in reversed(doc_prefix.splitlines()):
                if line.lstrip().startswith("///"):
                    doc_lines.insert(0, line.lstrip()[3:].strip())
                elif not line.strip() and not doc_lines:
                    continue
                else:
                    break
            docs = " ".join(doc_lines)
            if not args or not re.fullmatch(r"(?:&\s*)?(?:mut\s+)?self", args[0].strip()):
                continue
            if name.startswith("on_") or any(rust_type_kind(arg) == "callback" for arg in args[1:]):
                callbacks.append({"method": name, "description": docs})
                continue
            value_args = [
                arg for arg in args if not re.fullmatch(r"(?:&\s*)?(?:mut\s+)?self", arg.strip())
            ]
            if not value_args:
                if name.startswith(("with_", "is_", "get_", "as_", "into_", "prepare_")):
                    continue
                methods.append({"method": name, "label": label_from_doc(docs, name), "description": docs, "kind": "shortcut"})
                continue
            arg = value_args[0]
            if ":" not in arg:
                continue
            arg_name, rust_type = [part.strip() for part in arg.split(":", 1)]
            arg_name = re.sub(r"^(?:mut\s+)+", "", arg_name).strip()
            if arg_name in {"window", "cx", "app", "action", "context"}:
                continue
            kind = rust_type_kind(rust_type)
            target = rust_type.split("::")[-1].replace("&", "").strip()
            options = enums.get(target, []) if kind == "enum_or_custom" else []
            if options:
                kind = "enum"
            methods.append({
                "key": name,
                "label": label_from_doc(docs, name),
                "type": kind,
                "default": None,
                "options": options,
                "group": "Component",
                "storage": "attribute",
                "rust_method": name,
                "rust_type": rust_type,
                "description": docs,
                "editor": "readonly",
            })
    return methods, callbacks


DOCS_URL_OVERRIDES = {
    "VStack": "https://docs.rs/gpui-component/1.1.0/gpui_component/fn.v_flex.html",
    "HStack": "https://docs.rs/gpui-component/1.1.0/gpui_component/fn.h_flex.html",
    "Root": "https://docs.rs/gpui-component/1.1.0/gpui_component/struct.Root.html",
    "ButtonIcon": "https://docs.rs/gpui-component/1.1.0/gpui_component/button/struct.Button.html#method.icon",
    "Image": "https://docs.rs/gpui-kit/1.1.0/gpui_kit/fn.img.html",
    "DatePicker": "https://docs.rs/gpui-component/1.1.0/gpui_component/date_picker/struct.DatePicker.html",
    "TimeField": "https://docs.rs/gpui-component/1.1.0/gpui_component/time_field/struct.TimeField.html",
    "Calendar": "https://docs.rs/gpui-component/1.1.0/gpui_component/calendar/struct.Calendar.html",
}


def normalize_component(name: str, category: str, sources: dict[str, str], structs: dict[str, str], enums: dict[str, list[str]]):
    path, rust_type = ALIASES.get(name, (structs.get(name, ""), name))
    crate_component = bool(
        path
        and path in sources
        and re.search(r"\bpub\s+(?:struct|enum|trait)\s+" + re.escape(rust_type) + r"\b", sources[path])
    )
    attributes, callbacks = extract_api(path, rust_type, sources, enums) if crate_component else ([], [])

    shortcuts = [
        {"key": item["method"], "label": item["label"], "type": "boolean", "value": True, "rust_method": item["method"], "source": "gpui-component@1.1.0"}
        for item in attributes if item.get("kind") == "shortcut"
    ]
    attributes = [item for item in attributes if item.get("kind") != "shortcut"]

    curated = list(SPECIAL_ATTRIBUTES.get(name, []))
    keys = {item["key"] for item in curated}
    api_attributes = [item for item in attributes if item["key"] not in keys]

    if name in GPUI_PRIMITIVES:
        crate_name = "gpui-kit@1.1.0 (gpui)"
        docs_url = f"https://docs.rs/gpui-kit/1.1.0/gpui_kit/struct.{rust_type}.html"
        constructor = {
            "Div": "gpui_kit::div()",
            "VStack": "gpui_kit::component::v_flex()",
            "HStack": "gpui_kit::component::h_flex()",
            "Text": "gpui_kit::div().child(...)",
            "Image": "gpui_kit::img(source)",
        }[name]
    else:
        crate_name = "gpui-kit@1.1.0 (gpui-component)"
        if path:
            source = Path(path)
            docs_module = source.parent.as_posix()
            if docs_module == ".":
                docs_module = "" if source.stem == "mod" else source.stem
            prefix = f"{docs_module}/" if docs_module else ""
            docs_url = f"https://docs.rs/gpui-component/1.1.0/gpui_component/{prefix}struct.{rust_type}.html"
            mod_prefix = f"{docs_module.replace('/', '::')}::" if docs_module else ""
            constructor = f"gpui_kit::component::{mod_prefix}{rust_type}"
        else:
            docs_url = f"https://docs.rs/gpui-component/1.1.0/gpui_component/{name.lower()}/struct.{rust_type}.html"
            constructor = f"gpui_kit::component::{name}"

    docs_url = DOCS_URL_OVERRIDES.get(name, docs_url)

    all_attributes = [dict(item) for item in COMMON] + curated
    deduped = []
    seen = set()
    for item in all_attributes:
        if item["key"] not in seen:
            seen.add(item["key"])
            deduped.append(item)

    return {
        "name": name,
        "xml_tag": name,
        "category": category,
        "crate": crate_name,
        "docs": docs_url,
        "constructor": constructor,
        "available_in_1_1_0": crate_component or name in GPUI_PRIMITIVES or name in PUBLIC_REEXPORTS,
        "accepts_children": name in CONTAINERS,
        "child_tags": CHILD_TAGS.get(name, []),
        "state_model": "retained_state" if name in RETAINED_STATE else "configured_element",
        "attributes": deduped,
        "shortcuts": shortcuts,
        "api_attributes": api_attributes,
        "callbacks": callbacks,
    }


def main():
    comp_src = COMPONENT_SRC if COMPONENT_SRC.exists() else fetch_crate_src("gpui-component")
    base_src = BASE_SRC if BASE_SRC.exists() else fetch_crate_src("gpui-base")
    sources: dict[str, str] = {}
    for root in (base_src, comp_src):
        if root.exists():
            for path in root.rglob("*.rs"):
                rel = path.relative_to(root).as_posix()
                sources.setdefault(rel, path.read_text(encoding="utf-8"))
    # Prefer gpui-component sources over gpui-base for matching relative paths
    for path in comp_src.rglob("*.rs"):
        rel = path.relative_to(comp_src).as_posix()
        sources[rel] = path.read_text(encoding="utf-8")

    structs = {}
    enums = {}
    for path, text in sources.items():
        for match in re.finditer(r"\bpub\s+(?:struct|enum|trait)\s+([A-Za-z0-9_]+)", text):
            structs.setdefault(match.group(1), path)
        for match in re.finditer(r"\bpub(?:\([^)]*\))?\s+enum\s+([A-Za-z0-9_]+)", text):
            enum_name = match.group(1)
            brace = text.find("{", match.end())
            if brace < 0:
                continue
            end = matching_delimiter(text, brace, "{", "}")
            variants = []
            for line in text[brace + 1:end].splitlines():
                candidate = line.strip()
                variant = re.match(r"([A-Z][A-Za-z0-9_]*)\s*(?:,|$)", candidate)
                if variant:
                    variants.append(re.sub(r"(?<!^)(?=[A-Z])", "_", variant.group(1)).lower())
                elif candidate and not candidate.startswith(("#", "//")) and not candidate.startswith("}"):
                    if re.match(r"[A-Z][A-Za-z0-9_]*\s*[({]", candidate):
                        variants = []
                        break
            if variants:
                enums[enum_name] = variants

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    # Remove stale 0.7.0 files no longer in GROUPS if any, then rewrite cleanly
    for old_file in OUT_DIR.glob("*.json"):
        old_file.unlink()

    components = {}
    for category, names in GROUPS.items():
        for name in names:
            component = normalize_component(name, category, sources, structs, enums)
            components[name] = component
            filename = re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower() + ".json"
            (OUT_DIR / filename).write_text(
                json.dumps(component, ensure_ascii=False, indent=2) + "\n",
                encoding="utf-8",
            )

    INDEX.write_text(
        json.dumps(
            {"version": 2, "api": "gpui-kit 1.1.0", "components": components},
            ensure_ascii=False,
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    print(f"wrote {len(components)} component JSON files and {INDEX}")


if __name__ == "__main__":
    main()
