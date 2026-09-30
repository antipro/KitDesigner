"""Generate reviewable Kit Designer property JSON from gpui-component 0.7.0 sources.

The output is checked in under assets/components/ and consumed by the editor at
runtime. Run with `python tools/generate_component_specs.py` after changing the
catalog list or updating the crate version.
"""

from __future__ import annotations

import json
import os
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CARGO_HOME = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
CRATE_CANDIDATES = sorted((CARGO_HOME / "registry/src").glob("*/gpui-component-0.7.0/src"))
CRATE = CRATE_CANDIDATES[0] if CRATE_CANDIDATES else CARGO_HOME / "registry/src/gpui-component-0.7.0/src"
OUT_DIR = ROOT / "assets/components"
INDEX = ROOT / "assets/component-properties.json"

GROUPS = {
    "Basic": "Accordion Alert Attachment Avatar Badge Bubble Button Checkbox Collapsible DropdownButton Icon Image Kbd Label Marker Message MessageScroller Pagination Progress Questionnaire Radio Rating Skeleton Slider Spinner Stepper Switch Tag TextView Toggle Tooltip".split(),
    "Form": "Input Textarea Editor Select Combobox NumberInput DatePicker TimeField OtpInput ColorPicker Form".split(),
    "Layout": "Div DescriptionList GroupBox Root Theme Dialog Notification Popover Resizable Scrollable Sheet Sidebar StatusBar Toolbar".split(),
    "Advanced": "Calendar Carousel Command Chart List Menu Settings DataTable Dock Tabs Tree VirtualList".split(),
}

# Constructor type names differ from their catalog labels in several modules.
ALIASES = {
    "DropdownButton": ("button/dropdown_button.rs", "DropdownButton"),
    "DatePicker": ("time/date_picker.rs", "DatePicker"),
    "TimeField": ("time/time_field.rs", "TimeField"),
    "Calendar": ("time/calendar.rs", "Calendar"),
    "DataTable": ("table/data_table.rs", "DataTable"),
    "Tabs": ("tab/tab_bar.rs", "TabBar"),
    "Form": ("form/form.rs", "Form"),
    "Input": ("input/input.rs", "Input"),
    "Textarea": ("input/textarea.rs", "Textarea"),
    "Editor": ("input/editor.rs", "Editor"),
    "NumberInput": ("input/number_input.rs", "NumberInput"),
    "OtpInput": ("input/otp_input.rs", "OtpInput"),
    "GroupBox": ("group_box.rs", "GroupBox"),
    "DescriptionList": ("description_list.rs", "DescriptionList"),
    "StatusBar": ("status_bar.rs", "StatusBar"),
    "MessageScroller": ("message_scroller.rs", "MessageScroller"),
    "Questionnaire": ("questionnaire/components.rs", "Questionnaire"),
    "Resizable": ("resizable.rs", "ResizablePanelGroup"),
    "Scrollable": ("scroll/scrollable.rs", "Scrollable"),
    "Dock": ("dock/mod.rs", "DockArea"),
    "Icon": ("icon.rs", "Icon"),
    "Kbd": ("kbd.rs", "Kbd"),
    "Label": ("label.rs", "Label"),
    "Marker": ("marker.rs", "Marker"),
    "Popover": ("popover.rs", "Popover"),
    "Sheet": ("sheet.rs", "Sheet"),
    "Sidebar": ("sidebar/mod.rs", "Sidebar"),
    "Toolbar": ("toolbar.rs", "Toolbar"),
    "VirtualList": ("virtual_list.rs", "VirtualList"),
    "Command": ("command/command.rs", "Command"),
    "Settings": ("setting/settings.rs", "Settings"),
    "Menu": ("menu/popup_menu.rs", "PopupMenu"),
    "List": ("list/list.rs", "List"),
    "Tree": ("tree.rs", "Tree"),
    "Chart": ("chart/line_chart.rs", "LineChart"),
    "Carousel": ("carousel/carousel.rs", "Carousel"),
    "Toggle": ("button/toggle.rs", "Toggle"),
}

PUBLIC_REEXPORTS = {"Dock", "Resizable", "VirtualList"}

DOC_MODULES = {
    "Calendar": "calendar",
    "DatePicker": "date_picker",
    "TimeField": "time_field",
    "VirtualList": "",
    "Root": "",
    "Chart": "chart",
    "Dock": "dock",
    "Resizable": "",
    "Questionnaire": "questionnaire",
    "VirtualList": "",
}

# These are the shared, design-time visual properties available on GPUI's
# Styled elements. The `storage` field maps each JSON attribute to NodeProps or
# the generic component-attribute bag; the Rust snippets are intentionally
# reviewable and are also used when exporting supported values.
COMMON = [
    {"key": "width", "label": "Width", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "node.width", "rust": ".w(gpui::px(value))"},
    {"key": "height", "label": "Height", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "node.height", "rust": ".h(gpui::px(value))"},
    {"key": "min_width", "label": "Minimum width", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "attribute", "rust": ".min_w(gpui::px(value))"},
    {"key": "max_width", "label": "Maximum width", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "attribute", "rust": ".max_w(gpui::px(value))"},
    {"key": "min_height", "label": "Minimum height", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "attribute", "rust": ".min_h(gpui::px(value))"},
    {"key": "max_height", "label": "Maximum height", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "attribute", "rust": ".max_h(gpui::px(value))"},
    {"key": "padding", "label": "Padding", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "node.padding", "rust": ".p(gpui::px(value))"},
    {"key": "margin", "label": "Margin", "type": "number", "default": None, "unit": "px", "group": "Layout", "storage": "node.margin", "rust": ".m(gpui::px(value))"},
    {"key": "font_size", "label": "Font size", "type": "number", "default": None, "unit": "px", "group": "Typography", "storage": "attribute", "rust": ".text_size(gpui::px(value))"},
    {"key": "font_family", "label": "Font family", "type": "string", "default": None, "group": "Typography", "storage": "attribute", "rust": ".font_family(value)"},
    {"key": "font_weight", "label": "Font weight", "type": "number", "default": 400, "min": 100, "max": 900, "step": 100, "group": "Typography", "storage": "attribute", "rust": ".font_weight(gpui::FontWeight(value))"},
    {"key": "font_style", "label": "Font style", "type": "enum", "default": "normal", "options": ["normal", "italic"], "group": "Typography", "storage": "attribute", "rust": ".italic() / .not_italic()"},
    {"key": "line_height", "label": "Line height", "type": "number", "default": None, "unit": "px", "group": "Typography", "storage": "attribute", "rust": ".line_height(gpui::px(value))"},
    {"key": "text_decoration", "label": "Text decoration", "type": "enum", "default": "none", "options": ["none", "underline", "line_through"], "group": "Typography", "storage": "attribute", "rust": "Styled text decoration methods"},
    {"key": "text_align", "label": "Text alignment", "type": "enum", "default": "left", "options": ["left", "center", "right"], "group": "Typography", "storage": "attribute", "rust": ".text_align(gpui::TextAlign::value)"},
    {"key": "text_color", "label": "Text color", "type": "color", "default": None, "group": "Style", "storage": "node.text_color", "rust": ".text_color(gpui::rgb(value))"},
    {"key": "bg_color", "label": "Background color", "type": "color", "default": None, "group": "Style", "storage": "node.bg_color", "rust": ".bg(gpui::rgb(value))"},
    {"key": "border_width", "label": "Border width", "type": "number", "default": None, "unit": "px", "group": "Style", "storage": "node.border_width", "rust": ".border(value)"},
    {"key": "border_color", "label": "Border color", "type": "color", "default": None, "group": "Style", "storage": "node.border_color", "rust": ".border_color(gpui::rgb(value))"},
    {"key": "border_radius", "label": "Corner radius", "type": "number", "default": None, "unit": "px", "group": "Style", "storage": "attribute", "rust": ".rounded(gpui::px(value))"},
]

BUTTON_ATTRIBUTES = [
    {"key": "label", "label": "Label", "type": "string", "default": "Button", "group": "Content", "storage": "attribute", "rust": ".label(value)"},
    {"key": "variant", "label": "Style", "type": "enum", "default": "default", "options": ["default", "primary", "secondary", "danger", "info", "success", "warning", "ghost", "link", "text"], "group": "Appearance", "storage": "attribute", "rust": ".with_variant(ButtonVariant::value)"},
    {"key": "size", "label": "Size preset", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(Size::value)"},
    {"key": "content_align_x", "label": "Content horizontal alignment", "type": "enum", "default": "center", "options": ["start", "center", "end", "between"], "group": "Content layout", "storage": "attribute", "rust": ".justify_start() / .justify_center() / .justify_end() / .justify_between()"},
    {"key": "content_align_y", "label": "Content vertical alignment", "type": "enum", "default": "center", "options": ["start", "center", "end", "stretch"], "group": "Content layout", "storage": "attribute", "rust": ".items_start() / .items_center() / .items_end() / .items_stretch()"},
    {"key": "outline", "label": "Outline", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".outline()"},
    {"key": "rounded", "label": "Corner style", "type": "enum", "default": "medium", "options": ["none", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".rounded(ButtonRounded::value)"},
    {"key": "compact", "label": "Compact", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".compact()"},
    {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
    {"key": "loading", "label": "Loading", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".loading(value)"},
    {"key": "selected", "label": "Selected", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".selected(value)"},
    {"key": "tooltip", "label": "Tooltip", "type": "string", "default": None, "group": "Behavior", "storage": "attribute", "rust": ".tooltip(value)"},
    {"key": "icon", "label": "Icon name", "type": "enum", "default": None, "options": ["CircleCheck", "Plus", "Search", "Folder", "File", "Play", "ChevronDown"], "group": "Content", "storage": "attribute", "rust": ".icon(IconName::value)"},
    {"key": "accessibility_label", "label": "Accessibility label", "type": "string", "default": None, "group": "Accessibility", "storage": "attribute", "rust": ".accessibility_label(value)"},
    {"key": "accessibility_id", "label": "Accessibility ID", "type": "string", "default": None, "group": "Accessibility", "storage": "attribute", "rust": ".accessibility_id(value)"},
    {"key": "tab_index", "label": "Tab index", "type": "integer", "default": 0, "group": "Accessibility", "storage": "attribute", "rust": ".tab_index(value)"},
    {"key": "tab_stop", "label": "Keyboard focus stop", "type": "boolean", "default": True, "group": "Accessibility", "storage": "attribute", "rust": ".tab_stop(value)"},
    {"key": "dropdown_caret", "label": "Dropdown caret", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".dropdown_caret(value)"},
    {"key": "toggled", "label": "Toggle semantics", "type": "boolean", "default": None, "group": "Accessibility", "storage": "attribute", "rust": ".toggled(value)"},
]

SPECIAL_ATTRIBUTES = {
    "Alert": [
        {"key": "title", "label": "Title", "type": "string", "default": "", "group": "Content", "storage": "attribute", "rust": ".title(value)"},
        {"key": "message", "label": "Message", "type": "string", "default": "Your changes have been saved.", "group": "Content", "storage": "attribute", "rust": "Alert::info(id, value)"},
        {"key": "variant", "label": "Variant", "type": "enum", "default": "info", "options": ["info", "success", "warning", "error"], "group": "Appearance", "storage": "attribute", "rust": "Alert::variant(id, message)"},
        {"key": "visible", "label": "Visible", "type": "boolean", "default": True, "group": "Behavior", "storage": "attribute", "rust": ".visible(value)"},
        {"key": "banner", "label": "Banner layout", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".banner()"},
    ],
    "Avatar": [
        {"key": "name", "label": "Name / initials", "type": "string", "default": "Jane Doe", "group": "Content", "storage": "attribute", "rust": ".name(value)"},
        {"key": "src", "label": "Image URL", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": ".src(value)"},
        {"key": "size", "label": "Size preset", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(Size::value)"},
    ],
    "Checkbox": [
        {"key": "label", "label": "Label", "type": "string", "default": "Accept terms", "group": "Content", "storage": "attribute", "rust": ".label(value)"},
        {"key": "checked", "label": "Checked", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".checked(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
    ],
    "Badge": [
        {"key": "count", "label": "Count", "type": "integer", "default": 3, "group": "Content", "storage": "attribute", "rust": ".count(value)"},
        {"key": "max", "label": "Maximum count", "type": "integer", "default": 99, "min": 0, "group": "Content", "storage": "attribute", "rust": ".max(value)"},
        {"key": "size", "label": "Size preset", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(gpui_component::Size::value)"},
        {"key": "color", "label": "Background color", "type": "color", "default": None, "group": "Appearance", "storage": "attribute", "rust": ".color(gpui::rgb(value))"},
        {"key": "icon", "label": "Icon name", "type": "enum", "default": None, "options": ["CircleCheck", "Plus", "Search", "Folder", "File", "Play", "ChevronDown", "Loader"], "group": "Content", "storage": "attribute", "rust": ".icon(IconName::value)"},
    ],
    "Rating": [
        {"key": "value", "label": "Rating", "type": "integer", "default": 4, "min": 0, "group": "Content", "storage": "attribute", "rust": ".value(value)"},
        {"key": "max", "label": "Maximum stars", "type": "integer", "default": 5, "min": 1, "group": "Content", "storage": "attribute", "rust": ".max(value)"},
        {"key": "size", "label": "Star size", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(gpui_component::Size::value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "color", "label": "Active color", "type": "color", "default": None, "group": "Appearance", "storage": "attribute", "rust": ".color(gpui::rgb(value))"},
    ],
    "Progress": [
        {"key": "value", "label": "Progress", "type": "number", "default": 68, "min": 0, "max": 100, "step": 1, "unit": "%", "group": "Content", "storage": "attribute", "rust": ".value(value)"},
    ],
    "Switch": [
        {"key": "label", "label": "Label", "type": "string", "default": "Enabled", "group": "Content", "storage": "attribute", "rust": ".label(value)"},
        {"key": "checked", "label": "On", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".checked(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
    ],
    "Toggle": [
        {"key": "label", "label": "Label", "type": "string", "default": "Bold", "group": "Content", "storage": "attribute", "rust": ".label(value)"},
        {"key": "checked", "label": "Pressed", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".checked(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "size", "label": "Size preset", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(gpui_component::Size::value)"},
        {"key": "icon", "label": "Icon name", "type": "enum", "default": None, "options": ["CircleCheck", "Plus", "Search", "Folder", "File", "Play", "ChevronDown", "Loader"], "group": "Content", "storage": "attribute", "rust": ".icon(gpui_component::IconName::value)"},
        {"key": "tooltip", "label": "Tooltip", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": ".tooltip(value)"},
    ],
    "Radio": [
        {"key": "label", "label": "Label", "type": "string", "default": "Option A", "group": "Content", "storage": "attribute", "rust": ".label(value)"},
        {"key": "checked", "label": "Selected", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".checked(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
    ],
    "Input": [
        {"key": "placeholder", "label": "Placeholder", "type": "string", "default": "Enter text…", "group": "Content", "storage": "attribute", "rust": "InputState::placeholder(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "readonly", "label": "Read only", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".readonly(value)"},
        {"key": "cleanable", "label": "Clear button", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".cleanable(value)"},
        {"key": "value", "label": "Value", "type": "string", "default": "", "group": "Content", "storage": "attribute", "rust": "InputState::value(value)"},
    ],
    "Textarea": [
        {"key": "placeholder", "label": "Placeholder", "type": "string", "default": "Enter text…", "group": "Content", "storage": "attribute", "rust": "TextareaState::placeholder(value)"},
        {"key": "rows", "label": "Rows", "type": "integer", "default": 3, "min": 1, "max": 20, "group": "Layout", "storage": "attribute", "rust": "TextareaState::rows(value)"},
        {"key": "disabled", "label": "Disabled", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".disabled(value)"},
        {"key": "readonly", "label": "Read only", "type": "boolean", "default": False, "group": "Behavior", "storage": "attribute", "rust": ".readonly(value)"},
        {"key": "value", "label": "Value", "type": "string", "default": "", "group": "Content", "storage": "attribute", "rust": "TextareaState::value(value)"},
    ],
    "Spinner": [
        {"key": "size", "label": "Size preset", "type": "enum", "default": "medium", "options": ["xsmall", "small", "medium", "large"], "group": "Appearance", "storage": "attribute", "rust": ".with_size(gpui_component::Size::value)"},
        {"key": "color", "label": "Icon color", "type": "color", "default": None, "group": "Appearance", "storage": "attribute", "rust": ".color(gpui::rgb(value))"},
        {"key": "icon", "label": "Icon asset path", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": ".icon(gpui_component::Icon::default().path(value))"},
    ],
    "Tag": [
        {"key": "variant", "label": "Variant", "type": "enum", "default": "primary", "options": ["primary", "secondary", "danger", "success", "warning", "info"], "group": "Appearance", "storage": "attribute", "rust": ".with_variant(gpui_component::tag::TagVariant::value)"},
    ],
    "Label": [
        {"key": "label", "label": "Text", "type": "string", "default": "Form label", "group": "Content", "storage": "attribute", "rust": "Label::new(value)"},
        {"key": "secondary", "label": "Secondary text", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": ".secondary(value)"},
        {"key": "masked", "label": "Mask text", "type": "boolean", "default": False, "group": "Appearance", "storage": "attribute", "rust": ".masked(value)"},
        {"key": "highlights", "label": "Highlight text", "type": "string", "default": None, "group": "Appearance", "storage": "attribute", "rust": ".highlights(value)"},
    ],
    "Icon": [
        {"key": "icon", "label": "Icon name", "type": "enum", "default": "CircleCheck", "options": ["CircleCheck", "Plus", "Search", "Folder", "File", "Play", "ChevronDown", "Loader"], "group": "Content", "storage": "attribute", "rust": "IconName::value"},
        {"key": "path", "label": "Icon asset path", "type": "string", "default": None, "group": "Content", "storage": "attribute", "rust": ".path(value)"},
    ],
    "Kbd": [
        {"key": "keystroke", "label": "Keystroke", "type": "string", "default": "cmd-s", "group": "Content", "storage": "attribute", "rust": "Kbd::new(gpui::Keystroke::parse(value))"},
        {"key": "appearance", "label": "Appearance", "type": "boolean", "default": True, "group": "Appearance", "storage": "attribute", "rust": ".appearance(value)"},
    ],
}

RETAINED_STATE = {
    "Input", "Textarea", "Editor", "Select", "Combobox", "NumberInput", "DatePicker",
    "TimeField", "OtpInput", "ColorPicker", "Calendar", "Carousel", "Command", "Chart",
    "List", "DataTable", "Dock", "Tabs", "Tree", "VirtualList", "Menu", "Dialog",
    "Notification", "Popover", "Tooltip", "Settings", "Questionnaire", "MessageScroller",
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
            # Ignore Rust lifetimes; they are not character/string literals.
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
    if any(token in value for token in ("f32", "f64", "u8", "u16", "u32", "u64", "usize", "isize", "Pixels")):
        return "number"
    if any(token in value for token in ("String", "SharedString", "str")) or "implInto<" in value:
        return "string"
    if any(token in value for token in ("Color", "Hsla")):
        return "color"
    if "Fn(" in value or "FnMut(" in value or "FnOnce(" in value or "Action" in value:
        return "callback"
    if any(token in value for token in ("Element", "AnyView", "Entity<", "Vec<", "implIntoIterator")):
        return "content"
    if "Option<" in value:
        return "optional"
    return "enum_or_custom"


def unit_enum_options(rust_type: str, enums: dict[str, list[str]]) -> list[str]:
    target = rust_type.split("::")[-1].replace("&", "").strip()
    return enums.get(target, [])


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
        # In a trait impl, the first type is the trait name, so it won't match
        # the concrete component. This also supports inherent impls with where
        # clauses, which are common for data-driven controls.
        inherent_header = re.match(
            r"impl\s*(?:<[^{}]*>\s*)?"
            + re.escape(type_name)
            + r"(?:\s*<[^{}]*>)?(?=\s|$)",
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
                # Associated constructors and factories are not instance properties.
                continue
            if name.startswith("on_") or any(rust_type_kind(arg) == "callback" for arg in args[1:]):
                callbacks.append({"method": name, "description": docs})
                continue
            value_args = [arg for arg in args if not re.match(r"(?:&\s*)?mut?\s*self\b", arg)]
            # The receiver regex above intentionally tolerates `mut self` and `&mut self`.
            value_args = [arg for arg in value_args if not re.fullmatch(r"(?:&\s*)?(?:mut\s+)?self", arg.strip())]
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
            options = unit_enum_options(rust_type, enums) if kind == "enum_or_custom" else []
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


def normalize_component(name: str, category: str, sources: dict[str, str], structs: dict[str, str], enums: dict[str, list[str]]):
    path, rust_type = ALIASES.get(name, (structs.get(name, ""), name))
    crate_component = bool(path and path in sources and re.search(r"\bpub\s+(?:struct|enum|trait)\s+" + re.escape(rust_type) + r"\b", sources[path]))
    attributes, callbacks = extract_api(path, rust_type, sources, enums) if crate_component else ([], [])

    # Widget-size shortcuts come from the public Sizable trait rather than each
    # component's inherent impl. Record their availability without duplicating
    # implementation details as fake inherent methods.
    shortcuts = [
        {"key": item["method"], "label": item["label"], "type": "boolean", "value": True, "rust_method": item["method"], "source": "gpui-component inherent builder"}
        for item in attributes if item.get("kind") == "shortcut"
    ]
    attributes = [item for item in attributes if item.get("kind") != "shortcut"]

    # The panel's user-facing settings are explicitly curated; extracted source
    # signatures are retained in `api_attributes` for review rather than used as
    # unsafe, untyped builder code.
    curated = list(SPECIAL_ATTRIBUTES.get(name, []))
    if name == "Button":
        curated = BUTTON_ATTRIBUTES
    if name == "Tag":
        # The Tag preset API is represented by the designer's editable `variant`
        # selector; its numeric rounding maps to the shared border_radius style.
        attributes = [item for item in attributes if item.get("key") not in {"with_variant", "rounded"}]
    if name == "Rating":
        attributes = [item for item in attributes if item.get("key") != "with_size"]
    keys = {item["key"] for item in curated}
    api_attributes = [item for item in attributes if item["key"] not in keys]

    if name == "Button":
        shortcuts = [
            {"key": "variant", "label": "Style presets", "type": "enum", "options": ["default", "primary", "secondary", "danger", "info", "success", "warning", "ghost", "link", "text"], "source": "ButtonVariants"},
            {"key": "size", "label": "Size presets", "type": "enum", "options": ["xsmall", "small", "medium", "large"], "source": "Sizable"},
        ] + shortcuts

    display_name = name
    doc_crate = "gpui-component"
    if name in {"Div", "Image"}:
        doc_crate = "gpui"
    if name == "Dock":
        docs_url = "https://docs.rs/gpui-component/0.7.0/gpui_component/dock/struct.DockArea.html"
    elif name == "Resizable":
        docs_url = "https://docs.rs/gpui-component/0.7.0/gpui_component/struct.ResizablePanelGroup.html"
    elif name == "VirtualList":
        docs_url = "https://docs.rs/gpui-component/0.7.0/gpui_component/struct.VirtualList.html"
    elif path:
        if name in DOC_MODULES:
            docs_module = DOC_MODULES[name]
        else:
            source = Path(path)
            docs_module = source.parent.as_posix()
            if docs_module == ".":
                docs_module = source.stem
        if crate_component:
            type_page = f"struct.{rust_type}.html"
            prefix = f"{docs_module}/" if docs_module else ""
            docs_url = f"https://docs.rs/gpui-component/0.7.0/gpui_component/{prefix}{type_page}"
        else:
            prefix = f"{docs_module}/" if docs_module else ""
            docs_url = f"https://docs.rs/gpui-component/0.7.0/gpui_component/{prefix}index.html"
    elif name in {"Div", "Image"}:
        docs_url = f"https://docs.rs/gpui-pre/0.3.7/gpui/struct.{name}.html"
    elif name == "Root":
        docs_url = "https://docs.rs/gpui-component/0.7.0/gpui_component/struct.Root.html"
    else:
        docs_url = f"https://docs.rs/gpui-component/0.7.0/gpui_component/{name.lower()}/struct.{rust_type}.html"

    if name == "Div":
        constructor = "gpui::div()"
    elif name == "Image":
        constructor = "gpui::img(source)"
    elif name == "Icon":
        constructor = "gpui_component::Icon"
    elif name == "Root":
        constructor = "gpui_component::Root::new"
    elif name == "Resizable":
        constructor = "gpui_component::h_resizable(id) / gpui_component::v_resizable(id)"
    elif name == "Dock":
        constructor = "gpui_component::dock::DockArea::new"
    elif name == "VirtualList":
        constructor = "gpui_component::v_virtual_list"
    elif name == "Chart":
        constructor = "gpui_component::chart::LineChart::new"
    elif path:
        module = DOC_MODULES.get(name)
        if module is None:
            source = Path(path)
            module = source.parent.as_posix()
            if module == ".":
                module = "" if source.stem == "mod" else source.stem
        module_prefix = f"{module.replace('/', '::')}::" if module else ""
        constructor = f"gpui_component::{module_prefix}{rust_type}"
    else:
        constructor = f"gpui_component::{name}"
    if name in {"Input", "Textarea", "Editor", "NumberInput", "OtpInput"}:
        constructor = f"gpui_component::input::{rust_type}"

    all_attributes = [dict(item) for item in COMMON] + curated
    # Button's font, text alignment and colour controls are the same inherited
    # Styled API but should only appear once.
    deduped = []
    seen = set()
    for item in all_attributes:
        if item["key"] not in seen:
            seen.add(item["key"])
            deduped.append(item)

    return {
        "name": display_name,
        "category": category,
        "crate": "gpui-component@0.7.0" if name not in {"Div", "Image"} else "gpui-pre@0.3.7",
        "docs": docs_url,
        "constructor": constructor,
        "available_in_0_7_0": crate_component or name in {"Div", "Image", "Root"} or name in PUBLIC_REEXPORTS,
        "state_model": "retained_state" if name in RETAINED_STATE else "configured_element",
        "attributes": deduped,
        "shortcuts": shortcuts,
        "api_attributes": api_attributes,
        "callbacks": callbacks,
        "api_inventory": {
            "extraction_source": path or "GPUI element / application-owned adapter",
            "crate_type": rust_type,
            "public_type_path": constructor,
            "trait_apis": ["gpui::Styled"],
            "scope": "designer-supported gpui::Styled subset is editable in attributes; extracted component-specific builders are listed separately",
        },
        "limitations": [] if name not in RETAINED_STATE else ["Interactive state must be initialized by the generated Design view; callbacks are application behavior, not static design properties."],
    }


def main():
    if not CRATE.exists():
        raise SystemExit(f"gpui-component 0.7.0 source not found at {CRATE}")
    sources = {
        path.relative_to(CRATE).as_posix(): path.read_text(encoding="utf-8")
        for path in CRATE.rglob("*.rs")
    }
    structs = {}
    for path, text in sources.items():
        for match in re.finditer(r"\bpub\s+(?:struct|enum|trait)\s+([A-Za-z0-9_]+)", text):
            structs[match.group(1)] = path

    components = {}
    enums = {}
    for path, text in sources.items():
        for match in re.finditer(r"\bpub(?:\([^)]*\))?\s+enum\s+([A-Za-z0-9_]+)", text):
            enum_name = match.group(1)
            brace = text.find("{", match.end())
            end = matching_delimiter(text, brace, "{", "}")
            variants = []
            body = text[brace + 1:end]
            for line in body.splitlines():
                candidate = line.strip()
                variant = re.match(r"([A-Z][A-Za-z0-9_]*)\s*(?:,|$)", candidate)
                if variant:
                    variants.append(re.sub(r"(?<!^)(?=[A-Z])", "_", variant.group(1)).lower())
                elif candidate and not candidate.startswith(("#", "//")) and not candidate.startswith("}"):
                    # A tuple/struct variant is not an enum preset suitable for a scalar editor.
                    if re.match(r"[A-Z][A-Za-z0-9_]*\s*[({]", candidate):
                        variants = []
                        break
            if variants:
                enums[enum_name] = variants
    OUT_DIR.mkdir(parents=True, exist_ok=True)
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
        json.dumps({"version": 1, "api": "gpui-component 0.7.0", "components": components}, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    for name, component in components.items():
        required = {"key", "label", "type", "group", "storage", "rust"}
        for attribute in component["attributes"]:
            missing_fields = required - attribute.keys()
            if missing_fields:
                raise SystemExit(f"{name}.{attribute['key']} missing metadata: {sorted(missing_fields)}")
        if not component["constructor"] or not component["docs"].startswith("https://docs.rs/"):
            raise SystemExit(f"{name} has no verified public path or documentation URL")
    missing = [name for name, item in components.items() if not item["available_in_0_7_0"]]
    expected_files = {
        re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower() + ".json"
        for name in components
    }
    for name, component in components.items():
        filename = re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower() + ".json"
        written = json.loads((OUT_DIR / filename).read_text(encoding="utf-8"))
        if written != component:
            raise SystemExit(f"per-component asset {filename} differs from the generated registry")
    if len(expected_files) != len(components):
        raise SystemExit("catalog component names do not produce unique per-component JSON paths")
    print(f"wrote {len(components)} per-component JSON files and {INDEX}")
    print(f"not direct gpui-component structs (documented separately): {', '.join(missing) or 'none'}")


if __name__ == "__main__":
    main()
