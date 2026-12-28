use crate::ast::GxmlNode;
use crate::state::StateStore;
use gpui_kit::{AnyElement, App, Image, Window};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// Event payload emitted by rendered GXML widgets to an application controller.
#[derive(Clone, Debug, PartialEq)]
pub enum GxmlEventPayload {
    Click,
    Bool(bool),
    Text(String),
    Index(usize),
    Slider(f32),
    Select(Option<String>),
    Reorder { from: usize, to: usize },
}

/// Context passed into controller callbacks and registered action handlers.
pub struct GxmlEventContext<'a> {
    pub node_id: String,
    pub event_name: String,
    pub payload: GxmlEventPayload,
    pub root: &'a mut GxmlNode,
    pub states: &'a mut StateStore,
}

impl<'a> GxmlEventContext<'a> {
    /// Update an attribute on any node by explicit `id="..."`.
    pub fn set_attr(&mut self, id: &str, key: &str, value: impl Into<String>) -> bool {
        if let Some(node) = self.root.find_by_id_mut(id) {
            node.set_attr(key, value);
            true
        } else {
            false
        }
    }

    /// Read an attribute on any node by explicit `id="..."`.
    pub fn attr(&self, id: &str, key: &str) -> Option<&str> {
        self.root.find_by_id(id).and_then(|node| node.attr(key))
    }
}

/// Trait for FXML-style controllers bound to a `GxmlView` / `GxmlRuntime`.
pub trait GxmlController: 'static {
    fn on_event(&mut self, event: &mut GxmlEventContext<'_>, window: &mut Window, cx: &mut App);
}

pub type ActionCallback = Rc<dyn Fn(&mut GxmlEventContext<'_>, &mut Window, &mut App)>;
pub type CustomWidgetFn = Rc<dyn Fn(&GxmlNode, Vec<AnyElement>, &mut Window, &mut App) -> AnyElement>;

/// Event & custom-widget bindings registered by the host application.
#[derive(Default)]
pub struct GxmlBindings {
    pub controller: Option<Box<dyn GxmlController>>,
    pub actions: HashMap<String, ActionCallback>,
    pub custom_widgets: HashMap<String, CustomWidgetFn>,
    pub images: HashMap<String, Arc<Image>>,
}

impl GxmlBindings {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_image(&mut self, key: impl Into<String>, image: Arc<Image>) {
        self.images.insert(key.into(), image);
    }

    pub fn set_controller(&mut self, controller: impl GxmlController) {
        self.controller = Some(Box::new(controller));
    }

    pub fn on_action(
        &mut self,
        name: impl Into<String>,
        handler: impl Fn(&mut GxmlEventContext<'_>, &mut Window, &mut App) + 'static,
    ) {
        self.actions.insert(name.into(), Rc::new(handler));
    }

    pub fn register_widget(
        &mut self,
        tag: impl Into<String>,
        renderer: impl Fn(&GxmlNode, Vec<AnyElement>, &mut Window, &mut App) -> AnyElement + 'static,
    ) {
        self.custom_widgets
            .insert(tag.into(), Rc::new(renderer));
    }

    pub fn dispatch(
        &mut self,
        node_id: &str,
        handler_name: &str,
        payload: GxmlEventPayload,
        root: &mut GxmlNode,
        states: &mut StateStore,
        window: &mut Window,
        cx: &mut App,
    ) {
        let mut ctx = GxmlEventContext {
            node_id: node_id.to_owned(),
            event_name: handler_name.to_owned(),
            payload,
            root,
            states,
        };
        if let Some(cb) = self.actions.get(handler_name).cloned() {
            cb(&mut ctx, window, cx);
        }
        if let Some(controller) = self.controller.as_mut() {
            controller.on_event(&mut ctx, window, cx);
        }
    }
}
