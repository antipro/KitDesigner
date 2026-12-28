use super::{ChildRenderer, RenderCtx, render_all_children};
use crate::ast::GxmlNode;
use crate::controller::GxmlEventPayload;
use crate::style::{apply_common_style, parse_size, resolve_icon};
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Side, Sizable as _, StyledExt as _, TitleBar, h_flex,
    v_flex,
    accordion::Accordion,
    breadcrumb::{Breadcrumb, BreadcrumbItem},
    button::Button,
    pagination::Pagination,
    sidebar::{
        Sidebar, SidebarFooter, SidebarGroup, SidebarHeader, SidebarItem as _, SidebarMenu,
        SidebarMenuItem,
    },
    status_bar::StatusBar,
    stepper::{Stepper, StepperItem},
    tab::{Tab, TabBar, TabVariant},
    toolbar::Toolbar,
};
use gpui_kit::{
    AnyElement, App, Axis, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _,
    Window, div, px,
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
        "Accordion" => render_accordion(node, path, ctx, render_child, window, cx),
        "AccordionItem" => render_accordion_item_node(node, path, ctx, render_child, window, cx),
        "TabBar" => render_tab_bar(node, path, ctx, render_child, window, cx),
        "Tab" => render_tab_node(node, path, ctx, render_child, window, cx),
        "Breadcrumb" => render_breadcrumb(node, path, ctx, cx),
        "Pagination" => render_pagination(node, path, ctx, cx),
        "Stepper" => render_stepper(node, path, ctx, cx),
        "Sidebar" => render_sidebar(node, path, ctx, render_child, window, cx),
        "SidebarHeader" => render_sidebar_header_node(node, path, ctx, render_child, window, cx).into_any_element(),
        "SidebarFooter" => render_sidebar_footer_node(node, path, ctx, render_child, window, cx).into_any_element(),
        "SidebarGroup" => {
            let group = build_sidebar_group(node, path, ctx);
            let host = div()
                .id(ctx.node_element_id(node, path))
                .w_full()
                .child(group.render(ctx.node_element_id(node, path), window, cx));
            apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
        }
        "SidebarMenu" => {
            let menu = build_sidebar_menu(node, path, ctx);
            let host = div()
                .id(ctx.node_element_id(node, path))
                .w_full()
                .child(menu.render(ctx.node_element_id(node, path), window, cx));
            apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
        }
        "SidebarMenuItem" | "SidebarItem" => {
            let item = build_sidebar_menu_item(node, path, ctx);
            let host = div()
                .id(ctx.node_element_id(node, path))
                .w_full()
                .child(item.render(ctx.node_element_id(node, path), window, cx));
            apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
        }
        "Toolbar" => render_toolbar(node, path, ctx, render_child, window, cx),
        "TitleBar" => render_title_bar(node, path, ctx, render_child, window, cx),
        "StatusBar" => render_status_bar(node, path, ctx, render_child, window, cx),
        "Menu" => render_menu(node, path, ctx, cx),
        _ => return None,
    };
    Some(el)
}

fn render_accordion(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut acc = Accordion::new(ctx.node_element_id(node, path))
        .with_size(parse_size(node.attr("size")))
        .multiple(node.attr_bool(&["multiple"]).unwrap_or(false))
        .bordered(node.attr_bool(&["bordered"]).unwrap_or(true))
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));

    let item_nodes: Vec<_> = node
        .children
        .iter()
        .enumerate()
        .filter(|(_, c)| c.tag.eq_ignore_ascii_case("AccordionItem"))
        .collect();

    let mut item_keys = Vec::new();

    if item_nodes.is_empty() {
        let children = render_all_children(node, path, render_child, window, cx);
        let title = node.attr("title").unwrap_or("Section").to_owned();
        let open = ctx.bool_value(node, path, "open", true);
        item_keys.push(ctx.state_key(node, path));
        acc = acc.item(|item| {
            let item = item.title(title).open(open);
            if children.is_empty() {
                item.child("Accordion content")
            } else {
                item.child(v_flex().gap_2().children(children))
            }
        });
    } else {
        for (item_idx, (child_idx, item_node)) in item_nodes.iter().enumerate() {
            let item_path = format!("{path}.{child_idx}");
            let title = item_node
                .attr_any(&["title", "label"])
                .unwrap_or("Section")
                .to_owned();
            let open = ctx.bool_value(item_node, &item_path, "open", item_idx == 0);
            item_keys.push(ctx.state_key(item_node, &item_path));
            let disabled = item_node.attr_bool(&["disabled"]).unwrap_or(false);
            let item_el = render_child(item_node, &item_path, window, cx);
            acc = acc.item(|item| item.title(title).open(open).disabled(disabled).child(item_el));
        }
    }

    if ctx.interactive {
        let queue = ctx.events.clone();
        let nid = node.id().unwrap_or(path).to_owned();
        let handler = node
            .attr("on_change")
            .or(node.attr("on_toggle_click"))
            .map(str::to_owned);
        acc = acc.on_toggle_click(move |open_indices, _, _| {
            for (idx, state_key) in item_keys.iter().enumerate() {
                queue.push(
                    state_key.clone(),
                    "__internal_bool".to_owned(),
                    GxmlEventPayload::Bool(open_indices.contains(&idx)),
                );
            }
            if let Some(h) = &handler {
                let payload = open_indices
                    .first()
                    .copied()
                    .map(GxmlEventPayload::Index)
                    .unwrap_or(GxmlEventPayload::Click);
                queue.push(nid.clone(), h.clone(), payload);
            }
        });
    }

    let host = div().w_full().child(acc);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_tab_bar(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let tab_nodes: Vec<_> = node
        .children
        .iter()
        .enumerate()
        .filter(|(_, c)| c.tag.eq_ignore_ascii_case("Tab") || c.tag.eq_ignore_ascii_case("Item"))
        .collect();
    let count = tab_nodes.len().max(2);
    let selected = ctx
        .index_value(node, path, "selected_index", 0)
        .min(count.saturating_sub(1));

    let variant = match node.attr("variant").unwrap_or("tab") {
        "pill" => TabVariant::Pill,
        "outline" => TabVariant::Outline,
        "segmented" => TabVariant::Segmented,
        "underline" => TabVariant::Underline,
        "folder" => TabVariant::Folder,
        _ => TabVariant::Tab,
    };

    let mut bar = TabBar::new(ctx.node_element_id(node, path))
        .with_variant(variant)
        .with_size(parse_size(node.attr("size")))
        .selected_index(selected)
        .menu(node.attr_bool(&["menu"]).unwrap_or(false));

    let mut active_panel_content: Option<AnyElement> = None;

    if tab_nodes.is_empty() {
        bar = bar.child(Tab::new().label("Overview")).child(Tab::new().label("Settings"));
    } else {
        for (tab_ix, (child_idx, tab_node)) in tab_nodes.iter().enumerate() {
            let label = tab_node
                .attr_any(&["label", "title"])
                .unwrap_or("Tab")
                .to_owned();
            let mut tab = Tab::new().label(label);
            if let Some(icon) = tab_node.attr("icon").and_then(resolve_icon) {
                tab = tab.icon(icon);
            }
            if tab_node.attr_bool(&["disabled"]).unwrap_or(false) {
                tab = tab.disabled(true);
            }
            bar = bar.child(tab);
            if tab_ix == selected && !tab_node.children.is_empty() {
                let tab_path = format!("{path}.{child_idx}");
                active_panel_content = Some(render_child(tab_node, &tab_path, window, cx));
            }
        }
    }

    if ctx.interactive {
        let queue = ctx.events.clone();
        let nid = node.id().unwrap_or(path).to_owned();
        let state_key = ctx.state_key(node, path);
        let handler = node.attr("on_change").or(node.attr("on_select")).map(str::to_owned);
        bar = bar.on_click(move |ix, _, _| {
            if let Some(h) = &handler {
                queue.push(nid.clone(), h.clone(), GxmlEventPayload::Index(*ix));
            } else {
                queue.push(
                    state_key.clone(),
                    "__internal_index".to_owned(),
                    GxmlEventPayload::Index(*ix),
                );
            }
        });
        if let Some(reorder_handler) = node.attr("on_reorder").filter(|s| !s.is_empty()) {
            let queue = ctx.events.clone();
            let nid = node.id().unwrap_or(path).to_owned();
            let reorder_handler = reorder_handler.to_owned();
            bar = bar.on_reorder(move |from, to, _, _| {
                queue.push(
                    nid.clone(),
                    reorder_handler.clone(),
                    GxmlEventPayload::Reorder { from, to },
                );
            });
        }
    }

    if let Some(panel_el) = active_panel_content {
        let container = v_flex()
            .id(format!("tabs-host-{}", node.uid))
            .w_full()
            .min_w_0()
            .gap_2()
            .child(bar)
            .child(panel_el);
        apply_common_style(container, node, cx, ctx.include_margin).into_any_element()
    } else {
        apply_common_style(bar, node, cx, ctx.include_margin).into_any_element()
    }
}

fn render_accordion_item_node(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let children = render_all_children(node, path, render_child, window, cx);
    let container = if children.is_empty() {
        if let Some(text) = &node.text {
            v_flex().w_full().child(text.clone())
        } else {
            v_flex().w_full().min_h(px(16.))
        }
    } else {
        v_flex().w_full().gap_2().children(children)
    };
    apply_common_style(container, node, cx, ctx.include_margin).into_any_element()
}

fn render_tab_node(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let children = render_all_children(node, path, render_child, window, cx);
    let container = v_flex().w_full().min_w_0().gap_2().children(children);
    apply_common_style(container, node, cx, ctx.include_margin).into_any_element()
}

fn render_breadcrumb(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let mut bc = Breadcrumb::new();
    let mut any = false;
    for (idx, child) in node.children.iter().enumerate() {
        if child.tag.eq_ignore_ascii_case("BreadcrumbItem") || child.tag.eq_ignore_ascii_case("Item") {
            any = true;
            let label = child
                .attr_any(&["label", "title"])
                .map(str::to_owned)
                .or_else(|| child.text.clone())
                .unwrap_or_else(|| "Item".to_owned());
            let mut item = BreadcrumbItem::new(label)
                .disabled(child.attr_bool(&["disabled"]).unwrap_or(false));
            if ctx.interactive
                && let Some(handler) = child.attr("on_click").filter(|s| !s.is_empty())
            {
                let queue = ctx.events.clone();
                let nid = child.id().map(str::to_owned).unwrap_or_else(|| format!("{path}.{idx}"));
                let handler = handler.to_owned();
                item = item.on_click(move |_, _, _| {
                    queue.push(nid.clone(), handler.clone(), GxmlEventPayload::Click);
                });
            }
            bc = bc.child(item);
        }
    }
    if !any {
        bc = bc
            .child(BreadcrumbItem::new("Home"))
            .child(BreadcrumbItem::new("Components"))
            .child(BreadcrumbItem::new("Breadcrumb"));
    }
    let host = div().id(ctx.node_element_id(node, path)).child(bc);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_pagination(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let current = ctx.index_value(node, path, "current_page", 1).max(1);
    let total = node.attr_usize(&["total_pages"]).unwrap_or(10).max(current);
    let mut pag = Pagination::new(ctx.node_element_id(node, path))
        .with_size(parse_size(node.attr("size")))
        .current_page(current)
        .total_pages(total);
    if node.attr_bool(&["compact"]).unwrap_or(false) {
        pag = pag.compact();
    }
    if ctx.interactive {
        let queue = ctx.events.clone();
        let nid = node.id().unwrap_or(path).to_owned();
        let state_key = ctx.state_key(node, path);
        let handler = node.attr("on_change").or(node.attr("on_click")).map(str::to_owned);
        pag = pag.on_click(move |page, _, _| {
            if let Some(h) = &handler {
                queue.push(nid.clone(), h.clone(), GxmlEventPayload::Index(*page));
            } else {
                queue.push(
                    state_key.clone(),
                    "__internal_index".to_owned(),
                    GxmlEventPayload::Index(*page),
                );
            }
        });
    }
    apply_common_style(pag, node, cx, ctx.include_margin).into_any_element()
}

fn render_stepper(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let selected = ctx.index_value(node, path, "selected_index", 0);
    let mut stepper = Stepper::new(ctx.node_element_id(node, path))
        .with_size(parse_size(node.attr("size")))
        .selected_index(selected)
        .layout(match node.attr("layout") {
            Some("vertical") => Axis::Vertical,
            _ => Axis::Horizontal,
        })
        .text_center(node.attr_bool(&["text_center"]).unwrap_or(false))
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));

    let mut any = false;
    for child in &node.children {
        if child.tag.eq_ignore_ascii_case("StepperItem") || child.tag.eq_ignore_ascii_case("Item") {
            any = true;
            let label = child.attr_any(&["label", "title"]).unwrap_or("Step").to_owned();
            let mut item = StepperItem::new()
                .disabled(child.attr_bool(&["disabled"]).unwrap_or(false))
                .child(label);
            if let Some(icon) = child.attr("icon").and_then(resolve_icon) {
                item = item.icon(icon);
            }
            stepper = stepper.item(item);
        }
    }
    if !any {
        stepper = stepper
            .item(StepperItem::new().child("Account"))
            .item(StepperItem::new().child("Profile"))
            .item(StepperItem::new().child("Confirm"));
    }

    if ctx.interactive {
        let queue = ctx.events.clone();
        let nid = node.id().unwrap_or(path).to_owned();
        let state_key = ctx.state_key(node, path);
        let handler = node.attr("on_change").or(node.attr("on_click")).map(str::to_owned);
        stepper = stepper.on_click(move |ix, _, _| {
            if let Some(h) = &handler {
                queue.push(nid.clone(), h.clone(), GxmlEventPayload::Index(*ix));
            } else {
                queue.push(
                    state_key.clone(),
                    "__internal_index".to_owned(),
                    GxmlEventPayload::Index(*ix),
                );
            }
        });
    }

    apply_common_style(stepper, node, cx, ctx.include_margin).into_any_element()
}

fn is_sidebar_menu_item_tag(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("SidebarMenuItem")
        || tag.eq_ignore_ascii_case("SidebarItem")
        || tag.eq_ignore_ascii_case("Item")
}

fn build_sidebar_menu_item(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>) -> SidebarMenuItem {
    let label = node
        .attr_any(&["label", "title", "text"])
        .map(str::to_owned)
        .or_else(|| node.text.clone().filter(|t| !t.is_empty()))
        .unwrap_or_else(|| "Item".to_owned());

    let mut item = SidebarMenuItem::new(label)
        .active(node.attr_bool(&["active"]).unwrap_or(false))
        .disable(node.attr_bool(&["disabled"]).unwrap_or(false))
        .default_open(node.attr_bool(&["default_open", "open"]).unwrap_or(false));

    if let Some(icon) = node.attr("icon").and_then(resolve_icon) {
        item = item.icon(icon);
    }

    if let Some(id) = node.id() {
        item = item.id(gpui_kit::SharedString::from(id.to_owned()));
    }

    let mut sub_items = Vec::new();
    for (idx, child) in node.children.iter().enumerate() {
        let cpath = format!("{path}.{idx}");
        if is_sidebar_menu_item_tag(&child.tag) {
            sub_items.push(build_sidebar_menu_item(child, &cpath, ctx));
        } else if child.tag.eq_ignore_ascii_case("SidebarMenu") {
            for (sidx, sub) in child.children.iter().enumerate() {
                if is_sidebar_menu_item_tag(&sub.tag) {
                    sub_items.push(build_sidebar_menu_item(sub, &format!("{cpath}.{sidx}"), ctx));
                }
            }
        }
    }
    if !sub_items.is_empty() {
        item = item.children(sub_items);
    }

    if ctx.interactive
        && let Some(handler) = node.attr("on_click").filter(|s| !s.is_empty())
    {
        let queue = ctx.events.clone();
        let nid = node.id().map(str::to_owned).unwrap_or_else(|| path.to_owned());
        let handler = handler.to_owned();
        item = item.on_click(move |_, _, _| {
            queue.push(nid.clone(), handler.clone(), GxmlEventPayload::Click);
        });
    }

    item
}

fn build_sidebar_menu(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>) -> SidebarMenu {
    let mut menu = SidebarMenu::new();
    for (idx, child) in node.children.iter().enumerate() {
        if is_sidebar_menu_item_tag(&child.tag) {
            menu = menu.child(build_sidebar_menu_item(child, &format!("{path}.{idx}"), ctx));
        }
    }
    menu
}

fn build_sidebar_group(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
) -> SidebarGroup<SidebarMenu> {
    let label = node
        .attr_any(&["label", "title"])
        .unwrap_or("Group")
        .to_owned();
    let mut group = SidebarGroup::new(label);
    let mut loose_menu = SidebarMenu::new();
    let mut has_loose_items = false;

    for (idx, child) in node.children.iter().enumerate() {
        let cpath = format!("{path}.{idx}");
        if child.tag.eq_ignore_ascii_case("SidebarMenu") {
            if has_loose_items {
                group = group.child(std::mem::replace(&mut loose_menu, SidebarMenu::new()));
                has_loose_items = false;
            }
            group = group.child(build_sidebar_menu(child, &cpath, ctx));
        } else if is_sidebar_menu_item_tag(&child.tag) {
            has_loose_items = true;
            loose_menu = loose_menu.child(build_sidebar_menu_item(child, &cpath, ctx));
        }
    }
    if has_loose_items {
        group = group.child(loose_menu);
    }
    group
}

fn render_sidebar_header_node(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> SidebarHeader {
    let mut header = SidebarHeader::new().w_full();
    let children = render_all_children(node, path, render_child, window, cx);
    if !children.is_empty() {
        header = header.children(children);
    } else if let Some(text) = node
        .attr_any(&["title", "label", "text"])
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| node.text.clone().filter(|s| !s.is_empty()))
    {
        header = header.child(text);
    }
    apply_common_style(header, node, cx, ctx.include_margin)
}

fn render_sidebar_footer_node(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> SidebarFooter {
    let mut footer = SidebarFooter::new().w_full();
    let children = render_all_children(node, path, render_child, window, cx);
    if !children.is_empty() {
        footer = footer.children(children);
    } else if let Some(text) = node
        .attr_any(&["title", "label", "text"])
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| node.text.clone().filter(|s| !s.is_empty()))
    {
        footer = footer.child(text);
    }
    apply_common_style(footer, node, cx, ctx.include_margin)
}

fn render_sidebar(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let side = match node.attr("side") {
        Some("right") => Side::Right,
        _ => Side::Left,
    };
    let mut sidebar = Sidebar::new(ctx.node_element_id(node, path))
        .side(side)
        .collapsed(node.attr_bool(&["collapsed"]).unwrap_or(false))
        .collapsible(node.attr_bool(&["collapsible"]).unwrap_or(true));

    if let Some(title) = node.attr("title").filter(|s| !s.is_empty()) {
        sidebar = sidebar.header(SidebarHeader::new().w_full().child(title.to_owned()));
    }
    if let Some(footer) = node.attr("footer").filter(|s| !s.is_empty()) {
        sidebar = sidebar.footer(SidebarFooter::new().w_full().child(footer.to_owned()));
    }

    let default_group_label = node.attr("group").unwrap_or("Navigation");
    let mut groups: Vec<SidebarGroup<SidebarMenu>> = Vec::new();
    let mut loose_menu = SidebarMenu::new();
    let mut has_loose_items = false;
    let mut header_node_info: Option<(usize, &GxmlNode)> = None;
    let mut footer_node_info: Option<(usize, &GxmlNode)> = None;
    let mut extra: Vec<AnyElement> = Vec::new();

    for (idx, child) in node.children.iter().enumerate() {
        let cpath = format!("{path}.{idx}");
        if child.tag.eq_ignore_ascii_case("SidebarHeader") {
            header_node_info = Some((idx, child));
        } else if child.tag.eq_ignore_ascii_case("SidebarFooter") {
            footer_node_info = Some((idx, child));
        } else if child.tag.eq_ignore_ascii_case("SidebarGroup") {
            if has_loose_items {
                groups.push(
                    SidebarGroup::new(default_group_label)
                        .child(std::mem::replace(&mut loose_menu, SidebarMenu::new())),
                );
                has_loose_items = false;
            }
            groups.push(build_sidebar_group(child, &cpath, ctx));
        } else if child.tag.eq_ignore_ascii_case("SidebarMenu") {
            if has_loose_items {
                groups.push(
                    SidebarGroup::new(default_group_label)
                        .child(std::mem::replace(&mut loose_menu, SidebarMenu::new())),
                );
                has_loose_items = false;
            }
            groups.push(
                SidebarGroup::new(default_group_label).child(build_sidebar_menu(child, &cpath, ctx)),
            );
        } else if is_sidebar_menu_item_tag(&child.tag) {
            has_loose_items = true;
            loose_menu = loose_menu.child(build_sidebar_menu_item(child, &cpath, ctx));
        } else {
            extra.push(render_child(child, &cpath, window, cx));
        }
    }

    if has_loose_items {
        groups.push(SidebarGroup::new(default_group_label).child(loose_menu));
    }

    if let Some((idx, header_node)) = header_node_info {
        let cpath = format!("{path}.{idx}");
        let header = render_sidebar_header_node(header_node, &cpath, ctx, render_child, window, cx);
        sidebar = sidebar.header(header);
    }

    if groups.is_empty() {
        let default_menu = SidebarMenu::new()
            .child(SidebarMenuItem::new("Dashboard").active(true))
            .child(SidebarMenuItem::new("Settings"));
        sidebar = sidebar.child(SidebarGroup::new(default_group_label).child(default_menu));
    } else {
        sidebar = sidebar.children(groups);
    }

    if let Some((idx, footer_node)) = footer_node_info {
        let cpath = format!("{path}.{idx}");
        let mut footer = render_sidebar_footer_node(footer_node, &cpath, ctx, render_child, window, cx);
        if !extra.is_empty() {
            footer = footer.children(extra);
        }
        sidebar = sidebar.footer(footer);
    } else if !extra.is_empty() {
        sidebar = sidebar.footer(v_flex().w_full().gap_1().children(extra));
    }

    if node.attr_any(&["h", "height", "min_h", "min_height"]).is_none() {
        sidebar = sidebar.h(px(260.));
    }
    apply_common_style(sidebar, node, cx, ctx.include_margin).into_any_element()
}

fn render_toolbar(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let children = render_all_children(node, path, render_child, window, cx);
    let mut tb = Toolbar::new(ctx.node_element_id(node, path))
        .with_size(parse_size(node.attr("size")))
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));
    if children.is_empty() {
        tb = tb
            .child(Button::new("tb-save").label("Save"))
            .child(Button::new("tb-run").label("Preview"));
    } else {
        tb = tb.contents(children);
    }
    apply_common_style(tb, node, cx, ctx.include_margin).into_any_element()
}

fn render_title_bar(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let children = render_all_children(node, path, render_child, window, cx);
    if ctx.embedded {
        // Render a non-window-controlling preview so clicking the TitleBar's
        // close/min/max controls or dragging it never affects the host window.
        let left_pad = if cfg!(target_os = "macos") {
            px(80.)
        } else {
            px(12.)
        };
        let mut content = h_flex().flex_1().h_full().items_center().justify_between();
        if let Some(title) = node.attr("title").filter(|s| !s.is_empty()) {
            content = content.child(div().px_2().font_semibold().child(title.to_owned()));
        }
        content = content.children(children);

        let mut bar = h_flex()
            .id(ctx.node_element_id(node, path))
            .w_full()
            .h(px(34.))
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .pl(left_pad)
            .border_b_1()
            .border_color(cx.theme().title_bar_border)
            .bg(cx.theme().title_bar)
            .text_color(cx.theme().foreground)
            .child(content);

        if !cfg!(target_os = "macos") && node.attr_bool(&["window_controls"]).unwrap_or(true) {
            let ctrl_btn = |icon: IconName, is_close: bool| {
                let hover_bg = if is_close {
                    cx.theme().danger
                } else {
                    cx.theme().secondary_hover
                };
                let hover_fg = if is_close {
                    cx.theme().danger_foreground
                } else {
                    cx.theme().secondary_foreground
                };
                div()
                    .flex()
                    .w(px(34.))
                    .h_full()
                    .flex_shrink_0()
                    .justify_center()
                    .items_center()
                    .text_color(cx.theme().foreground)
                    .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                    .child(Icon::new(icon).small())
            };
            bar = bar.child(
                h_flex()
                    .h_full()
                    .flex_shrink_0()
                    .child(ctrl_btn(IconName::WindowMinimize, false))
                    .child(ctrl_btn(IconName::WindowMaximize, false))
                    .child(ctrl_btn(IconName::WindowClose, true)),
            );
        }

        return apply_common_style(bar, node, cx, ctx.include_margin).into_any_element();
    }

    let mut bar = TitleBar::new();
    if let Some(wc) = node.attr_bool(&["window_controls"]) {
        bar = bar.window_controls(wc);
    }
    if let Some(title) = node.attr("title").filter(|s| !s.is_empty()) {
        bar = bar.child(div().px_2().font_semibold().child(title.to_owned()));
    }
    bar = bar.children(children);
    apply_common_style(bar, node, cx, ctx.include_margin).into_any_element()
}

fn render_status_bar(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut bar = StatusBar::new();
    if let Some(left) = node.attr("left").filter(|s| !s.is_empty()) {
        bar = bar.left(left.to_owned());
    }
    if let Some(right) = node.attr("right").filter(|s| !s.is_empty()) {
        bar = bar.right(right.to_owned());
    }
    for (idx, child) in node.children.iter().enumerate() {
        let child_path = format!("{path}.{idx}");
        if child.tag.eq_ignore_ascii_case("Right") {
            let inner = render_all_children(child, &child_path, render_child, window, cx);
            bar = bar.right(div().flex().gap_2().children(inner));
        } else if child.tag.eq_ignore_ascii_case("Left") {
            let inner = render_all_children(child, &child_path, render_child, window, cx);
            bar = bar.left(div().flex().gap_2().children(inner));
        } else {
            bar = bar.left(render_child(child, &child_path, window, cx));
        }
    }
    apply_common_style(bar, node, cx, ctx.include_margin).into_any_element()
}

fn render_menu(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let label = node.attr_any(&["label", "title"]).unwrap_or("Menu").to_owned();
    let items: Vec<String> = node
        .children
        .iter()
        .filter_map(|c| c.attr_any(&["label", "title"]).map(str::to_owned))
        .collect();
    let entries = if items.is_empty() {
        vec!["New".to_owned(), "Open".to_owned(), "Save".to_owned()]
    } else {
        items
    };
    let btn = Button::new(ctx.node_element_id(node, path))
        .label(label)
        .dropdown_caret(true)
        .dropdown_menu(move |mut menu, _, _| {
            for item in &entries {
                menu = menu.label(item.clone());
            }
            menu
        });
    let host = div().child(btn);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}
