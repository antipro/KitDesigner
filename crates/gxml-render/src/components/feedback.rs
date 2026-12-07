use super::{ChildRenderer, RenderCtx, render_all_children};
use crate::ast::GxmlNode;
use crate::style::{apply_common_style, parse_size, resolve_icon};
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, StyledExt as _, v_flex,
    alert::{Alert, AlertVariant},
    attachment::{Attachment, AttachmentContent, AttachmentDescription, AttachmentStatus, AttachmentTitle},
    bubble::{Bubble, BubbleContent, BubbleVariant},
    button::{Button, ButtonVariants as _},
    dialog::{AlertDialog, Dialog},
    hover_card::HoverCard,
    live_region::LiveRegion,
    marker::{Marker, MarkerContent, MarkerIcon},
    message::{Message, MessageAlignment, MessageContent, MessageHeader},
    popover::Popover,
    sheet::Sheet,
    tooltip::Tooltip,
};
use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

pub fn try_render(
    tag: &str,
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let el = match tag {
        "Alert" => render_alert(node, path, ctx, cx),
        "Tooltip" => render_tooltip(node, path, ctx, render_child, window, cx),
        "Popover" => render_popover(node, path, ctx, render_child, window, cx),
        "HoverCard" => render_hover_card(node, path, ctx, render_child, window, cx),
        "Dialog" => render_dialog(node, path, ctx, render_child, window, cx),
        "AlertDialog" => render_alert_dialog(node, path, ctx, render_child, window, cx),
        "Sheet" => render_sheet(node, path, ctx, render_child, window, cx),
        "Notification" => render_notification(node, path, ctx, cx),
        "Bubble" => render_bubble(node, path, ctx, render_child, window, cx),
        "Message" => render_message(node, path, ctx, render_child, window, cx),
        "MessageScroller" => render_message_scroller(node, path, ctx, cx),
        "Attachment" => render_attachment(node, path, ctx, cx),
        "Marker" => render_marker(node, path, ctx, cx),
        "LiveRegion" => render_live_region(node, path, ctx, cx),
        _ => return None,
    };
    Some(el)
}

fn render_alert(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let message = node
        .attr_any(&["message", "description"])
        .map(str::to_owned)
        .or_else(|| node.text.clone())
        .unwrap_or_else(|| "Your changes have been saved.".to_owned());
    let variant = match node.attr("variant").unwrap_or("info") {
        "default" => AlertVariant::Default,
        "success" => AlertVariant::Success,
        "warning" => AlertVariant::Warning,
        "error" | "danger" => AlertVariant::Error,
        _ => AlertVariant::Info,
    };
    let mut alert = Alert::new(ctx.node_element_id(node, path), message)
        .with_variant(variant)
        .with_size(parse_size(node.attr("size")))
        .visible(node.attr_bool(&["visible"]).unwrap_or(true));
    if let Some(title) = node.attr("title").filter(|s| !s.is_empty()) {
        alert = alert.title(title.to_owned());
    }
    if node.attr_bool(&["banner"]).unwrap_or(false) {
        alert = alert.banner();
    }
    if let Some(icon) = node.attr("icon").and_then(resolve_icon) {
        alert = alert.icon(icon);
    }
    apply_common_style(alert, node, cx, ctx.include_margin).into_any_element()
}

fn render_tooltip(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let tip = node
        .attr_any(&["tooltip", "text", "label"])
        .unwrap_or("Tooltip text")
        .to_owned();
    let children = render_all_children(node, path, render_child, window, cx);
    let host = div()
        .id(ctx.node_element_id(node, path))
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx));
    let host = if children.is_empty() {
        host.px_3()
            .py_1()
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(cx.theme().border)
            .child("Hover for tooltip")
    } else {
        host.children(children)
    };
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn split_trigger_content(
    node: &GxmlNode,
    path: &str,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> (Option<AnyElement>, Vec<AnyElement>) {
    let mut trigger = None;
    let mut content = Vec::new();
    for (idx, child) in node.children.iter().enumerate() {
        let child_path = format!("{path}.{idx}");
        if child.tag.eq_ignore_ascii_case("Trigger") {
            let mut inner = render_all_children(child, &child_path, render_child, window, cx);
            trigger = inner.drain(..).next();
        } else if child.tag.eq_ignore_ascii_case("Content") {
            content.extend(render_all_children(child, &child_path, render_child, window, cx));
        } else {
            content.push(render_child(child, &child_path, window, cx));
        }
    }
    (trigger, content)
}

fn render_popover(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (trigger_el, content) = split_trigger_content(node, path, render_child, window, cx);
    let trigger_label = node.attr("trigger").unwrap_or("Open Popover").to_owned();
    let text_fallback = node
        .attr_any(&["content", "text"])
        .map(str::to_owned)
        .or_else(|| node.text.clone())
        .unwrap_or_else(|| "Popover content".to_owned());

    let mut pop = Popover::new(ctx.node_element_id(node, path))
        .default_open(node.attr_bool(&["open"]).unwrap_or(false))
        .arrow(node.attr_bool(&["arrow"]).unwrap_or(false));

    if trigger_el.is_none() {
        pop = pop.trigger(Button::new(format!("pop-trig-{}", node.uid)).label(trigger_label));
    }
    if content.is_empty() {
        pop = pop.content(move |_, _, _| div().child(text_fallback.clone()));
    } else {
        pop = pop.children(content);
    }
    apply_common_style(pop, node, cx, ctx.include_margin).into_any_element()
}

fn render_hover_card(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (_, content) = split_trigger_content(node, path, render_child, window, cx);
    let trigger_label = node.attr("trigger").unwrap_or("@gpui-kit").to_owned();
    let text_fallback = node
        .attr_any(&["content", "text"])
        .map(str::to_owned)
        .or_else(|| node.text.clone())
        .unwrap_or_else(|| "HoverCard details".to_owned());

    let mut card = HoverCard::new(ctx.node_element_id(node, path))
        .trigger(Button::new(format!("hc-trig-{}", node.uid)).link().label(trigger_label));
    if content.is_empty() {
        card = card.content(move |_, _, _| div().child(text_fallback.clone()));
    } else {
        card = card.children(content);
    }
    apply_common_style(card, node, cx, ctx.include_margin).into_any_element()
}

fn render_dialog(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let title = node.attr("title").unwrap_or("Dialog").to_owned();
    let trigger_label = node.attr("trigger").unwrap_or("Open Dialog").to_owned();
    let children = render_all_children(node, path, render_child, window, cx);
    let mut dialog = Dialog::new(cx)
        .title(title)
        .trigger(Button::new(format!("dlg-trig-{}", node.uid)).label(trigger_label))
        .overlay(false);
    if children.is_empty() {
        dialog = dialog.child(div().text_sm().child("Dialog body content"));
    } else {
        dialog = dialog.children(children);
    }
    apply_common_style(dialog, node, cx, ctx.include_margin).into_any_element()
}

fn render_alert_dialog(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let title = node.attr("title").unwrap_or("Are you sure?").to_owned();
    let trigger_label = node.attr("trigger").unwrap_or("Delete…").to_owned();
    let children = render_all_children(node, path, render_child, window, cx);
    let mut dlg = AlertDialog::new(cx)
        .title(title)
        .trigger(Button::new(format!("adlg-trig-{}", node.uid)).label(trigger_label));
    if node.attr_bool(&["confirm"]) == Some(true) {
        dlg = dlg.confirm();
    }
    if let Some(desc) = node.attr("description").filter(|s| !s.is_empty()) {
        dlg = dlg.description(desc.to_owned());
    }
    if let Some(icon) = node.attr("icon").and_then(resolve_icon) {
        dlg = dlg.icon(icon);
    }
    if let Some(ok_text) = node.attr("ok_text").filter(|s| !s.is_empty()) {
        dlg = dlg.ok_text(ok_text.to_owned());
    }
    if let Some(variant) = node.attr("ok_variant").filter(|s| !s.is_empty()) {
        dlg = dlg.ok_variant(super::basic::button_variant(Some(variant)));
    }
    if let Some(cancel_text) = node.attr("cancel_text").filter(|s| !s.is_empty()) {
        dlg = dlg.cancel_text(cancel_text.to_owned());
    }
    if let Some(show_cancel) = node.attr_bool(&["show_cancel"]) {
        dlg = dlg.show_cancel(show_cancel);
    }
    if let Some(close_button) = node.attr_bool(&["close_button"]) {
        dlg = dlg.close_button(close_button);
    }
    if let Some(keyboard) = node.attr_bool(&["keyboard"]) {
        dlg = dlg.keyboard(keyboard);
    }
    if node.attr_bool(&["centered"]) == Some(true) {
        dlg = dlg.centered();
    }
    if let Some(w) = node.attr_f32(&["w", "width"]) {
        dlg = dlg.width(px(w));
    }
    if children.is_empty() && node.attr("description").is_none_or(str::is_empty) {
        dlg = dlg.child(div().text_sm().child("This action cannot be undone."));
    } else if !children.is_empty() {
        dlg = dlg.children(children);
    }
    apply_common_style(dlg, node, cx, ctx.include_margin).into_any_element()
}

fn render_sheet(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let title = node.attr("title").unwrap_or("Sheet").to_owned();
    let children = render_all_children(node, path, render_child, window, cx);
    let mut sheet = Sheet::new(window, cx)
        .title(title)
        .overlay(false)
        .size(px(node.attr_f32(&["w", "width", "size"]).unwrap_or(320.)));
    if children.is_empty() {
        sheet = sheet.child(div().p_4().child("Sheet body"));
    } else {
        sheet = sheet.children(children);
    }
    apply_common_style(sheet, node, cx, ctx.include_margin).into_any_element()
}

fn render_notification(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let title = node.attr("title").unwrap_or("Notification").to_owned();
    let msg = node
        .attr_any(&["message", "description"])
        .unwrap_or("Operation completed successfully.")
        .to_owned();
    let card = v_flex()
        .id(ctx.node_element_id(node, path))
        .w(px(300.))
        .gap_1()
        .p_3()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().popover)
        .text_color(cx.theme().popover_foreground)
        .shadow_md()
        .child(div().font_semibold().text_sm().child(title))
        .child(div().text_xs().text_color(cx.theme().muted_foreground).child(msg));
    apply_common_style(card, node, cx, ctx.include_margin).into_any_element()
}

fn render_bubble(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let variant = match node.attr("variant").unwrap_or("filled") {
        "secondary" => BubbleVariant::Secondary,
        "muted" => BubbleVariant::Muted,
        "tinted" => BubbleVariant::Tinted,
        "outline" => BubbleVariant::Outline,
        "ghost" => BubbleVariant::Ghost,
        "destructive" | "danger" => BubbleVariant::Destructive,
        _ => BubbleVariant::Filled,
    };
    let alignment = match node.attr("alignment") {
        Some("end") => MessageAlignment::End,
        _ => MessageAlignment::Start,
    };
    let text = node
        .attr_any(&["text", "message"])
        .map(str::to_owned)
        .or_else(|| node.text.clone())
        .unwrap_or_else(|| "Hello from GXML!".to_owned());
    let children = render_all_children(node, path, render_child, window, cx);
    let content = if children.is_empty() {
        BubbleContent::new().child(text)
    } else {
        BubbleContent::new().children(children)
    };
    let bubble = Bubble::new()
        .with_variant(variant)
        .alignment(alignment)
        .content(content);
    apply_common_style(bubble, node, cx, ctx.include_margin).into_any_element()
}

fn render_message(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let alignment = match node.attr("alignment") {
        Some("end") => MessageAlignment::End,
        _ => MessageAlignment::Start,
    };
    let children = render_all_children(node, path, render_child, window, cx);
    let text = node
        .attr_any(&["text", "content", "message"])
        .map(str::to_owned)
        .or_else(|| node.text.clone())
        .unwrap_or_else(|| "Message body".to_owned());
    let mut msg = Message::new()
        .id(ctx.node_element_id(node, path))
        .alignment(alignment);
    if let Some(header) = node.attr("author").filter(|s| !s.is_empty()) {
        msg = msg.header(MessageHeader::new().child(header.to_owned()));
    }
    if children.is_empty() {
        msg = msg.content(
            MessageContent::new()
                .child(Bubble::new().content(BubbleContent::new().child(text))),
        );
    } else {
        msg = msg.content(MessageContent::new().child(v_flex().gap_2().children(children)));
    }
    apply_common_style(msg, node, cx, ctx.include_margin).into_any_element()
}

fn render_message_scroller(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let host = v_flex()
        .id(ctx.node_element_id(node, path))
        .gap_2()
        .p_3()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(cx.theme().border)
        .child(
            Message::new()
                .header(MessageHeader::new().child("Assistant"))
                .content(
                    MessageContent::new()
                        .child(Bubble::new().content(BubbleContent::new().child("Ready to help!"))),
                ),
        );
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_attachment(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let title = node.attr_any(&["title", "label"]).unwrap_or("design.gxml").to_owned();
    let desc = node.attr("description").unwrap_or("4.2 KB").to_owned();
    let status = match node.attr("status").unwrap_or("complete") {
        "pending" => AttachmentStatus::Pending,
        "uploading" => AttachmentStatus::Uploading,
        "processing" => AttachmentStatus::Processing,
        "failed" => AttachmentStatus::Failed,
        _ => AttachmentStatus::Complete,
    };
    let mut att = Attachment::new()
        .id(ctx.node_element_id(node, path))
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new(title))
                .description(AttachmentDescription::new(desc)),
        )
        .status(status);
    if let Some(progress) = node.attr_f32(&["progress"]) {
        att = att.progress(progress);
    }
    if let Some(tooltip) = node.attr("tooltip").filter(|s| !s.is_empty()) {
        att = att.tooltip(tooltip.to_owned());
    }
    if let Some(axis) = node.attr("axis") {
        let parsed = match axis {
            "vertical" => gpui_kit::Axis::Vertical,
            _ => gpui_kit::Axis::Horizontal,
        };
        att = att.axis(parsed);
    }
    apply_common_style(att, node, cx, ctx.include_margin).into_any_element()
}

fn render_marker(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let text = node.attr_any(&["text", "label"]).unwrap_or("Step completed").to_owned();
    let mut marker = Marker::new()
        .id(ctx.node_element_id(node, path))
        .content(MarkerContent::new().child(text));
    if let Some(icon) = node.attr("icon").and_then(resolve_icon) {
        marker = marker.icon(MarkerIcon::new().child(icon));
    }
    if let Some(loading) = node.attr_bool(&["loading"]) {
        marker = marker.loading(loading);
    }
    apply_common_style(marker, node, cx, ctx.include_margin).into_any_element()
}

fn render_live_region(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let text = node
        .attr_any(&["text", "label"])
        .map(str::to_owned)
        .or_else(|| node.text.clone())
        .unwrap_or_else(|| "Status updated".to_owned());
    let mut region = LiveRegion::new(ctx.node_element_id(node, path), text);
    if node.attr_bool(&["assertive"]).unwrap_or(false) {
        region = region.assertive();
    }
    apply_common_style(region, node, cx, ctx.include_margin).into_any_element()
}
