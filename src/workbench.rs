use gpui::*;
use gpui_component::{
    Icon, IconName, Side, h_flex,
    separator::Separator,
    sidebar::{Sidebar, SidebarGroup, SidebarHeader, SidebarMenuItem},
    v_flex,
};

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
                    h_flex()
                        .h_12()
                        .items_center()
                        .px_4()
                        .border_b_1()
                        .child("Kit Designer"),
                )
                .child(Separator::horizontal())
                .child(
                    v_flex()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .child("Welcome to Kit Designer"),
                ),
        )
}
