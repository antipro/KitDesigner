use crate::ast::{GxmlAttr, GxmlNode};
use std::borrow::Cow;
use std::collections::HashMap;
use std::rc::Rc;

pub type BindingResolver = Rc<dyn Fn(&str) -> Option<String>>;

/// Declarative data & resolver store for `{var}` and `{prefix:key}` template bindings.
#[derive(Default)]
pub struct BindingStore {
    vars: HashMap<String, String>,
    resolvers: HashMap<String, BindingResolver>,
}

impl BindingStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_active(&self) -> bool {
        !self.vars.is_empty() || !self.resolvers.is_empty()
    }

    pub fn set_var(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.vars.insert(key.into(), value.into());
    }

    pub fn set_bool(&mut self, key: impl Into<String>, value: bool) {
        self.vars
            .insert(key.into(), if value { "true" } else { "false" }.to_owned());
    }

    pub fn remove_var(&mut self, key: &str) -> Option<String> {
        self.vars.remove(key)
    }

    pub fn var(&self, key: &str) -> Option<&str> {
        self.vars.get(key).map(String::as_str)
    }

    pub fn register_resolver(
        &mut self,
        prefix: impl Into<String>,
        resolver: impl Fn(&str) -> Option<String> + 'static,
    ) {
        self.resolvers.insert(prefix.into(), Rc::new(resolver));
    }

    pub fn resolve_expr(&self, expr: &str) -> Option<String> {
        let trimmed = expr.trim();
        if trimmed.is_empty() {
            return None;
        }
        if let Some((prefix, arg)) = trimmed.split_once(':')
            && let Some(resolver) = self.resolvers.get(prefix.trim())
        {
            return resolver(arg.trim());
        }
        self.vars.get(trimmed).cloned()
    }

    pub fn interpolate<'a>(&self, template: &'a str) -> Cow<'a, str> {
        if !self.is_active() || !template.contains('{') {
            return Cow::Borrowed(template);
        }
        let mut out = String::with_capacity(template.len());
        let mut rest = template;
        let mut changed = false;

        while let Some(open_idx) = rest.find('{') {
            out.push_str(&rest[..open_idx]);
            let after_open = &rest[open_idx + 1..];
            if let Some(close_idx) = after_open.find('}') {
                let expr = &after_open[..close_idx];
                if !expr.is_empty() && !expr.contains('{') {
                    if let Some(val) = self.resolve_expr(expr) {
                        out.push_str(&val);
                        changed = true;
                        rest = &after_open[close_idx + 1..];
                        continue;
                    }
                }
            }
            out.push('{');
            rest = after_open;
        }
        out.push_str(rest);
        if changed {
            Cow::Owned(out)
        } else {
            Cow::Borrowed(template)
        }
    }

    pub fn resolve_node<'a>(&self, node: &'a GxmlNode) -> Cow<'a, GxmlNode> {
        if !self.is_active() {
            return Cow::Borrowed(node);
        }
        Cow::Owned(self.resolve_node_owned(node))
    }

    fn resolve_node_owned(&self, node: &GxmlNode) -> GxmlNode {
        let mut out = node.clone();
        out.attrs = node
            .attrs
            .iter()
            .map(|attr| GxmlAttr {
                key: attr.key.clone(),
                value: self.interpolate(&attr.value).into_owned(),
            })
            .collect();
        out.text = node
            .text
            .as_deref()
            .map(|t| self.interpolate(t).into_owned());
        out.children = node
            .children
            .iter()
            .map(|c| self.resolve_node_owned(c))
            .collect();
        out
    }
}
