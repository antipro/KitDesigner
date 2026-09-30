# Component rendering units

Each of the 68 catalog entries has its own Rust module and `render(node,
children)` implementation. `mod.rs` registers the implementations and their
child-layout capabilities. The workbench uses the same registry for drop targets.

## Ownership

- **Component module**: constructs its painted element and applies common styles
  to that element. Stateful components without adapters retain explicitly marked
  design-time placeholders; splitting files does not make them native controls.
- **`shared::style`**: width/height, padding, borders, colors and typography.
  Explicit width/height remain width/height, not minimum sizes. No implicit clipping.
- **Container module**: receives rendered children and places them in its own
  native slots. `child_flow` supplies internal flex layout without applying the
  container's dimensions or padding a second time. `flow` is the styled Div unit.
- **Editor render layer**: traverses the tree, calls a registered unit, and adds
  selection/drag/resize interaction. Margin is applied to the outer placement
  frame, outside the painted box and selection outline.

Badge, Spinner and DescriptionList do not implement GPUI `Styled`; their own
modules explicitly own a styled host. These are component adapters rather than
unconditional hosts imposed by the editor.

## Verification

`component_owned_boxes_preserve_size_padding_and_flex_gap` measures Textarea,
Alert and Button at their configured sizes, with padding and margin, in a short
parent Div. It compares measured content/selection bounds and sibling spacing.

`every_catalog_entry_has_one_dedicated_renderer` verifies exact registry coverage.
The ignored gallery test exercises all 68 dispatch entries. Its SVG is a geometry
diagram, **not** a screenshot and not evidence of correct pixels or native-widget
coverage.
