use crate::ast::{GxmlDocument, GxmlNode, canonical_tag_name};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A parsed CSS stylesheet containing ordered style rules.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stylesheet {
    pub rules: Vec<CssRule>,
}

/// A single CSS rule (`selector1, selector2 { prop: val; ... }`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CssRule {
    pub selectors: Vec<ComplexSelector>,
    pub declarations: Vec<CssDeclaration>,
}

/// A CSS declaration (`property: value [!important]`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CssDeclaration {
    pub property: String,
    pub value: String,
    pub important: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combinator {
    Descendant,
    Child,
}

/// A selector chain such as `.sidebar > Button.primary`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComplexSelector {
    /// Sequence of `(compound, combinator_to_next)`. The last element has `combinator_to_next = None`.
    pub parts: Vec<(CompoundSelector, Option<Combinator>)>,
    pub specificity: (u32, u32, u32),
}

/// A compound selector matching a single element (e.g. `Button#save.primary.large`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompoundSelector {
    pub tag: Option<String>,
    pub ids: Vec<String>,
    pub classes: Vec<String>,
    pub is_root: bool,
    pub unsupported: bool,
}

impl CompoundSelector {
    fn matches(&self, node: &GxmlNode, is_root: bool) -> bool {
        if self.unsupported {
            return false;
        }
        if self.is_root && !is_root {
            return false;
        }
        if let Some(tag) = &self.tag {
            let canonical_sel = canonical_tag_name(tag);
            if !node.canonical_tag().eq_ignore_ascii_case(canonical_sel)
                && !node.tag.eq_ignore_ascii_case(tag)
            {
                return false;
            }
        }
        if !self.ids.is_empty() {
            let Some(node_id) = node.id() else {
                return false;
            };
            if self.ids.iter().any(|id| id != node_id) {
                return false;
            }
        }
        for cls in &self.classes {
            if !node.has_class(cls) {
                return false;
            }
        }
        true
    }
}

impl ComplexSelector {
    fn matches(&self, node: &GxmlNode, ancestors: &[&GxmlNode]) -> bool {
        let Some((last_compound, _)) = self.parts.last() else {
            return false;
        };
        if !last_compound.matches(node, ancestors.is_empty()) {
            return false;
        }
        if self.parts.len() == 1 {
            return true;
        }
        match_parts_rev(&self.parts[..self.parts.len() - 1], ancestors)
    }
}

fn match_parts_rev(parts: &[(CompoundSelector, Option<Combinator>)], ancestors: &[&GxmlNode]) -> bool {
    let Some((compound, combinator)) = parts.last() else {
        return true;
    };
    let rest = &parts[..parts.len() - 1];
    match combinator {
        Some(Combinator::Child) => {
            let Some((&parent, parent_ancestors)) = ancestors.split_last() else {
                return false;
            };
            compound.matches(parent, parent_ancestors.is_empty())
                && match_parts_rev(rest, parent_ancestors)
        }
        Some(Combinator::Descendant) => {
            for idx in (0..ancestors.len()).rev() {
                let candidate = ancestors[idx];
                let cand_ancestors = &ancestors[..idx];
                if compound.matches(candidate, cand_ancestors.is_empty())
                    && match_parts_rev(rest, cand_ancestors)
                {
                    return true;
                }
            }
            false
        }
        None => false,
    }
}

impl Stylesheet {
    /// Parse a CSS stylesheet string into a [`Stylesheet`].
    pub fn parse(css: &str) -> Self {
        let cleaned = strip_css_comments(css);
        let mut rules = Vec::new();
        let bytes = cleaned.as_bytes();
        let len = bytes.len();
        let mut i = 0;

        while i < len {
            // Skip whitespace
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i >= len {
                break;
            }

            // Skip @-rules (e.g. @charset, @import, @media) gracefully
            if bytes[i] == b'@' {
                i = skip_at_rule(&cleaned, i);
                continue;
            }

            // Read selector list up to '{'
            let sel_start = i;
            let mut in_quote: Option<u8> = None;
            while i < len {
                let b = bytes[i];
                if let Some(q) = in_quote {
                    if b == b'\\' && i + 1 < len {
                        i += 2;
                        continue;
                    }
                    if b == q {
                        in_quote = None;
                    }
                    i += 1;
                    continue;
                }
                if b == b'\'' || b == b'"' {
                    in_quote = Some(b);
                    i += 1;
                    continue;
                }
                if b == b'{' || b == b'}' {
                    break;
                }
                i += 1;
            }

            if i >= len {
                break;
            }
            if bytes[i] == b'}' {
                i += 1;
                continue;
            }

            let sel_raw = &cleaned[sel_start..i];
            i += 1; // consume '{'

            // Read block body up to matching '}'
            let body_start = i;
            let mut depth = 1usize;
            in_quote = None;
            while i < len && depth > 0 {
                let b = bytes[i];
                if let Some(q) = in_quote {
                    if b == b'\\' && i + 1 < len {
                        i += 2;
                        continue;
                    }
                    if b == q {
                        in_quote = None;
                    }
                    i += 1;
                    continue;
                }
                if b == b'\'' || b == b'"' {
                    in_quote = Some(b);
                    i += 1;
                    continue;
                }
                if b == b'{' {
                    depth += 1;
                } else if b == b'}' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                i += 1;
            }
            let body_raw = &cleaned[body_start..i];
            if i < len && bytes[i] == b'}' {
                i += 1;
            }

            let selectors = parse_selector_list(sel_raw);
            if selectors.is_empty() {
                continue;
            }
            let declarations = parse_declarations(body_raw);
            if !declarations.is_empty() {
                rules.push(CssRule {
                    selectors,
                    declarations,
                });
            }
        }

        Self { rules }
    }
}

fn strip_css_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut in_quote: Option<u8> = None;

    while i < len {
        let b = bytes[i];
        if let Some(q) = in_quote {
            out.push(b as char);
            if b == b'\\' && i + 1 < len {
                out.push(bytes[i + 1] as char);
                i += 2;
                continue;
            }
            if b == q {
                in_quote = None;
            }
            i += 1;
            continue;
        }
        if b == b'\'' || b == b'"' {
            in_quote = Some(b);
            out.push(b as char);
            i += 1;
            continue;
        }
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(len);
            out.push(' ');
            continue;
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn skip_at_rule(css: &str, mut i: usize) -> usize {
    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut depth = 0usize;
    let mut in_quote: Option<u8> = None;
    while i < len {
        let b = bytes[i];
        if let Some(q) = in_quote {
            if b == b'\\' && i + 1 < len {
                i += 2;
                continue;
            }
            if b == q {
                in_quote = None;
            }
            i += 1;
            continue;
        }
        if b == b'\'' || b == b'"' {
            in_quote = Some(b);
            i += 1;
            continue;
        }
        if b == b';' && depth == 0 {
            return i + 1;
        }
        if b == b'{' {
            depth += 1;
        } else if b == b'}' {
            if depth <= 1 {
                return i + 1;
            }
            depth -= 1;
        }
        i += 1;
    }
    len
}

fn parse_selector_list(raw: &str) -> Vec<ComplexSelector> {
    raw.split(',')
        .filter_map(|part| parse_complex_selector(part.trim()))
        .collect()
}

fn parse_complex_selector(raw: &str) -> Option<ComplexSelector> {
    if raw.is_empty() {
        return None;
    }
    // Tokenize into compound strings and combinators (`>` or whitespace)
    let mut tokens: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '>' {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            tokens.push(">".to_owned());
        } else if ch.is_whitespace() {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            while chars.peek().is_some_and(|c| c.is_whitespace()) {
                chars.next();
            }
        } else {
            cur.push(ch);
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }

    let mut parts: Vec<(CompoundSelector, Option<Combinator>)> = Vec::new();
    let mut idx = 0;
    while idx < tokens.len() {
        if tokens[idx] == ">" {
            return None;
        }
        let compound = parse_compound_selector(&tokens[idx])?;
        idx += 1;
        let combinator = if idx < tokens.len() {
            if tokens[idx] == ">" {
                idx += 1;
                if idx >= tokens.len() {
                    return None;
                }
                Some(Combinator::Child)
            } else {
                Some(Combinator::Descendant)
            }
        } else {
            None
        };
        parts.push((compound, combinator));
    }

    if parts.is_empty() {
        return None;
    }

    let mut id_count = 0u32;
    let mut class_count = 0u32;
    let mut tag_count = 0u32;
    for (compound, _) in &parts {
        id_count += compound.ids.len() as u32;
        class_count += compound.classes.len() as u32 + u32::from(compound.is_root);
        if compound.tag.is_some() {
            tag_count += 1;
        }
    }

    Some(ComplexSelector {
        parts,
        specificity: (id_count, class_count, tag_count),
    })
}

fn parse_compound_selector(raw: &str) -> Option<CompoundSelector> {
    if raw.is_empty() {
        return None;
    }
    let mut sel = CompoundSelector::default();
    let mut chars = raw.char_indices().peekable();

    while let Some(&(start, ch)) = chars.peek() {
        match ch {
            '#' => {
                chars.next();
                let name = take_ident(&mut chars, raw, start + 1);
                if name.is_empty() {
                    return None;
                }
                sel.ids.push(name.to_owned());
            }
            '.' => {
                chars.next();
                let name = take_ident(&mut chars, raw, start + 1);
                if name.is_empty() {
                    return None;
                }
                sel.classes.push(name.to_owned());
            }
            '*' => {
                chars.next();
            }
            ':' => {
                chars.next();
                if chars.peek().is_some_and(|&(_, c)| c == ':') {
                    chars.next();
                }
                let pseudo_start = chars.peek().map(|&(i, _)| i).unwrap_or(raw.len());
                let name = take_ident(&mut chars, raw, pseudo_start);
                if name.eq_ignore_ascii_case("root") {
                    sel.is_root = true;
                } else {
                    sel.unsupported = true;
                }
            }
            '[' => {
                // Unsupported attribute selector: skip to ']' and mark unsupported
                sel.unsupported = true;
                for (_, c) in chars.by_ref() {
                    if c == ']' {
                        break;
                    }
                }
            }
            _ => {
                let name = take_ident(&mut chars, raw, start);
                if name.is_empty() {
                    return None;
                }
                sel.tag = Some(name.to_owned());
            }
        }
    }

    Some(sel)
}

fn take_ident<'a>(
    chars: &mut std::iter::Peekable<std::str::CharIndices<'a>>,
    raw: &'a str,
    start: usize,
) -> &'a str {
    let mut end = start;
    while let Some(&(idx, ch)) = chars.peek() {
        if matches!(ch, '#' | '.' | ':' | '[' | '*' | '>') || ch.is_whitespace() {
            break;
        }
        end = idx + ch.len_utf8();
        chars.next();
    }
    &raw[start..end]
}

fn parse_declarations(body: &str) -> Vec<CssDeclaration> {
    let mut decls = Vec::new();
    for item in split_declarations(body) {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((prop_raw, val_raw)) = trimmed.split_once(':') else {
            continue;
        };
        let prop = prop_raw.trim().to_ascii_lowercase();
        if prop.is_empty() {
            continue;
        }
        let mut val = val_raw.trim();
        let important = if let Some(stripped) = strip_important(val) {
            val = stripped.trim();
            true
        } else {
            false
        };
        if !val.is_empty() {
            decls.push(CssDeclaration {
                property: prop,
                value: val.to_owned(),
                important,
            });
        }
    }
    decls
}

fn split_declarations(body: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = body.as_bytes();
    let mut start = 0;
    let mut i = 0;
    let mut in_quote: Option<u8> = None;
    let mut paren_depth = 0usize;

    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = in_quote {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == q {
                in_quote = None;
            }
            i += 1;
            continue;
        }
        if b == b'\'' || b == b'"' {
            in_quote = Some(b);
        } else if b == b'(' {
            paren_depth += 1;
        } else if b == b')' {
            paren_depth = paren_depth.saturating_sub(1);
        } else if b == b';' && paren_depth == 0 {
            out.push(&body[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    if start < body.len() {
        out.push(&body[start..]);
    }
    out
}

fn strip_important(val: &str) -> Option<&str> {
    let trimmed = val.trim_end();
    let lower = trimmed.to_ascii_lowercase();
    if lower.ends_with("!important") {
        Some(&trimmed[..trimmed.len() - "!important".len()])
    } else {
        None
    }
}

/// Map a CSS declaration into one or more `(gxml_attr_key, gxml_attr_value)` pairs.
pub fn map_declaration_to_gxml_attrs(decl: &CssDeclaration) -> Vec<(String, String)> {
    let prop = decl.property.as_str();
    let val = strip_outer_quotes(decl.value.trim());

    match prop {
        "width" => vec![("w".into(), val.to_owned())],
        "height" => vec![("h".into(), val.to_owned())],
        "min-width" => vec![("min_w".into(), val.to_owned())],
        "max-width" => vec![("max_w".into(), val.to_owned())],
        "min-height" => vec![("min_h".into(), val.to_owned())],
        "max-height" => vec![("max_h".into(), val.to_owned())],

        "padding" => expand_box_shorthand(val, "p", "px", "py", "pt", "pr", "pb", "pl"),
        "padding-top" => vec![("pt".into(), val.to_owned())],
        "padding-right" => vec![("pr".into(), val.to_owned())],
        "padding-bottom" => vec![("pb".into(), val.to_owned())],
        "padding-left" => vec![("pl".into(), val.to_owned())],
        "padding-x" => vec![("px".into(), val.to_owned())],
        "padding-y" => vec![("py".into(), val.to_owned())],

        "margin" => expand_box_shorthand(val, "m", "mx", "my", "mt", "mr", "mb", "ml"),
        "margin-top" => vec![("mt".into(), val.to_owned())],
        "margin-right" => vec![("mr".into(), val.to_owned())],
        "margin-bottom" => vec![("mb".into(), val.to_owned())],
        "margin-left" => vec![("ml".into(), val.to_owned())],
        "margin-x" => vec![("mx".into(), val.to_owned())],
        "margin-y" => vec![("my".into(), val.to_owned())],

        "background-color" | "background" | "bg-color" => vec![("bg".into(), val.to_owned())],
        "color" | "text-color" => vec![("text_color".into(), val.to_owned())],
        "border-width" => vec![("border_width".into(), val.to_owned())],
        "border-color" => vec![("border_color".into(), val.to_owned())],
        "border" => parse_border_shorthand(val),
        "border-radius" | "rounded" => {
            let mapped = if val == "50%" || val == "9999px" {
                "full"
            } else {
                val
            };
            vec![("rounded".into(), mapped.to_owned())]
        }
        "box-shadow" | "shadow" => vec![("shadow".into(), val.to_owned())],
        "opacity" => vec![("opacity".into(), val.to_owned())],

        "font-size" | "text-size" => vec![("text_size".into(), val.to_owned())],
        "font-family" => vec![("font_family".into(), val.to_owned())],
        "font-weight" => {
            let mapped = match val.to_ascii_lowercase().as_str() {
                "thin" => "100",
                "extralight" | "extra-light" => "200",
                "light" => "300",
                "normal" | "regular" => "400",
                "medium" => "500",
                "semibold" | "semi-bold" => "600",
                "bold" => "700",
                "extrabold" | "extra-bold" => "800",
                "black" => "900",
                _ => val,
            };
            vec![("font_weight".into(), mapped.to_owned())]
        }
        "font-style" => vec![("font_style".into(), val.to_owned())],
        "line-height" => vec![("line_height".into(), val.to_owned())],
        "text-decoration" => vec![("text_decoration".into(), val.to_owned())],
        "text-align" => vec![("text_align".into(), val.to_owned())],
        "overflow" => vec![("overflow".into(), val.to_owned())],
        "display" => {
            if val.eq_ignore_ascii_case("none") {
                vec![("visible".into(), "false".into())]
            } else {
                vec![("display".into(), val.to_owned())]
            }
        }

        "gap" | "row-gap" | "column-gap" | "spacing" => vec![("gap".into(), val.to_owned())],
        "flex-direction" => vec![("flex_direction".into(), val.to_owned())],
        "justify-content" => vec![("justify".into(), val.to_owned())],
        "align-items" => vec![("items".into(), val.to_owned())],
        "flex-wrap" => {
            let b = match val.to_ascii_lowercase().as_str() {
                "wrap" | "true" => "true",
                "nowrap" | "false" => "false",
                _ => val,
            };
            vec![("flex_wrap".into(), b.to_owned())]
        }
        "flex-grow" => {
            let b = if val == "0" || val.eq_ignore_ascii_case("false") {
                "false"
            } else {
                "true"
            };
            vec![("flex_grow".into(), b.to_owned())]
        }
        "flex-shrink" => {
            let b = if val == "0" { "true" } else { "false" };
            vec![("flex_shrink_0".into(), b.to_owned())]
        }
        "flex" => match val.to_ascii_lowercase().as_str() {
            "1" | "1 1 0%" | "1 1 auto" => vec![("flex_1".into(), "true".into())],
            "none" | "0 0 auto" => vec![("flex_none".into(), "true".into())],
            _ => Vec::new(),
        },

        // Direct GXML properties (e.g. `variant: primary;`, `size: lg;`, `outline: true;`, `bg: $primary;`)
        other => {
            let normalized = other.trim_start_matches("-gxml-").trim_start_matches("-fx-").replace('-', "_");
            vec![(normalized, val.to_owned())]
        }
    }
}

fn strip_outer_quotes(s: &str) -> &str {
    if s.len() >= 2
        && ((s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')))
    {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

fn expand_box_shorthand(
    val: &str,
    all: &str,
    x: &str,
    y: &str,
    top: &str,
    right: &str,
    bottom: &str,
    left: &str,
) -> Vec<(String, String)> {
    let parts: Vec<&str> = val.split_whitespace().collect();
    match parts.as_slice() {
        [v] => vec![(all.into(), (*v).to_owned())],
        [vy, vx] => vec![
            (y.into(), (*vy).to_owned()),
            (x.into(), (*vx).to_owned()),
        ],
        [vt, vx, vb] => vec![
            (top.into(), (*vt).to_owned()),
            (x.into(), (*vx).to_owned()),
            (bottom.into(), (*vb).to_owned()),
        ],
        [vt, vr, vb, vl, ..] => vec![
            (top.into(), (*vt).to_owned()),
            (right.into(), (*vr).to_owned()),
            (bottom.into(), (*vb).to_owned()),
            (left.into(), (*vl).to_owned()),
        ],
        [] => Vec::new(),
    }
}

fn parse_border_shorthand(val: &str) -> Vec<(String, String)> {
    let trimmed = val.trim();
    if trimmed.eq_ignore_ascii_case("none") || trimmed == "0" {
        return vec![("border_width".into(), "0".into())];
    }
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    if parts.len() == 1 {
        return vec![("border_width".into(), parts[0].to_owned())];
    }
    let mut out = Vec::new();
    for part in parts {
        if part.eq_ignore_ascii_case("solid")
            || part.eq_ignore_ascii_case("dashed")
            || part.eq_ignore_ascii_case("dotted")
        {
            continue;
        }
        if part.ends_with("px") || part.chars().all(|c| c.is_ascii_digit() || c == '.') {
            out.push(("border_width".into(), part.to_owned()));
        } else {
            out.push(("border_color".into(), part.to_owned()));
        }
    }
    out
}

/// Parse a GXML `stylesheets` attribute value into individual stylesheet path specs.
/// Supports comma or semicolon separators and optional JavaFX-style `@` prefix.
pub fn parse_stylesheet_refs(raw: &str) -> Vec<String> {
    raw.split([',', ';'])
        .map(str::trim)
        .map(|s| s.strip_prefix('@').unwrap_or(s).trim())
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Resolve a stylesheet path spec against an optional document base directory.
pub fn resolve_stylesheet_path(spec: &str, base_dir: Option<&Path>) -> PathBuf {
    let path = Path::new(spec);
    if path.is_absolute() {
        path.to_path_buf()
    } else if let Some(dir) = base_dir {
        dir.join(path)
    } else {
        path.to_path_buf()
    }
}

#[derive(Clone, Debug)]
struct CachedFileStylesheet {
    source: String,
    sheet: Stylesheet,
    modified: Option<SystemTime>,
    exists: bool,
}

/// Manages external `.css` files and programmatic runtime stylesheets with hot-reload support.
#[derive(Clone, Debug, Default)]
pub struct StylesheetManager {
    files: HashMap<PathBuf, CachedFileStylesheet>,
    extra_files: Vec<String>,
    runtime_sheets: Vec<(String, Stylesheet)>,
    fallbacks: HashMap<String, Stylesheet>,
    last_errors: Vec<String>,
}

impl StylesheetManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn last_errors(&self) -> &[String] {
        &self.last_errors
    }

    pub fn has_file_stylesheets(&self) -> bool {
        !self.files.is_empty() || !self.extra_files.is_empty()
    }

    pub fn has_runtime_stylesheets(&self) -> bool {
        !self.runtime_sheets.is_empty()
    }

    /// Append an external `.css` file path to be loaded and cascaded after document stylesheets.
    pub fn add_stylesheet_file(&mut self, path: impl Into<String>) {
        let path = path.into();
        if !self.extra_files.iter().any(|p| p == &path) {
            self.extra_files.push(path);
        }
    }

    /// Remove a previously appended external `.css` file path.
    pub fn remove_stylesheet_file(&mut self, path: &str) -> bool {
        let len_before = self.extra_files.len();
        self.extra_files.retain(|p| p != path);
        self.extra_files.len() != len_before
    }

    /// Clear all runtime-appended external `.css` file paths.
    pub fn clear_stylesheet_files(&mut self) {
        self.extra_files.clear();
    }

    /// Add or replace a named programmatic CSS stylesheet at runtime.
    pub fn set_runtime_stylesheet(&mut self, name: impl Into<String>, css: &str) {
        let name = name.into();
        let sheet = Stylesheet::parse(css);
        if let Some(entry) = self.runtime_sheets.iter_mut().find(|(n, _)| n == &name) {
            entry.1 = sheet;
        } else {
            self.runtime_sheets.push((name, sheet));
        }
    }

    /// Remove a named programmatic CSS stylesheet at runtime.
    pub fn remove_runtime_stylesheet(&mut self, name: &str) -> bool {
        let len_before = self.runtime_sheets.len();
        self.runtime_sheets.retain(|(n, _)| n != name);
        self.runtime_sheets.len() != len_before
    }

    /// Remove all programmatic runtime stylesheets.
    pub fn clear_runtime_stylesheets(&mut self) {
        self.runtime_sheets.clear();
    }

    /// Register an embedded fallback stylesheet used when `spec` cannot be read from disk.
    pub fn set_fallback_stylesheet(&mut self, spec: impl Into<String>, css: &str) {
        self.fallbacks.insert(spec.into(), Stylesheet::parse(css));
    }

    /// Remove all registered fallback stylesheets.
    pub fn clear_fallback_stylesheets(&mut self) {
        self.fallbacks.clear();
    }

    /// Clear cached file stylesheets so they are re-read from disk on next render.
    pub fn invalidate_file_cache(&mut self) {
        self.files.clear();
    }

    /// Check all cached `.css` files on disk for modifications and reload any that changed.
    /// Returns `true` if at least one stylesheet changed.
    pub fn reload_changed(&mut self) -> bool {
        let mut changed = false;
        self.last_errors.clear();
        let paths: Vec<PathBuf> = self.files.keys().cloned().collect();
        for path in paths {
            let meta = std::fs::metadata(&path);
            let (exists, modified) = match meta {
                Ok(m) => (true, m.modified().ok()),
                Err(_) => (false, None),
            };
            let prev = self.files.get(&path).unwrap();
            if exists != prev.exists || modified != prev.modified {
                match std::fs::read_to_string(&path) {
                    Ok(content) => {
                        if content != prev.source || !prev.exists {
                            let sheet = Stylesheet::parse(&content);
                            self.files.insert(
                                path,
                                CachedFileStylesheet {
                                    source: content,
                                    sheet,
                                    modified,
                                    exists: true,
                                },
                            );
                            changed = true;
                        } else if let Some(entry) = self.files.get_mut(&path) {
                            entry.modified = modified;
                        }
                    }
                    Err(err) => {
                        self.last_errors
                            .push(format!("Failed to read CSS {}: {err}", path.display()));
                        if prev.exists {
                            self.files.insert(
                                path,
                                CachedFileStylesheet {
                                    source: String::new(),
                                    sheet: Stylesheet::default(),
                                    modified: None,
                                    exists: false,
                                },
                            );
                            changed = true;
                        }
                    }
                }
            }
        }
        changed
    }

    fn ensure_loaded(&mut self, path: &Path, record_error: bool) -> Option<Stylesheet> {
        if let Some(cached) = self.files.get(path) {
            return cached.exists.then(|| cached.sheet.clone());
        }
        let modified = std::fs::metadata(path).ok().and_then(|m| m.modified().ok());
        match std::fs::read_to_string(path) {
            Ok(content) => {
                let sheet = Stylesheet::parse(&content);
                self.files.insert(
                    path.to_path_buf(),
                    CachedFileStylesheet {
                        source: content,
                        sheet: sheet.clone(),
                        modified,
                        exists: true,
                    },
                );
                Some(sheet)
            }
            Err(err) => {
                if record_error {
                    self.last_errors
                        .push(format!("Failed to read CSS {}: {err}", path.display()));
                }
                self.files.insert(
                    path.to_path_buf(),
                    CachedFileStylesheet {
                        source: String::new(),
                        sheet: Stylesheet::default(),
                        modified: None,
                        exists: false,
                    },
                );
                None
            }
        }
    }

    fn load_spec(&mut self, spec: &str, base_dir: Option<&Path>) -> Option<Stylesheet> {
        let path = resolve_stylesheet_path(spec, base_dir);
        let fallback = self.fallbacks.get(spec).cloned();
        if let Some(sheet) = self.ensure_loaded(&path, fallback.is_none()) {
            return Some(sheet);
        }
        fallback
    }

    /// Resolve all active stylesheets against `doc` and return a styled root node if any
    /// stylesheets are active; returns `None` when no stylesheets apply (zero overhead).
    pub fn resolve_document(
        &mut self,
        doc: &GxmlDocument,
        base_dir: Option<&Path>,
    ) -> Option<GxmlNode> {
        let has_any = !doc.stylesheets.is_empty()
            || !self.extra_files.is_empty()
            || !self.runtime_sheets.is_empty()
            || node_tree_has_stylesheets(&doc.root);
        if !has_any {
            return None;
        }

        self.last_errors.clear();
        let mut doc_sheets = Vec::new();
        for spec in &doc.stylesheets {
            if let Some(sheet) = self.load_spec(spec, base_dir) {
                doc_sheets.push(sheet);
            }
        }
        let extra_specs = self.extra_files.clone();
        let mut extra_sheets = Vec::new();
        for spec in &extra_specs {
            if let Some(sheet) = self.load_spec(spec, base_dir) {
                extra_sheets.push(sheet);
            }
        }

        let mut ancestors: Vec<&GxmlNode> = Vec::new();
        Some(self.resolve_node(&doc.root, &mut ancestors, &doc_sheets, &extra_sheets, base_dir))
    }

    fn resolve_node<'a>(
        &mut self,
        node: &'a GxmlNode,
        ancestors: &mut Vec<&'a GxmlNode>,
        inherited_sheets: &[Stylesheet],
        extra_sheets: &[Stylesheet],
        base_dir: Option<&Path>,
    ) -> GxmlNode {
        let mut scoped_sheets: Option<Vec<Stylesheet>> = None;
        if let Some(raw_refs) = node.attr("stylesheets") {
            let refs = parse_stylesheet_refs(raw_refs);
            if !refs.is_empty() {
                let mut combined = inherited_sheets.to_vec();
                for spec in refs {
                    if let Some(sheet) = self.load_spec(&spec, base_dir) {
                        combined.push(sheet);
                    }
                }
                scoped_sheets = Some(combined);
            }
        }

        let active_sheets = scoped_sheets.as_deref().unwrap_or(inherited_sheets);
        let mut resolved = GxmlNode {
            uid: node.uid,
            tag: node.tag.clone(),
            attrs: merge_node_attrs(
                node,
                ancestors,
                active_sheets,
                extra_sheets,
                &self.runtime_sheets,
            ),
            text: node.text.clone(),
            children: Vec::with_capacity(node.children.len()),
            span: node.span,
        };

        ancestors.push(node);
        for child in &node.children {
            resolved.children.push(self.resolve_node(
                child,
                ancestors,
                active_sheets,
                extra_sheets,
                base_dir,
            ));
        }
        ancestors.pop();

        resolved
    }
}

fn node_tree_has_stylesheets(node: &GxmlNode) -> bool {
    if node.attr("stylesheets").is_some_and(|s| !s.trim().is_empty()) {
        return true;
    }
    node.children.iter().any(node_tree_has_stylesheets)
}

fn merge_node_attrs(
    node: &GxmlNode,
    ancestors: &[&GxmlNode],
    scoped_sheets: &[Stylesheet],
    extra_sheets: &[Stylesheet],
    runtime_sheets: &[(String, Stylesheet)],
) -> Vec<crate::ast::GxmlAttr> {
    // Collect matching declarations with priority key:
    // (important, spec.0, spec.1, spec.2, sheet_idx, rule_idx, decl_idx)
    struct MatchedDecl {
        important: bool,
        specificity: (u32, u32, u32),
        sheet_idx: usize,
        rule_idx: usize,
        decl_idx: usize,
        key: String,
        value: String,
    }

    let mut matched: Vec<MatchedDecl> = Vec::new();
    let all_sheets = scoped_sheets
        .iter()
        .chain(extra_sheets.iter())
        .chain(runtime_sheets.iter().map(|(_, s)| s));

    for (sheet_idx, sheet) in all_sheets.enumerate() {
        for (rule_idx, rule) in sheet.rules.iter().enumerate() {
            let best_spec = rule
                .selectors
                .iter()
                .filter(|sel| sel.matches(node, ancestors))
                .map(|sel| sel.specificity)
                .max();
            let Some(specificity) = best_spec else {
                continue;
            };
            for (decl_idx, decl) in rule.declarations.iter().enumerate() {
                for (key, value) in map_declaration_to_gxml_attrs(decl) {
                    matched.push(MatchedDecl {
                        important: decl.important,
                        specificity,
                        sheet_idx,
                        rule_idx,
                        decl_idx,
                        key,
                        value,
                    });
                }
            }
        }
    }

    if matched.is_empty() {
        return node.attrs.clone();
    }

    matched.sort_by_key(|m| {
        (
            m.important,
            m.specificity.0,
            m.specificity.1,
            m.specificity.2,
            m.sheet_idx,
            m.rule_idx,
            m.decl_idx,
        )
    });

    // Apply normal CSS -> inline node attrs -> !important CSS
    let mut result = GxmlNode::new(&node.tag);
    for m in matched.iter().filter(|m| !m.important) {
        result.set_attr(m.key.clone(), m.value.clone());
    }
    for attr in &node.attrs {
        result.set_attr(attr.key.clone(), attr.value.clone());
    }
    for m in matched.iter().filter(|m| m.important) {
        result.set_attr(m.key.clone(), m.value.clone());
    }
    result.attrs
}
