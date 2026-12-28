use super::{ChildRenderer, RenderCtx, render_all_children};
use crate::ast::GxmlNode;
use crate::controller::GxmlEventPayload;
use crate::style::{apply_common_style, parse_size, resolve_color, resolve_icon};
use gpui_kit::component::{
    Disableable as _, Icon, IconName, Selectable as _, Sizable as _,
    avatar::{Avatar, AvatarGroup},
    badge::Badge,
    button::{
        Button, ButtonCustomVariant, ButtonGroup, ButtonRounded, ButtonVariant, ButtonVariants as _,
        DropdownButton, Toggle, ToggleGroup, ToggleVariant, ToggleVariants as _,
    },
    clipboard::Clipboard,
    kbd::Kbd,
    label::Label,
    link::Link,
    progress::{Progress, ProgressCircle},
    rating::Rating,
    shimmer::ShimmerText,
    skeleton::Skeleton,
    spinner::Spinner,
    tag::{Tag, TagVariant},
};
use gpui_kit::{
    AnyElement, App, Axis, InteractiveElement as _, IntoElement, Keystroke, ParentElement as _,
    Styled as _, Window, div, px,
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
        "Button" => render_button(node, path, ctx, cx),
        "ButtonGroup" => render_button_group(node, path, ctx, cx),
        "ButtonIcon" => render_button_icon(node, path, ctx, cx),
        "DropdownButton" => render_dropdown_button(node, path, ctx, cx),
        "Toggle" => render_toggle(node, path, ctx, cx),
        "ToggleGroup" => render_toggle_group(node, path, ctx, cx),
        "Label" => render_label(node, path, ctx, cx),
        "Link" => render_link(node, path, ctx, cx),
        "Icon" => render_icon(node, path, ctx, cx),
        "Badge" => render_badge(node, path, ctx, render_child, window, cx),
        "Tag" => render_tag(node, path, ctx, cx),
        "Kbd" => render_kbd(node, path, ctx, cx),
        "Avatar" => render_avatar(node, path, ctx, cx),
        "AvatarGroup" => render_avatar_group(node, path, ctx, cx),
        "Spinner" => render_spinner(node, path, ctx, cx),
        "Skeleton" => render_skeleton(node, path, ctx, cx),
        "ShimmerText" => render_shimmer(node, path, ctx, cx),
        "Progress" => render_progress(node, path, ctx, cx),
        "ProgressCircle" => render_progress_circle(node, path, ctx, cx),
        "Rating" => render_rating(node, path, ctx, cx),
        "Clipboard" => render_clipboard(node, path, ctx, cx),
        _ => return None,
    };
    Some(el)
}

pub(crate) fn button_variant(raw: Option<&str>) -> ButtonVariant {
    match raw.map(str::trim).unwrap_or("default").to_ascii_lowercase().as_str() {
        "primary" => ButtonVariant::Primary,
        "secondary" => ButtonVariant::Secondary,
        "danger" | "destructive" => ButtonVariant::Danger,
        "info" => ButtonVariant::Info,
        "success" => ButtonVariant::Success,
        "warning" => ButtonVariant::Warning,
        "ghost" => ButtonVariant::Ghost,
        "link" => ButtonVariant::Link,
        "text" => ButtonVariant::Text,
        _ => ButtonVariant::Default,
    }
}

fn build_button(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> Button {
    let icon = node.attr("icon").and_then(resolve_icon);
    let label = node
        .attr("label")
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| node.text.clone().filter(|s| !s.is_empty()))
        .or_else(|| {
            if icon.is_none() {
                Some("Button".to_owned())
            } else {
                None
            }
        });

    let variant = if let Some(accent) = node.attr("color").and_then(|s| resolve_color(s, cx)) {
        ButtonVariant::Custom(
            ButtonCustomVariant::new(cx)
                .color(accent)
                .foreground(accent)
                .hover(accent.opacity(0.28))
                .active(accent.opacity(0.38)),
        )
    } else {
        button_variant(node.attr("variant"))
    };

    let mut btn = Button::new(ctx.node_element_id(node, path))
        .with_variant(variant)
        .with_size(parse_size(node.attr("size")));
    if let Some(label) = label {
        btn = btn.label(label);
    }

    if node.attr_bool(&["outline"]).unwrap_or(false) {
        btn = btn.outline();
    }
    if node.attr_bool(&["compact"]).unwrap_or(false) {
        btn = btn.compact();
    }
    if let Some(rounded) = node.attr("rounded") {
        btn = btn.rounded(match rounded {
            "none" => ButtonRounded::None,
            "small" | "sm" => ButtonRounded::Small,
            "large" | "lg" => ButtonRounded::Large,
            _ => ButtonRounded::Medium,
        });
    }
    if node.attr_bool(&["disabled"]).unwrap_or(false) {
        btn = btn.disabled(true);
    }
    if node.attr_bool(&["loading"]).unwrap_or(false) {
        btn = btn.loading(true);
    }
    if node.attr_bool(&["selected"]).unwrap_or(false) {
        btn = btn.selected(true);
    }
    if let Some(caret) = node.attr_bool(&["dropdown_caret"]) {
        btn = btn.dropdown_caret(caret);
    }
    if let Some(tooltip) = node.attr("tooltip").filter(|s| !s.is_empty()) {
        btn = btn.tooltip(tooltip.to_owned());
    }
    if let Some(icon) = icon {
        btn = btn.icon(icon);
    }
    btn = crate::apply_accessibility_id!(btn, node);
    if ctx.interactive
        && let Some(handler) = node.attr("on_click").filter(|s| !s.is_empty())
    {
        let queue = ctx.events.clone();
        let nid = node.id().unwrap_or(path).to_owned();
        let handler = handler.to_owned();
        btn = btn.on_click(move |_, _, _| {
            queue.push(nid.clone(), handler.clone(), GxmlEventPayload::Click);
        });
    }
    btn
}

fn render_button(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let btn = build_button(node, path, ctx, cx);
    apply_common_style(btn, node, cx, ctx.include_margin).into_any_element()
}

fn render_button_group(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let mut group = ButtonGroup::new(ctx.node_element_id(node, path))
        .with_size(parse_size(node.attr("size")));
    if matches!(node.attr_any(&["layout", "orientation"]), Some("vertical")) {
        group = group.layout(Axis::Vertical);
    }
    if node.attr_bool(&["outline"]).unwrap_or(false) {
        group = group.outline();
    }
    if node.attr_bool(&["compact"]).unwrap_or(false) {
        group = group.compact();
    }
    if node.attr_bool(&["multiple"]).unwrap_or(false) {
        group = group.multiple(true);
    }
    if node.children.is_empty() {
        group = group
            .child(Button::new("bg-1").label("First"))
            .child(Button::new("bg-2").label("Second"));
    } else {
        for (idx, child) in node.children.iter().enumerate() {
            let child_path = format!("{path}.{idx}");
            group = group.child(build_button(child, &child_path, ctx, cx));
        }
    }
    apply_common_style(group, node, cx, ctx.include_margin).into_any_element()
}

fn render_button_icon(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let icon = node
        .attr("icon")
        .and_then(resolve_icon)
        .unwrap_or_else(|| Icon::new(IconName::Plus));
    let mut btn = Button::new(ctx.node_element_id(node, path))
        .icon(icon)
        .with_variant(button_variant(node.attr("variant")))
        .with_size(parse_size(node.attr("size")));
    if node.attr_bool(&["outline"]).unwrap_or(false) {
        btn = btn.outline();
    }
    if node.attr_bool(&["disabled"]).unwrap_or(false) {
        btn = btn.disabled(true);
    }
    btn = crate::apply_accessibility_id!(btn, node);
    if ctx.interactive
        && let Some(handler) = node.attr("on_click").filter(|s| !s.is_empty())
    {
        let queue = ctx.events.clone();
        let nid = node.id().unwrap_or(path).to_owned();
        let handler = handler.to_owned();
        btn = btn.on_click(move |_, _, _| {
            queue.push(nid.clone(), handler.clone(), GxmlEventPayload::Click);
        });
    }
    apply_common_style(btn, node, cx, ctx.include_margin).into_any_element()
}

fn render_dropdown_button(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let btn = build_button(node, path, ctx, cx);
    let item_labels: Vec<String> = node
        .children
        .iter()
        .filter_map(|c| c.attr_any(&["label", "title"]).map(str::to_owned))
        .collect();
    let labels = if item_labels.is_empty() {
        vec!["Action 1".to_owned(), "Action 2".to_owned()]
    } else {
        item_labels
    };

    let mut dd = DropdownButton::new(ctx.node_element_id(node, path))
        .button(btn)
        .dropdown_menu(move |mut menu, _, _| {
            for label in &labels {
                menu = menu.label(label.clone());
            }
            menu
        });
    if node.attr_bool(&["outline"]).unwrap_or(false) {
        dd = dd.outline();
    }
    apply_common_style(dd, node, cx, ctx.include_margin).into_any_element()
}

fn build_toggle(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>) -> Toggle {
    let checked = ctx.bool_value(node, path, "checked", false);
    let mut toggle = Toggle::new(ctx.node_element_id(node, path))
        .checked(checked)
        .with_size(parse_size(node.attr("size")))
        .with_variant(match node.attr("variant") {
            Some("outline") => ToggleVariant::Outline,
            _ => ToggleVariant::Ghost,
        })
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));
    if let Some(label) = node.attr("label").filter(|s| !s.is_empty()) {
        toggle = toggle.label(label.to_owned());
    }
    if let Some(icon) = node.attr("icon").and_then(resolve_icon) {
        toggle = toggle.icon(icon);
    }
    if let Some(tooltip) = node.attr("tooltip").filter(|s| !s.is_empty()) {
        toggle = toggle.tooltip(tooltip.to_owned());
    }
    if ctx.interactive {
        let queue = ctx.events.clone();
        let nid = node.id().unwrap_or(path).to_owned();
        let state_key = ctx.state_key(node, path);
        let handler = node.attr("on_change").or(node.attr("on_click")).map(str::to_owned);
        toggle = toggle.on_click(move |next, _, _| {
            if let Some(h) = &handler {
                queue.push(nid.clone(), h.clone(), GxmlEventPayload::Bool(*next));
            } else {
                queue.push(state_key.clone(), "__internal_bool".to_owned(), GxmlEventPayload::Bool(*next));
            }
        });
    }
    toggle
}

fn render_toggle(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let toggle = build_toggle(node, path, ctx);
    apply_common_style(toggle, node, cx, ctx.include_margin).into_any_element()
}

fn render_toggle_group(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let mut group = ToggleGroup::new(ctx.node_element_id(node, path))
        .with_size(parse_size(node.attr("size")));
    if node.attr_bool(&["segmented"]).unwrap_or(false) {
        group = group.segmented();
    }
    if node.attr_bool(&["single"]).unwrap_or(true) {
        group = group.single();
    }
    group = crate::apply_accessibility_id!(group, node);
    if node.children.is_empty() {
        group = group
            .child(Toggle::new("tg-1").label("Left"))
            .child(Toggle::new("tg-2").label("Center"))
            .child(Toggle::new("tg-3").label("Right"));
    } else {
        for (idx, child) in node.children.iter().enumerate() {
            let child_path = format!("{path}.{idx}");
            group = group.child(build_toggle(child, &child_path, ctx));
        }
    }
    apply_common_style(group, node, cx, ctx.include_margin).into_any_element()
}

fn render_label(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let text = node
        .attr_any(&["label", "text"])
        .map(str::to_owned)
        .or_else(|| node.text.clone())
        .unwrap_or_else(|| "Label".to_owned());
    let mut label = Label::new(text).id(ctx.node_element_id(node, path));
    if let Some(sec) = node.attr("secondary").filter(|s| !s.is_empty()) {
        label = label.secondary(sec.to_owned());
    }
    if let Some(masked) = node.attr_bool(&["masked"]) {
        label = label.masked(masked);
    }
    if let Some(highlights) = node.attr("highlights").filter(|s| !s.is_empty()) {
        label = label.highlights(highlights.to_owned());
    }
    if let Some(selectable) = node.attr_bool(&["selectable"]) {
        label = label.selectable(selectable);
    }
    apply_common_style(label, node, cx, ctx.include_margin).into_any_element()
}

fn render_link(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let label = node
        .attr_any(&["label", "text"])
        .map(str::to_owned)
        .or_else(|| node.text.clone())
        .unwrap_or_else(|| "Link".to_owned());
    let mut link = Link::new(ctx.node_element_id(node, path)).child(label);
    if let Some(href) = node.attr("href").filter(|s| !s.is_empty()) {
        link = link.href(href.to_owned());
    }
    if node.attr_bool(&["disabled"]).unwrap_or(false) {
        link = link.disabled(true);
    }
    if ctx.interactive
        && let Some(handler) = node.attr("on_click").filter(|s| !s.is_empty())
    {
        let queue = ctx.events.clone();
        let nid = node.id().unwrap_or(path).to_owned();
        let handler = handler.to_owned();
        link = link.on_click(move |_, _, _| {
            queue.push(nid.clone(), handler.clone(), GxmlEventPayload::Click);
        });
    }
    apply_common_style(link, node, cx, ctx.include_margin).into_any_element()
}

fn render_icon(node: &GxmlNode, _path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let icon = node
        .attr("path")
        .filter(|s| !s.is_empty())
        .map(|p| Icon::empty().path(p.to_owned()))
        .or_else(|| node.attr("icon").and_then(resolve_icon))
        .unwrap_or_else(|| Icon::new(IconName::CircleCheck));
    let icon = icon.with_size(parse_size(node.attr("size")));
    apply_common_style(icon, node, cx, ctx.include_margin).into_any_element()
}

fn render_badge(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut badge = Badge::new().with_size(parse_size(node.attr("size")));
    if node.attr_bool(&["dot"]).unwrap_or(false) {
        badge = badge.dot();
    } else if let Some(icon) = node.attr("icon").and_then(resolve_icon) {
        badge = badge.icon(icon);
    } else {
        badge = badge.count(node.attr_usize(&["count"]).unwrap_or(3));
    }
    if let Some(max) = node.attr_usize(&["max"]) {
        badge = badge.max(max);
    }
    if let Some(color) = node.attr("color").and_then(|s| resolve_color(s, cx)) {
        badge = badge.color(color);
    }
    let children = render_all_children(node, path, render_child, window, cx);
    if let Some(first) = children.into_iter().next() {
        badge = badge.child(first);
    }
    let host = div().id(ctx.node_element_id(node, path)).child(badge);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_tag(node: &GxmlNode, _path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let label = node
        .attr_any(&["label", "text"])
        .map(str::to_owned)
        .or_else(|| node.text.clone())
        .unwrap_or_else(|| "Tag".to_owned());
    let variant = match node.attr("variant").unwrap_or("primary") {
        "secondary" => TagVariant::Secondary,
        "danger" | "destructive" => TagVariant::Danger,
        "success" => TagVariant::Success,
        "warning" => TagVariant::Warning,
        "info" => TagVariant::Info,
        _ => TagVariant::Primary,
    };
    let mut tag = Tag::new()
        .with_variant(variant)
        .with_size(parse_size(node.attr("size")))
        .child(label);
    if node.attr_bool(&["outline"]).unwrap_or(false) {
        tag = tag.outline();
    }
    apply_common_style(tag, node, cx, ctx.include_margin).into_any_element()
}

fn render_kbd(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let mut kbd = if let Some(label) = node.attr("label").filter(|s| !s.is_empty()) {
        Kbd::label(label.to_owned())
    } else {
        let stroke_str = node.attr("keystroke").unwrap_or("cmd-s");
        let keystroke = Keystroke::parse_with_os(
            stroke_str,
            if cfg!(target_os = "macos") {
                gpui_kit::OperatingSystem::Mac
            } else if cfg!(target_os = "windows") {
                gpui_kit::OperatingSystem::Windows
            } else {
                gpui_kit::OperatingSystem::Linux
            },
        )
        .unwrap_or_else(|_| Keystroke::parse("cmd-s").unwrap());
        Kbd::new(keystroke)
    };
    if let Some(app) = node.attr_bool(&["appearance"]) {
        kbd = kbd.appearance(app);
    }
    if node.attr_bool(&["outline"]).unwrap_or(false) {
        kbd = kbd.outline();
    }
    let host = div().id(ctx.node_element_id(node, path)).child(kbd);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_avatar(node: &GxmlNode, _path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let mut avatar = Avatar::new().with_size(parse_size(node.attr("size")));
    if let Some(name) = node.attr("name").filter(|s| !s.is_empty()) {
        avatar = avatar.name(name.to_owned());
    } else if node.attr("src").is_none() {
        avatar = avatar.name("JD");
    }
    if let Some(src) = node.attr("src").filter(|s| !s.is_empty()) {
        avatar = avatar.src(src.to_owned());
    }
    apply_common_style(avatar, node, cx, ctx.include_margin).into_any_element()
}

fn render_avatar_group(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let mut group = AvatarGroup::new().with_size(parse_size(node.attr("size")));
    if let Some(limit) = node.attr_usize(&["limit"]) {
        group = group.limit(limit);
    }
    if node.attr_bool(&["ellipsis"]).unwrap_or(false) {
        group = group.ellipsis();
    }
    if node.children.is_empty() {
        group = group
            .child(Avatar::new().name("Alice"))
            .child(Avatar::new().name("Bob"))
            .child(Avatar::new().name("Charlie"));
    } else {
        for child in &node.children {
            let mut av = Avatar::new();
            if let Some(name) = child.attr("name") {
                av = av.name(name.to_owned());
            }
            if let Some(src) = child.attr("src") {
                av = av.src(src.to_owned());
            }
            group = group.child(av);
        }
    }
    let host = div().id(ctx.node_element_id(node, path)).child(group);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_spinner(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let mut spinner = Spinner::new().with_size(parse_size(node.attr("size")));
    if let Some(color) = node.attr("color").and_then(|s| resolve_color(s, cx)) {
        spinner = spinner.color(color);
    }
    if let Some(icon) = node.attr("icon").and_then(resolve_icon) {
        spinner = spinner.icon(icon);
    }
    let host = div().id(ctx.node_element_id(node, path)).child(spinner);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_skeleton(node: &GxmlNode, _path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let mut sk = Skeleton::new().w(px(160.)).h(px(20.));
    if node.attr_bool(&["secondary"]).unwrap_or(false) {
        sk = sk.secondary();
    }
    apply_common_style(sk, node, cx, ctx.include_margin).into_any_element()
}

fn render_shimmer(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let text = node
        .attr_any(&["text", "label"])
        .map(str::to_owned)
        .or_else(|| node.text.clone())
        .unwrap_or_else(|| "Thinking…".to_owned());
    let mut shimmer = ShimmerText::new(text).id(ctx.node_element_id(node, path));
    if let Some(rev) = node.attr_bool(&["reverse"]) {
        shimmer = shimmer.reverse(rev);
    }
    apply_common_style(shimmer, node, cx, ctx.include_margin).into_any_element()
}

fn render_progress(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let value = node.attr_f32(&["value"]).unwrap_or(68.0).clamp(0.0, 100.0);
    let mut prog = Progress::new(ctx.node_element_id(node, path))
        .w(px(220.))
        .value(value);
    if let Some(loading) = node.attr_bool(&["loading"]) {
        prog = prog.loading(loading);
    }
    if let Some(color) = node.attr("color").and_then(|s| resolve_color(s, cx)) {
        prog = prog.color(color);
    }
    prog = crate::apply_accessibility_id!(prog, node);
    apply_common_style(prog, node, cx, ctx.include_margin).into_any_element()
}

fn render_progress_circle(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let value = node.attr_f32(&["value"]).unwrap_or(68.0).clamp(0.0, 100.0);
    let mut prog = ProgressCircle::new(ctx.node_element_id(node, path))
        .with_size(parse_size(node.attr("size")))
        .value(value);
    if let Some(loading) = node.attr_bool(&["loading"]) {
        prog = prog.loading(loading);
    }
    if let Some(color) = node.attr("color").and_then(|s| resolve_color(s, cx)) {
        prog = prog.color(color);
    }
    prog = crate::apply_accessibility_id!(prog, node);
    apply_common_style(prog, node, cx, ctx.include_margin).into_any_element()
}

fn render_rating(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let value = ctx.index_value(node, path, "value", 4);
    let max = node.attr_usize(&["max"]).unwrap_or(5).max(1);
    let mut rating = Rating::new(ctx.node_element_id(node, path))
        .with_size(parse_size(node.attr("size")))
        .max(max)
        .value(value)
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));
    if let Some(color) = node.attr("color").and_then(|s| resolve_color(s, cx)) {
        rating = rating.color(color);
    }
    if ctx.interactive {
        let queue = ctx.events.clone();
        let nid = node.id().unwrap_or(path).to_owned();
        let state_key = ctx.state_key(node, path);
        let handler = node.attr("on_change").or(node.attr("on_click")).map(str::to_owned);
        rating = rating.on_click(move |val, _, _| {
            if let Some(h) = &handler {
                queue.push(nid.clone(), h.clone(), GxmlEventPayload::Index(*val));
            } else {
                queue.push(state_key.clone(), "__internal_index".to_owned(), GxmlEventPayload::Index(*val));
            }
        });
    }
    apply_common_style(rating, node, cx, ctx.include_margin).into_any_element()
}

fn render_clipboard(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let value = node.attr("value").unwrap_or("gpui-kit").to_owned();
    let mut clip = Clipboard::new(ctx.node_element_id(node, path))
        .with_size(parse_size(node.attr("size")))
        .value(value);
    if let Some(label) = node.attr("label").filter(|s| !s.is_empty()) {
        clip = clip.label(label.to_owned());
    }
    if let Some(tooltip) = node.attr("tooltip").filter(|s| !s.is_empty()) {
        clip = clip.tooltip(tooltip.to_owned());
    }
    clip = crate::apply_accessibility_id!(clip, node);
    let host = div().id(format!("clip-host-{}", node.uid)).child(clip);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}
