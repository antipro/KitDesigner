# gxml-render

GXML (GPUI Markup XML) declarative UI parser, serializer, retained component state store, controller/event dispatcher, and live widget renderer built for [`gpui-kit`](https://crates.io/crates/gpui-kit) **0.13.0**.

## Development Tool: Kit Designer

[**Kit Designer**](https://github.com/antipro/KitDesigner) (`kit-designer`) is the companion SceneBuilder-style visual UI studio for authoring `.gxml` layouts:

- **Visual & Code Modes**: Switch seamlessly between Design, Live Preview, Split, and XML Source views.
- **99 `gpui-kit` Components**: Searchable component palette, interactive outline hierarchy tree, drag-and-drop, and canvas resize handles.
- **Inspector & Theming**: Multi-tab Inspector (`Props`, `Layout`, `Style`, `Docs`), Undo/Redo, sample templates, and Light/Dark theme switching.

Launch Kit Designer from the [KitDesigner](https://github.com/antipro/KitDesigner) repository:

```sh
cargo run -p kit-designer
# Or open an existing .gxml file directly:
cargo run -p kit-designer -- path/to/layout.gxml
```

## Best Practice: Coding Agent + `kit-designer --check`

The recommended workflow for building UIs with `gxml-render` is to have a **coding agent** author or update `.gxml` files (using the GXML spec in [`docs/SKILL.md`](https://github.com/antipro/KitDesigner/blob/main/docs/SKILL.md) and component schemas) and immediately validate every edit with the headless CLI checker `kit-designer --check`:

```sh
kit-designer --check path/to/layout.gxml [more.gxml ...]
# Or from the KitDesigner workspace:
cargo run -p kit-designer -- --check path/to/layout.gxml
```

`kit-designer --check` runs without opening a GUI window and verifies:

1. File readability and UTF-8 XML well-formedness (with line/column diagnostics).
2. Non-empty `<Gxml>` document envelope.
3. Valid `gpui-kit 0.13.0` component tags (after canonical alias normalization).
4. Unique `id` attributes within each document (for `StateStore` and event lookups).
5. Structural warnings when leaf components or restricted containers receive unexpected child tags.

Exit codes: `0` on success, `1` if any errors are found, `2` on invalid CLI usage.

## Quick Start

```rust
use gxml_render::GxmlView;
use gpui_kit::{AppContext as _, TaskExt as _, WindowOptions, application, init, open_window};

fn main() {
    let xml = r#"
<Gxml version="1">
  <VStack w="full" h="full" p="24" gap="12" bg="$background">
    <Input id="email_input" placeholder="you@example.com" />
    <Button id="submit_btn" variant="primary" label="Sign In" on_click="handle_sign_in" />
  </VStack>
</Gxml>
"#;

    application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            init(cx);
            open_window(WindowOptions::default(), cx, |_, cx| {
                let view = GxmlView::from_str(xml)
                    .expect("valid GXML")
                    .on_action("handle_sign_in", |event, _window, _cx| {
                        let email = event.attr("email_input", "value").unwrap_or("");
                        println!("Sign in requested for {email}");
                        event.set_attr("submit_btn", "label", "Signing in...");
                    });
                cx.new(|_| view)
            })
            .detach_and_log_err(cx);
        });
}
```

## Main APIs

- `GxmlDocument` / `GxmlNode` — Parse and serialize `.gxml` documents (`from_str`, `from_file`, `to_xml_string`, `is_visible`, `has_class`/`add_class`/`remove_class`).
- `GxmlView` — Ready-to-mount GPUI `Render` view with `.on_action(...)`, `.with_controller(...)`, `.with_image(...)`, `.with_css(...)`, `.add_stylesheet_file(...)`, and automatic `.css` hot-reload.
- `GxmlRuntime` — Embeddable runtime for custom GPUI views (`bind_host`, `drain_events`, `prepare`, `render`, `render_with`, `set_var`, `set_bool`, `register_resolver`, `set_attr`, `set_text`, `set_visible`, `register_image`, `register_widget`, `apply_css`, `add_stylesheet_file`).
- `GxmlController` / `GxmlEventContext` / `GxmlEventPayload` — Centralized event handling across buttons, inputs, toggles, sliders, selects, and tabs.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
