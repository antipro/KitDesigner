use super::{ChildRenderer, RenderCtx, render_all_children};
use crate::ast::GxmlNode;
use crate::controller::GxmlEventPayload;
use crate::style::{apply_common_style, parse_size, resolve_icon};
use gpui_kit::component::{
    Disableable as _, Sizable as _, h_flex,
    calendar::Calendar,
    checkbox::Checkbox,
    color_picker::ColorPicker,
    combobox::Combobox,
    date_picker::DatePicker,
    form::{Field, Form},
    input::{Editor, Input, InputGroup, InputGroupAddon, InputGroupText, NumberInput, OtpInput, Textarea},
    radio::{Radio, RadioGroup},
    select::Select,
    slider::Slider,
    switch::Switch,
    time_field::TimeField,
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
        "Checkbox" => render_checkbox(node, path, ctx, cx),
        "Switch" => render_switch(node, path, ctx, cx),
        "Radio" => render_radio(node, path, ctx, cx),
        "RadioGroup" => render_radio_group(node, path, ctx, cx),
        "Slider" => render_slider(node, path, ctx, cx),
        "Input" => render_input(node, path, ctx, cx),
        "Textarea" => render_textarea(node, path, ctx, cx),
        "Editor" => render_editor(node, path, ctx, cx),
        "NumberInput" => render_number_input(node, path, ctx, cx),
        "OtpInput" => render_otp_input(node, path, ctx, cx),
        "InputGroup" => render_input_group(node, path, ctx, render_child, window, cx),
        "InputGroupAddon" => {
            let children = render_all_children(node, path, render_child, window, cx);
            let host = div()
                .id(ctx.node_element_id(node, path))
                .flex()
                .items_center()
                .gap_1()
                .children(children);
            apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
        }
        "InputGroupText" => {
            let text = extract_input_group_text(node);
            let host = div()
                .id(ctx.node_element_id(node, path))
                .text_sm()
                .child(text);
            apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
        }
        "Select" => render_select(node, path, ctx, cx),
        "Combobox" => render_combobox(node, path, ctx, cx),
        "DatePicker" => render_date_picker(node, path, ctx, cx),
        "TimeField" => render_time_field(node, path, ctx, cx),
        "Calendar" => render_calendar(node, path, ctx, cx),
        "ColorPicker" => render_color_picker(node, path, ctx, cx),
        "Form" => render_form(node, path, ctx, render_child, window, cx),
        "Field" => render_field(node, path, ctx, render_child, window, cx),
        _ => return None,
    };
    Some(el)
}

fn render_checkbox(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let checked = ctx.bool_value(node, path, "checked", false);
    let mut cb = Checkbox::new(ctx.node_element_id(node, path))
        .checked(checked)
        .indeterminate(node.attr_bool(&["indeterminate"]).unwrap_or(false))
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false))
        .with_size(parse_size(node.attr("size")));
    if let Some(label) = node.attr("label").filter(|s| !s.is_empty()) {
        cb = cb.label(label.to_owned());
    }
    if ctx.interactive {
        let queue = ctx.events.clone();
        let nid = node.id().unwrap_or(path).to_owned();
        let state_key = ctx.state_key(node, path);
        let handler = node.attr("on_change").or(node.attr("on_click")).map(str::to_owned);
        cb = cb.on_click(move |next, _, _| {
            if let Some(h) = &handler {
                queue.push(nid.clone(), h.clone(), GxmlEventPayload::Bool(*next));
            } else {
                queue.push(state_key.clone(), "__internal_bool".to_owned(), GxmlEventPayload::Bool(*next));
            }
        });
    }
    apply_common_style(cb, node, cx, ctx.include_margin).into_any_element()
}

fn render_switch(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let checked = ctx.bool_value(node, path, "checked", false);
    let mut sw = Switch::new(ctx.node_element_id(node, path))
        .checked(checked)
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false))
        .with_size(parse_size(node.attr("size")));
    if let Some(label) = node.attr("label").filter(|s| !s.is_empty()) {
        sw = sw.label(label.to_owned());
    }
    if let Some(side) = node.attr("label_side") {
        sw = sw.label_side(if side.eq_ignore_ascii_case("left") {
            gpui_kit::component::Side::Left
        } else {
            gpui_kit::component::Side::Right
        });
    }
    sw = crate::apply_accessibility_id!(sw, node);
    if ctx.interactive {
        let queue = ctx.events.clone();
        let nid = node.id().unwrap_or(path).to_owned();
        let state_key = ctx.state_key(node, path);
        let handler = node.attr("on_change").or(node.attr("on_click")).map(str::to_owned);
        sw = sw.on_click(move |next, _, _| {
            if let Some(h) = &handler {
                queue.push(nid.clone(), h.clone(), GxmlEventPayload::Bool(*next));
            } else {
                queue.push(state_key.clone(), "__internal_bool".to_owned(), GxmlEventPayload::Bool(*next));
            }
        });
    }
    apply_common_style(sw, node, cx, ctx.include_margin).into_any_element()
}

fn build_radio(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>) -> Radio {
    let mut radio = Radio::new(ctx.node_element_id(node, path))
        .checked(node.attr_bool(&["checked"]).unwrap_or(false))
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));
    if let Some(label) = node.attr("label").filter(|s| !s.is_empty()) {
        radio = radio.label(label.to_owned());
    }
    radio
}

fn render_radio(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    apply_common_style(build_radio(node, path, ctx), node, cx, ctx.include_margin).into_any_element()
}

fn render_radio_group(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let selected = ctx.index_value(node, path, "selected_index", 0);
    let mut group = RadioGroup::new(ctx.node_element_id(node, path))
        .layout(match node.attr_any(&["layout", "orientation"]) {
            Some("horizontal") => Axis::Horizontal,
            _ => Axis::Vertical,
        })
        .selected_index(Some(selected))
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));

    if node.children.is_empty() {
        group = group
            .child(Radio::new("rg-1").label("Option A"))
            .child(Radio::new("rg-2").label("Option B"));
    } else {
        for (idx, child) in node.children.iter().enumerate() {
            let child_path = format!("{path}.{idx}");
            group = group.child(build_radio(child, &child_path, ctx));
        }
    }

    if ctx.interactive {
        let queue = ctx.events.clone();
        let nid = node.id().unwrap_or(path).to_owned();
        let state_key = ctx.state_key(node, path);
        let handler = node.attr("on_change").or(node.attr("on_click")).map(str::to_owned);
        group = group.on_change(move |ix, _, _| {
            if let Some(h) = &handler {
                queue.push(nid.clone(), h.clone(), GxmlEventPayload::Index(*ix));
            } else {
                queue.push(state_key.clone(), "__internal_index".to_owned(), GxmlEventPayload::Index(*ix));
            }
        });
    }

    apply_common_style(group, node, cx, ctx.include_margin).into_any_element()
}

fn render_slider(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(entry) = ctx.states.sliders.get(&key) else {
        return div().into_any_element();
    };
    let mut slider = Slider::new(&entry.entity)
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));
    let vertical = matches!(node.attr_any(&["axis", "orientation"]), Some("vertical"));
    if vertical {
        slider = slider.vertical();
    }
    slider = crate::apply_accessibility_id!(slider, node);
    let has_w = node.attr_any(&["w", "width"]).is_some();
    let has_h = node.attr_any(&["h", "height"]).is_some();
    let mut host = div().id(ctx.node_element_id(node, path)).child(slider);
    if let Some(id) = node.id().map(str::to_owned) {
        host = host.debug_selector(move || id.clone());
    }
    if vertical {
        if !has_w {
            host = host.w(px(24.));
        }
        if !has_h {
            host = host.h(px(140.));
        }
    } else if !has_w {
        host = host.w(px(200.));
    }
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_input(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(entry) = ctx.states.inputs.get(&key) else {
        return div().into_any_element();
    };
    let mut input = Input::new(&entry.entity)
        .id(ctx.node_element_id(node, path))
        .with_size(parse_size(node.attr("size")))
        .cleanable(node.attr_bool(&["cleanable"]).unwrap_or(false))
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false))
        .appearance(node.attr_bool(&["appearance"]).unwrap_or(true));
    if node.attr_bool(&["mask_toggle"]).unwrap_or(false) {
        input = input.mask_toggle();
    }
    if let Some(prefix_icon) = node.attr("prefix_icon").and_then(resolve_icon) {
        input = input.prefix(prefix_icon);
    }
    if let Some(suffix_icon) = node.attr("suffix_icon").and_then(resolve_icon) {
        input = input.suffix(suffix_icon);
    }
    input = crate::apply_accessibility_id!(input, node);
    if node.attr_any(&["w", "width"]).is_some()
        && !node.attr_bool(&["flex_1"]).unwrap_or(false)
        && node.attr_bool(&["flex_shrink_0"]).is_none()
    {
        input = input.flex_shrink_0();
    }
    apply_common_style(input, node, cx, ctx.include_margin).into_any_element()
}

fn render_textarea(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(entry) = ctx.states.textareas.get(&key) else {
        return div().into_any_element();
    };
    let textarea = crate::apply_accessibility_id!(
        Textarea::new(&entry.entity)
            .with_size(parse_size(node.attr("size")))
            .disabled(node.attr_bool(&["disabled"]).unwrap_or(false))
            .readonly(node.attr_bool(&["readonly"]).unwrap_or(false)),
        node
    );
    apply_common_style(textarea, node, cx, ctx.include_margin).into_any_element()
}

fn render_editor(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(entry) = ctx.states.editors.get(&key) else {
        return div().into_any_element();
    };
    let editor = crate::apply_accessibility_id!(
        Editor::new(&entry.entity)
            .w(px(320.))
            .h(px(160.))
            .with_size(parse_size(node.attr("size"))),
        node
    );
    apply_common_style(editor, node, cx, ctx.include_margin).into_any_element()
}

fn render_number_input(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(entry) = ctx.states.inputs.get(&key) else {
        return div().into_any_element();
    };
    let num = crate::apply_accessibility_id!(
        NumberInput::new(&entry.entity)
            .with_size(parse_size(node.attr("size")))
            .disabled(node.attr_bool(&["disabled"]).unwrap_or(false)),
        node
    );
    apply_common_style(num, node, cx, ctx.include_margin).into_any_element()
}

fn render_otp_input(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(entry) = ctx.states.otps.get(&key) else {
        return div().into_any_element();
    };
    let otp = OtpInput::new(&entry.entity)
        .with_size(parse_size(node.attr("size")))
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));
    let host = h_flex().id(ctx.node_element_id(node, path)).child(otp);
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn extract_input_group_text(node: &GxmlNode) -> String {
    node.attr_any(&["text", "label"])
        .map(str::to_owned)
        .or_else(|| node.text.clone().filter(|t| !t.is_empty()))
        .unwrap_or_else(|| "@".to_owned())
}

fn render_input_group(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut group = crate::apply_accessibility_id!(
        InputGroup::new(ctx.node_element_id(node, path))
            .with_size(parse_size(node.attr("size")))
            .disabled(node.attr_bool(&["disabled"]).unwrap_or(false)),
        node
    );

    for (idx, child) in node.children.iter().enumerate() {
        let child_path = format!("{path}.{idx}");
        let child_key = ctx.state_key(child, &child_path);
        match child.canonical_tag() {
            "Input" => {
                if let Some(entry) = ctx.states.inputs.get(&child_key) {
                    group = group.input(Input::new(&entry.entity));
                }
            }
            "InputGroupAddon" => {
                let mut addon = InputGroupAddon::new(format!("addon-{}", child.uid));
                if child.children.is_empty() {
                    let text = extract_input_group_text(child);
                    addon = addon.child(InputGroupText::new().child(text));
                } else {
                    for (sub_idx, nested) in child.children.iter().enumerate() {
                        let sub_path = format!("{child_path}.{sub_idx}");
                        match nested.canonical_tag() {
                            "InputGroupText" | "Text" | "Label" => {
                                let text = extract_input_group_text(nested);
                                addon = addon.child(InputGroupText::new().child(text));
                            }
                            _ => {
                                addon = addon.child(render_child(nested, &sub_path, window, cx));
                            }
                        }
                    }
                }
                group = group.addon(addon);
            }
            "InputGroupText" | "Text" | "Label" => {
                let text = extract_input_group_text(child);
                group = group.addon(
                    InputGroupAddon::new(format!("addon-{}", child.uid))
                        .child(InputGroupText::new().child(text)),
                );
            }
            _ => {
                let el = render_child(child, &child_path, window, cx);
                group = group.addon(InputGroupAddon::new(format!("addon-{}", child.uid)).child(el));
            }
        }
    }
    apply_common_style(group, node, cx, ctx.include_margin).into_any_element()
}

fn render_select(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(entry) = ctx.states.selects.get(&key) else {
        return div().into_any_element();
    };
    let mut select = Select::new(&entry.entity)
        .with_size(parse_size(node.attr("size")))
        .cleanable(node.attr_bool(&["cleanable"]).unwrap_or(false))
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));
    if let Some(ph) = node.attr("placeholder").filter(|s| !s.is_empty()) {
        select = select.placeholder(ph.to_owned());
    }
    if let Some(mh) = node.attr_f32(&["menu_max_h"]) {
        select = select.menu_max_h(px(mh));
    }
    select = crate::apply_accessibility_id!(select, node);
    let mut host = div().id(ctx.node_element_id(node, path)).child(select);
    if let Some(id) = node.id().map(str::to_owned) {
        host = host.debug_selector(move || id.clone());
    }
    if node.attr_any(&["w", "width"]).is_some()
        && !node.attr_bool(&["flex_1"]).unwrap_or(false)
        && node.attr_bool(&["flex_shrink_0"]).is_none()
    {
        host = host.flex_shrink_0();
    }
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_combobox(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(entry) = ctx.states.comboboxes.get(&key) else {
        return div().into_any_element();
    };
    let mut combo = Combobox::new(&entry.entity)
        .with_size(parse_size(node.attr("size")))
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));
    if let Some(ph) = node.attr("placeholder").filter(|s| !s.is_empty()) {
        combo = combo.placeholder(ph.to_owned());
    }
    if let Some(sph) = node.attr("search_placeholder").filter(|s| !s.is_empty()) {
        combo = combo.search_placeholder(sph.to_owned());
    }
    let mut host = div().id(ctx.node_element_id(node, path)).child(combo);
    if let Some(id) = node.id().map(str::to_owned) {
        host = host.debug_selector(move || id.clone());
    }
    if node.attr_any(&["w", "width"]).is_some()
        && !node.attr_bool(&["flex_1"]).unwrap_or(false)
        && node.attr_bool(&["flex_shrink_0"]).is_none()
    {
        host = host.flex_shrink_0();
    }
    apply_common_style(host, node, cx, ctx.include_margin).into_any_element()
}

fn render_date_picker(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(state) = ctx.states.date_pickers.get(&key) else {
        return div().into_any_element();
    };
    let mut picker = DatePicker::new(state)
        .with_size(parse_size(node.attr("size")))
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));
    if let Some(label) = node.attr("accessibility_label").filter(|s| !s.is_empty()) {
        picker = picker.accessibility_label(label.to_owned());
    }
    picker = crate::apply_accessibility_id!(picker, node);
    apply_common_style(picker, node, cx, ctx.include_margin).into_any_element()
}

fn render_time_field(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(state) = ctx.states.time_fields.get(&key) else {
        return div().into_any_element();
    };
    let field = TimeField::new(state)
        .with_size(parse_size(node.attr("size")))
        .disabled(node.attr_bool(&["disabled"]).unwrap_or(false));
    apply_common_style(field, node, cx, ctx.include_margin).into_any_element()
}

fn render_calendar(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(state) = ctx.states.calendars.get(&key) else {
        return div().into_any_element();
    };
    let cal = Calendar::new(state).with_size(parse_size(node.attr("size")));
    apply_common_style(cal, node, cx, ctx.include_margin).into_any_element()
}

fn render_color_picker(node: &GxmlNode, path: &str, ctx: &RenderCtx<'_>, cx: &App) -> AnyElement {
    let key = ctx.state_key(node, path);
    let Some(state) = ctx.states.color_pickers.get(&key) else {
        return div().into_any_element();
    };
    let mut cp = ColorPicker::new(state).with_size(parse_size(node.attr("size")));
    if let Some(label) = node.attr("label").filter(|s| !s.is_empty()) {
        cp = cp.label(label.to_owned());
    }
    if let Some(icon) = node.attr("icon").and_then(resolve_icon) {
        cp = cp.icon(icon);
    }
    if let Some(anchor) = node.attr("anchor") {
        let parsed = match anchor {
            "top_right" => gpui_kit::Anchor::TopRight,
            "bottom_left" => gpui_kit::Anchor::BottomLeft,
            "bottom_right" => gpui_kit::Anchor::BottomRight,
            _ => gpui_kit::Anchor::TopLeft,
        };
        cp = cp.anchor(parsed);
    }
    if let Some(raw) = node.attr("featured_colors").filter(|s| !s.trim().is_empty()) {
        let colors: Vec<_> = raw
            .split(',')
            .filter_map(|part| crate::style::resolve_color(part.trim(), cx))
            .collect();
        if !colors.is_empty() {
            cp = cp.featured_colors(colors);
        }
    }
    cp = crate::apply_accessibility_id!(cp, node);
    apply_common_style(cp, node, cx, ctx.include_margin).into_any_element()
}

fn build_field(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> Field {
    let mut f = Field::new();
    if let Some(label) = node.attr("label").filter(|s| !s.is_empty()) {
        f = f.label(label.to_owned());
    }
    if let Some(desc) = node.attr("description").filter(|s| !s.is_empty()) {
        f = f.description(desc.to_owned());
    }
    if let Some(req) = node.attr_bool(&["required"]) {
        f = f.required(req);
    }
    let children = render_all_children(node, path, render_child, window, cx);
    f = f.children(children);
    apply_common_style(f, node, cx, ctx.include_margin)
}

fn render_field(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    build_field(node, path, ctx, render_child, window, cx).into_any_element()
}

fn render_form(
    node: &GxmlNode,
    path: &str,
    ctx: &RenderCtx<'_>,
    render_child: ChildRenderer<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut form = match node.attr("layout") {
        Some("horizontal") => Form::horizontal(),
        _ => Form::vertical(),
    };
    if let Some(cols) = node.attr_usize(&["columns", "cols"]) {
        form = form.columns(cols.max(1));
    }
    for (idx, child) in node.children.iter().enumerate() {
        let child_path = format!("{path}.{idx}");
        if child.canonical_tag() == "Field" {
            form = form.child(build_field(child, &child_path, ctx, render_child, window, cx));
        } else {
            let rendered = render_child(child, &child_path, window, cx);
            form = form.child(Field::new().label_indent(false).child(rendered));
        }
    }
    apply_common_style(form, node, cx, ctx.include_margin).into_any_element()
}
