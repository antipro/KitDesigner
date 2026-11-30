# gxml-render

GXML (GPUI Markup XML) declarative UI parser, serializer, retained component state store, controller/event dispatcher, and live widget renderer built for [`gpui-kit`](https://crates.io/crates/gpui-kit) **0.11.0**.

## Quick Start

```rust
use gxml_render::GxmlView;
use gpui_kit::{AppContext as _, WindowOptions, application, init, open_window};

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
            let _ = open_window(WindowOptions::default(), cx, |_, cx| {
                let view = GxmlView::from_str(xml)
                    .expect("valid GXML")
                    .on_action("handle_sign_in", |event, _window, _cx| {
                        let email = event.attr("email_input", "value").unwrap_or("");
                        println!("Sign in requested for {email}");
                        event.set_attr("submit_btn", "label", "Signing in...");
                    });
                cx.new(|_| view)
            });
        });
}
```

## Main APIs

- `GxmlDocument` / `GxmlNode` — Parse and serialize `.gxml` documents (`from_str`, `from_file`, `to_xml_string`).
- `GxmlView` — Ready-to-mount GPUI `Render` view with `.on_action(...)` and `.with_controller(...)`.
- `GxmlRuntime` — Embeddable runtime for custom GPUI views (`prepare`, `render`, `render_with`, `register_widget`).
- `GxmlController` / `GxmlEventContext` / `GxmlEventPayload` — Centralized event handling across buttons, inputs, toggles, sliders, selects, and tabs.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
