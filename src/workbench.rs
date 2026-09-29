use gpui::*;
use gpui_component::{
    Icon, IconName, Side, Sizable,
    button::{Button, ButtonVariants},
    h_flex,
    label::{HighlightsMatch, Label},
    separator::Separator,
    sidebar::{Sidebar, SidebarGroup, SidebarHeader, SidebarMenuItem},
    toolbar::{Toolbar, ToolbarGroup},
    v_flex,
};
use gpui_kit::assets::IconName as AssetIconName;

/// Main application sidebar and its accompanying workspace content area.
pub fn workspace_sidebar() -> impl IntoElement {
    h_flex()
        .size_full()
        .child(
            Sidebar::new("main-sidebar")
                .side(Side::Left)
                .collapsible(false)
                .w(px(240.))
                .header(
                    SidebarHeader::new().child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(Icon::new(IconName::GalleryVerticalEnd))
                            .child("Kit Designer"),
                    ),
                )
                .child(
                    SidebarGroup::new("Basic Components").children(
                        [
                            "Accordion",
                            "Alert",
                            "Attachment",
                            "Avatar",
                            "Badge",
                            "Bubble",
                            "Button",
                            "Checkbox",
                            "Collapsible",
                            "DropdownButton",
                            "Icon",
                            "Image",
                            "Kbd",
                            "Label",
                            "Marker",
                            "Message",
                            "MessageScroller",
                            "Pagination",
                            "Progress",
                            "Questionnaire",
                            "Radio",
                            "Rating",
                            "Skeleton",
                            "Slider",
                            "Spinner",
                            "Stepper",
                            "Switch",
                            "Tag",
                            "TextView",
                            "Toggle",
                            "Tooltip",
                        ]
                        .into_iter()
                        .map(SidebarMenuItem::new),
                    ),
                )
                .child(
                    SidebarGroup::new("Form Components").children(
                        [
                            "Input",
                            "Textarea",
                            "Editor",
                            "Select",
                            "Combobox",
                            "NumberInput",
                            "DatePicker",
                            "TimeField",
                            "OtpInput",
                            "ColorPicker",
                            "Form",
                        ]
                        .into_iter()
                        .map(SidebarMenuItem::new),
                    ),
                )
                .child(
                    SidebarGroup::new("Layout Components").children(
                        [
                            "DescriptionList",
                            "GroupBox",
                            "Root",
                            "Theme",
                            "Dialog",
                            "Notification",
                            "Popover",
                            "Resizable",
                            "Scrollable",
                            "Sheet",
                            "Sidebar",
                            "StatusBar",
                            "Toolbar",
                        ]
                        .into_iter()
                        .map(SidebarMenuItem::new),
                    ),
                )
                .child(
                    SidebarGroup::new("Advanced Components").children(
                        [
                            "Calendar",
                            "Carousel",
                            "Command",
                            "Chart",
                            "List",
                            "Menu",
                            "Settings",
                            "DataTable",
                            "Dock",
                            "Tabs",
                            "Tree",
                            "VirtualList",
                        ]
                        .into_iter()
                        .map(SidebarMenuItem::new),
                    ),
                ),
        )
        .child(
            v_flex()
                .size_full()
                .min_w_0()
                .child(
                    Toolbar::new("main-toolbar")
                        .w_full()
                        .border_b_1()
                        .child(
                            ToolbarGroup::new("workspace-title")
                                .content(div().child(Label::new("Unknown"))),
                        )
                        .content(div().flex_1())
                        .child(
                            ToolbarGroup::new("workspace-actions")
                                .gap_1()
                                .child(
                                    Button::new("new-file")
                                        .icon(IconName::Plus)
                                        .label("New")
                                        .on_click(|_, _, _| println!("New clicked")),
                                )
                                .child(
                                    Button::new("open-file")
                                        .primary()
                                        .large()
                                        .label("Open")
                                        .on_click(|_, _, _| println!("Open clicked")),
                                )
                                .child(
                                    Button::new("save-file")
                                        .icon(AssetIconName::Save)
                                        .large()
                                        .label("Save")
                                        .on_click(|_, _, _| println!("Save clicked")),
                                )
                                .child(
                                    Button::new("preview-file")
                                        .primary()
                                        .large()
                                        .label("Preview")
                                        .on_click(|_, _, _| println!("Preview clicked")),
                                ),
                        ),
                )
                .child(Separator::horizontal())
                .child(
                    // Render Engine
                    v_flex()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .child("Welcome to Kit Designer"),
                ),
        )
}
