use crate::ast::{GxmlDocument, GxmlNode};
use crate::components::{self, RenderCtx};
use crate::controller::{GxmlBindings, GxmlController, GxmlEventContext, GxmlEventPayload};
use crate::error::GxmlError;
use crate::state::StateStore;
use gpui_kit::{
    AnyElement, App, Context, IntoElement, Render, Window,
};
use std::path::Path;

/// Metadata about a node passed to a [`NodeDecorator`].
pub struct DecorateInfo<'a> {
    pub node: &'a GxmlNode,
    pub path: &'a str,
    pub is_root: bool,
    pub accepts_children: bool,
    pub has_decorated_children: bool,
}

/// Optional decorator hook invoked around every rendered GXML node.
///
/// Production apps use [`NoopDecorator`] (zero overhead). Visual tools like
/// `kit-designer` supply their own decorator for selection frames, drag/drop
/// indicators, and resize handles without polluting the render engine.
pub trait NodeDecorator {
    fn decorate(
        &self,
        element: AnyElement,
        info: DecorateInfo<'_>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement;
}

/// Default zero-overhead decorator that renders elements untouched.
#[derive(Clone, Copy, Default)]
pub struct NoopDecorator;

impl NodeDecorator for NoopDecorator {
    fn decorate(
        &self,
        element: AnyElement,
        _info: DecorateInfo<'_>,
        _window: &mut Window,
        _cx: &mut App,
    ) -> AnyElement {
        element
    }
}

/// Stateful GXML runtime engine combining document AST, retained GPUI widget states,
/// and controller/event bindings. Can be embedded in any custom GPUI view or driven via [`GxmlView`].
pub struct GxmlRuntime {
    pub document: GxmlDocument,
    pub states: StateStore,
    pub bindings: GxmlBindings,
    embedded: bool,
}

impl GxmlRuntime {
    pub fn new(document: GxmlDocument) -> Self {
        Self {
            document,
            states: StateStore::new(),
            bindings: GxmlBindings::new(),
            embedded: false,
        }
    }

    /// Marks this runtime as embedded inside a host canvas (e.g. a designer
    /// drawing pane), disabling OS window-control actions on `<TitleBar>`.
    pub fn set_embedded(&mut self, embedded: bool) {
        self.embedded = embedded;
    }

    pub fn from_str(xml: &str) -> Result<Self, GxmlError> {
        Ok(Self::new(GxmlDocument::from_str(xml)?))
    }

    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, GxmlError> {
        Ok(Self::new(GxmlDocument::from_file(path)?))
    }

    pub fn set_document(&mut self, document: GxmlDocument) {
        self.document = document;
    }

    pub fn set_controller(&mut self, controller: impl GxmlController) {
        self.bindings.set_controller(controller);
    }

    pub fn on_action(
        &mut self,
        name: impl Into<String>,
        handler: impl Fn(&mut GxmlEventContext<'_>, &mut Window, &mut App) + 'static,
    ) {
        self.bindings.on_action(name, handler);
    }

    pub fn register_widget(
        &mut self,
        tag: impl Into<String>,
        renderer: impl Fn(&GxmlNode, Vec<AnyElement>, &mut Window, &mut App) -> AnyElement + 'static,
    ) {
        self.bindings.register_widget(tag, renderer);
    }

    /// Synchronize retained states and drain queued widget events into registered handlers.
    pub fn prepare(&mut self, window: &mut Window, cx: &mut App) {
        self.states.sync(&self.document.root, window, cx);
        let pending = self.states.events.drain();
        for ev in pending {
            match (ev.handler.as_str(), &ev.payload) {
                ("__internal_bool", GxmlEventPayload::Bool(val)) => {
                    self.states.bool_states.insert(ev.node_id, *val);
                }
                ("__internal_index", GxmlEventPayload::Index(ix)) => {
                    self.states.index_states.insert(ev.node_id, *ix);
                }
                _ => {
                    self.bindings.dispatch(
                        &ev.node_id,
                        &ev.handler,
                        ev.payload,
                        &mut self.document.root,
                        &mut self.states,
                        window,
                        cx,
                    );
                }
            }
        }
    }

    /// Render the entire GXML document into a GPUI [`AnyElement`].
    pub fn render_with(
        &mut self,
        interactive: bool,
        include_margin: bool,
        decorator: &dyn NodeDecorator,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        self.prepare(window, cx);
        self.states.unknown_tags.borrow_mut().clear();
        let ctx = RenderCtx {
            states: &self.states,
            events: &self.states.events,
            bindings: &self.bindings,
            interactive,
            include_margin,
            embedded: self.embedded,
        };
        render_subtree(&self.document.root, "0", true, &ctx, decorator, window, cx)
    }

    /// Return any unknown GXML tags encountered during the most recent render pass.
    pub fn last_unknown_tags(&self) -> Vec<String> {
        self.states.unknown_tags.borrow().clone()
    }

    /// Render the GXML document in standard interactive production mode.
    pub fn render(&mut self, window: &mut Window, cx: &mut App) -> AnyElement {
        self.render_with(true, true, &NoopDecorator, window, cx)
    }
}

fn render_subtree(
    node: &GxmlNode,
    path: &str,
    is_root: bool,
    ctx: &RenderCtx<'_>,
    decorator: &dyn NodeDecorator,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let child_rendered = std::cell::Cell::new(false);
    let child_fn = |child: &GxmlNode, child_path: &str, w: &mut Window, c: &mut App| {
        child_rendered.set(true);
        render_subtree(child, child_path, false, ctx, decorator, w, c)
    };
    let rendered = components::dispatch_component(node, path, ctx, &child_fn, window, cx);
    decorator.decorate(
        rendered,
        DecorateInfo {
            node,
            path,
            is_root,
            accepts_children: components::accepts_children(&node.tag),
            has_decorated_children: child_rendered.get(),
        },
        window,
        cx,
    )
}

/// Ready-to-mount GPUI `Render` view for any [`GxmlDocument`].
///
/// External projects can pass a `GxmlView` directly to `gpui_kit::open_window` or
/// mount it inside another GPUI container.
pub struct GxmlView {
    pub runtime: GxmlRuntime,
}

impl GxmlView {
    pub fn new(document: GxmlDocument) -> Self {
        Self {
            runtime: GxmlRuntime::new(document),
        }
    }

    pub fn from_str(xml: &str) -> Result<Self, GxmlError> {
        Ok(Self::new(GxmlDocument::from_str(xml)?))
    }

    pub fn with_controller(mut self, controller: impl GxmlController) -> Self {
        self.runtime.set_controller(controller);
        self
    }

    pub fn on_action(
        mut self,
        name: impl Into<String>,
        handler: impl Fn(&mut GxmlEventContext<'_>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.runtime.on_action(name, handler);
        self
    }

    pub fn set_document(&mut self, document: GxmlDocument, cx: &mut Context<Self>) {
        self.runtime.set_document(document);
        cx.notify();
    }
}

impl Render for GxmlView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.runtime.render(window, cx)
    }
}
