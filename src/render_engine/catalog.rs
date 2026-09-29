use super::schema::Node;
use gpui::{
    AnyElement, InteractiveElement, IntoElement, Keystroke, ParentElement, Styled, div, img, px,
    rgb,
};
use gpui_component::{
    Icon, IconName, StyledExt,
    accordion::Accordion,
    alert::Alert,
    attachment::{Attachment, AttachmentContent, AttachmentDescription, AttachmentTitle},
    avatar::Avatar,
    badge::Badge,
    bubble::Bubble,
    button::{Button, ButtonVariants as _, DropdownButton, Toggle},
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

    match name {
        "Div" => div()
            .min_w(px(80.))
            .min_h(px(48.))
            .child("Div")
            .into_any_element(),
        // Alert renders itself with `w_full()`. Give it a definite preview
        // width so a width-auto parent layout (for example a newly dropped
        // Div) never has to resolve a percentage against an indefinite size.
        "Alert" => div()
            .id(format!("{id}-preview-frame"))
            .w(px(node.props.width.unwrap_or(320.)))
            .child(Alert::info(id, "Your changes have been saved."))
            .into_any_element(),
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
        "Avatar" => Avatar::new().name("Jane Doe").into_any_element(),
        "Badge" => Badge::new().count(3).into_any_element(),
        "Bubble" => Bubble::new().child("A message bubble").into_any_element(),
        "Button" => Button::new(id).primary().label(name).into_any_element(),
        "DropdownButton" => DropdownButton::new(id)
            .button(Button::new("dropdown-action").label("Options"))
            .into_any_element(),
        "Checkbox" => Checkbox::new(id)
            .checked(true)
            .label("Accept terms")
            .into_any_element(),
        "Icon" => Icon::new(IconName::CircleCheck).into_any_element(),
        "Image" => img("icons/inbox.svg").size(px(64.)).into_any_element(),
        "Input Field" | "Input" => div()
            .v_flex()
            .gap_1()
            .w(px(240.))
            .child(Label::new("Email address"))
            .child(
                div()
                    .w_full()
                    .px_3()
                    .py_2()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(rgb(0xcbd5e1))
                    .bg(rgb(0xffffff))
                    .text_color(rgb(0x64748b))
                    .child("name@example.com"),
            )
            .into_any_element(),
        "Kbd" => Kbd::new(Keystroke::parse("cmd-s").expect("valid shortcut")).into_any_element(),
        "Label" => Label::new("Form label").into_any_element(),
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
        "Progress" => Progress::new(id).value(68.).into_any_element(),
        "Radio" => Radio::new(id)
            .checked(true)
            .label("Option A")
            .into_any_element(),
        "Rating" => Rating::new(id).value(4).disabled(true).into_any_element(),
        "Skeleton" => Skeleton::new().w(px(180.)).into_any_element(),
        "Spinner" => Spinner::new().into_any_element(),
        "Switch" => Switch::new(id)
            .checked(true)
            .label("Enabled")
            .into_any_element(),
        "Tag" => Tag::new().child("Design").into_any_element(),
        "Toggle" => Toggle::new(id)
            .label("Bold")
            .checked(true)
            .into_any_element(),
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
