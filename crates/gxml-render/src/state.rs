use crate::ast::GxmlNode;
use crate::controller::GxmlEventPayload;
use crate::delegates::{
    GxmlListDelegate, GxmlSelectItem, GxmlTableDelegate, extract_select_items, extract_tree_items,
};
use gpui_kit::component::{
    calendar::CalendarState,
    carousel::CarouselState,
    color_picker::ColorPickerState,
    command::CommandState,
    diff::{DiffFile, DiffState},
    grid_layout::{GridArea, GridLayoutState},
    input::{EditorState, InputEvent, InputState, OtpState, TextareaState},
    list::ListState,
    searchable_list::SearchableVec,
    select::{SelectEvent, SelectState},
    slider::{SliderEvent, SliderState, SliderValue},
    table::TableState,
    date_picker::DatePickerState,
    time_field::TimeFieldState,
    tree::TreeState,
    combobox::{ComboboxEvent, ComboboxState},
    IndexPath,
};
use gpui_kit::{App, AppContext as _, Entity, ScrollHandle, Subscription, Window};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Pending widget event queued during GPUI subscriptions/listeners and drained by `GxmlView`.
#[derive(Clone, Debug)]
pub struct QueuedGxmlEvent {
    pub node_id: String,
    pub handler: String,
    pub payload: GxmlEventPayload,
}

#[derive(Clone, Default)]
pub struct EventQueue {
    events: Rc<RefCell<Vec<QueuedGxmlEvent>>>,
    notifier: Rc<RefCell<Option<Rc<dyn Fn(&mut App)>>>>,
}

impl EventQueue {
    pub fn set_notifier(&self, notifier: impl Fn(&mut App) + 'static) {
        *self.notifier.borrow_mut() = Some(Rc::new(notifier));
    }

    pub fn notify(&self, cx: &mut App) {
        if let Some(cb) = self.notifier.borrow().as_ref().cloned() {
            cb(cx);
        }
    }

    pub fn push(&self, node_id: String, handler: String, payload: GxmlEventPayload) {
        self.events.borrow_mut().push(QueuedGxmlEvent {
            node_id,
            handler,
            payload,
        });
    }

    pub fn push_and_notify(
        &self,
        node_id: String,
        handler: String,
        payload: GxmlEventPayload,
        cx: &mut App,
    ) {
        self.push(node_id, handler, payload);
        self.notify(cx);
    }

    pub fn drain(&self) -> Vec<QueuedGxmlEvent> {
        std::mem::take(&mut *self.events.borrow_mut())
    }
}

pub struct InputEntry {
    pub entity: Entity<InputState>,
    last_placeholder: Option<String>,
    last_default: Option<String>,
    _sub: Option<Subscription>,
}

pub struct TextareaEntry {
    pub entity: Entity<TextareaState>,
    last_placeholder: Option<String>,
    last_default: Option<String>,
    last_rows: Option<usize>,
    _sub: Option<Subscription>,
}

pub struct EditorEntry {
    pub entity: Entity<EditorState>,
    last_default: Option<String>,
    last_language: Option<String>,
}

pub struct OtpEntry {
    pub entity: Entity<OtpState>,
    last_len: usize,
    last_default: Option<String>,
}

pub struct SelectEntry {
    pub entity: Entity<SelectState<SearchableVec<GxmlSelectItem>>>,
    last_items: Vec<GxmlSelectItem>,
    last_selected: Option<String>,
    _sub: Option<Subscription>,
}

pub struct ComboboxEntry {
    pub entity: Entity<ComboboxState<SearchableVec<GxmlSelectItem>>>,
    last_items: Vec<GxmlSelectItem>,
    _sub: Option<Subscription>,
}

pub struct SliderEntry {
    pub entity: Entity<SliderState>,
    last_min: f32,
    last_max: f32,
    last_step: f32,
    last_default: Option<f32>,
    _sub: Option<Subscription>,
}

/// Persistent GPUI `Entity` store for stateful `gpui-kit` components rendered from GXML.
#[derive(Default)]
pub struct StateStore {
    pub inputs: HashMap<String, InputEntry>,
    pub textareas: HashMap<String, TextareaEntry>,
    pub editors: HashMap<String, EditorEntry>,
    pub otps: HashMap<String, OtpEntry>,
    pub selects: HashMap<String, SelectEntry>,
    pub comboboxes: HashMap<String, ComboboxEntry>,
    pub sliders: HashMap<String, SliderEntry>,
    pub date_pickers: HashMap<String, Entity<DatePickerState>>,
    pub time_fields: HashMap<String, Entity<TimeFieldState>>,
    pub calendars: HashMap<String, Entity<CalendarState>>,
    pub color_pickers: HashMap<String, Entity<ColorPickerState>>,
    pub carousels: HashMap<String, Entity<CarouselState>>,
    pub commands: HashMap<String, Entity<CommandState>>,
    pub lists: HashMap<String, (Entity<ListState<GxmlListDelegate>>, GxmlListDelegate)>,
    list_multiple: HashMap<String, bool>,
    pub tables: HashMap<String, (Entity<TableState<GxmlTableDelegate>>, GxmlTableDelegate)>,
    table_multiple: HashMap<String, bool>,
    pub trees: HashMap<String, (Entity<TreeState>, Vec<(String, String, bool, bool)>)>,
    tree_multiple: HashMap<String, bool>,
    pub diffs: HashMap<String, Entity<DiffState>>,
    pub grids: HashMap<String, Entity<GridLayoutState>>,
    grid_signatures: HashMap<String, (usize, Vec<GridArea>, bool, bool)>,
    pub scroll_handles: HashMap<String, ScrollHandle>,
    /// Local interactive state overrides (used in Preview Mode / standalone apps when no controller overrides).
    pub bool_states: HashMap<String, bool>,
    pub index_states: HashMap<String, usize>,
    pub events: EventQueue,
    pub unknown_tags: RefCell<Vec<String>>,
}

impl StateStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Look up an `InputState` entity by explicit `id="..."` attribute.
    pub fn input_by_id(&self, id: &str) -> Option<Entity<InputState>> {
        self.inputs
            .get(&format!("id:{id}"))
            .map(|entry| entry.entity.clone())
    }

    pub fn textarea_by_id(&self, id: &str) -> Option<Entity<TextareaState>> {
        self.textareas
            .get(&format!("id:{id}"))
            .map(|entry| entry.entity.clone())
    }

    pub fn select_by_id(&self, id: &str) -> Option<Entity<SelectState<SearchableVec<GxmlSelectItem>>>> {
        self.selects
            .get(&format!("id:{id}"))
            .map(|entry| entry.entity.clone())
    }

    pub fn slider_by_id(&self, id: &str) -> Option<Entity<SliderState>> {
        self.sliders
            .get(&format!("id:{id}"))
            .map(|entry| entry.entity.clone())
    }

    /// Reconcile retained component entities against the current GXML tree.
    pub fn sync(&mut self, root: &GxmlNode, window: &mut Window, cx: &mut App) {
        let mut active_keys = HashSet::new();
        self.sync_node(root, "0", &mut active_keys, window, cx);
        self.retain_active(&active_keys);
    }

    fn sync_node(
        &mut self,
        node: &GxmlNode,
        path: &str,
        active_keys: &mut HashSet<String>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let key = node.state_key(path);
        active_keys.insert(key.clone());
        let node_id = node.id().unwrap_or(path).to_owned();

        match node.canonical_tag() {
            "Input" | "NumberInput" => self.sync_input(&key, &node_id, node, window, cx),
            "Textarea" => self.sync_textarea(&key, &node_id, node, window, cx),
            "Editor" => self.sync_editor(&key, node, window, cx),
            "OtpInput" => self.sync_otp(&key, node, window, cx),
            "Select" => self.sync_select(&key, &node_id, node, window, cx),
            "Combobox" => self.sync_combobox(&key, &node_id, node, window, cx),
            "Slider" => self.sync_slider(&key, &node_id, node, window, cx),
            "DatePicker" => {
                self.date_pickers
                    .entry(key.clone())
                    .or_insert_with(|| cx.new(|cx| DatePickerState::new(window, cx)));
            }
            "TimeField" => {
                self.time_fields
                    .entry(key.clone())
                    .or_insert_with(|| cx.new(|cx| TimeFieldState::new(window, cx)));
            }
            "Calendar" => {
                self.calendars
                    .entry(key.clone())
                    .or_insert_with(|| cx.new(|cx| CalendarState::new(window, cx)));
            }
            "ColorPicker" => {
                let initial = node
                    .attr_any(&["value", "color", "default_value"])
                    .and_then(|raw| crate::style::resolve_color(raw, cx));
                self.color_pickers.entry(key.clone()).or_insert_with(|| {
                    cx.new(|cx| {
                        let mut st = ColorPickerState::new(window, cx);
                        if let Some(c) = initial {
                            st = st.default_value(c);
                        }
                        st
                    })
                });
            }
            "Carousel" => {
                let count = node.children.len().max(3);
                self.carousels
                    .entry(key.clone())
                    .or_insert_with(|| cx.new(|_| CarouselState::new(count)));
            }
            "Command" => {
                self.commands
                    .entry(key.clone())
                    .or_insert_with(|| cx.new(|cx| CommandState::new(window, cx)));
            }
            "List" => self.sync_list(&key, node, window, cx),
            "DataTable" => self.sync_table(&key, node, window, cx),
            "Tree" => self.sync_tree(&key, node, cx),
            "Diff" => {
                self.diffs.entry(key.clone()).or_insert_with(|| {
                    let default_patch = "--- a/src/lib.rs\n+++ b/src/lib.rs\n@@ -1,3 +1,3 @@\n fn hello() {\n-    println!(\"old\");\n+    println!(\"gpui-kit 1.1.0\");\n }\n";
                    let patch = node
                        .attr("patch")
                        .or(node.text.as_deref())
                        .unwrap_or(default_patch);
                    let files = DiffFile::parse(patch).unwrap_or_default();
                    cx.new(|cx| DiffState::new(files, cx))
                });
            }
            "GridLayout" => {
                let sig = compute_grid_config(node);
                let changed = self
                    .grid_signatures
                    .get(&key)
                    .is_none_or(|prev| prev != &sig);
                if let Some(existing) = self.grids.get(&key) {
                    if changed {
                        let (cols, areas, draggable, resizable) = sig.clone();
                        existing.update(cx, |state, cx| {
                            state.set_cols(cols, cx);
                            state.set_areas(areas, cx);
                            state.set_draggable(draggable, cx);
                            state.set_resizable(resizable, cx);
                        });
                        self.grid_signatures.insert(key.clone(), sig);
                    }
                } else {
                    let (cols, areas, draggable, resizable) = sig.clone();
                    let entity = cx.new(|cx| {
                        GridLayoutState::new(cx)
                            .cols(cols)
                            .draggable(draggable)
                            .resizable(resizable)
                            .default_areas(areas)
                    });
                    self.grids.insert(key.clone(), entity);
                    self.grid_signatures.insert(key.clone(), sig);
                }
            }
            "Scrollable" => {
                self.scroll_handles.entry(key.clone()).or_default();
            }
            _ => {}
        }

        for (index, child) in node.children.iter().enumerate() {
            let child_path = format!("{path}.{index}");
            self.sync_node(child, &child_path, active_keys, window, cx);
        }
    }

    fn sync_input(
        &mut self,
        key: &str,
        node_id: &str,
        node: &GxmlNode,
        window: &mut Window,
        cx: &mut App,
    ) {
        let placeholder = node.attr("placeholder").map(str::to_owned);
        let default_value = node.attr("value").map(str::to_owned);
        let on_change = node.attr("on_change").map(str::to_owned);
        let on_enter = node.attr_any(&["on_enter", "on_press_enter"]).map(str::to_owned);
        let on_blur = node.attr("on_blur").map(str::to_owned);
        let on_focus = node.attr("on_focus").map(str::to_owned);

        if let Some(entry) = self.inputs.get_mut(key) {
            if entry.last_placeholder != placeholder {
                entry.last_placeholder = placeholder.clone();
                let ph = placeholder.unwrap_or_default();
                entry
                    .entity
                    .update(cx, |state, cx| state.set_placeholder(ph, window, cx));
            }
            if entry.last_default != default_value {
                entry.last_default = default_value.clone();
                if let Some(val) = default_value {
                    entry
                        .entity
                        .update(cx, |state, cx| state.set_value(val, window, cx));
                }
            }
            return;
        }

        let entity = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            if let Some(ph) = &placeholder {
                state = state.placeholder(ph.clone());
            }
            if let Some(val) = &default_value {
                state = state.default_value(val.clone());
            }
            state
        });
        let has_events =
            on_change.is_some() || on_enter.is_some() || on_blur.is_some() || on_focus.is_some();
        let sub = has_events.then(|| {
            let queue = self.events.clone();
            let nid = node_id.to_owned();
            cx.subscribe(&entity, move |state, event: &InputEvent, cx| {
                let handler = match event {
                    InputEvent::Change => on_change.as_ref(),
                    InputEvent::PressEnter { .. } => on_enter.as_ref(),
                    InputEvent::Blur => on_blur.as_ref(),
                    InputEvent::Focus => on_focus.as_ref(),
                };
                if let Some(handler) = handler {
                    let val = state.read(cx).value().to_string();
                    queue.push_and_notify(
                        nid.clone(),
                        handler.clone(),
                        GxmlEventPayload::Text(val),
                        cx,
                    );
                }
            })
        });
        self.inputs.insert(
            key.to_owned(),
            InputEntry {
                entity,
                last_placeholder: placeholder,
                last_default: default_value,
                _sub: sub,
            },
        );
    }

    fn sync_textarea(
        &mut self,
        key: &str,
        node_id: &str,
        node: &GxmlNode,
        window: &mut Window,
        cx: &mut App,
    ) {
        let placeholder = node.attr("placeholder").map(str::to_owned);
        let default_value = node
            .attr("value")
            .map(str::to_owned)
            .or_else(|| node.text.clone());
        let rows = node.attr_usize(&["rows"]);
        let on_change = node.attr("on_change").map(str::to_owned);

        if let Some(entry) = self.textareas.get_mut(key) {
            if entry.last_placeholder != placeholder {
                entry.last_placeholder = placeholder.clone();
                let ph = placeholder.unwrap_or_default();
                entry
                    .entity
                    .update(cx, |state, cx| state.set_placeholder(ph, window, cx));
            }
            if entry.last_default != default_value {
                entry.last_default = default_value.clone();
                if let Some(val) = default_value {
                    entry
                        .entity
                        .update(cx, |state, cx| state.set_value(val, window, cx));
                }
            }
            if entry.last_rows != rows {
                entry.last_rows = rows;
            }
            return;
        }

        let entity = cx.new(|cx| {
            let mut state = TextareaState::new(window, cx).rows(rows.unwrap_or(4));
            if let Some(ph) = &placeholder {
                state = state.placeholder(ph.clone());
            }
            if let Some(val) = &default_value {
                state = state.default_value(val.clone());
            }
            state
        });
        let sub = on_change.map(|handler| {
            let queue = self.events.clone();
            let nid = node_id.to_owned();
            cx.subscribe(&entity, move |state, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let val = state.read(cx).value().to_string();
                    queue.push(nid.clone(), handler.clone(), GxmlEventPayload::Text(val));
                }
            })
        });
        self.textareas.insert(
            key.to_owned(),
            TextareaEntry {
                entity,
                last_placeholder: placeholder,
                last_default: default_value,
                last_rows: rows,
                _sub: sub,
            },
        );
    }

    fn sync_editor(&mut self, key: &str, node: &GxmlNode, window: &mut Window, cx: &mut App) {
        let default_value = node
            .attr("value")
            .map(str::to_owned)
            .or_else(|| node.text.clone());
        let language = node.attr("language").map(str::to_owned);
        let line_number = node.attr_bool(&["line_number"]).unwrap_or(true);

        if let Some(entry) = self.editors.get_mut(key) {
            if entry.last_default != default_value {
                entry.last_default = default_value.clone();
                if let Some(val) = default_value {
                    entry
                        .entity
                        .update(cx, |state, cx| state.set_value(val, window, cx));
                }
            }
            if entry.last_language != language {
                entry.last_language = language.clone();
            }
            return;
        }

        let entity = cx.new(|cx| {
            let mut state = EditorState::new(window, cx).line_number(line_number);
            if let Some(lang) = &language {
                state = state.language(lang.clone());
            }
            if let Some(val) = &default_value {
                state = state.default_value(val.clone());
            }
            state
        });
        self.editors.insert(
            key.to_owned(),
            EditorEntry {
                entity,
                last_default: default_value,
                last_language: language,
            },
        );
    }

    fn sync_otp(&mut self, key: &str, node: &GxmlNode, window: &mut Window, cx: &mut App) {
        let len = node.attr_usize(&["length"]).unwrap_or(6).clamp(2, 12);
        let default_value = node.attr("value").map(str::to_owned);
        if let Some(entry) = self.otps.get_mut(key)
            && entry.last_len == len
        {
            if entry.last_default != default_value {
                entry.last_default = default_value.clone();
                if let Some(val) = default_value {
                    entry
                        .entity
                        .update(cx, |state, cx| state.set_value(val, window, cx));
                }
            }
            return;
        }
        let entity = cx.new(|cx| {
            let mut state = OtpState::new(len, window, cx);
            if let Some(val) = &default_value {
                state = state.default_value(val.clone());
            }
            state
        });
        self.otps.insert(
            key.to_owned(),
            OtpEntry {
                entity,
                last_len: len,
                last_default: default_value,
            },
        );
    }

    fn sync_select(
        &mut self,
        key: &str,
        node_id: &str,
        node: &GxmlNode,
        window: &mut Window,
        cx: &mut App,
    ) {
        let items = extract_select_items(node);
        let selected = node.attr("value").map(str::to_owned);
        let on_select = node
            .attr_any(&["on_select", "on_change"])
            .map(str::to_owned);

        if let Some(entry) = self.selects.get_mut(key) {
            if entry.last_items != items {
                entry.last_items = items.clone();
                entry
                    .entity
                    .update(cx, |state, cx| state.set_items(SearchableVec::new(items), window, cx));
            }
            if entry.last_selected != selected {
                entry.last_selected = selected.clone();
                if let Some(val) = selected {
                    entry
                        .entity
                        .update(cx, |state, cx| state.set_selected_value(&val, window, cx));
                }
            }
            return;
        }

        let selected_ix = selected
            .as_ref()
            .and_then(|val| items.iter().position(|item| item.value == *val))
            .map(IndexPath::new);
        let vec = SearchableVec::new(items.clone());
        let entity = cx.new(|cx| SelectState::new(vec, selected_ix, window, cx));
        let sub = on_select.map(|handler| {
            let queue = self.events.clone();
            let nid = node_id.to_owned();
            cx.subscribe(
                &entity,
                move |_, event: &SelectEvent<SearchableVec<GxmlSelectItem>>, cx| {
                    let SelectEvent::Confirm(value) = event;
                    queue.push_and_notify(
                        nid.clone(),
                        handler.clone(),
                        GxmlEventPayload::Select(value.clone()),
                        cx,
                    );
                },
            )
        });
        self.selects.insert(
            key.to_owned(),
            SelectEntry {
                entity,
                last_items: items,
                last_selected: selected,
                _sub: sub,
            },
        );
    }

    fn sync_combobox(
        &mut self,
        key: &str,
        node_id: &str,
        node: &GxmlNode,
        window: &mut Window,
        cx: &mut App,
    ) {
        let items = extract_select_items(node);
        let selected = node.attr("value").map(str::to_owned);
        let on_select = node
            .attr_any(&["on_select", "on_change"])
            .map(str::to_owned);

        if let Some(entry) = self.comboboxes.get_mut(key) {
            if entry.last_items != items {
                entry.last_items = items.clone();
                entry
                    .entity
                    .update(cx, |state, cx| state.set_items(SearchableVec::new(items), window, cx));
            }
            return;
        }

        let selected_indices: Vec<IndexPath> = selected
            .as_ref()
            .and_then(|val| items.iter().position(|item| item.value == *val))
            .map(IndexPath::new)
            .into_iter()
            .collect();
        let vec = SearchableVec::new(items.clone());
        let entity =
            cx.new(|cx| ComboboxState::new(vec, selected_indices, window, cx).searchable(true));
        let sub = on_select.map(|handler| {
            let queue = self.events.clone();
            let nid = node_id.to_owned();
            cx.subscribe(
                &entity,
                move |_, event: &ComboboxEvent<SearchableVec<GxmlSelectItem>>, _| {
                    if let ComboboxEvent::Change(values) = event {
                        queue.push(
                            nid.clone(),
                            handler.clone(),
                            GxmlEventPayload::Select(values.first().cloned()),
                        );
                    }
                },
            )
        });
        self.comboboxes.insert(
            key.to_owned(),
            ComboboxEntry {
                entity,
                last_items: items,
                _sub: sub,
            },
        );
    }

    fn sync_slider(&mut self, key: &str, node_id: &str, node: &GxmlNode, window: &mut Window, cx: &mut App) {
        let min = node.attr_f32(&["min"]).unwrap_or(0.0);
        let max = node.attr_f32(&["max"]).unwrap_or(100.0).max(min + 0.01);
        let step = node.attr_f32(&["step"]).unwrap_or(1.0).max(0.001);
        let default_val = node.attr_f32(&["value"]).or(Some(50.0));
        let on_change = node.attr("on_change").map(str::to_owned);

        if let Some(entry) = self.sliders.get_mut(key)
            && (entry.last_min - min).abs() < f32::EPSILON
            && (entry.last_max - max).abs() < f32::EPSILON
            && (entry.last_step - step).abs() < f32::EPSILON
        {
            if entry.last_default != default_val {
                entry.last_default = default_val;
                if let Some(v) = default_val {
                    entry.entity.update(cx, |state, cx| {
                        state.set_value(SliderValue::Single(v).clamp(min, max), window, cx);
                    });
                }
            }
            return;
        }

        let entity = cx.new(|_| {
            let mut state = SliderState::new().min(min).max(max).step(step);
            if let Some(v) = default_val {
                state = state.default_value(v.clamp(min, max));
            }
            state
        });
        let sub = on_change.map(|handler| {
            let queue = self.events.clone();
            let nid = node_id.to_owned();
            cx.subscribe(&entity, move |_, event: &SliderEvent, _| {
                if let SliderEvent::Change(value) = event {
                    queue.push(
                        nid.clone(),
                        handler.clone(),
                        GxmlEventPayload::Slider(value.end()),
                    );
                }
            })
        });
        self.sliders.insert(
            key.to_owned(),
            SliderEntry {
                entity,
                last_min: min,
                last_max: max,
                last_step: step,
                last_default: default_val,
                _sub: sub,
            },
        );
    }

    fn sync_list(&mut self, key: &str, node: &GxmlNode, window: &mut Window, cx: &mut App) {
        let delegate = GxmlListDelegate::from_node(node);
        let multiple = node.attr_bool(&["multiple"]).unwrap_or(false);
        let measure_row = delegate
            .items
            .iter()
            .position(|item| item.subtitle.is_some())
            .unwrap_or(0);
        if self.list_multiple.get(key).copied() == Some(multiple)
            && let Some((entity, cached)) = self.lists.get_mut(key)
        {
            if *cached != delegate {
                *cached = delegate.clone();
                entity.update(cx, |state, cx| {
                    *state.delegate_mut() = delegate;
                    state.set_item_to_measure_index(IndexPath::default().row(measure_row), window, cx);
                    cx.notify();
                });
            }
            return;
        }
        let entity = cx.new(|cx| {
            let mut state = ListState::new(delegate.clone(), window, cx).multiple(multiple);
            if measure_row > 0 {
                state.set_item_to_measure_index(IndexPath::default().row(measure_row), window, cx);
            }
            state
        });
        self.lists.insert(key.to_owned(), (entity, delegate));
        self.list_multiple.insert(key.to_owned(), multiple);
    }

    fn sync_table(&mut self, key: &str, node: &GxmlNode, window: &mut Window, cx: &mut App) {
        let delegate = GxmlTableDelegate::from_node(node);
        let multiple = node.attr_bool(&["multiple"]).unwrap_or(false);
        if self.table_multiple.get(key).copied() == Some(multiple)
            && let Some((entity, cached)) = self.tables.get_mut(key)
        {
            if *cached != delegate {
                *cached = delegate.clone();
                entity.update(cx, |state, cx| {
                    *state.delegate_mut() = delegate;
                    state.refresh(cx);
                });
            }
            return;
        }
        let entity = cx.new(|cx| TableState::new(delegate.clone(), window, cx).multiple(multiple));
        self.tables.insert(key.to_owned(), (entity, delegate));
        self.table_multiple.insert(key.to_owned(), multiple);
    }

    fn sync_tree(&mut self, key: &str, node: &GxmlNode, cx: &mut App) {
        fn snapshot(n: &GxmlNode, out: &mut Vec<(String, String, bool, bool)>) {
            for c in &n.children {
                if c.tag.eq_ignore_ascii_case("TreeItem") || c.tag.eq_ignore_ascii_case("Item") {
                    out.push((
                        c.id().unwrap_or_default().to_owned(),
                        c.attr_any(&["label", "title"]).unwrap_or_default().to_owned(),
                        c.attr_bool(&["expanded"]).unwrap_or(false),
                        c.attr_bool(&["disabled"]).unwrap_or(false),
                    ));
                    snapshot(c, out);
                }
            }
        }
        let multiple = node.attr_bool(&["multiple"]).unwrap_or(false);
        let mut snap = Vec::new();
        snapshot(node, &mut snap);
        if self.tree_multiple.get(key).copied() == Some(multiple)
            && let Some((entity, prev)) = self.trees.get_mut(key)
        {
            if *prev != snap {
                *prev = snap;
                let items = extract_tree_items(node);
                entity.update(cx, |state, cx| state.set_items(items, cx));
            }
            return;
        }
        let items = extract_tree_items(node);
        let entity = cx.new(|cx| TreeState::new(cx).items(items).multiple(multiple));
        self.trees.insert(key.to_owned(), (entity, snap));
        self.tree_multiple.insert(key.to_owned(), multiple);
    }

    fn retain_active(&mut self, active: &HashSet<String>) {
        self.inputs.retain(|k, _| active.contains(k));
        self.textareas.retain(|k, _| active.contains(k));
        self.editors.retain(|k, _| active.contains(k));
        self.otps.retain(|k, _| active.contains(k));
        self.selects.retain(|k, _| active.contains(k));
        self.comboboxes.retain(|k, _| active.contains(k));
        self.sliders.retain(|k, _| active.contains(k));
        self.date_pickers.retain(|k, _| active.contains(k));
        self.time_fields.retain(|k, _| active.contains(k));
        self.calendars.retain(|k, _| active.contains(k));
        self.color_pickers.retain(|k, _| active.contains(k));
        self.carousels.retain(|k, _| active.contains(k));
        self.commands.retain(|k, _| active.contains(k));
        self.lists.retain(|k, _| active.contains(k));
        self.list_multiple.retain(|k, _| active.contains(k));
        self.tables.retain(|k, _| active.contains(k));
        self.table_multiple.retain(|k, _| active.contains(k));
        self.trees.retain(|k, _| active.contains(k));
        self.tree_multiple.retain(|k, _| active.contains(k));
        self.diffs.retain(|k, _| active.contains(k));
        self.grids.retain(|k, _| active.contains(k));
        self.grid_signatures.retain(|k, _| active.contains(k));
        self.scroll_handles.retain(|k, _| active.contains(k));
    }
}

/// Computes `(cols, areas, draggable, resizable)` for a `<GridLayout>` node with wrapping auto-flow.
pub fn compute_grid_config(node: &GxmlNode) -> (usize, Vec<GridArea>, bool, bool) {
    let cols = node.attr_usize(&["cols", "columns"]).unwrap_or(12).max(1);
    let draggable = node.attr_bool(&["draggable"]).unwrap_or(true);
    let resizable = node.attr_bool(&["resizable"]).unwrap_or(true);
    let default_col_span = if cols <= 6 { 1 } else { 4.min(cols) };
    let default_row_span = if cols <= 6 { 8 } else { 2 };

    let mut areas = Vec::with_capacity(node.children.len());
    let mut cursor_col = 0usize;
    let mut cursor_row = 0usize;
    let mut band_height = 1usize;

    for (i, child) in node.children.iter().enumerate() {
        let id = child
            .id()
            .map(str::to_owned)
            .unwrap_or_else(|| format!("item-{i}"));
        let col_span = child
            .attr_usize(&["col_span"])
            .unwrap_or(default_col_span)
            .clamp(1, cols);
        let row_span = child
            .attr_usize(&["row_span"])
            .unwrap_or(default_row_span)
            .max(1);

        if child.attr_usize(&["col"]).is_none()
            && child.attr_usize(&["row"]).is_none()
            && cursor_col + col_span > cols
        {
            cursor_row += band_height;
            cursor_col = 0;
            band_height = 1;
        }

        let col = child
            .attr_usize(&["col"])
            .unwrap_or(cursor_col)
            .min(cols.saturating_sub(col_span));
        let row = child.attr_usize(&["row"]).unwrap_or(cursor_row);

        areas.push(
            GridArea::new(id)
                .col(col)
                .row(row)
                .col_span(col_span)
                .row_span(row_span),
        );
        cursor_col = col + col_span;
        band_height = band_height.max(row_span);
    }

    (cols, areas, draggable, resizable)
}
