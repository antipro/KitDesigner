use super::{ChildRenderer, RenderCtx, render_all_children};
use crate::ast::GxmlNode;
use crate::style::{apply_common_style, parse_size, resolve_color, resolve_icon};
use gpui_kit::component::empty::{
    Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
    collapsible::Collapsible as CollapsibleWidget,
    description_list::DescriptionList,
    grid_layout::{GridItem, grid_layout},
    group_box::{GroupBox, GroupBoxVariant, GroupBoxVariants as _},
    h_resizable, resizable_panel,
    scroll::ScrollableElement as _,
    separator::Separator,
    v_resizable,
};
use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ObjectFit, ParentElement as _, Rems,
    Styled as _, StyledImage as _, Window, div, img, prelude::FluentBuilder as _, px, rems,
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
        "Div" | "Root" | "Theme" => render_div(node, path, ctx, render_child, window, cx),
        "VStack" => render_vstack(node, path, ctx, render_child, window, cx),
        "HStack" => render_hstack(node, path, ctx, render_child, window, cx),
        "Text" => render_text(node, path, ctx, cx),
        "Image" => render_image(node, path, ctx, cx),
        "Separator" => render_separator(node, path, ctx, cx),
        "Scrollable" => render_scrollable(node, path, ctx, render_child, window, cx),
        "Resizable" => render_resizable(node, path, ctx, render_child, window, cx),
        "GridLayout" => render_grid(node, path, ctx, render_child, window, cx),
        "GroupBox" => render_group_box(node, path, ctx, render_child, window, cx),
        "DescriptionList" => render_description_list(node, path, ctx, cx),
        "Empty" => render_empty(node, path, ctx, render_child, window, cx),
        "Collapsible" => render_collapsible(node, path, ctx, render_child, window, cx),
        _ => return None,
    };
    Some(el)
}

fn render_div(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let children = render_all_children(node, path, render_child, window, cx);
    let mut el = div().id(ctx.node_element_id(node, path));
    if node.canonical_tag() == "Theme" && node.attr_any(&["bg", "bg_color"]).is_none() {
        el = el.bg(cx.theme().background).text_color(cx.theme().foreground);
    }
    if node.attr_any(&["flex_direction", "direction"]).is_none() && !children.is_empty() {
        el = el.flex().flex_col();
    }
    if let Some(text) = node.text.as_deref().filter(|t| !t.is_empty()) {
        el = el.child(text.to_owned());
    }
    el = el.children(children);
    apply_common_style(el, node, cx, ctx.include_margin).into_any_element()
}

fn render_vstack(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let children = render_all_children(node, path, render_child, window, cx);
    let mut el = v_flex()
        .id(ctx.node_element_id(node, path))
        .children(children);
    if let Some(text) = node.text.as_deref().filter(|t| !t.is_empty()) {
        el = el.child(text.to_owned());
    }
    apply_common_style(el, node, cx, ctx.include_margin).into_any_element()
}

fn render_hstack(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let children = render_all_children(node, path, render_child, window, cx);
    let mut el = h_flex()
        .id(ctx.node_element_id(node, path))
        .children(children);
    if let Some(text) = node.text.as_deref().filter(|t| !t.is_empty()) {
        el = el.child(text.to_owned());
    }
    apply_common_style(el, node, cx, ctx.include_margin).into_any_element()
}

fn render_text(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let content = node
        .attr_any(&["text", "label", "value"])
        .map(str::to_owned)
        .or_else(|| node.text.clone())
        .unwrap_or_else(|| {
            if ctx.embedded {
                "Text".to_owned()
            } else {
                String::new()
            }
        });
    let el = div().id(ctx.node_element_id(node, path)).child(content);
    apply_common_style(el, node, cx, ctx.include_margin).into_any_element()
}

fn render_image(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let src = node.attr_any(&["src", "path", "source"]).unwrap_or("");
    if src.is_empty() {
        let placeholder = div()
            .id(ctx.node_element_id(node, path))
            .w(px(160.))
            .h(px(100.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(cx.theme().radius)
            .border_1()
            .border_dashed()
            .border_color(cx.theme().border)
            .bg(cx.theme().muted)
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child("Image (set src=...)");
        return apply_common_style(placeholder, node, cx, ctx.include_margin).into_any_element();
    }
    let lookup_key = src.strip_prefix("mem://").unwrap_or(src);
    let mut image = if let Some(mem_img) = ctx.bindings.images.get(lookup_key) {
        img(mem_img.clone()).id(ctx.node_element_id(node, path))
    } else {
        img(src.to_owned()).id(ctx.node_element_id(node, path))
    };
    if let Some(fit) = node.attr_any(&["object_fit", "fit"]) {
        image = image.object_fit(match fit.trim().to_ascii_lowercase().as_str() {
            "cover" => ObjectFit::Cover,
            "contain" => ObjectFit::Contain,
            "fill" => ObjectFit::Fill,
            "scale_down" | "scale-down" => ObjectFit::ScaleDown,
            "none" => ObjectFit::None,
            _ => ObjectFit::Contain,
        });
    }
    apply_common_style(image, node, cx, ctx.include_margin).into_any_element()
}

fn render_separator(node: &GxmlNode, _path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let vertical = matches!(
        node.attr_any(&["orientation", "direction", "axis"]),
        Some("vertical")
    );
    let mut sep = if vertical {
        Separator::vertical()
    } else {
        Separator::horizontal()
    };
    if node.attr_bool(&["dashed"]).unwrap_or(false) {
        sep = sep.dashed();
    }
    if let Some(label) = node.attr("label").filter(|s| !s.is_empty()) {
        sep = sep.label(label.to_owned());
    }
    if let Some(color) = node.attr("color").and_then(|s| resolve_color(s, cx)) {
        sep = sep.color(color);
    }
    apply_common_style(sep, node, cx, ctx.include_margin).into_any_element()
}

fn render_scrollable(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let children = render_all_children(node, path, render_child, window, cx);
    let inner = apply_common_style(
        v_flex()
            .id(ctx.node_element_id(node, path))
            .children(children),
        node,
        cx,
        ctx.include_margin,
    );
    match node
        .attr("axis")
        .unwrap_or("vertical")
        .to_ascii_lowercase()
        .as_str()
    {
        "horizontal" | "x" => inner.overflow_x_scrollbar().into_any_element(),
        "both" => inner.overflow_scrollbar().into_any_element(),
        _ => inner.overflow_y_scrollbar().into_any_element(),
    }
}

fn render_resizable(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let vertical = matches!(
        node.attr_any(&["axis", "direction", "orientation"]),
        Some("vertical")
    );
    let mut group = if vertical {
        v_resizable(ctx.node_element_id(node, path))
    } else {
        h_resizable(ctx.node_element_id(node, path))
    };

    if node.children.is_empty() {
        group = group
            .child(resizable_panel().child(div().p_3().child("Panel 1")))
            .child(resizable_panel().child(div().p_3().child("Panel 2")));
    } else {
        for (idx, child) in node.children.iter().enumerate() {
            let child_path = format!("{path}.{idx}");
            let mut panel = resizable_panel();
            if let Some(sz) = child.attr_f32(&["size", "w", "width"]) {
                panel = panel.size(px(sz));
            }
            if child.attr_bool(&["fixed"]).unwrap_or(false) {
                panel = panel.fixed();
            }
            if child.tag.eq_ignore_ascii_case("ResizablePanel") {
                let inner_children = render_all_children(child, &child_path, render_child, window, cx);
                panel = panel.child(
                    v_flex()
                        .size_full()
                        .min_w_0()
                        .min_h_0()
                        .overflow_hidden()
                        .children(inner_children),
                );
            } else {
                panel = panel.child(render_child(child, &child_path, window, cx));
            }
            group = group.child(panel);
        }
    }

    let host = v_flex()
        .w_full()
        .min_h(px(140.))
        .min_w_0()
        .child(group);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn parse_row_height_rems(raw: Option<&str>) -> Option<Rems> {
    let trimmed = raw?.trim().to_ascii_lowercase();
    if let Some(v) = trimmed.strip_suffix("rem") {
        return v.trim().parse::<f32>().ok().filter(|v| *v > 0.0).map(rems);
    }
    let px_val = trimmed
        .strip_suffix("px")
        .unwrap_or(&trimmed)
        .trim()
        .parse::<f32>()
        .ok()
        .filter(|v| *v > 0.0)?;
    Some(rems(px_val / 16.0))
}

fn render_grid(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(state) = ctx.states.grids.get(&key) else {
        return div().into_any_element();
    };
    let mut grid = grid_layout(ctx.node_element_id(node, path), state, cx);
    if let Some(rh) = parse_row_height_rems(node.attr("row_height")) {
        grid = grid.row_height(rh);
    }
    for (idx, child) in node.children.iter().enumerate() {
        let child_path = format!("{path}.{idx}");
        let item_id = child
            .id()
            .map(str::to_owned)
            .unwrap_or_else(|| format!("item-{idx}"));
        let content = if child.tag.eq_ignore_ascii_case("GridItem") {
            let inner = render_all_children(child, &child_path, render_child, window, cx);
            v_flex()
                .size_full()
                .min_w_0()
                .min_h_0()
                .overflow_hidden()
                .children(inner)
                .into_any_element()
        } else {
            render_child(child, &child_path, window, cx)
        };
        grid = grid.item(GridItem::new(item_id).child(content));
    }
    apply_common_style(grid, node, cx, ctx.include_margin).into_any_element()
}

fn render_group_box(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let children = render_all_children(node, path, render_child, window, cx);
    let mut gb = GroupBox::new().id(ctx.node_element_id(node, path));
    if let Some(title) = node.attr_any(&["title", "label"]).filter(|s| !s.is_empty()) {
        gb = gb.title(title.to_owned());
    }
    gb = gb.with_variant(match node.attr("variant") {
        Some("fill") => GroupBoxVariant::Fill,
        Some("outline") => GroupBoxVariant::Outline,
        Some("normal") => GroupBoxVariant::Normal,
        _ if node.attr("border_color").is_some() || node.attr("border_width").is_some() => {
            GroupBoxVariant::Outline
        }
        _ => GroupBoxVariant::Normal,
    });
    gb = gb.children(children);
    apply_common_style(gb, node, cx, ctx.include_margin).into_any_element()
}

fn render_description_list(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    cx: &App,
) -> AnyElement {
    let mut list = match node.attr_any(&["layout", "direction"]) {
        Some("vertical") => DescriptionList::vertical(),
        _ => DescriptionList::horizontal(),
    };
    list = list.with_size(parse_size(node.attr("size")));
    if let Some(bordered) = node.attr_bool(&["bordered"]) {
        list = list.bordered(bordered);
    }
    if let Some(cols) = node.attr_usize(&["columns", "cols"]) {
        list = list.columns(cols.max(1));
    }

    let mut has_items = false;
    for child in &node.children {
        if child.tag.eq_ignore_ascii_case("DescriptionItem") || child.tag.eq_ignore_ascii_case("Item") {
            has_items = true;
            let label = child.attr_any(&["label", "title"]).unwrap_or("Key").to_owned();
            let value = child
                .attr("value")
                .map(str::to_owned)
                .or_else(|| child.text.clone())
                .unwrap_or_default();
            let span = child.attr_usize(&["span"]).unwrap_or(1).max(1);
            list = list.item(label, value, span);
        }
    }
    if !has_items {
        list = list
            .item("Version", "0.11.0", 1)
            .item("Status", "Active", 1);
    }

    let wrapper = div()
        .id(ctx.node_element_id(node, path))
        .w_full()
        .child(list);
    apply_common_style(wrapper, node, cx, ctx.include_margin).into_any_element()
}

fn render_empty(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let title = node.attr("title").unwrap_or("Nothing here yet").to_owned();
    let desc = node
        .attr_any(&["description", "message"])
        .unwrap_or("Add items or adjust your filters.")
        .to_owned();
    let icon_name = node.attr("icon").unwrap_or("Inbox");

    let mut header = EmptyHeader::new()
        .title(EmptyTitle::new().child(title))
        .description(EmptyDescription::new().child(desc));
    if let Some(icon) = resolve_icon(icon_name) {
        header = header.media(
            EmptyMedia::new()
                .with_variant(EmptyMediaVariant::Icon)
                .child(icon),
        );
    }

    let mut empty = Empty::new().header(header);
    let children = render_all_children(node, path, render_child, window, cx);
    if !children.is_empty() {
        empty = empty.content(EmptyContent::new().children(children));
    }
    apply_common_style(empty, node, cx, ctx.include_margin).into_any_element()
}

fn render_collapsible(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let open = ctx.bool_value(node, path, "open", true);
    let title = node.attr_any(&["title", "label"]).unwrap_or("Details").to_owned();
    let children = render_all_children(node, path, render_child, window, cx);

    let collapsible = CollapsibleWidget::new()
        .open(open)
        .motion_id(ctx.node_element_id(node, path))
        .child(
            h_flex()
                .px_3()
                .py_2()
                .items_center()
                .justify_between()
                .font_semibold()
                .text_color(cx.theme().foreground)
                .child(title)
                .child(
                    Icon::new(if open {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .size_4()
                    .text_color(cx.theme().muted_foreground),
                ),
        )
        .when(!children.is_empty(), |this| {
            this.content(v_flex().gap_2().px_3().pb_3().children(children))
        });

    apply_common_style(collapsible, node, cx, ctx.include_margin).into_any_element()
}
