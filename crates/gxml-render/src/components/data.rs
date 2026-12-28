use super::{ChildRenderer, RenderCtx, render_all_children};
use crate::ast::GxmlNode;
use crate::style::{apply_common_style, parse_size, resolve_color};
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, StyledExt as _, v_flex,
    carousel::{Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious},
    chart::{AreaChart, BarChart, LineChart, PieChart},
    command::{Command, CommandGroup, CommandItem},
    diff::Diff,
    group_box::GroupBoxVariant,
    list::List,
    scroll::ScrollbarMode,
    setting::{
        NumberFieldOptions, SettingField, SettingGroup, SettingItem, SettingPage, SettingSection,
        Settings,
    },
    table::{DataTable, Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow},
    text::TextView,
    tree::tree,
};
use gpui_kit::{
    AnyElement, App, Axis, Hsla, InteractiveElement as _, IntoElement, ParentElement, SharedString,
    Styled as _, Window, div, px,
};

#[derive(Clone)]
struct ChartDatum {
    label: String,
    value: f64,
    color: Hsla,
}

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
        "Table" => render_declarative_table(node, path, ctx, render_child, window, cx),
        "DataTable" => render_data_table(node, path, ctx, cx),
        "List" => render_list(node, path, ctx, cx),
        "Tree" => render_tree(node, path, ctx, cx),
        "TextView" => render_text_view(node, path, ctx, cx),
        "Carousel" => render_carousel(node, path, ctx, render_child, window, cx),
        "Chart" | "LineChart" | "BarChart" | "AreaChart" | "PieChart" => {
            render_chart(tag, node, path, ctx, cx)
        }
        "Command" => render_command(node, path, ctx, cx),
        "Diff" => render_diff(node, path, ctx, cx),
        "Settings" => render_settings(node, path, ctx, cx),
        "Dock" | "Questionnaire" | "VirtualList" => {
            render_workspace_widget(tag, node, path, ctx, render_child, window, cx)
        }
        _ => return None,
    };
    Some(el)
}

fn render_declarative_table(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut table = crate::apply_accessibility_id!(
        Table::new()
            .id(ctx.node_element_id(node, path))
            .with_size(parse_size(node.attr("size"))),
        node
    );
    let mut has_parts = false;

    for (idx, child) in node.children.iter().enumerate() {
        let cpath = format!("{path}.{idx}");
        if child.tag.eq_ignore_ascii_case("TableHeader") {
            has_parts = true;
            let mut header = TableHeader::new();
            for (ridx, row_node) in child.children.iter().enumerate() {
                let mut row = TableRow::new().id(format!("th-row-{}-{ridx}", node.uid));
                for (cidx, cell) in row_node.children.iter().enumerate() {
                    let text = cell
                        .text
                        .clone()
                        .or_else(|| cell.attr_any(&["label", "title"]).map(str::to_owned))
                        .unwrap_or_default();
                    let inner = render_all_children(cell, &format!("{cpath}.{ridx}.{cidx}"), render_child, window, cx);
                    let mut th = TableHead::new();
                    if inner.is_empty() {
                        th = th.child(text);
                    } else {
                        th = th.children(inner);
                    }
                    row = row.child(th);
                }
                header = header.child(row);
            }
            table = table.child(header);
        } else if child.tag.eq_ignore_ascii_case("TableBody") {
            has_parts = true;
            let mut body = TableBody::new();
            for (ridx, row_node) in child.children.iter().enumerate() {
                let mut row = TableRow::new().id(format!("tb-row-{}-{ridx}", node.uid));
                for (cidx, cell) in row_node.children.iter().enumerate() {
                    let text = cell
                        .text
                        .clone()
                        .or_else(|| cell.attr_any(&["label", "value"]).map(str::to_owned))
                        .unwrap_or_default();
                    let inner = render_all_children(cell, &format!("{cpath}.{ridx}.{cidx}"), render_child, window, cx);
                    let mut td = TableCell::new();
                    if inner.is_empty() {
                        td = td.child(text);
                    } else {
                        td = td.children(inner);
                    }
                    row = row.child(td);
                }
                body = body.child(row);
            }
            table = table.child(body);
        } else if child.tag.eq_ignore_ascii_case("TableCaption") {
            has_parts = true;
            let text = child.text.clone().or_else(|| child.attr("label").map(str::to_owned)).unwrap_or_default();
            table = table.child(TableCaption::new().child(text));
        }
    }

    if !has_parts {
        table = table
            .child(
                TableHeader::new().child(
                    TableRow::new()
                        .child(TableHead::new().child("Name"))
                        .child(TableHead::new().child("Role")),
                ),
            )
            .child(
                TableBody::new()
                    .child(
                        TableRow::new()
                            .child(TableCell::new().child("Alice"))
                            .child(TableCell::new().child("Admin")),
                    )
                    .child(
                        TableRow::new()
                            .child(TableCell::new().child("Bob"))
                            .child(TableCell::new().child("Editor")),
                    ),
            );
    }

    let host = div().id(ctx.node_element_id(node, path)).w_full().child(table);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_data_table(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some((state, _)) = ctx.states.tables.get(&key) else {
        return div().into_any_element();
    };
    let dt = crate::apply_accessibility_id!(
        DataTable::new(state).with_size(parse_size(node.attr("size"))),
        node
    );
    let host = div()
        .id(ctx.node_element_id(node, path))
        .w(px(420.))
        .min_w_0()
        .h(px(200.))
        .overflow_hidden()
        .child(dt);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_list(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some((state, _)) = ctx.states.lists.get(&key) else {
        return div().into_any_element();
    };
    let list = List::new(state)
        .w(px(260.))
        .h(px(180.))
        .with_size(parse_size(node.attr("size")));
    apply_common_style(list, node, cx, ctx.include_margin).into_any_element()
}

fn render_tree(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some((state, _)) = ctx.states.trees.get(&key) else {
        return div().into_any_element();
    };
    let widget = tree(state, |ix, entry, selected, _, _| {
        gpui_kit::component::list::ListItem::new(ix)
            .selected(selected)
            .child(entry.item().label.clone())
    });
    let host = div()
        .id(ctx.node_element_id(node, path))
        .w(px(260.))
        .h(px(180.))
        .child(widget);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_text_view(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let content = node
        .attr_any(&["markdown", "html", "text"])
        .map(str::to_owned)
        .or_else(|| node.text.clone())
        .unwrap_or_else(|| "### Rich TextView\n\nSupports **Markdown** and *HTML*.".to_owned());
    let is_html = node.attr("html").is_some() || node.attr("format") == Some("html");
    let view = if is_html {
        TextView::html(ctx.node_element_id(node, path), content)
    } else {
        TextView::markdown(ctx.node_element_id(node, path), content)
    }
    .selectable(node.attr_bool(&["selectable"]).unwrap_or(true));
    apply_common_style(view, node, cx, ctx.include_margin).into_any_element()
}

fn render_carousel(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(state) = ctx.states.carousels.get(&key) else {
        return div().into_any_element();
    };
    let mut content = CarouselContent::new(state);
    if node.children.is_empty() {
        for i in 0..3 {
            content = content.child(
                CarouselItem::new(format!("slide-{}-{i}", node.uid), i, state).child(
                    div()
                        .w_full()
                        .h(px(120.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(cx.theme().radius)
                        .bg(cx.theme().muted)
                        .child(format!("Slide {}", i + 1)),
                ),
            );
        }
    } else {
        for (i, child) in node.children.iter().enumerate() {
            let child_el = render_child(child, &format!("{path}.{i}"), window, cx);
            content = content.child(
                CarouselItem::new(format!("slide-{}-{i}", node.uid), i, state).child(child_el),
            );
        }
    }

    let carousel = crate::apply_accessibility_id!(
        Carousel::new(ctx.node_element_id(node, path), state)
            .w(px(320.))
            .h(px(140.))
            .child(content)
            .child(CarouselPrevious::new(state))
            .child(CarouselNext::new(state)),
        node
    );
    apply_common_style(carousel, node, cx, ctx.include_margin).into_any_element()
}

fn render_chart(
    tag: &str,
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    cx: &App,
) -> AnyElement {
    let t = cx.theme();
    let palette = [t.chart_1, t.chart_2, t.chart_3, t.chart_4, t.chart_5];
    let chart_color = node.attr("color").and_then(|s| resolve_color(s, cx));

    let mut data: Vec<ChartDatum> = node
        .children
        .iter()
        .filter(|c| c.tag.eq_ignore_ascii_case("Point") || c.tag.eq_ignore_ascii_case("Datum"))
        .enumerate()
        .map(|(ix, c)| ChartDatum {
            label: c.attr_any(&["x", "label"]).unwrap_or("Item").to_owned(),
            value: c.attr_f32(&["y", "value"]).unwrap_or(50.0) as f64,
            color: c
                .attr("color")
                .and_then(|s| resolve_color(s, cx))
                .or(chart_color)
                .unwrap_or(palette[ix % palette.len()]),
        })
        .collect();
    if data.is_empty() {
        data = vec![
            ChartDatum { label: "Jan".into(), value: 42.0, color: chart_color.unwrap_or(palette[0]) },
            ChartDatum { label: "Feb".into(), value: 68.0, color: chart_color.unwrap_or(palette[1]) },
            ChartDatum { label: "Mar".into(), value: 55.0, color: chart_color.unwrap_or(palette[2]) },
            ChartDatum { label: "Apr".into(), value: 91.0, color: chart_color.unwrap_or(palette[3]) },
        ];
    }

    let kind = match tag {
        "BarChart" => "bar",
        "AreaChart" => "area",
        "PieChart" => "pie",
        _ => node.attr("kind").unwrap_or("line"),
    };

    let primary = chart_color.unwrap_or(t.chart_1);
    let fill_color = node
        .attr("fill")
        .and_then(|s| resolve_color(s, cx))
        .unwrap_or_else(|| primary.opacity(0.28));
    let id = ctx.node_element_id(node, path);
    let chart_el = match kind {
        "bar" => {
            let mut chart = BarChart::new(data)
                .id(id)
                .band(|d| d.label.clone())
                .value(|d| d.value)
                .fill(move |d, _, _, _| d.color);
            if let Some(v) = node.attr_bool(&["label_axis"]) {
                chart = chart.label_axis(v);
            }
            if let Some(v) = node.attr_bool(&["value_axis"]) {
                chart = chart.value_axis(v);
            }
            if let Some(v) = node.attr_bool(&["grid"]) {
                chart = chart.grid(v);
            }
            if let Some(v) = node.attr_bool(&["grid_dashed"]) {
                chart = chart.grid_dashed(v);
            }
            if let Some(v) = node.attr_usize(&["tick_margin"]) {
                chart = chart.tick_margin(v);
            }
            if let Some(v) = node.attr_f32(&["padding_inner"]) {
                chart = chart.padding_inner(v);
            }
            if let Some(v) = node.attr_f32(&["padding_outer"]) {
                chart = chart.padding_outer(v);
            }
            if let Some(v) = node.attr_f32(&["min_length"]) {
                chart = chart.min_length(v);
            }
            if let Some(v) = node.attr_bool(&["interactive"]) {
                chart = chart.interactive(v);
            }
            chart.into_any_element()
        }
        "area" => {
            let mut chart = AreaChart::new(data)
                .id(id)
                .x(|d| d.label.clone())
                .y(|d| d.value)
                .stroke(primary)
                .fill(fill_color);
            match node.attr("curve") {
                Some("natural") => chart = chart.natural(),
                Some("step_after") => chart = chart.step_after(),
                Some("linear") => chart = chart.linear(),
                _ => {}
            }
            if let Some(v) = node.attr_bool(&["x_axis"]) {
                chart = chart.x_axis(v);
            }
            if let Some(v) = node.attr_bool(&["y_axis"]) {
                chart = chart.y_axis(v);
            }
            if let Some(v) = node.attr_bool(&["grid"]) {
                chart = chart.grid(v);
            }
            if let Some(v) = node.attr_bool(&["grid_dashed"]) {
                chart = chart.grid_dashed(v);
            }
            if let Some(v) = node.attr_usize(&["tick_margin"]) {
                chart = chart.tick_margin(v);
            }
            if let Some(v) = node.attr_bool(&["interactive"]) {
                chart = chart.interactive(v);
            }
            chart.into_any_element()
        }
        "pie" => {
            let mut chart = PieChart::new(data)
                .id(id)
                .value(|d| d.value as f32)
                .label(|d| d.label.clone().into())
                .color(move |d| d.color);
            if let Some(v) = node.attr_f32(&["inner_radius"]) {
                chart = chart.inner_radius(v);
            }
            if let Some(v) = node.attr_f32(&["outer_radius"]) {
                chart = chart.outer_radius(v);
            }
            if let Some(v) = node.attr_f32(&["pad_angle"]) {
                chart = chart.pad_angle(v);
            }
            if let Some(v) = node.attr_f32(&["label_gap"]) {
                chart = chart.label_gap(v);
            }
            if let Some(v) = node.attr_bool(&["interactive"]) {
                chart = chart.interactive(v);
            }
            chart.into_any_element()
        }
        _ => {
            let mut chart = LineChart::new(data)
                .id(id)
                .x(|d| d.label.clone())
                .y(|d| d.value)
                .stroke(primary);
            match node.attr("curve") {
                Some("natural") => chart = chart.natural(),
                Some("step_after") => chart = chart.step_after(),
                Some("linear") => chart = chart.linear(),
                _ => {}
            }
            if node.attr_bool(&["dot"]) == Some(true) {
                chart = chart.dot();
            }
            if let Some(v) = node.attr_bool(&["x_axis"]) {
                chart = chart.x_axis(v);
            }
            if let Some(v) = node.attr_bool(&["y_axis"]) {
                chart = chart.y_axis(v);
            }
            if let Some(v) = node.attr_bool(&["grid"]) {
                chart = chart.grid(v);
            }
            if let Some(v) = node.attr_bool(&["grid_dashed"]) {
                chart = chart.grid_dashed(v);
            }
            if let Some(v) = node.attr_usize(&["tick_margin"]) {
                chart = chart.tick_margin(v);
            }
            if let Some(v) = node.attr_bool(&["interactive"]) {
                chart = chart.interactive(v);
            }
            chart.into_any_element()
        }
    };

    let host = div()
        .w(px(360.))
        .h(px(200.))
        .child(chart_el);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn build_command_item(node: &GxmlNode) -> CommandItem {
    let label = node
        .attr_any(&["label", "title", "name", "value"])
        .map(str::to_owned)
        .or_else(|| node.text.clone().filter(|t| !t.is_empty()))
        .unwrap_or_else(|| "Command".to_owned());
    let mut item = CommandItem::new().label(label);
    if let Some(icon) = node.attr("icon").and_then(crate::style::resolve_icon) {
        item = item.icon(icon);
    }
    if let Some(keywords) = node.attr("keywords").filter(|s| !s.is_empty()) {
        item = item.keywords(
            keywords
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
        );
    }
    item
}

fn render_command(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(state) = ctx.states.commands.get(&key) else {
        return div().into_any_element();
    };
    let mut cmd = Command::new(state).w(px(360.)).h(px(220.));
    if let Some(ph) = node.attr("placeholder").filter(|s| !s.is_empty()) {
        cmd = cmd.placeholder(ph.to_owned());
    }
    if let Some(aria) = node.attr("aria_label").filter(|s| !s.is_empty()) {
        cmd = cmd.aria_label(aria.to_owned());
    }
    cmd = crate::apply_accessibility_id!(cmd, node);
    for child in &node.children {
        if child.tag.eq_ignore_ascii_case("CommandGroup") || child.tag.eq_ignore_ascii_case("Group") {
            let mut group = CommandGroup::new();
            if let Some(label) = child.attr_any(&["label", "title", "heading"]) {
                group = group.label(label.to_owned());
            }
            for item_node in &child.children {
                if item_node.tag.eq_ignore_ascii_case("CommandItem")
                    || item_node.tag.eq_ignore_ascii_case("Item")
                {
                    group = group.item(build_command_item(item_node));
                }
            }
            cmd = cmd.group(group);
        } else if child.tag.eq_ignore_ascii_case("CommandItem")
            || child.tag.eq_ignore_ascii_case("Item")
        {
            cmd = cmd.item(build_command_item(child));
        }
    }
    apply_common_style(cmd, node, cx, ctx.include_margin).into_any_element()
}

fn render_diff(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(state) = ctx.states.diffs.get(&key) else {
        return div().into_any_element();
    };
    let mut diff = Diff::new(state).w(px(460.)).h(px(180.));
    if let Some(sticky) = node.attr_bool(&["sticky_header"]) {
        diff = diff.sticky_header(sticky);
    }
    if let Some(mode) = node.attr("horizontal_scrollbar_mode") {
        let parsed = match mode {
            "hover" => Some(ScrollbarMode::Hover),
            "always" => Some(ScrollbarMode::Always),
            "scrolling" => Some(ScrollbarMode::Scrolling),
            _ => None,
        };
        if let Some(mode) = parsed {
            diff = diff.horizontal_scrollbar_mode(mode);
        }
    }
    apply_common_style(diff, node, cx, ctx.include_margin).into_any_element()
}

fn parse_group_variant(raw: Option<&str>) -> Option<GroupBoxVariant> {
    match raw? {
        "normal" => Some(GroupBoxVariant::Normal),
        "fill" => Some(GroupBoxVariant::Fill),
        "outline" => Some(GroupBoxVariant::Outline),
        _ => None,
    }
}

fn build_setting_item(node: &GxmlNode) -> SettingItem {
    let title = node
        .attr_any(&["title", "label", "name"])
        .unwrap_or("Option")
        .to_owned();
    let kind = node.attr("kind").unwrap_or("switch");
    let initial_raw = node.attr("value").unwrap_or("");

    let mut item = match kind {
        "checkbox" => {
            let state = std::rc::Rc::new(std::cell::Cell::new(
                initial_raw.eq_ignore_ascii_case("true") || initial_raw == "1",
            ));
            let s_get = state.clone();
            let s_set = state;
            SettingItem::new(
                title,
                SettingField::checkbox(move |_| s_get.get(), move |v, _| s_set.set(v)),
            )
        }
        "input" => {
            let state = std::rc::Rc::new(std::cell::RefCell::new(SharedString::from(
                initial_raw.to_owned(),
            )));
            let s_get = state.clone();
            let s_set = state;
            SettingItem::new(
                title,
                SettingField::input(
                    move |_| s_get.borrow().clone(),
                    move |v, _| *s_set.borrow_mut() = v,
                ),
            )
        }
        "number" => {
            let initial_num = initial_raw.parse::<f64>().unwrap_or(0.0);
            let state = std::rc::Rc::new(std::cell::Cell::new(initial_num));
            let s_get = state.clone();
            let s_set = state;
            SettingItem::new(
                title,
                SettingField::number_input(
                    NumberFieldOptions::default(),
                    move |_| s_get.get(),
                    move |v, _| s_set.set(v),
                ),
            )
        }
        "dropdown" => {
            let opts: Vec<(SharedString, SharedString)> = node
                .attr("options")
                .map(|raw| {
                    raw.split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(|s| (SharedString::from(s.to_owned()), SharedString::from(s.to_owned())))
                        .collect()
                })
                .filter(|v: &Vec<_>| !v.is_empty())
                .unwrap_or_else(|| {
                    vec![
                        ("Option A".into(), "Option A".into()),
                        ("Option B".into(), "Option B".into()),
                    ]
                });
            let first = if initial_raw.is_empty() {
                opts[0].0.clone()
            } else {
                SharedString::from(initial_raw.to_owned())
            };
            let state = std::rc::Rc::new(std::cell::RefCell::new(first));
            let s_get = state.clone();
            let s_set = state;
            SettingItem::new(
                title,
                SettingField::dropdown(
                    opts,
                    move |_| s_get.borrow().clone(),
                    move |v, _| *s_set.borrow_mut() = v,
                ),
            )
        }
        _ => {
            let initial_bool =
                initial_raw.is_empty() || initial_raw.eq_ignore_ascii_case("true") || initial_raw == "1";
            let state = std::rc::Rc::new(std::cell::Cell::new(initial_bool));
            let s_get = state.clone();
            let s_set = state;
            SettingItem::new(
                title,
                SettingField::switch(move |_| s_get.get(), move |v, _| s_set.set(v)),
            )
        }
    };
    if let Some(id) = node.id() {
        item = item.id(SharedString::from(id.to_owned()));
    }
    if let Some(desc) = node.attr("description").filter(|s| !s.is_empty()) {
        item = item.description(desc.to_owned());
    }
    if node.attr_bool(&["disabled"]) == Some(true) {
        item = item.disabled(true);
    }
    if node.attr("layout") == Some("vertical") {
        item = item.layout(Axis::Vertical);
    }
    item
}

fn build_setting_group(node: &GxmlNode) -> SettingGroup {
    let mut group = SettingGroup::new();
    if let Some(title) = node.attr_any(&["title", "label"]).filter(|s| !s.is_empty()) {
        group = group.title(title.to_owned());
    }
    if let Some(desc) = node.attr("description").filter(|s| !s.is_empty()) {
        group = group.description(desc.to_owned());
    }
    if let Some(variant) = parse_group_variant(node.attr("variant")) {
        group = group.variant(variant);
    }
    for child in &node.children {
        if child.tag.eq_ignore_ascii_case("SettingItem") || child.tag.eq_ignore_ascii_case("Item") {
            group = group.item(build_setting_item(child));
        }
    }
    group
}

fn build_setting_page(node: &GxmlNode) -> SettingPage {
    let title = node
        .attr_any(&["title", "label", "name"])
        .unwrap_or("General")
        .to_owned();
    let mut page = SettingPage::new(title);
    if let Some(desc) = node.attr("description").filter(|s| !s.is_empty()) {
        page = page.description(desc.to_owned());
    }
    if let Some(icon) = node.attr("icon").and_then(crate::style::resolve_icon) {
        page = page.icon(icon);
    }
    if let Some(open) = node.attr_bool(&["default_open"]) {
        page = page.default_open(open);
    }
    if let Some(resettable) = node.attr_bool(&["resettable"]) {
        page = page.resettable(resettable);
    }
    for child in &node.children {
        if child.tag.eq_ignore_ascii_case("SettingGroup") || child.tag.eq_ignore_ascii_case("Group")
        {
            page = page.group(build_setting_group(child));
        }
    }
    page
}

fn render_settings(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let mut settings = Settings::new(ctx.node_element_id(node, path));
    if let Some(sw) = node.attr_f32(&["sidebar_width"]) {
        settings = settings.sidebar_width(px(sw));
    }
    if let Some(variant) = parse_group_variant(node.attr("group_variant")) {
        settings = settings.with_group_variant(variant);
    }

    let mut has_content = false;
    for child in &node.children {
        if child.tag.eq_ignore_ascii_case("SettingPage") || child.tag.eq_ignore_ascii_case("Page") {
            settings = settings.page(build_setting_page(child));
            has_content = true;
        } else if child.tag.eq_ignore_ascii_case("SettingSection")
            || child.tag.eq_ignore_ascii_case("Section")
        {
            let heading = child
                .attr_any(&["title", "label", "heading"])
                .unwrap_or("Section")
                .to_owned();
            let pages: Vec<SettingPage> = child
                .children
                .iter()
                .filter(|c| {
                    c.tag.eq_ignore_ascii_case("SettingPage") || c.tag.eq_ignore_ascii_case("Page")
                })
                .map(build_setting_page)
                .collect();
            settings = settings.section(SettingSection::new(heading).pages(pages));
            has_content = true;
        }
    }

    if !has_content {
        settings = settings.page(
            SettingPage::new("General")
                .default_open(true)
                .group(SettingGroup::new().title("Preferences").item(build_setting_item(
                    &GxmlNode::new("SettingItem")
                        .with_attr("title", "Enable feature")
                        .with_attr("kind", "switch")
                        .with_attr("value", "true"),
                ))),
        );
    }

    let host = div().w(px(640.)).h(px(360.)).child(settings);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_workspace_widget(
    tag: &str,
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let children = render_all_children(node, path, render_child, window, cx);
    let title = node.attr("title").unwrap_or(tag).to_owned();
    let host = v_flex()
        .id(ctx.node_element_id(node, path))
        .gap_2()
        .p_3()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().group_box)
        .child(div().text_sm().font_semibold().child(title))
        .when_children_present(children);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

trait WhenChildrenExt: ParentElement + Sized {
    fn when_children_present(self, children: Vec<AnyElement>) -> Self {
        if children.is_empty() {
            self
        } else {
            self.children(children)
        }
    }
}

impl<T: ParentElement + Sized> WhenChildrenExt for T {}
