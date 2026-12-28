use crate::ast::GxmlNode;
use gpui_kit::assets::IconName as AssetIconName;
use gpui_kit::component::{ActiveTheme as _, Icon, Size};
use gpui_kit::{
    App, DefiniteLength, FontWeight, Hsla, Length, Styled, TextAlign, px, relative, rems, rgb,
    rgba, transparent_black,
};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Resolve a hex color (`#RRGGBB`, `#RRGGBBAA`, `#RGB`), `0xRRGGBB`, named color, or `$theme_token`.
fn parse_alpha_suffix(raw: &str) -> Option<f32> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(pct) = trimmed.strip_suffix('%') {
        let v = pct.trim().parse::<f32>().ok()?;
        return Some((v / 100.0).clamp(0.0, 1.0));
    }
    let v = trimmed.parse::<f32>().ok()?;
    if trimmed.contains('.') || v <= 1.0 {
        Some(v.clamp(0.0, 1.0))
    } else {
        Some((v / 100.0).clamp(0.0, 1.0))
    }
}

pub fn resolve_color(raw: &str, cx: &App) -> Option<Hsla> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some((base, alpha_str)) = trimmed.rsplit_once('/')
        && let Some(alpha) = parse_alpha_suffix(alpha_str)
        && let Some(color) = resolve_color(base, cx)
    {
        return Some(color.opacity(alpha));
    }

    if let Some(token) = trimmed.strip_prefix('$') {
        return resolve_theme_token(token, cx);
    }

    if let Some(c) = resolve_named_accent(&trimmed.to_ascii_lowercase().replace('-', "_"), cx) {
        return Some(c);
    }

    if let Some(hex) = trimmed
        .strip_prefix('#')
        .or_else(|| trimmed.strip_prefix("0x"))
    {
        return parse_hex_color(hex);
    }

    if let Some(c) = parse_rgb_fn(trimmed) {
        return Some(c);
    }

    None
}

fn parse_rgb_fn(raw: &str) -> Option<Hsla> {
    let lower = raw.trim().to_ascii_lowercase();
    let inner = lower
        .strip_prefix("rgba(")
        .or_else(|| lower.strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
    if parts.len() != 3 && parts.len() != 4 {
        return None;
    }
    let r = parts[0].parse::<f32>().ok()?.clamp(0.0, 255.0) as u32;
    let g = parts[1].parse::<f32>().ok()?.clamp(0.0, 255.0) as u32;
    let b = parts[2].parse::<f32>().ok()?.clamp(0.0, 255.0) as u32;
    let packed = (r << 16) | (g << 8) | b;
    let mut color: Hsla = rgb(packed).into();
    if let Some(alpha_str) = parts.get(3) {
        let a = alpha_str.parse::<f32>().ok()?.clamp(0.0, 1.0);
        color = color.opacity(a);
    }
    Some(color)
}

fn parse_hex_color(hex: &str) -> Option<Hsla> {
    match hex.len() {
        3 => {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            let packed = ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
            Some(rgb(packed).into())
        }
        6 => u32::from_str_radix(hex, 16).ok().map(|v| rgb(v).into()),
        8 => u32::from_str_radix(hex, 16).ok().map(|v| rgba(v).into()),
        _ => None,
    }
}

fn resolve_named_accent(normalized: &str, cx: &App) -> Option<Hsla> {
    let t = cx.theme();
    Some(match normalized {
        "transparent" => transparent_black(),
        "white" => rgb(0xffffff).into(),
        "black" => rgb(0x000000).into(),
        "red" => t.red,
        "green" => t.green,
        "blue" => t.blue,
        "yellow" => t.yellow,
        "cyan" => t.cyan,
        "magenta" => t.magenta,
        "indigo" => rgb(0x4f46e5).into(),
        "violet" => rgb(0x7c3aed).into(),
        "purple" => rgb(0x9333ea).into(),
        "emerald" => rgb(0x059669).into(),
        "teal" => rgb(0x0d9488).into(),
        "amber" => rgb(0xd97706).into(),
        "orange" => rgb(0xf97316).into(),
        "rose" => rgb(0xe11d48).into(),
        "pink" => rgb(0xec4899).into(),
        "sky" => rgb(0x0284c7).into(),
        "slate" => rgb(0x475569).into(),
        _ => return None,
    })
}

fn resolve_theme_token(token: &str, cx: &App) -> Option<Hsla> {
    let t = cx.theme();
    let normalized = token.trim().to_ascii_lowercase().replace('-', "_");

    // Theme-adaptive soft tints (`$blue_tint`, `$indigo_tint`, `$emerald_tint`, etc.)
    // and subtle tinted borders (`$blue_border`, etc.) work cleanly in both light & dark modes.
    if let Some(base) = normalized.strip_suffix("_tint") {
        let color = resolve_theme_token(base, cx)?;
        return Some(color.opacity(0.11));
    }
    if let Some(base) = normalized.strip_suffix("_soft") {
        let color = resolve_theme_token(base, cx)?;
        return Some(color.opacity(0.16));
    }
    if let Some(base) = normalized.strip_suffix("_border") {
        let color = resolve_theme_token(base, cx)?;
        return Some(color.opacity(0.38));
    }

    if let Some(accent) = resolve_named_accent(&normalized, cx) {
        return Some(accent);
    }

    Some(match normalized.as_str() {
        "background" | "bg" => t.background,
        "foreground" | "fg" => t.foreground,
        "primary" => t.primary,
        "primary_foreground" => t.primary_foreground,
        "primary_hover" => t.primary_hover,
        "secondary" => t.secondary,
        "secondary_foreground" => t.secondary_foreground,
        "muted" => t.muted,
        "muted_foreground" => t.muted_foreground,
        "accent" => t.accent,
        "accent_foreground" => t.accent_foreground,
        "border" => t.border,
        "input" => t.input,
        "ring" => t.ring,
        "danger" | "destructive" => t.danger,
        "danger_foreground" => t.danger_foreground,
        "success" => t.success,
        "success_foreground" => t.success_foreground,
        "warning" => t.warning,
        "warning_foreground" => t.warning_foreground,
        "info" => t.info,
        "info_foreground" => t.info_foreground,
        "link" => t.link,
        "list" => *t.tokens.list,
        "list_active" => t.list_active,
        "list_hover" => t.list_hover,
        "popover" => t.popover,
        "popover_foreground" => t.popover_foreground,
        "group_box" | "card" => t.group_box,
        "group_box_foreground" | "card_foreground" => t.group_box_foreground,
        "sidebar" => t.sidebar,
        "sidebar_foreground" => t.sidebar_foreground,
        "sidebar_border" => t.sidebar_border,
        "title_bar" => t.title_bar,
        "status_bar" => t.status_bar,
        "table" => t.table,
        "table_head" => t.table_head,
        "chart_1" => t.chart_1,
        "chart_2" => t.chart_2,
        "chart_3" => t.chart_3,
        "chart_4" => t.chart_4,
        "chart_5" => t.chart_5,
        _ => return None,
    })
}

/// Parse a length value (`120`, `120px`, `50%`, `full`, `auto`, `2rem`).
pub fn parse_length(raw: &str) -> Option<Length> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed == "auto" {
        return Some(Length::Auto);
    }
    parse_definite_length(&trimmed).map(Into::into)
}

/// Parse a definite length (`120`, `120px`, `50%`, `full`, `2rem`).
pub fn parse_definite_length(raw: &str) -> Option<DefiniteLength> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed == "full" || trimmed == "100%" {
        return Some(relative(1.));
    }
    if let Some(pct) = trimmed.strip_suffix('%') {
        return pct.trim().parse::<f32>().ok().map(|v| relative(v / 100.));
    }
    if let Some(rem) = trimmed.strip_suffix("rem") {
        return rem.trim().parse::<f32>().ok().map(|v| rems(v).into());
    }
    let px_str = trimmed.strip_suffix("px").unwrap_or(&trimmed).trim();
    px_str.parse::<f32>().ok().map(|v| px(v).into())
}

/// Parse a `Size` preset (`xsmall` / `xs`, `small` / `sm`, `medium` / `md`, `large` / `lg`).
pub fn parse_size(raw: Option<&str>) -> Size {
    match raw.map(str::trim).unwrap_or("medium").to_ascii_lowercase().as_str() {
        "xsmall" | "xs" => Size::XSmall,
        "small" | "sm" => Size::Small,
        "large" | "lg" => Size::Large,
        _ => Size::Medium,
    }
}

/// Parse a pixel value (`12`, `12px`) or named radius preset (`none`, `sm`, `md`, `lg`, `xl`, `full`).
pub fn parse_radius(raw: &str, cx: &App) -> Option<gpui_kit::Pixels> {
    let trimmed = raw.trim().to_ascii_lowercase();
    let t = cx.theme();
    match trimmed.as_str() {
        "none" => Some(px(0.)),
        "xs" | "xsmall" => Some(px(2.)),
        "sm" | "small" => Some(px(4.)),
        "md" | "medium" => Some(t.radius),
        "lg" | "large" => Some(t.radius_lg),
        "xl" => Some(px(12.)),
        "full" => Some(px(9999.)),
        other => other
            .strip_suffix("px")
            .unwrap_or(other)
            .trim()
            .parse::<f32>()
            .ok()
            .map(px),
    }
}

/// Apply common GPUI `Styled` attributes (size, spacing, flex, colors, borders, typography).
///
/// When `include_margin` is false, outer margin attributes are left for an external wrapper
/// (such as a designer selection frame) so margin sits outside the selection outline.
pub fn apply_common_style<T: Styled>(
    mut el: T,
    node: &GxmlNode,
    cx: &App,
    include_margin: bool,
) -> T {
    apply_style_refinement(el.style(), node, cx, include_margin);
    el
}

/// Apply common GPUI `Styled` attributes directly onto a [`gpui_kit::StyleRefinement`].
fn apply_style_refinement(
    target: &mut gpui_kit::StyleRefinement,
    node: &GxmlNode,
    cx: &App,
    include_margin: bool,
) {
    let mut style = std::mem::take(target);
    style = apply_sizing_and_spacing(style, node, include_margin);
    style = apply_flex_layout(style, node);
    style = apply_visual_style(style, node, cx);
    style = apply_typography(style, node);
    *target = style;
}

#[inline(never)]
fn apply_sizing_and_spacing(
    mut el: gpui_kit::StyleRefinement,
    node: &GxmlNode,
    include_margin: bool,
) -> gpui_kit::StyleRefinement {
    if let Some(w) = node.attr_any(&["w", "width"]).and_then(parse_length) {
        el = el.w(w);
    }
    if let Some(h) = node.attr_any(&["h", "height"]).and_then(parse_length) {
        el = el.h(h);
    }
    if let Some(v) = node.attr_any(&["min_w", "min_width"]).and_then(parse_length) {
        el = el.min_w(v);
    }
    if let Some(v) = node.attr_any(&["max_w", "max_width"]).and_then(parse_length) {
        el = el.max_w(v);
    }
    if let Some(v) = node.attr_any(&["min_h", "min_height"]).and_then(parse_length) {
        el = el.min_h(v);
    }
    if let Some(v) = node.attr_any(&["max_h", "max_height"]).and_then(parse_length) {
        el = el.max_h(v);
    }

    if let Some(p) = node.attr_f32(&["p", "padding"]) {
        el = el.p(px(p));
    }
    if let Some(px_v) = node.attr_f32(&["px"]) {
        el = el.px(px(px_v));
    }
    if let Some(py_v) = node.attr_f32(&["py"]) {
        el = el.py(px(py_v));
    }
    if let Some(pt) = node.attr_f32(&["pt"]) {
        el = el.pt(px(pt));
    }
    if let Some(pb) = node.attr_f32(&["pb"]) {
        el = el.pb(px(pb));
    }
    if let Some(pl) = node.attr_f32(&["pl"]) {
        el = el.pl(px(pl));
    }
    if let Some(pr) = node.attr_f32(&["pr"]) {
        el = el.pr(px(pr));
    }

    if include_margin {
        el = apply_margin_refinement(el, node);
    }
    el
}

#[inline(never)]
fn apply_flex_layout(
    mut el: gpui_kit::StyleRefinement,
    node: &GxmlNode,
) -> gpui_kit::StyleRefinement {
    if let Some(gap) = node.attr_f32(&["gap", "spacing"]) {
        el = el.gap(px(gap));
    }
    if node.attr_bool(&["flex_1"]).unwrap_or(false) {
        el = el.flex_1();
        if node.attr_any(&["min_w", "min_width"]).is_none() {
            el = el.min_w_0();
        }
        if node.attr_any(&["min_h", "min_height"]).is_none() {
            el = el.min_h_0();
        }
    }
    if node.attr_bool(&["flex_none"]).unwrap_or(false) {
        el = el.flex_none();
    }
    if node.attr_bool(&["flex_shrink_0"]).unwrap_or(false) {
        el = el.flex_shrink_0();
    }
    if node.attr_bool(&["flex_grow"]).unwrap_or(false) {
        el = el.flex_grow(1.0);
    }
    if node.attr_bool(&["flex_wrap", "wrap"]).unwrap_or(false) {
        el = el.flex_wrap();
    }

    if let Some(dir) = node.attr_any(&["flex_direction", "direction"]) {
        el = match dir.trim().to_ascii_lowercase().as_str() {
            "row" | "horizontal" => el.flex().flex_row(),
            "col" | "column" | "vertical" => el.flex().flex_col(),
            _ => el,
        };
    }

    if let Some(justify) = node.attr_any(&["justify", "justify_content"]) {
        el = match justify.trim().to_ascii_lowercase().as_str() {
            "start" => el.justify_start(),
            "center" => el.justify_center(),
            "end" => el.justify_end(),
            "between" | "space_between" => el.justify_between(),
            "around" | "space_around" => el.justify_around(),
            _ => el,
        };
    }

    if let Some(items) = node.attr_any(&["items", "align_items"]) {
        el = match items.trim().to_ascii_lowercase().as_str() {
            "start" => el.items_start(),
            "center" => el.items_center(),
            "end" => el.items_end(),
            "stretch" => el.items_stretch(),
            "baseline" => el.items_baseline(),
            _ => el,
        };
    }
    el
}

#[inline(never)]
fn apply_visual_style(
    mut el: gpui_kit::StyleRefinement,
    node: &GxmlNode,
    cx: &App,
) -> gpui_kit::StyleRefinement {
    if let Some(bg) = node.attr_any(&["bg", "bg_color"]).and_then(|s| resolve_color(s, cx)) {
        el = el.bg(bg);
    }
    if let Some(fg) = node
        .attr_any(&["text_color", "color"])
        .and_then(|s| resolve_color(s, cx))
    {
        el = el.text_color(fg);
    }

    if let Some(bw) = node.attr_f32(&["border_width", "border"]) {
        el = el.border(px(bw));
    }
    if let Some(bc) = node
        .attr_any(&["border_color"])
        .and_then(|s| resolve_color(s, cx))
    {
        el = el.border_color(bc);
    }
    if let Some(radius) = node
        .attr_any(&["rounded", "border_radius"])
        .and_then(|s| parse_radius(s, cx))
    {
        el = el.rounded(radius);
    }

    if let Some(shadow) = node.attr("shadow") {
        el = match shadow.trim().to_ascii_lowercase().as_str() {
            "none" => el.shadow_none(),
            "2xs" => el.shadow_2xs(),
            "xs" => el.shadow_xs(),
            "sm" => el.shadow_sm(),
            "md" => el.shadow_md(),
            "lg" => el.shadow_lg(),
            "xl" => el.shadow_xl(),
            "2xl" => el.shadow_2xl(),
            _ => el,
        };
    }

    if let Some(opacity) = node.attr_f32(&["opacity"]) {
        el = el.opacity(opacity.clamp(0.0, 1.0));
    }
    el
}

#[inline(never)]
fn apply_typography(
    mut el: gpui_kit::StyleRefinement,
    node: &GxmlNode,
) -> gpui_kit::StyleRefinement {
    if let Some(ts) = node.attr_f32(&["text_size", "font_size"]) {
        el = el.text_size(px(ts));
    }
    if let Some(ff) = node.attr_any(&["font_family"]) {
        el = el.font_family(ff.to_owned());
    }
    if let Some(fw) = node.attr_f32(&["font_weight"]) {
        el = el.font_weight(FontWeight(fw));
    }
    if let Some(lh) = node.attr_f32(&["line_height"]) {
        el = el.line_height(px(lh));
    }
    if let Some(fs) = node.attr("font_style") {
        el = match fs.trim().to_ascii_lowercase().as_str() {
            "italic" => el.italic(),
            "normal" => el.not_italic(),
            _ => el,
        };
    }
    if let Some(td) = node.attr("text_decoration") {
        el = match td.trim().to_ascii_lowercase().as_str() {
            "underline" => el.underline(),
            "line_through" => el.line_through(),
            "none" => el.text_decoration_none(),
            _ => el,
        };
    }
    if let Some(ta) = node.attr("text_align") {
        el = el.text_align(match ta.trim().to_ascii_lowercase().as_str() {
            "center" => TextAlign::Center,
            "right" => TextAlign::Right,
            _ => TextAlign::Left,
        });
    }

    if let Some(overflow) = node.attr("overflow") {
        el = match overflow.trim().to_ascii_lowercase().as_str() {
            "hidden" => el.overflow_hidden(),
            "visible" => el,
            _ => el,
        };
    }

    el
}

/// Apply margin attributes onto an element (used directly or on a placement frame).
pub fn apply_margin<T: Styled>(mut el: T, node: &GxmlNode) -> T {
    let s = std::mem::take(el.style());
    *el.style() = apply_margin_refinement(s, node);
    el
}

#[inline(never)]
fn apply_margin_refinement(
    mut el: gpui_kit::StyleRefinement,
    node: &GxmlNode,
) -> gpui_kit::StyleRefinement {
    if let Some(m) = node.attr_f32(&["m", "margin"]) {
        el = el.m(px(m));
    }
    if let Some(mx) = node.attr_f32(&["mx"]) {
        el = el.mx(px(mx));
    }
    if let Some(my) = node.attr_f32(&["my"]) {
        el = el.my(px(my));
    }
    if let Some(mt) = node.attr_f32(&["mt"]) {
        el = el.mt(px(mt));
    }
    if let Some(mb) = node.attr_f32(&["mb"]) {
        el = el.mb(px(mb));
    }
    if let Some(ml) = node.attr_f32(&["ml"]) {
        el = el.ml(px(ml));
    }
    if let Some(mr) = node.attr_f32(&["mr"]) {
        el = el.mr(px(mr));
    }
    el
}

static ICON_LOOKUP: OnceLock<HashMap<String, AssetIconName>> = OnceLock::new();

fn icon_lookup() -> &'static HashMap<String, AssetIconName> {
    ICON_LOOKUP.get_or_init(|| {
        let mut map = HashMap::with_capacity(AssetIconName::ALL.len() * 2);
        for &variant in AssetIconName::ALL {
            let path = variant.path();
            let debug_name = format!("{variant:?}");
            map.insert(debug_name.to_ascii_lowercase(), variant);
            // Also allow kebab-case stem like "circle-check" or "icons/circle-check.svg"
            let stem = path
                .strip_prefix("icons/")
                .unwrap_or(path.as_ref())
                .strip_suffix(".svg")
                .unwrap_or(path.as_ref());
            map.insert(stem.to_ascii_lowercase(), variant);
            map.insert(stem.replace('-', "_").to_ascii_lowercase(), variant);
            map.insert(path.to_ascii_lowercase(), variant);
        }
        map
    })
}

/// Resolve any Lucide `gpui_kit::assets::IconName` or custom asset path into a GPUI `Icon`.
pub fn resolve_icon(spec: &str) -> Option<Icon> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(&variant) = icon_lookup().get(&trimmed.to_ascii_lowercase()) {
        return Some(Icon::new(variant));
    }
    if trimmed.ends_with(".svg") || trimmed.contains('/') {
        return Some(Icon::empty().path(trimmed.to_owned()));
    }
    None
}
