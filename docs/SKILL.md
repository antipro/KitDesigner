---
name: gxml
description: Specification for GXML (GPUI Markup XML) declarative UI files targeting gpui-kit 0.11.0 and gxml-render, plus CLI validation with kit-designer --check.
---

# GXML (GPUI Markup XML) Specification

GXML is a declarative XML format for building native desktop interfaces with [`gpui-kit`](https://crates.io/crates/gpui-kit) (`0.11.0`) and `gxml-render`.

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

GXML supports all **91** `gpui-kit 0.11.0` components defined in `assets/component-properties.json` and `assets/components/`, organized into 6 categories:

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
- **Adaptive modifiers**: append `_tint`, `_soft`, or `_border` to any theme or accent token (e.g. `$blue_tint`, `$primary_soft`, `$emerald_border`).

### Borders, Effects & Typography
- `border_width` / `border`, `rounded` / `border_radius`, `shadow`, `opacity`, `overflow`
- `text_size` / `font_size`, `font_family`, `font_weight`, `line_height`, `font_style`, `text_decoration`, `text_align`

---

## 4. Identity & Event Bindings

- `id="..."` — Unique identifier for state persistence and programmatic queries/updates.
- Event attributes bind UI interactions to `GxmlView::on_action(...)` or `GxmlController`:
  - `on_click` — Button / clickable element activation
  - `on_change` — Input, Textarea, Checkbox, Switch, Slider value changes
  - `on_select` — Select, TabBar, SidebarMenuItem, RadioGroup selection changes

---

## 5. Validating `.gxml` Files After Editing

Whenever an AI assistant or developer creates or modifies a `.gxml` file, run `kit-designer --check` to verify it headlessly (no GUI window is opened):

```sh
cargo run -p kit-designer -- --check path/to/file.gxml
# Or using the installed binary:
kit-designer --check path/to/file.gxml [more.gxml ...]
```

### What `--check` verifies
1. File readability and UTF-8 XML well-formedness (reports line/column on mismatched or unclosed tags).
2. Non-empty `<Gxml>` document envelope.
3. Every tag (after alias normalization) exists in the `gpui-kit 0.11.0` component catalog (`assets/component-properties.json`).
4. No duplicate `id` attributes within the document.
5. Structural warnings when a leaf component contains children or a restricted container receives unexpected child tags.

Exit codes: `0` on success (0 errors), `1` if any errors are found, `2` on invalid CLI usage.
