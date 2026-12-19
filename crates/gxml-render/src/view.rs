use crate::ast::{GxmlDocument, GxmlNode};
use crate::binding::BindingStore;
use crate::components::{self, RenderCtx};
use crate::controller::{GxmlBindings, GxmlController, GxmlEventContext, GxmlEventPayload};
use crate::css::StylesheetManager;
use crate::error::GxmlError;
use crate::state::{QueuedGxmlEvent, StateStore};
use gpui_kit::{
    AnyElement, App, Context, IntoElement, Render, Window,
};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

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
    pub data_bindings: BindingStore,
    pub base_dir: Option<PathBuf>,
    pub stylesheets: StylesheetManager,
    last_css_poll: Option<Instant>,
    embedded: bool,
}

impl GxmlRuntime {
    pub fn new(document: GxmlDocument) -> Self {
        Self {
            document,
            states: StateStore::new(),
            bindings: GxmlBindings::new(),
            data_bindings: BindingStore::new(),
            base_dir: None,
            stylesheets: StylesheetManager::new(),
            last_css_poll: None,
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
        let path = path.as_ref();
        let mut runtime = Self::new(GxmlDocument::from_file(path)?);
        runtime.base_dir = path.parent().map(Path::to_path_buf);
        Ok(runtime)
    }

    /// Set the base directory used to resolve relative `stylesheets` paths.
    pub fn set_base_dir(&mut self, dir: Option<PathBuf>) {
        if self.base_dir != dir {
            self.base_dir = dir;
            self.stylesheets.invalidate_file_cache();
        }
    }

    /// Apply or replace the default runtime CSS stylesheet string (takes effect on next render).
    pub fn apply_css(&mut self, css: &str) {
        self.stylesheets.set_runtime_stylesheet("runtime", css);
    }

    /// Append a CSS string as an additional runtime stylesheet without replacing existing ones.
    pub fn append_css(&mut self, css: &str) {
        let name = format!("runtime-{}", crate::ast::next_node_uid());
        self.stylesheets.set_runtime_stylesheet(name, css);
    }

    /// Add or replace a named runtime CSS stylesheet string.
    pub fn set_stylesheet(&mut self, name: impl Into<String>, css: &str) {
        self.stylesheets.set_runtime_stylesheet(name, css);
    }

    /// Append an external `.css` file path at runtime (cascades after document stylesheets).
    pub fn add_stylesheet_file(&mut self, path: impl AsRef<Path>) {
        self.stylesheets
            .add_stylesheet_file(path.as_ref().to_string_lossy().into_owned());
    }

    /// Remove a previously appended external `.css` file path.
    pub fn remove_stylesheet_file(&mut self, path: impl AsRef<Path>) -> bool {
        self.stylesheets
            .remove_stylesheet_file(&path.as_ref().to_string_lossy())
    }

    /// Clear all runtime-appended external `.css` file paths.
    pub fn clear_stylesheet_files(&mut self) {
        self.stylesheets.clear_stylesheet_files();
    }

    /// Remove a named runtime CSS stylesheet.
    pub fn remove_stylesheet(&mut self, name: &str) -> bool {
        self.stylesheets.remove_runtime_stylesheet(name)
    }

    /// Remove all programmatic runtime CSS stylesheets.
    pub fn clear_runtime_stylesheets(&mut self) {
        self.stylesheets.clear_runtime_stylesheets();
    }

    /// Register an embedded fallback stylesheet used when `spec` cannot be read from disk.
    pub fn set_fallback_stylesheet(&mut self, spec: impl Into<String>, css: &str) {
        self.stylesheets.set_fallback_stylesheet(spec, css);
    }

    /// Remove all registered fallback stylesheets.
    pub fn clear_fallback_stylesheets(&mut self) {
        self.stylesheets.clear_fallback_stylesheets();
    }

    /// Force-reload all external `.css` files referenced by `stylesheets` attributes.
    pub fn reload_stylesheets(&mut self) {
        self.stylesheets.invalidate_file_cache();
    }

    /// Check external `.css` files for changes on disk and reload any modified files.
    /// Returns `true` if any stylesheet content changed.
    pub fn reload_changed_stylesheets(&mut self) -> bool {
        self.stylesheets.reload_changed()
    }

    pub fn has_file_stylesheets(&self) -> bool {
        self.stylesheets.has_file_stylesheets()
    }

    pub fn last_css_errors(&self) -> &[String] {
        self.stylesheets.last_errors()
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

    /// Register an in-memory image asset addressable via `<Image src="mem://<key>" />` or `src="<key>"`.
    pub fn register_image(&mut self, key: impl Into<String>, image: std::sync::Arc<gpui_kit::Image>) {
        self.bindings.register_image(key, image);
    }

    /// Set a declarative binding variable (`{key}`) for template interpolation.
    pub fn set_var(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.data_bindings.set_var(key, value);
    }

    /// Set a boolean declarative binding variable (`"true"` / `"false"`).
    pub fn set_bool(&mut self, key: impl Into<String>, value: bool) {
        self.data_bindings.set_bool(key, value);
    }

    /// Remove a declarative binding variable.
    pub fn remove_var(&mut self, key: &str) -> Option<String> {
        self.data_bindings.remove_var(key)
    }

    /// Read a declarative binding variable.
    pub fn var(&self, key: &str) -> Option<&str> {
        self.data_bindings.var(key)
    }

    /// Register a prefixed declarative resolver (`{prefix:arg}`), such as `i18n`.
    pub fn register_resolver(
        &mut self,
        prefix: impl Into<String>,
        resolver: impl Fn(&str) -> Option<String> + 'static,
    ) {
        self.data_bindings.register_resolver(prefix, resolver);
    }

    /// Update an attribute on the first node matching `id="..."`.
    pub fn set_attr(&mut self, id: &str, key: &str, value: impl Into<String>) -> bool {
        if let Some(node) = self.document.find_by_id_mut(id) {
            node.set_attr(key, value);
            true
        } else {
            false
        }
    }

    /// Update the inline text content of the first node matching `id="..."`.
    pub fn set_text(&mut self, id: &str, text: impl Into<String>) -> bool {
        if let Some(node) = self.document.find_by_id_mut(id) {
            node.text = Some(text.into());
            true
        } else {
            false
        }
    }

    /// Show or hide the first node matching `id="..."` via its `visible` attribute.
    pub fn set_visible(&mut self, id: &str, visible: bool) -> bool {
        self.set_attr(id, "visible", if visible { "true" } else { "false" })
    }

    /// Bind a host GPUI `Entity` so widget events automatically call `cx.notify()` on it.
    pub fn bind_host<V: 'static>(&mut self, cx: &Context<V>) {
        let weak = cx.weak_entity();
        self.states.events.set_notifier(move |cx| {
            let _ = weak.update(cx, |_, cx| cx.notify());
        });
    }

    /// Synchronize retained states, dispatch internal/registered handlers, and return
    /// non-internal events so an embedding host view can handle them directly on `&mut self`.
    pub fn drain_events(&mut self, window: &mut Window, cx: &mut App) -> Vec<QueuedGxmlEvent> {
        let resolved_root = self.data_bindings.resolve_node(&self.document.root);
        self.states.sync(resolved_root.as_ref(), window, cx);
        let pending = self.states.events.drain();
        let mut host_events = Vec::new();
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
                        ev.payload.clone(),
                        &mut self.document.root,
                        &mut self.states,
                        window,
                        cx,
                    );
                    host_events.push(ev);
                }
            }
        }
        host_events
    }

    /// Synchronize retained states and drain queued widget events into registered handlers.
    pub fn prepare(&mut self, window: &mut Window, cx: &mut App) {
        let _ = self.drain_events(window, cx);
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
        if self.stylesheets.has_file_stylesheets() {
            let now = Instant::now();
            let should_poll = self
                .last_css_poll
                .is_none_or(|prev| now.duration_since(prev) >= Duration::from_millis(250));
            if should_poll {
                self.last_css_poll = Some(now);
                self.stylesheets.reload_changed();
            }
        }
        self.states.unknown_tags.borrow_mut().clear();
        let ctx = RenderCtx {
            states: &self.states,
            events: &self.states.events,
            bindings: &self.bindings,
            interactive,
            include_margin,
            embedded: self.embedded,
        };
        let styled_root = self
            .stylesheets
            .resolve_document(&self.document, self.base_dir.as_deref());
        let base_root = styled_root.as_ref().unwrap_or(&self.document.root);
        let bound_root = self.data_bindings.resolve_node(base_root);
        render_subtree(bound_root.as_ref(), "0", true, &ctx, decorator, window, cx)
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
    if !node.is_visible() {
        return gpui_kit::div().into_any_element();
    }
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
    watching_stylesheets: bool,
}

impl GxmlView {
    pub fn new(document: GxmlDocument) -> Self {
        Self {
            runtime: GxmlRuntime::new(document),
            watching_stylesheets: false,
        }
    }

    pub fn from_str(xml: &str) -> Result<Self, GxmlError> {
        Ok(Self::new(GxmlDocument::from_str(xml)?))
    }

    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, GxmlError> {
        Ok(Self {
            runtime: GxmlRuntime::from_file(path)?,
            watching_stylesheets: false,
        })
    }

    pub fn with_base_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.runtime.set_base_dir(Some(dir.into()));
        self
    }

    pub fn with_css(mut self, css: &str) -> Self {
        self.runtime.apply_css(css);
        self
    }

    pub fn with_stylesheet_file(mut self, path: impl AsRef<Path>) -> Self {
        self.runtime.add_stylesheet_file(path);
        self
    }

    pub fn with_image(mut self, key: impl Into<String>, image: std::sync::Arc<gpui_kit::Image>) -> Self {
        self.runtime.register_image(key, image);
        self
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

    /// Apply or replace the default runtime CSS stylesheet and re-render immediately.
    pub fn apply_css(&mut self, css: &str, cx: &mut Context<Self>) {
        self.runtime.apply_css(css);
        cx.notify();
    }

    /// Append an additional CSS string without replacing existing stylesheets and re-render.
    pub fn append_css(&mut self, css: &str, cx: &mut Context<Self>) {
        self.runtime.append_css(css);
        cx.notify();
    }

    /// Add or replace a named runtime CSS stylesheet and re-render immediately.
    pub fn set_stylesheet(&mut self, name: impl Into<String>, css: &str, cx: &mut Context<Self>) {
        self.runtime.set_stylesheet(name, css);
        cx.notify();
    }

    /// Append an external `.css` file at runtime, watch it for hot-reload, and re-render immediately.
    pub fn add_stylesheet_file(&mut self, path: impl AsRef<Path>, cx: &mut Context<Self>) {
        self.runtime.add_stylesheet_file(path);
        if !self.watching_stylesheets {
            self.watch_stylesheets(cx);
        }
        cx.notify();
    }

    /// Remove a runtime-appended external `.css` file and re-render immediately.
    pub fn remove_stylesheet_file(&mut self, path: impl AsRef<Path>, cx: &mut Context<Self>) -> bool {
        let removed = self.runtime.remove_stylesheet_file(path);
        if removed {
            cx.notify();
        }
        removed
    }

    /// Force-reload external `.css` files and re-render immediately.
    pub fn reload_stylesheets(&mut self, cx: &mut Context<Self>) {
        self.runtime.reload_stylesheets();
        cx.notify();
    }

    /// Start background hot-reload polling for linked `.css` files if not already running.
    pub fn watch_stylesheets(&mut self, cx: &mut Context<Self>) {
        if self.watching_stylesheets {
            return;
        }
        self.watching_stylesheets = true;
        cx.spawn(async move |weak, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(300))
                    .await;
                let keep_going = weak
                    .update(cx, |this, cx| {
                        if this.runtime.reload_changed_stylesheets() {
                            cx.notify();
                        }
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }
}

impl Render for GxmlView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let el = self.runtime.render(window, cx);
        if !self.watching_stylesheets && self.runtime.has_file_stylesheets() {
            self.watch_stylesheets(cx);
        }
        el
    }
}
