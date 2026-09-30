//! Component-owned painting and child layout. Dispatch contains no visual policy.
use super::schema::Node;
use gpui::AnyElement;
mod accordion;
mod alert;
mod attachment;
mod avatar;
mod badge;
mod bubble;
mod button;
mod calendar;
mod carousel;
mod chart;
mod checkbox;
mod collapsible;
mod color_picker;
mod combobox;
mod command;
mod data_table;
mod date_picker;
mod description_list;
mod dialog;
mod div;
mod dock;
mod dropdown_button;
mod editor;
mod form;
mod group_box;
mod icon;
mod image;
mod input;
mod kbd;
mod label;
mod list;
mod marker;
mod menu;
mod message;
mod message_scroller;
mod notification;
mod number_input;
mod otp_input;
mod pagination;
mod popover;
mod progress;
mod questionnaire;
mod radio;
mod rating;
mod resizable;
mod root;
mod scrollable;
mod select;
mod settings;
mod shared;
mod sheet;
mod sidebar;
mod skeleton;
mod slider;
mod spinner;
mod status_bar;
mod stepper;
mod switch;
mod tabs;
mod tag;
mod text_view;
mod textarea;
mod theme;
mod time_field;
mod toggle;
mod toolbar;
mod tooltip;
mod tree;
mod virtual_list;

pub(crate) struct Renderer {
    pub name: &'static str,
    pub accepts_children: bool,
    pub draw: fn(&Node, Vec<AnyElement>) -> AnyElement,
}
pub(crate) const RENDERERS: &[Renderer] = &[
    Renderer {
        name: "Accordion",
        accepts_children: true,
        draw: accordion::render,
    },
    Renderer {
        name: "Alert",
        accepts_children: false,
        draw: alert::render,
    },
    Renderer {
        name: "Attachment",
        accepts_children: false,
        draw: attachment::render,
    },
    Renderer {
        name: "Avatar",
        accepts_children: false,
        draw: avatar::render,
    },
    Renderer {
        name: "Badge",
        accepts_children: false,
        draw: badge::render,
    },
    Renderer {
        name: "Bubble",
        accepts_children: true,
        draw: bubble::render,
    },
    Renderer {
        name: "Button",
        accepts_children: false,
        draw: button::render,
    },
    Renderer {
        name: "Calendar",
        accepts_children: false,
        draw: calendar::render,
    },
    Renderer {
        name: "Carousel",
        accepts_children: false,
        draw: carousel::render,
    },
    Renderer {
        name: "Chart",
        accepts_children: false,
        draw: chart::render,
    },
    Renderer {
        name: "Checkbox",
        accepts_children: false,
        draw: checkbox::render,
    },
    Renderer {
        name: "Collapsible",
        accepts_children: true,
        draw: collapsible::render,
    },
    Renderer {
        name: "ColorPicker",
        accepts_children: false,
        draw: color_picker::render,
    },
    Renderer {
        name: "Combobox",
        accepts_children: false,
        draw: combobox::render,
    },
    Renderer {
        name: "Command",
        accepts_children: false,
        draw: command::render,
    },
    Renderer {
        name: "DataTable",
        accepts_children: false,
        draw: data_table::render,
    },
    Renderer {
        name: "DatePicker",
        accepts_children: false,
        draw: date_picker::render,
    },
    Renderer {
        name: "DescriptionList",
        accepts_children: true,
        draw: description_list::render,
    },
    Renderer {
        name: "Dialog",
        accepts_children: true,
        draw: dialog::render,
    },
    Renderer {
        name: "Div",
        accepts_children: true,
        draw: div::render,
    },
    Renderer {
        name: "Dock",
        accepts_children: false,
        draw: dock::render,
    },
    Renderer {
        name: "DropdownButton",
        accepts_children: false,
        draw: dropdown_button::render,
    },
    Renderer {
        name: "Editor",
        accepts_children: false,
        draw: editor::render,
    },
    Renderer {
        name: "Form",
        accepts_children: true,
        draw: form::render,
    },
    Renderer {
        name: "GroupBox",
        accepts_children: true,
        draw: group_box::render,
    },
    Renderer {
        name: "Icon",
        accepts_children: false,
        draw: icon::render,
    },
    Renderer {
        name: "Image",
        accepts_children: false,
        draw: image::render,
    },
    Renderer {
        name: "Input",
        accepts_children: false,
        draw: input::render,
    },
    Renderer {
        name: "Kbd",
        accepts_children: false,
        draw: kbd::render,
    },
    Renderer {
        name: "Label",
        accepts_children: false,
        draw: label::render,
    },
    Renderer {
        name: "List",
        accepts_children: false,
        draw: list::render,
    },
    Renderer {
        name: "Marker",
        accepts_children: false,
        draw: marker::render,
    },
    Renderer {
        name: "Menu",
        accepts_children: false,
        draw: menu::render,
    },
    Renderer {
        name: "Message",
        accepts_children: false,
        draw: message::render,
    },
    Renderer {
        name: "MessageScroller",
        accepts_children: false,
        draw: message_scroller::render,
    },
    Renderer {
        name: "Notification",
        accepts_children: true,
        draw: notification::render,
    },
    Renderer {
        name: "NumberInput",
        accepts_children: false,
        draw: number_input::render,
    },
    Renderer {
        name: "OtpInput",
        accepts_children: false,
        draw: otp_input::render,
    },
    Renderer {
        name: "Pagination",
        accepts_children: false,
        draw: pagination::render,
    },
    Renderer {
        name: "Popover",
        accepts_children: true,
        draw: popover::render,
    },
    Renderer {
        name: "Progress",
        accepts_children: false,
        draw: progress::render,
    },
    Renderer {
        name: "Questionnaire",
        accepts_children: false,
        draw: questionnaire::render,
    },
    Renderer {
        name: "Radio",
        accepts_children: false,
        draw: radio::render,
    },
    Renderer {
        name: "Rating",
        accepts_children: false,
        draw: rating::render,
    },
    Renderer {
        name: "Resizable",
        accepts_children: true,
        draw: resizable::render,
    },
    Renderer {
        name: "Root",
        accepts_children: true,
        draw: root::render,
    },
    Renderer {
        name: "Scrollable",
        accepts_children: true,
        draw: scrollable::render,
    },
    Renderer {
        name: "Select",
        accepts_children: false,
        draw: select::render,
    },
    Renderer {
        name: "Settings",
        accepts_children: false,
        draw: settings::render,
    },
    Renderer {
        name: "Sheet",
        accepts_children: true,
        draw: sheet::render,
    },
    Renderer {
        name: "Sidebar",
        accepts_children: true,
        draw: sidebar::render,
    },
    Renderer {
        name: "Skeleton",
        accepts_children: false,
        draw: skeleton::render,
    },
    Renderer {
        name: "Slider",
        accepts_children: false,
        draw: slider::render,
    },
    Renderer {
        name: "Spinner",
        accepts_children: false,
        draw: spinner::render,
    },
    Renderer {
        name: "StatusBar",
        accepts_children: true,
        draw: status_bar::render,
    },
    Renderer {
        name: "Stepper",
        accepts_children: false,
        draw: stepper::render,
    },
    Renderer {
        name: "Switch",
        accepts_children: false,
        draw: switch::render,
    },
    Renderer {
        name: "Tabs",
        accepts_children: false,
        draw: tabs::render,
    },
    Renderer {
        name: "Tag",
        accepts_children: false,
        draw: tag::render,
    },
    Renderer {
        name: "TextView",
        accepts_children: false,
        draw: text_view::render,
    },
    Renderer {
        name: "Textarea",
        accepts_children: false,
        draw: textarea::render,
    },
    Renderer {
        name: "Theme",
        accepts_children: true,
        draw: theme::render,
    },
    Renderer {
        name: "TimeField",
        accepts_children: false,
        draw: time_field::render,
    },
    Renderer {
        name: "Toggle",
        accepts_children: false,
        draw: toggle::render,
    },
    Renderer {
        name: "Toolbar",
        accepts_children: true,
        draw: toolbar::render,
    },
    Renderer {
        name: "Tooltip",
        accepts_children: false,
        draw: tooltip::render,
    },
    Renderer {
        name: "Tree",
        accepts_children: false,
        draw: tree::render,
    },
    Renderer {
        name: "VirtualList",
        accepts_children: false,
        draw: virtual_list::render,
    },
];
pub(crate) fn get(name: &str) -> Option<&'static Renderer> {
    let name = match name {
        "Input Field" => "Input",
        "TextArea" => "Textarea",
        "Plot" => "Chart",
        "Table" => "DataTable",
        "HoverCard" => "Popover",
        other => other,
    };
    RENDERERS.iter().find(|entry| entry.name == name)
}
pub(crate) fn render(name: &str, node: &Node, children: Vec<AnyElement>) -> AnyElement {
    (get(name)
        .unwrap_or_else(|| panic!("No component renderer: {name}"))
        .draw)(node, children)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_catalog_entry_has_one_dedicated_renderer() {
        let catalog = super::super::component_specs::catalog();
        assert_eq!(RENDERERS.len(), 68);
        let names: std::collections::BTreeSet<_> = RENDERERS.iter().map(|r| r.name).collect();
        assert_eq!(names.len(), RENDERERS.len());
        for name in catalog.components.keys() {
            assert!(get(name).is_some(), "Missing renderer for {name}");
        }
    }
}
