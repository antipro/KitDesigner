use super::schema::Node;
use gpui::{
    AnyElement, InteractiveElement, IntoElement, Keystroke, ParentElement, Styled, TextAlign, div,
    img, prelude::FluentBuilder, px, rgb,
};
use gpui_component::{
    Disableable, Icon, IconName, StyledExt,
    accordion::Accordion,
    alert::Alert,
    attachment::{Attachment, AttachmentContent, AttachmentDescription, AttachmentTitle},
    avatar::Avatar,
    badge::Badge,
    bubble::Bubble,
    button::{Button, DropdownButton, Toggle},
    checkbox::Checkbox,
    collapsible::Collapsible,
    description_list::DescriptionList,
    form::{Field, Form},
    group_box::GroupBox,
    h_flex,
    kbd::Kbd,
    label::Label,
    marker::{Marker, MarkerContent},
    message::{Message, MessageContent},
    pagination::Pagination,
    progress::Progress,
    radio::Radio,
    rating::Rating,
    shimmer::ShimmerText,
    skeleton::Skeleton,
    spinner::Spinner,
    status_bar::StatusBar,
    stepper::{Stepper, StepperItem},
    switch::Switch,
    tag::Tag,
    text::TextView,
};
/// Prefer real GPUI Kit controls for catalog previews. Complex controls that
/// require retained state use an explicit text fallback until their editor
/// state is wired into the schema renderer.
pub(crate) fn render_catalog_component(node: &Node) -> AnyElement {
    let name = node
        .props
        .component_name
        .as_deref()
        .or(node.props.label.as_deref())
        .unwrap_or("Component");
    let id = node.id.clone();
    let string_property = |key: &str| {
        node.props
            .component_attributes
            .get(key)
            .and_then(serde_json::Value::as_str)
    };
    let bool_property = |key: &str, default: bool| {
        node.props
            .component_attributes
            .get(key)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(default)
    };
    let number_property = |key: &str, default: f32| {
        node.props
            .component_attributes
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .map(|value| value as f32)
            .unwrap_or(default)
    };
    let color_property = |key: &str| {
        let value = node.props.component_attributes.get(key)?;
        value
            .as_u64()
            .and_then(|value| u32::try_from(value).ok())
            .or_else(|| {
                value
                    .as_str()
                    .and_then(|value| u32::from_str_radix(value.trim_start_matches('#'), 16).ok())
            })
    };

    match name {
        "Div" => div()
            .min_w(px(80.))
            .min_h(px(48.))
            .child("Div")
            .into_any_element(),
        // Alert renders itself with `w_full()`. Give it a definite preview
        // width so a width-auto parent layout (for example a newly dropped
        // Div) never has to resolve a percentage against an indefinite size.
        "Alert" => {
            let message = string_property("message").unwrap_or("Your changes have been saved.");
            let mut alert = match string_property("variant").unwrap_or("info") {
                "success" => Alert::success(id.clone(), message),
                "warning" => Alert::warning(id.clone(), message),
                "error" => Alert::error(id.clone(), message),
                _ => Alert::info(id.clone(), message),
            };
            if let Some(title) = string_property("title") {
                alert = alert.title(title.to_owned());
            }
            alert = alert.visible(bool_property("visible", true));
            if bool_property("banner", false) {
                alert = alert.banner();
            }
            div()
                .id(format!("{id}-preview-frame"))
                .w(px(node.props.width.unwrap_or(320.)))
                .when_some(node.props.height, |this, height| {
                    this.h(px(height)).overflow_hidden()
                })
                .child(alert)
                .into_any_element()
        }
        "Accordion" => Accordion::new(id)
            .item(|item| {
                item.title("What is GPUI Kit?")
                    .open(true)
                    .child("A component library for native GPUI applications.")
            })
            .into_any_element(),
        "Attachment" => Attachment::new()
            .content(
                AttachmentContent::new()
                    .title(AttachmentTitle::new("design.sketch"))
                    .description(AttachmentDescription::new("4.2 MB · Sketch file")),
            )
            .into_any_element(),
        "Avatar" => {
            use gpui_component::{Sizable, Size};
            let mut avatar =
                Avatar::new().name(string_property("name").unwrap_or("Jane Doe").to_owned());
            if let Some(source) = string_property("src") {
                avatar = avatar.src(source.to_owned());
            }
            avatar = avatar.with_size(match string_property("size").unwrap_or("medium") {
                "xsmall" => Size::XSmall,
                "small" => Size::Small,
                "large" => Size::Large,
                _ => Size::Medium,
            });
            avatar.into_any_element()
        }
        "Badge" => {
            use gpui_component::{Sizable, Size};
            let mut badge = Badge::new()
                .count(number_property("count", 3.).max(0.) as usize)
                .max(number_property("max", 99.).max(0.) as usize)
                .with_size(match string_property("size").unwrap_or("medium") {
                    "xsmall" => Size::XSmall,
                    "small" => Size::Small,
                    "large" => Size::Large,
                    _ => Size::Medium,
                });
            if let Some(icon) = string_property("icon").and_then(button_icon) {
                badge = badge.icon(icon);
            }
            if let Some(color) = color_property("color") {
                badge = badge.color(rgb(color));
            }
            if bool_property("dot", false) {
                badge = badge.dot();
            }
            badge.into_any_element()
        }
        "Bubble" => Bubble::new().child("A message bubble").into_any_element(),
        "Button" => render_button(node),
        "DropdownButton" => DropdownButton::new(id.clone())
            .button(Button::new(format!("{id}-action")).label("Options"))
            .into_any_element(),
        "Checkbox" => Checkbox::new(id)
            .checked(bool_property("checked", false))
            .label(
                string_property("label")
                    .unwrap_or("Accept terms")
                    .to_owned(),
            )
            .disabled(bool_property("disabled", false))
            .into_any_element(),
        "Icon" => {
            if let Some(path) = string_property("path") {
                Icon::default().path(path.to_owned()).into_any_element()
            } else {
                Icon::new(
                    string_property("icon")
                        .and_then(button_icon)
                        .unwrap_or(IconName::CircleCheck),
                )
                .into_any_element()
            }
        }
        "Image" => img("icons/inbox.svg").size(px(64.)).into_any_element(),
        "Input Field" | "Input" => {
            let disabled = bool_property("disabled", false);
            let value = string_property("value").filter(|value| !value.is_empty());
            let prompt = value
                .or_else(|| string_property("placeholder"))
                .unwrap_or("Enter text…");
            let mut input = div()
                .w_full()
                .px_3()
                .py_2()
                .rounded(px(6.))
                .border_1()
                .border_color(if disabled {
                    rgb(0xe2e8f0)
                } else {
                    rgb(0xcbd5e1)
                })
                .bg(if disabled {
                    rgb(0xf8fafc)
                } else {
                    rgb(0xffffff)
                })
                .text_color(if disabled {
                    rgb(0x94a3b8)
                } else {
                    rgb(0x64748b)
                })
                .child(prompt.to_owned());
            if disabled {
                input = input.opacity(0.65);
            }
            div()
                .v_flex()
                .gap_1()
                .w(px(240.))
                .child(Label::new(
                    string_property("label").unwrap_or("Email address"),
                ))
                .child(input)
                .into_any_element()
        }
        "Textarea" => {
            let disabled = bool_property("disabled", false);
            let rows = number_property("rows", 3.).clamp(1., 20.);
            let value = string_property("value").filter(|value| !value.is_empty());
            let text = value
                .or_else(|| string_property("placeholder"))
                .unwrap_or("Enter text…");
            let height = node.props.height.unwrap_or(rows * 24. + 16.).max(24.);
            let mut field = div()
                .w(px(node.props.width.unwrap_or(240.)))
                .h(px(height))
                .px_3()
                .py_2()
                .rounded(px(6.))
                .border_1()
                .border_color(if disabled {
                    rgb(0xe2e8f0)
                } else {
                    rgb(0xcbd5e1)
                })
                .bg(if disabled {
                    rgb(0xf8fafc)
                } else {
                    rgb(0xffffff)
                })
                .text_color(if disabled {
                    rgb(0x94a3b8)
                } else {
                    rgb(0x64748b)
                })
                .child(text.to_owned());
            if disabled {
                field = field.opacity(0.65);
            }
            field.into_any_element()
        }
        "Kbd" => {
            let keystroke = string_property("keystroke").unwrap_or("cmd-s");
            let mut key = Kbd::new(Keystroke::parse(keystroke).unwrap_or_else(|_| {
                Keystroke::parse("cmd-s").expect("the built-in fallback keystroke is valid")
            }));
            if let Some(appearance) = node
                .props
                .component_attributes
                .get("appearance")
                .and_then(serde_json::Value::as_bool)
            {
                key = key.appearance(appearance);
            }
            if bool_property("outline", false) {
                key = key.outline();
            }
            key.into_any_element()
        }
        "Label" => {
            let mut label = Label::new(string_property("label").unwrap_or("Form label").to_owned());
            if let Some(secondary) = string_property("secondary") {
                label = label.secondary(secondary.to_owned());
            }
            label = label.masked(bool_property("masked", false));
            if let Some(highlights) = string_property("highlights") {
                label = label.highlights(highlights.to_owned());
            }
            label.into_any_element()
        }
        "Marker" => Marker::new()
            .content(MarkerContent::new().text("Today"))
            .into_any_element(),
        "Message" => Message::new()
            .content(MessageContent::new().bubble(Bubble::new().child("Hello there!")))
            .into_any_element(),
        "Pagination" => Pagination::new(id)
            .current_page(2)
            .total_pages(5)
            .into_any_element(),
        "Progress" => Progress::new(id)
            .value(number_property("value", 68.))
            .into_any_element(),
        "Radio" => Radio::new(id)
            .checked(bool_property("checked", false))
            .disabled(bool_property("disabled", false))
            .label(string_property("label").unwrap_or("Option A").to_owned())
            .into_any_element(),
        "Rating" => {
            use gpui_component::Size;
            let mut rating = Rating::new(id)
                .max(number_property("max", 5.).max(1.) as usize)
                .value(number_property("value", 4.).max(0.) as usize)
                .with_size(match string_property("size").unwrap_or("medium") {
                    "xsmall" => Size::XSmall,
                    "small" => Size::Small,
                    "large" => Size::Large,
                    _ => Size::Medium,
                })
                .disabled(bool_property("disabled", false));
            if let Some(color) = color_property("color") {
                rating = rating.color(rgb(color));
            }
            rating.into_any_element()
        }
        "Skeleton" => {
            let mut skeleton = Skeleton::new().w(px(node.props.width.unwrap_or(180.)));
            if bool_property("secondary", false) {
                skeleton = skeleton.secondary();
            }
            skeleton.into_any_element()
        }
        "Spinner" => {
            use gpui_component::{Sizable, Size};
            let size = match string_property("size").unwrap_or("medium") {
                "xsmall" => Size::XSmall,
                "small" => Size::Small,
                "large" => Size::Large,
                _ => Size::Medium,
            };
            let mut spinner = Spinner::new().with_size(size);
            if let Some(path) = string_property("icon") {
                spinner = spinner.icon(Icon::default().path(path.to_owned()));
            }
            if let Some(color) = color_property("color") {
                spinner = spinner.color(rgb(color).into());
            }
            spinner.into_any_element()
        }
        "Switch" => Switch::new(id)
            .checked(bool_property("checked", false))
            .label(string_property("label").unwrap_or("Enabled").to_owned())
            .disabled(bool_property("disabled", false))
            .into_any_element(),
        "Tag" => {
            let variant = match string_property("variant").unwrap_or("primary") {
                "secondary" => gpui_component::tag::TagVariant::Secondary,
                "danger" => gpui_component::tag::TagVariant::Danger,
                "success" => gpui_component::tag::TagVariant::Success,
                "warning" => gpui_component::tag::TagVariant::Warning,
                "info" => gpui_component::tag::TagVariant::Info,
                _ => gpui_component::tag::TagVariant::Primary,
            };
            let mut tag = Tag::new().with_variant(variant);
            if bool_property("outline", false) {
                tag = tag.outline();
            }
            if bool_property("rounded_full", false) {
                tag = tag.rounded_full();
            }
            tag.child("Design").into_any_element()
        }
        "Toggle" => {
            use gpui_component::{Sizable, Size};
            let mut toggle = Toggle::new(id)
                .label(string_property("label").unwrap_or("Bold"))
                .checked(bool_property("checked", false))
                .disabled(bool_property("disabled", false))
                .with_size(match string_property("size").unwrap_or("medium") {
                    "xsmall" => Size::XSmall,
                    "small" => Size::Small,
                    "large" => Size::Large,
                    _ => Size::Medium,
                });
            if let Some(icon) = string_property("icon").and_then(button_icon) {
                toggle = toggle.icon(icon);
            }
            if let Some(tooltip) = string_property("tooltip") {
                toggle = toggle.tooltip(tooltip.to_owned());
            }
            toggle.into_any_element()
        }
        "Collapsible" => Collapsible::new()
            .open(true)
            .child("Details")
            .content("Expanded component content")
            .into_any_element(),
        "DescriptionList" => DescriptionList::new()
            .columns(2)
            .item("Name", "Jane Doe", 1)
            .item("Role", "Designer", 1)
            .item("Team", "Product", 2)
            .into_any_element(),
        "GroupBox" => GroupBox::new()
            .title("Account details")
            .child("Jane Doe")
            .child("jane@example.com")
            .into_any_element(),
        "Form" => Form::new()
            .child(Field::new().label("Name").child("Jane Doe"))
            .child(Field::new().label("Email").child("jane@example.com"))
            .into_any_element(),
        "StatusBar" => StatusBar::new()
            .left("Ready")
            .right("2 items")
            .into_any_element(),
        "Stepper" => Stepper::new(id)
            .selected_index(1)
            .item(StepperItem::new().child("Details"))
            .item(StepperItem::new().child("Review"))
            .item(StepperItem::new().child("Complete"))
            .into_any_element(),
        "TextView" => TextView::markdown(
            id,
            "### Markdown preview\n\nRendered with **GPUI Kit TextView**.",
        )
        .into_any_element(),
        "Shimmer" => ShimmerText::new("Loading your content…")
            .id(id)
            .into_any_element(),
        // These component families need app-level state, data models, or
        // overlays. Show a representative native layout rather than the old
        // empty rectangle while keeping their interaction out of the canvas.
        "Calendar" => preview_card(
            "September 2026",
            [
                "Mo  Tu  We  Th  Fr  Sa  Su",
                "14  15  16  17  18  19  20",
                "21  22  23  24  25  26  27",
            ],
        ),
        "Chart" | "Plot" => div()
            .v_flex()
            .gap_2()
            .child(Label::new("Monthly activity"))
            .child(
                h_flex().h(px(76.)).items_end().gap_2().children(
                    [28., 52., 40., 68., 46., 60., 34.]
                        .into_iter()
                        .enumerate()
                        .map(|(index, height)| {
                            div()
                                .id(format!("{id}-bar-{index}"))
                                .w(px(16.))
                                .h(px(height))
                                .rounded(px(3.))
                                .bg(rgb(0x6366f1))
                        }),
                ),
            )
            .into_any_element(),
        "DataTable" | "Table" => preview_card(
            "Recent items",
            [
                "Name              Status",
                "Draft proposal    In review",
                "Design system     Ready",
            ],
        ),
        "List" | "VirtualList" => preview_card(
            "Tasks",
            [
                "✓  Define layout",
                "◉  Build components",
                "○  Review design",
            ],
        ),
        "Tabs" => preview_card(
            "Overview     Activity     Settings",
            ["Project summary and recent updates"],
        ),
        "Tree" => preview_card(
            "Files",
            ["▾ src", "   ▾ components", "      button.rs", "   main.rs"],
        ),
        "Tooltip" | "HoverCard" | "Popover" => div()
            .v_flex()
            .gap_2()
            .child(Button::new(id).label("Hover for details"))
            .child(Label::new("Tooltip / popover content"))
            .into_any_element(),
        _ => div()
            .v_flex()
            .gap_1()
            .child(Label::new(name))
            .child(
                div()
                    .text_xs()
                    .child("Preview needs retained component state"),
            )
            .into_any_element(),
    }
}

pub(crate) fn render_button(node: &Node) -> AnyElement {
    render_styled_button_preview(node)
}

fn render_styled_button_preview(node: &Node) -> AnyElement {
    let property = |key: &str| node.props.component_attributes.get(key);
    let string = |key: &str| property(key).and_then(serde_json::Value::as_str);
    let boolean = |key: &str| {
        property(key)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
    };
    let number = |key: &str| {
        property(key)
            .and_then(serde_json::Value::as_f64)
            .map(|value| value as f32)
    };
    let label = string("label")
        .or(node.props.label.as_deref())
        .unwrap_or("Button");
    let (mut background, mut foreground, mut border) = match string("variant").unwrap_or("default")
    {
        "primary" => (0x2563eb, 0xffffff, 0x2563eb),
        "secondary" => (0xffffff, 0x0f172a, 0xcbd5e1),
        "danger" => (0xdc2626, 0xffffff, 0xdc2626),
        "info" => (0x0284c7, 0xffffff, 0x0284c7),
        "success" => (0x16a34a, 0xffffff, 0x16a34a),
        "warning" => (0xd97706, 0xffffff, 0xd97706),
        "ghost" => (0xf1f5f9, 0x1e293b, 0xf1f5f9),
        "link" | "text" => (0xffffff, 0x2563eb, 0xffffff),
        _ => (0xffffff, 0x0f172a, 0xcbd5e1),
    };
    if boolean("outline") {
        background = 0xffffff;
        foreground = match string("variant").unwrap_or("default") {
            "danger" => 0xdc2626,
            "success" => 0x16a34a,
            "warning" => 0xd97706,
            _ => 0x2563eb,
        };
        border = foreground;
    }
    if let Some(value) = node.props.bg_color {
        background = value;
    }
    if let Some(value) = node.props.text_color {
        foreground = value;
    }
    if let Some(value) = node.props.border_color {
        border = value;
    }

    let (base_height, pad_x, pad_y, font_size) = match string("size").unwrap_or("medium") {
        "xsmall" => (24., 8., 3., 11.),
        "small" => (30., 10., 5., 12.),
        "large" => (42., 16., 10., 15.),
        _ => (36., 12., 8., 13.),
    };
    let radius =
        number("border_radius").unwrap_or_else(|| match string("rounded").unwrap_or("medium") {
            "none" => 0.,
            "small" => 4.,
            "large" => 12.,
            _ => 7.,
        });
    let mut preview = div()
        .id(node.id.clone())
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .min_h(px(base_height))
        .px(px(if boolean("compact") {
            pad_x / 2.
        } else {
            pad_x
        }))
        .py(px(pad_y))
        .rounded(px(radius))
        .bg(rgb(background))
        .text_color(rgb(foreground))
        .text_size(px(number("font_size").unwrap_or(font_size)))
        .border_1()
        .border_color(rgb(border));
    if let Some(width) = node.props.width.or_else(|| number("width")) {
        preview = preview.w(px(width));
    }
    if let Some(height) = node.props.height.or_else(|| number("height")) {
        preview = preview.h(px(height));
    }
    if let Some(family) = string("font_family") {
        preview = preview.font_family(family.to_owned());
    }
    if let Some(weight) = number("font_weight") {
        preview = preview.font_weight(gpui::FontWeight(weight));
    }
    if let Some(height) = number("line_height") {
        preview = preview.line_height(px(height));
    }
    match string("font_style") {
        Some("italic") => preview = preview.italic(),
        Some("normal") => preview = preview.not_italic(),
        _ => {}
    }
    match string("text_decoration") {
        Some("underline") => preview = preview.underline(),
        Some("line_through") => preview = preview.line_through(),
        Some("none") => preview = preview.text_decoration_none(),
        _ => {}
    }
    if let Some(align) = string("text_align") {
        preview = preview.text_align(match align {
            "center" => TextAlign::Center,
            "right" => TextAlign::Right,
            _ => TextAlign::Left,
        });
    }
    match string("content_align_x") {
        Some("start") => preview = preview.justify_start(),
        Some("end") => preview = preview.justify_end(),
        Some("between") => preview = preview.justify_between(),
        _ => {}
    }
    match string("content_align_y") {
        Some("start") => preview = preview.items_start(),
        Some("end") => preview = preview.items_end(),
        Some("stretch") => preview = preview.items_stretch(),
        _ => {}
    }
    if boolean("disabled") {
        preview = preview.opacity(0.55);
    }
    if let Some(icon) = string("icon").and_then(button_icon) {
        preview = preview.child(Icon::new(icon));
    }
    if boolean("loading") {
        preview = preview.child("…");
    }
    preview.child(label.to_owned()).into_any_element()
}

#[allow(dead_code)]
fn render_interactive_button(node: &Node) -> AnyElement {
    use gpui_component::{
        Selectable, Sizable, Size,
        button::{ButtonRounded, ButtonVariant, ButtonVariants},
    };

    let property = |key: &str| node.props.component_attributes.get(key);
    let string = |key: &str| property(key).and_then(serde_json::Value::as_str);
    let boolean = |key: &str| {
        property(key)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
    };
    let number = |key: &str| {
        property(key)
            .and_then(serde_json::Value::as_f64)
            .map(|value| value as f32)
    };
    let color = |value: Option<u32>| value.map(rgb);

    let label = string("label")
        .or(node.props.label.as_deref())
        .unwrap_or("Button");
    let mut button = Button::new(node.id.clone()).label(label);
    if let Some(variant) = string("variant") {
        let variant = match variant {
            "primary" => ButtonVariant::Primary,
            "secondary" => ButtonVariant::Secondary,
            "danger" => ButtonVariant::Danger,
            "info" => ButtonVariant::Info,
            "success" => ButtonVariant::Success,
            "warning" => ButtonVariant::Warning,
            "ghost" => ButtonVariant::Ghost,
            "link" => ButtonVariant::Link,
            "text" => ButtonVariant::Text,
            _ => ButtonVariant::Default,
        };
        button = button.with_variant(variant);
    }
    if let Some(size) = string("size") {
        button = button.with_size(match size {
            "xsmall" => Size::XSmall,
            "small" => Size::Small,
            "large" => Size::Large,
            _ => Size::Medium,
        });
    }
    if let Some(rounded) = string("rounded") {
        button = button.rounded(match rounded {
            "none" => ButtonRounded::None,
            "small" => ButtonRounded::Small,
            "large" => ButtonRounded::Large,
            _ => ButtonRounded::Medium,
        });
    }
    if boolean("outline") {
        button = button.outline();
    }
    if boolean("compact") {
        button = button.compact();
    }
    button = button
        .disabled(boolean("disabled"))
        .loading(boolean("loading"))
        .selected(boolean("selected"));
    if let Some(value) = string("tooltip") {
        button = button.tooltip(value.to_owned());
    }
    if let Some(value) = string("accessibility_label") {
        button = button.accessibility_label(value.to_owned());
    }
    if let Some(value) = string("accessibility_id") {
        button = button.accessibility_id(value.to_owned());
    }
    if let Some(value) = property("tab_index").and_then(serde_json::Value::as_i64) {
        button = button.tab_index(value as isize);
    }
    if let Some(value) = property("tab_stop").and_then(serde_json::Value::as_bool) {
        button = button.tab_stop(value);
    }
    if let Some(value) = property("dropdown_caret").and_then(serde_json::Value::as_bool) {
        button = button.dropdown_caret(value);
    }
    if let Some(value) = property("toggled").and_then(serde_json::Value::as_bool) {
        button = button.toggled(value);
    }
    if let Some(icon) = string("icon").and_then(button_icon) {
        button = button.icon(icon);
    }

    if let Some(width) = node.props.width.or_else(|| number("width")) {
        button = button.w(px(width));
    }
    if let Some(height) = node.props.height.or_else(|| number("height")) {
        button = button.h(px(height));
    }
    if let Some(width) = number("min_width") {
        button = button.min_w(px(width));
    }
    if let Some(width) = number("max_width") {
        button = button.max_w(px(width));
    }
    if let Some(height) = number("min_height") {
        button = button.min_h(px(height));
    }
    if let Some(height) = number("max_height") {
        button = button.max_h(px(height));
    }
    if let Some(padding) = node.props.padding.or_else(|| number("padding")) {
        button = button.p(px(padding));
    }
    if let Some(margin) = node.props.margin.or_else(|| number("margin")) {
        button = button.m(px(margin));
    }
    if let Some(size) = number("font_size") {
        button = button.text_size(px(size));
    }
    if let Some(family) = string("font_family") {
        button = button.font_family(family.to_owned());
    }
    if let Some(align) = string("text_align") {
        button = button.text_align(match align {
            "center" => TextAlign::Center,
            "right" => TextAlign::Right,
            _ => TextAlign::Left,
        });
    }
    if let Some(weight) = number("font_weight") {
        button = button.font_weight(gpui::FontWeight(weight));
    }
    if let Some(height) = number("line_height") {
        button = button.line_height(px(height));
    }
    match string("font_style") {
        Some("italic") => button = button.italic(),
        Some("normal") => button = button.not_italic(),
        _ => {}
    }
    match string("text_decoration") {
        Some("underline") => button = button.underline(),
        Some("line_through") => button = button.line_through(),
        Some("none") => button = button.text_decoration_none(),
        _ => {}
    }
    match string("content_align_x") {
        Some("start") => button = button.justify_start(),
        Some("end") => button = button.justify_end(),
        Some("between") => button = button.justify_between(),
        Some("center") => button = button.justify_center(),
        _ => {}
    }
    match string("content_align_y") {
        Some("start") => button = button.items_start(),
        Some("end") => button = button.items_end(),
        Some("stretch") => button = button.items_stretch(),
        Some("center") => button = button.items_center(),
        _ => {}
    }
    if let Some(color) = color(node.props.text_color) {
        button = button.text_color(color);
    }
    if let Some(color) = color(node.props.bg_color) {
        button = button.bg(color);
    }
    if node.props.border_width.is_some_and(|value| value > 0.) {
        button = button.border_1();
    }
    if let Some(color) = color(node.props.border_color) {
        button = button.border_color(color);
    }
    if let Some(radius) = number("border_radius") {
        button = button.rounded(px(radius));
    }
    button.into_any_element()
}

fn button_icon(name: &str) -> Option<IconName> {
    Some(match name {
        "CircleCheck" => IconName::CircleCheck,
        "Plus" => IconName::Plus,
        "Search" => IconName::Search,
        "Folder" => IconName::Folder,
        "File" => IconName::File,
        "Play" => IconName::Play,
        "ChevronDown" => IconName::ChevronDown,
        "Loader" => IconName::Loader,
        _ => return None,
    })
}

fn preview_card<const N: usize>(title: &str, rows: [&str; N]) -> AnyElement {
    let mut card = div()
        .v_flex()
        .gap_2()
        .p_3()
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(0xd1d5db))
        .child(Label::new(title.to_owned()));
    for row in rows {
        card = card.child(div().text_sm().child(row.to_owned()));
    }
    card.into_any_element()
}
