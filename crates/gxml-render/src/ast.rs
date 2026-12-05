use crate::error::{GxmlError, SourceSpan};
use crate::{parser, serializer};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_UID: AtomicU64 = AtomicU64::new(1);

/// Allocate a process-unique node runtime ID for AST nodes.
pub fn next_node_uid() -> u64 {
    NEXT_UID.fetch_add(1, Ordering::Relaxed)
}

/// An ordered key/value attribute on a GXML XML element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GxmlAttr {
    pub key: String,
    pub value: String,
}

impl GxmlAttr {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}

/// A parsed GXML document containing a root UI node and optional envelope metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GxmlDocument {
    pub version: String,
    pub controller: Option<String>,
    pub stylesheets: Vec<String>,
    pub has_wrapper: bool,
    pub root: GxmlNode,
}

impl Default for GxmlDocument {
    fn default() -> Self {
        let mut root = GxmlNode::new("VStack");
        root.set_attr("id", "root");
        root.set_attr("w", "full");
        root.set_attr("h", "full");
        root.set_attr("p", "24");
        root.set_attr("gap", "16");
        Self {
            version: "1".to_owned(),
            controller: None,
            stylesheets: Vec::new(),
            has_wrapper: true,
            root,
        }
    }
}

impl GxmlDocument {
    /// Wrap a root node in a v1 GXML document envelope.
    pub fn new(root: GxmlNode) -> Self {
        Self {
            version: "1".to_owned(),
            controller: None,
            stylesheets: Vec::new(),
            has_wrapper: true,
            root,
        }
    }

    /// Parse a GXML XML string into a [`GxmlDocument`].
    pub fn from_str(xml: &str) -> Result<Self, GxmlError> {
        parser::parse_gxml(xml)
    }

    /// Read and parse a `.gxml` file from disk.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, GxmlError> {
        let path = path.as_ref();
        let content = std::fs::read_to_string(path).map_err(|source| GxmlError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_str(&content)
    }

    /// Serialize this document back into formatted GXML XML.
    pub fn to_xml_string(&self) -> String {
        serializer::serialize_gxml(self)
    }

    /// Find the first node matching an explicit `id="..."` attribute.
    pub fn find_by_id(&self, id: &str) -> Option<&GxmlNode> {
        self.root.find_by_id(id)
    }

    /// Mutably find the first node matching an explicit `id="..."` attribute.
    pub fn find_by_id_mut(&mut self, id: &str) -> Option<&mut GxmlNode> {
        self.root.find_by_id_mut(id)
    }

    /// Find a node by its internal runtime `uid`.
    pub fn find_by_uid(&self, uid: u64) -> Option<&GxmlNode> {
        self.root.find_by_uid(uid)
    }

    /// Mutably find a node by its internal runtime `uid`.
    pub fn find_by_uid_mut(&mut self, uid: u64) -> Option<&mut GxmlNode> {
        self.root.find_by_uid_mut(uid)
    }
}

/// A single XML element in a GXML tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GxmlNode {
    /// Stable runtime identifier assigned in memory (not serialized as XML `id`).
    pub uid: u64,
    pub tag: String,
    pub attrs: Vec<GxmlAttr>,
    pub text: Option<String>,
    pub children: Vec<GxmlNode>,
    pub span: Option<SourceSpan>,
}

impl GxmlNode {
    pub fn new(tag: impl Into<String>) -> Self {
        Self {
            uid: next_node_uid(),
            tag: tag.into(),
            attrs: Vec::new(),
            text: None,
            children: Vec::new(),
            span: None,
        }
    }

    pub fn with_attr(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.set_attr(key, value);
        self
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn with_child(mut self, child: GxmlNode) -> Self {
        self.children.push(child);
        self
    }

    /// Assign fresh runtime UIDs across the entire subtree (e.g. when duplicating).
    pub fn reassign_uids(&mut self) {
        self.uid = next_node_uid();
        for child in &mut self.children {
            child.reassign_uids();
        }
    }

    /// Explicit GXML `id="..."` attribute if authored.
    pub fn id(&self) -> Option<&str> {
        self.attr("id")
    }

    /// Space-separated CSS classes from `class` (or `style_class` / `styleClass`).
    pub fn classes(&self) -> impl Iterator<Item = &str> {
        self.attr_any(&["class", "style_class", "styleClass"])
            .into_iter()
            .flat_map(|s| s.split_whitespace())
    }

    /// Returns whether this node has the given CSS class name.
    pub fn has_class(&self, cls: &str) -> bool {
        self.classes().any(|c| c == cls)
    }

    /// Add a CSS class to this node's `class` attribute if not already present.
    pub fn add_class(&mut self, cls: &str) {
        let cls = cls.trim();
        if cls.is_empty() || self.has_class(cls) {
            return;
        }
        let next = match self.attr("class").map(str::trim).filter(|s| !s.is_empty()) {
            Some(existing) => format!("{existing} {cls}"),
            None => cls.to_owned(),
        };
        self.set_attr("class", next);
    }

    /// Remove a CSS class from this node's `class` attribute.
    pub fn remove_class(&mut self, cls: &str) -> bool {
        let Some(existing) = self.attr("class") else {
            return false;
        };
        let mut kept: Vec<&str> = existing.split_whitespace().filter(|&c| c != cls).collect();
        if kept.len() == existing.split_whitespace().count() {
            return false;
        }
        if kept.is_empty() {
            self.remove_attr("class");
        } else {
            let joined = kept.drain(..).collect::<Vec<_>>().join(" ");
            self.set_attr("class", joined);
        }
        true
    }

    /// Stable state key used by the runtime `StateStore`.
    /// Prefers explicit `id`, falling back to structural path so re-parsed XML retains state.
    pub fn state_key(&self, path: &str) -> String {
        if let Some(id) = self.id().filter(|id| !id.is_empty()) {
            format!("id:{id}")
        } else {
            format!("path:{path}:{}", self.canonical_tag())
        }
    }

    /// Canonical `gpui-kit` component tag name for dispatch.
    pub fn canonical_tag(&self) -> &str {
        canonical_tag_name(&self.tag)
    }

    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|attr| attr.key == key)
            .map(|attr| attr.value.as_str())
    }

    /// Look up the first matching attribute among canonical/alias keys.
    pub fn attr_any(&self, keys: &[&str]) -> Option<&str> {
        for key in keys {
            if let Some(value) = self.attr(key) {
                return Some(value);
            }
        }
        None
    }

    pub fn attr_bool(&self, keys: &[&str]) -> Option<bool> {
        self.attr_any(keys).and_then(|raw| match raw.trim() {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" => Some(false),
            _ => None,
        })
    }

    /// Returns whether this node should be rendered (`visible` != false, `hidden` != true, `display` != none).
    pub fn is_visible(&self) -> bool {
        if self.attr_bool(&["visible"]) == Some(false) {
            return false;
        }
        if self.attr_bool(&["hidden"]) == Some(true) {
            return false;
        }
        if self
            .attr("display")
            .is_some_and(|d| d.trim().eq_ignore_ascii_case("none"))
        {
            return false;
        }
        true
    }

    pub fn attr_f32(&self, keys: &[&str]) -> Option<f32> {
        self.attr_any(keys).and_then(|raw| {
            let trimmed = raw.trim();
            let numeric = trimmed.strip_suffix("px").unwrap_or(trimmed);
            numeric.parse::<f32>().ok()
        })
    }

    pub fn attr_usize(&self, keys: &[&str]) -> Option<usize> {
        self.attr_any(keys)
            .and_then(|raw| raw.trim().parse::<usize>().ok())
    }

    pub fn attr_i64(&self, keys: &[&str]) -> Option<i64> {
        self.attr_any(keys)
            .and_then(|raw| raw.trim().parse::<i64>().ok())
    }

    pub fn set_attr(&mut self, key: impl Into<String>, value: impl Into<String>) {
        let key = key.into();
        let value = value.into();
        if let Some(existing) = self.attrs.iter_mut().find(|attr| attr.key == key) {
            existing.value = value;
        } else {
            self.attrs.push(GxmlAttr::new(key, value));
        }
    }

    pub fn remove_attr(&mut self, key: &str) -> bool {
        let len_before = self.attrs.len();
        self.attrs.retain(|attr| attr.key != key);
        self.attrs.len() != len_before
    }

    pub fn find_by_id(&self, id: &str) -> Option<&GxmlNode> {
        if self.id() == Some(id) {
            return Some(self);
        }
        self.children.iter().find_map(|child| child.find_by_id(id))
    }

    pub fn find_by_id_mut(&mut self, id: &str) -> Option<&mut GxmlNode> {
        if self.id() == Some(id) {
            return Some(self);
        }
        self.children
            .iter_mut()
            .find_map(|child| child.find_by_id_mut(id))
    }

    pub fn find_by_uid(&self, uid: u64) -> Option<&GxmlNode> {
        if self.uid == uid {
            return Some(self);
        }
        self.children
            .iter()
            .find_map(|child| child.find_by_uid(uid))
    }

    pub fn find_by_uid_mut(&mut self, uid: u64) -> Option<&mut GxmlNode> {
        if self.uid == uid {
            return Some(self);
        }
        self.children
            .iter_mut()
            .find_map(|child| child.find_by_uid_mut(uid))
    }

    pub fn children_with_tag(&self, tag: &str) -> impl Iterator<Item = &GxmlNode> {
        self.children
            .iter()
            .filter(move |child| child.tag.eq_ignore_ascii_case(tag))
    }

    /// Display summary for hierarchy trees and breadcrumbs.
    pub fn display_title(&self) -> String {
        if let Some(id) = self.id() {
            format!("{} #{id}", self.tag)
        } else if let Some(label) = self
            .attr_any(&["label", "title", "placeholder", "text", "name"])
            .filter(|v| !v.is_empty())
        {
            let short = if label.chars().count() > 24 {
                let prefix: String = label.chars().take(24).collect();
                format!("{prefix}…")
            } else {
                label.to_owned()
            };
            format!("{} \"{short}\"", self.tag)
        } else {
            self.tag.clone()
        }
    }
}

/// Normalize tag aliases into canonical component names.
pub fn canonical_tag_name(tag: &str) -> &str {
    match tag {
        "div" => "Div",
        "vstack" | "v_flex" | "VFlex" => "VStack",
        "hstack" | "h_flex" | "HFlex" => "HStack",
        "text" => "Text",
        "img" | "Img" => "Image",
        "Tabs" => "TabBar",
        "TextArea" => "Textarea",
        "Plot" => "Chart",
        "TableView" => "DataTable",
        "InputField" => "Input",
        "ButtonGroup" => "ButtonGroup",
        other => other,
    }
}
