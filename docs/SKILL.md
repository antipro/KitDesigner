---
name: gxml
description: Specification for GXML (GPUI Markup XML) declarative UI files targeting gpui-kit 1.1.0 and gxml-render, plus CLI validation with kit-designer --check.
---

# GXML (GPUI Markup XML) Specification

GXML is a declarative XML format for building native desktop interfaces with [`gpui-kit`](https://crates.io/crates/gpui-kit) (`1.1.0`) and `gxml-render`.

---

## 1. Document Structure

Every `.gxml` file should use a `<Gxml version="1">` envelope containing **one root component** (typically a layout container such as `<VStack>`, `<HStack>`, `<Div>`, or `<Root>`). A bare root component without `<Gxml>` is also accepted by the parser, though `<Gxml version="1">` is the canonical format produced by Kit Designer.

```xml
<Gxml version="1">
  <VStack id="root" w="full" h="full" p="24" gap="12" bg="$background">
    <Label id="heading" text="Welcome" text_size="20" font_weight="700" />
    <Input id="email" placeholder="you@example.com" />
    <Button id="submit_btn" variant="primary" label="Continue" on_click="handle_submit" />
  </VStack>
</Gxml>
```

### Rules
- Standard XML syntax: every opening tag must have a matching closing tag (`<VStack>...</VStack>`) or be self-closing (`<Button ... />`).
- `<Gxml>` must contain at least one element child; empty `<Gxml></Gxml>` documents are rejected.
- `id` attributes should be **unique** within a document. `gxml-render` uses `id` to address widget state (`StateStore`) and look up values in event handlers (`event.attr("email", "value")`).

---

## 2. Components & Tag Aliases

GXML supports all **99** `gpui-kit 1.1.0` components defined in `assets/component-properties.json` and `assets/components/`, organized into 6 categories:

| Category | Example Tags |
| :--- | :--- |
| **Layout** | `VStack`, `HStack`, `Div`, `GridLayout`, `GroupBox`, `Collapsible`, `DescriptionList`, `Resizable`, `Root`, `Scrollable`, `Empty`, `Divider`, `Spacer` |
| **Basic** | `Button`, `ButtonGroup`, `Label`, `Text`, `Heading`, `Icon`, `Badge`, `Tag`, `Avatar`, `Link`, `Image`, `Kbd`, `CodeBlock`, `Markdown` |
| **Form** | `Input`, `Textarea`, `Checkbox`, `Switch`, `Radio`, `RadioGroup`, `Select`, `Slider`, `NumberInput`, `DatePicker`, `ColorPicker`, `SearchInput`, `FileUpload`, `FormField` |
| **Navigation** | `TabBar`, `Sidebar`, `SidebarHeader`, `SidebarGroup`, `SidebarMenu`, `SidebarMenuItem`, `Breadcrumb`, `Pagination`, `Stepper`, `DropdownMenu`, `ContextMenu`, `Toolbar` |
| **Feedback** | `Alert`, `Banner`, `Toast`, `Dialog`, `Drawer`, `Popover`, `Tooltip`, `Progress`, `Spinner`, `Skeleton`, `EmptyState`, `StatusBadge` |
| **Advanced** | `DataTable`, `TreeView`, `List`, `Accordion`, `Calendar`, `LineChart`, `BarChart`, `AreaChart`, `PieChart`, `VirtualList`, `CommandPalette`, `SplitPane` |

### Canonical Tag Aliases
`gxml-render` normalizes common aliases automatically:
- `div` → `Div`
- `vstack`, `v_flex`, `VFlex` → `VStack`
- `hstack`, `h_flex`, `HFlex` → `HStack`
- `text` → `Text`
- `img`, `Img` → `Image`
- `Tabs` → `TabBar`
- `TextArea` → `Textarea`
- `Plot` → `Chart`
- `TableView` → `DataTable`
- `InputField` → `Input`

> For exact per-component attributes, types, defaults, and callbacks, inspect `assets/component-properties.json` or `assets/components/<ComponentName>.json`.

---

## 3. Common Layout & Style Attributes

Most components accept common GPUI `Styled` attributes in addition to component-specific properties:

### Sizing
- `w` / `width`, `h` / `height`
- `min_w` / `min_width`, `max_w` / `max_width`
- `min_h` / `min_height`, `max_h` / `max_height`
- Values: pixel numbers (`"240"`, `"240px"`), percentages (`"50%"`), `"full"`, or `"auto"`.

### Spacing
- Padding: `p` / `padding`, `px`, `py`, `pt`, `pb`, `pl`, `pr` (numeric pixels, e.g. `"16"`)
- Margin: `m` / `margin`, `mx`, `my`, `mt`, `mb`, `ml`, `mr`
- Gap: `gap` / `spacing`

### Flexbox & Alignment
- `flex_1="true"`, `flex_none="true"`, `flex_shrink_0="true"`, `flex_grow="true"`, `flex_wrap="true"` (or `wrap="true"`)
- `flex_direction` / `direction`: `"row"`, `"column"`, `"row_reverse"`, `"column_reverse"`
- `justify` / `justify_content`: `"start"`, `"center"`, `"end"`, `"between"`, `"around"`, `"evenly"`
- `items` / `align_items`: `"start"`, `"center"`, `"end"`, `"stretch"`, `"baseline"`

### Colors & Theme Tokens
Applies to `bg` / `bg_color`, `text_color` / `color`, and `border_color`:
- **Hex**: `#RGB`, `#RRGGBB`, `#RRGGBBAA`, `0xRRGGBB`
- **Named accents**: `transparent`, `white`, `black`, `red`, `green`, `blue`, `yellow`, `cyan`, `magenta`, `indigo`, `violet`, `purple`, `emerald`, `teal`, `amber`, `orange`, `rose`, `pink`, `sky`, `slate`
- **Theme tokens** (light/dark adaptive): `$background` (`$bg`), `$foreground` (`$fg`), `$primary`, `$primary_foreground`, `$primary_hover`, `$secondary`, `$secondary_foreground`, `$muted`, `$muted_foreground`, `$accent`, `$accent_foreground`, `$border`, `$input`, `$ring`, `$danger` (`$destructive`), `$danger_foreground`, `$success`, `$success_foreground`, `$warning`
- **Adaptive modifiers**: append `_tint`, `_soft`, or `_border` to any theme or accent token (e.g. `$blue_tint`, `$primary_soft`, `$emerald_border`), or append `/alpha` for custom opacity (e.g. `$secondary/35`, `$primary/0.5`, `$secondary/35%`, `#ff0000/40`).

### Borders, Effects & Typography
- `border_width` / `border`, `rounded` / `border_radius`, `shadow`, `opacity`, `overflow`
- `text_size` / `font_size`, `font_family`, `font_weight`, `line_height`, `font_style`, `text_decoration`, `text_align`

### Visibility & Media
- `visible="true|false"` / `hidden="true|false"` (or CSS `display: none`) — Conditionally hide a node without leaving flex gaps (preserves sibling state paths).
- `<Image src="..." object_fit="contain|cover|fill|scale_down|none" />` — Supports file paths as well as in-memory images registered via `GxmlRuntime::register_image("key", img)` / `GxmlView::with_image("key", img)` using `src="mem://key"`.
- `<Text>` — Renders `""` at runtime when empty/unset (and shows `"Text"` as a canvas placeholder inside Kit Designer).

---

## 4. External CSS Stylesheets (`stylesheets` & `class`)

Like JavaFX FXML, GXML supports external `.css` files via the `stylesheets` attribute and element styling via `id` and `class`:

```xml
<Gxml version="1" stylesheets="css_theming.css">
  <VStack id="root" class="container">
    <VStack id="featured-card" class="card">
      <Label class="card-title" label="Hello CSS" />
      <Button id="apply_btn" class="cta-primary" label="Apply Theme" />
    </VStack>
  </VStack>
</Gxml>
```

### Attaching & Scoping Stylesheets
- **Document-wide**: `<Gxml version="1" stylesheets="base.css, theme.css">` (comma or semicolon separated; optional JavaFX-style `@` prefix such as `@base.css` is stripped).
- **Subtree-scoped**: `<VStack stylesheets="panel.css">` applies `panel.css` only to that container and its descendants.
- **Relative paths**: Resolved relative to the `.gxml` file's directory (or `GxmlRuntime::set_base_dir`).
- **Node classes**: Use space-separated class names on any node via `class="btn primary"` (aliases: `style_class`, `styleClass`).

### Selectors & Cascade
- **Selectors**: `#id`, `.class`, `Tag` (e.g. `Button`), `*`, `:root`, compound (`Button#submit.primary`), child (`A > B`), descendant (`A B`), and comma-separated lists (`.a, #b`).
- **Cascade priority** (lowest to highest):
  1. Normal CSS rules, ordered by specificity `(id_count, class_count, tag_count)` then stylesheet/rule order.
  2. Inline GXML attributes on the node (e.g. `p="32"`).
  3. `!important` CSS declarations (ordered by specificity and rule order).

### Supported CSS Properties
- **Sizing**: `width`, `height`, `min-width`, `max-width`, `min-height`, `max-height`
- **Spacing**: `padding` (1–4 values), `padding-top/right/bottom/left/x/y`, `margin` (1–4 values), `margin-top/right/bottom/left/x/y`, `gap` / `row-gap` / `column-gap`
- **Colors**: `background-color` / `background`, `color` (hex `#RGB`/`#RRGGBB`/`#RRGGBBAA`, `rgb(...)`, `rgba(...)`, named colors, or `$theme` tokens)
- **Borders & Effects**: `border` (`1px solid #e2e8f0` or `none`), `border-width`, `border-color`, `border-radius`, `box-shadow`, `opacity`, `overflow`, `display: none`
- **Typography**: `font-size`, `font-family`, `font-weight` (`light`/`normal`/`medium`/`semibold`/`bold` or numeric), `font-style`, `line-height`, `text-decoration`, `text-align`
- **Flexbox**: `flex` (`1`, `none`), `flex-direction`, `justify-content`, `align-items`, `flex-wrap`, `flex-grow`, `flex-shrink`
- **Component attributes**: Any GXML property (e.g. `variant: primary;`, `size: lg;`, `outline: true;`)

### Runtime Updates & Hot-Reload
- Linked `.css` files are watched on disk and automatically hot-reloaded at runtime in `GxmlView` and Kit Designer.
- Programmatic APIs on `GxmlView` / `GxmlRuntime`: `add_stylesheet_file`, `remove_stylesheet_file`, `apply_css`, `append_css`, `set_stylesheet`, `reload_stylesheets`.

---

## 5. Identity, Runtime Updates & Event Bindings

- `id="..."` — Unique identifier for state persistence, CSS `#id` targeting, GPUI `ElementId` in standalone `GxmlView`/`GxmlRuntime` apps, and programmatic queries/updates.
- `class="..."` — Space-separated CSS class names for `.class` styling.
- Runtime helpers on `GxmlRuntime`: `set_attr(id, key, val)`, `set_text(id, text)`, `set_visible(id, bool)`, `register_image(key, img)`, `register_widget(tag, fn)`.
- **Declarative bindings**: use `{var}` or `{prefix:key}` in any text or attribute (e.g. `{i18n:prefs.lang.section}`, `value="{recent_limit}"`, `visible="{has_msg}"`), backed by `set_var(key, val)`, `set_bool(key, bool)`, and `register_resolver("i18n", fn)` without mutating the underlying AST.
- **Host view integration**: call `runtime.bind_host(cx)` so widget events automatically call `cx.notify()` on the embedding GPUI view, and `runtime.drain_events(window, cx)` inside `render` to handle events directly on `&mut self`.
- **Icon-only buttons**: `<Button icon="minus" />` renders as an icon-only button when `label` and inner text are omitted.
- Event attributes bind UI interactions to `GxmlView::on_action(...)`, `GxmlController`, or `drain_events`:
  - `on_click` — Button / clickable element activation
  - `on_change` — Input, Textarea, Checkbox, Switch, Slider value changes
  - `on_enter` / `on_press_enter`, `on_blur`, `on_focus` — Input keyboard submit and focus lifecycle events
  - `on_select` — Select, TabBar, SidebarMenuItem, RadioGroup selection changes
  - `on_reorder` — TabBar tab drag-reordering (`Reorder { from, to }`)

---

## 6. Validating `.gxml` Files After Editing

Whenever an AI assistant or developer creates or modifies a `.gxml` file, run `kit-designer --check` to verify it headlessly (no GUI window is opened):

```sh
cargo run -p kit-designer -- --check path/to/file.gxml
# Or using the installed binary:
kit-designer --check path/to/file.gxml [more.gxml ...]
```

### What `--check` verifies
1. File readability and UTF-8 XML well-formedness (reports line/column on mismatched or unclosed tags).
2. Non-empty `<Gxml>` document envelope.
3. Every tag (after alias normalization) exists in the `gpui-kit 1.1.0` component catalog (`assets/component-properties.json`).
4. No duplicate `id` attributes within the document.
5. Structural warnings when a leaf component contains children or a restricted container receives unexpected child tags.

Exit codes: `0` on success (0 errors), `1` if any errors are found, `2` on invalid CLI usage.
