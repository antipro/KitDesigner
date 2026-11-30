use crate::ast::GxmlNode;
use gpui_kit::component::{
    ActiveTheme as _, IndexPath,
    list::{ListDelegate, ListItem, ListState},
    searchable_list::SearchableListItem,
    table::{Column, TableDelegate, TableState},
    tree::TreeItem,
};
use gpui_kit::{App, Context, IntoElement, ParentElement as _, SharedString, Styled as _, Window, div, px};

/// Declarative item for `<Select>` and `<Combobox>` populated from `<Item>` child tags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GxmlSelectItem {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

impl SearchableListItem for GxmlSelectItem {
    type Value = String;

    fn title(&self) -> SharedString {
        self.label.clone().into()
    }

    fn value(&self) -> &Self::Value {
        &self.value
    }

    fn disabled(&self) -> bool {
        self.disabled
    }
}

/// Extract `<Item value="..." label="..." />` children for `<Select>` / `<Combobox>`.
pub fn extract_select_items(node: &GxmlNode) -> Vec<GxmlSelectItem> {
    let mut items = Vec::new();
    for child in &node.children {
        if child.tag.eq_ignore_ascii_case("Item") || child.tag.eq_ignore_ascii_case("Option") {
            let label = child
                .attr_any(&["label", "title", "value"])
                .map(str::to_owned)
                .or_else(|| child.text.clone())
                .unwrap_or_else(|| "Item".to_owned());
            let value = child
                .attr("value")
                .map(str::to_owned)
                .unwrap_or_else(|| label.clone());
            let disabled = child.attr_bool(&["disabled"]).unwrap_or(false);
            items.push(GxmlSelectItem {
                value,
                label,
                disabled,
            });
        } else if child.tag.eq_ignore_ascii_case("Group") {
            items.extend(extract_select_items(child));
        }
    }
    if items.is_empty() {
        items.push(GxmlSelectItem {
            value: "option-1".to_owned(),
            label: "Option 1".to_owned(),
            disabled: false,
        });
        items.push(GxmlSelectItem {
            value: "option-2".to_owned(),
            label: "Option 2".to_owned(),
            disabled: false,
        });
    }
    items
}

/// Declarative item for `<List>` populated from `<Item>` child tags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GxmlListEntry {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub disabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GxmlListDelegate {
    pub items: Vec<GxmlListEntry>,
    pub selected: Option<IndexPath>,
}

impl GxmlListDelegate {
    pub fn from_node(node: &GxmlNode) -> Self {
        let mut items = Vec::new();
        for (ix, child) in node.children.iter().enumerate() {
            if child.tag.eq_ignore_ascii_case("Item") || child.tag.eq_ignore_ascii_case("ListItem") {
                let title = child
                    .attr_any(&["label", "title"])
                    .map(str::to_owned)
                    .or_else(|| child.text.clone())
                    .unwrap_or_else(|| format!("Item {}", ix + 1));
                let id = child
                    .id()
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("item-{ix}"));
                let subtitle = child.attr_any(&["subtitle", "description"]).map(str::to_owned);
                let disabled = child.attr_bool(&["disabled"]).unwrap_or(false);
                items.push(GxmlListEntry {
                    id,
                    title,
                    subtitle,
                    disabled,
                });
            }
        }
        if items.is_empty() {
            items = vec![
                GxmlListEntry {
                    id: "1".to_owned(),
                    title: "First item".to_owned(),
                    subtitle: Some("Add <Item label=\"...\"/> children".to_owned()),
                    disabled: false,
                },
                GxmlListEntry {
                    id: "2".to_owned(),
                    title: "Second item".to_owned(),
                    subtitle: None,
                    disabled: false,
                },
            ];
        }
        Self {
            items,
            selected: Some(IndexPath::default()),
        }
    }
}

impl ListDelegate for GxmlListDelegate {
    type Item = ListItem;

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.items.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let entry = self.items.get(ix.row)?;
        let selected = self.selected == Some(ix);
        let mut content = div()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .truncate()
                    .child(entry.title.clone()),
            );
        if let Some(sub) = &entry.subtitle {
            content = content.child(
                div()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .truncate()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(sub.clone()),
            );
        }
        Some(
            ListItem::new(ix)
                .max_w_full()
                .overflow_hidden()
                .selected(selected)
                .disabled(entry.disabled)
                .child(content),
        )
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        self.selected = ix;
        cx.notify();
    }
}

/// Column definition extracted from `<Column .../>` in `<DataTable>`.
#[derive(Clone, Debug, PartialEq)]
pub struct GxmlColumnSpec {
    pub key: String,
    pub title: String,
    pub width: f32,
    pub sortable: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GxmlTableDelegate {
    pub columns: Vec<GxmlColumnSpec>,
    pub rows: Vec<Vec<String>>,
}

impl GxmlTableDelegate {
    pub fn from_node(node: &GxmlNode) -> Self {
        let mut columns = Vec::new();
        for child in node.children_with_tag("Column") {
            let title = child
                .attr_any(&["title", "label", "name", "key"])
                .unwrap_or("Column")
                .to_owned();
            let key = child
                .attr("key")
                .map(str::to_owned)
                .unwrap_or_else(|| title.to_ascii_lowercase());
            let width = child.attr_f32(&["width", "w"]).unwrap_or(140.0);
            let sortable = child.attr_bool(&["sortable"]).unwrap_or(false);
            columns.push(GxmlColumnSpec {
                key,
                title,
                width,
                sortable,
            });
        }
        if columns.is_empty() {
            columns = vec![
                GxmlColumnSpec {
                    key: "name".to_owned(),
                    title: "Name".to_owned(),
                    width: 160.0,
                    sortable: true,
                },
                GxmlColumnSpec {
                    key: "status".to_owned(),
                    title: "Status".to_owned(),
                    width: 120.0,
                    sortable: false,
                },
            ];
        }

        let mut rows = Vec::new();
        for row_node in node.children_with_tag("Row") {
            let cell_children: Vec<_> = row_node.children_with_tag("Cell").collect();
            let row = if !cell_children.is_empty() {
                (0..columns.len())
                    .map(|idx| {
                        cell_children
                            .get(idx)
                            .and_then(|c| c.text.as_deref().or_else(|| c.attr("value")))
                            .unwrap_or_default()
                            .to_owned()
                    })
                    .collect()
            } else {
                columns
                    .iter()
                    .map(|col| row_node.attr(&col.key).unwrap_or_default().to_owned())
                    .collect()
            };
            rows.push(row);
        }
        if rows.is_empty() {
            rows.push(vec!["Example Item".to_owned(), "Active".to_owned()]);
            rows.push(vec!["Secondary Row".to_owned(), "Pending".to_owned()]);
        }
        Self { columns, rows }
    }
}

impl TableDelegate for GxmlTableDelegate {
    fn columns_count(&self, _cx: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _cx: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _cx: &App) -> Column {
        let spec = &self.columns[col_ix];
        let mut col = Column::new(spec.key.clone(), spec.title.clone()).width(px(spec.width));
        if spec.sortable {
            col = col.sortable();
        }
        col
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let value = self
            .rows
            .get(row_ix)
            .and_then(|row| row.get(col_ix))
            .cloned()
            .unwrap_or_default();
        div().child(value)
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, _cx: &App) -> Option<SharedString> {
        self.rows
            .get(row_ix)
            .and_then(|row| row.get(col_ix))
            .cloned()
            .map(Into::into)
    }
}

/// Build `gpui_component::tree::TreeItem` nodes recursively from `<TreeItem>` children.
pub fn extract_tree_items(node: &GxmlNode) -> Vec<TreeItem> {
    fn convert(n: &GxmlNode, fallback_idx: usize) -> Option<TreeItem> {
        if !n.tag.eq_ignore_ascii_case("TreeItem") && !n.tag.eq_ignore_ascii_case("Item") {
            return None;
        }
        let label = n
            .attr_any(&["label", "title"])
            .unwrap_or("Node")
            .to_owned();
        let id = n
            .id()
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{}-{}", label.to_ascii_lowercase(), fallback_idx));
        let expanded = n.attr_bool(&["expanded"]).unwrap_or(false);
        let disabled = n.attr_bool(&["disabled"]).unwrap_or(false);
        let children: Vec<TreeItem> = n
            .children
            .iter()
            .enumerate()
            .filter_map(|(i, c)| convert(c, i))
            .collect();
        Some(
            TreeItem::new(id, label)
                .expanded(expanded)
                .disabled(disabled)
                .children(children),
        )
    }

    let items: Vec<TreeItem> = node
        .children
        .iter()
        .enumerate()
        .filter_map(|(i, c)| convert(c, i))
        .collect();
    if items.is_empty() {
        vec![
            TreeItem::new("src", "src")
                .expanded(true)
                .child(TreeItem::new("main", "main.rs"))
                .child(TreeItem::new("lib", "lib.rs")),
            TreeItem::new("cargo", "Cargo.toml"),
        ]
    } else {
        items
    }
}
