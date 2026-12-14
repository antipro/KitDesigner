<p align="left">
  <img src="assets/icons/KitDesigner.png" alt="Kit Designer icon" width="72" />
</p>

# Kit Designer

GXML runtime render engine and SceneBuilder-style visual UI designer built for [`gpui-kit`](https://crates.io/crates/gpui-kit) **0.13.0**.

<p align="center">
  <img src="assets/images/kit-designer-screenshot.jpg" alt="Kit Designer visual UI studio" width="900" />
</p>

## How It Works: Draw, Save, and Use in Your Project

<p align="center">
  <img src="assets/images/gxml-workflow.svg" alt="Workflow: Draw UI in Kit Designer, save to .gxml, and embed in your GPUI Rust project" width="900" />
</p>

1. **Draw UI** — Drag and arrange `gpui-kit` components in **Kit Designer** with live layout, theme tokens, and inspector editing.
2. **Save to `.gxml`** — Save your layout to a declarative `.gxml` file (for example, `ui/counter.gxml`).
3. **Use in Project** — Load the saved `.gxml` file in your Rust application via [`gxml-render`](crates/gxml-render/Cargo.toml) (`GxmlView::from_str(include_str!("../ui/counter.gxml"))` or `GxmlView::from_file(...)`) and bind interactive handlers.

## Workspace Crates

- [`crates/gxml-render`](crates/gxml-render/Cargo.toml) (`gxml_render`) — Standalone GXML (GPUI Markup XML) parser, serializer, retained `gpui_component` state store, controller/event dispatcher, and live `gpui-kit 0.13.0` widget renderer covering all **99** components in `assets/components/`. Designed to be embedded in any GPUI application without pulling in designer tooling.
- [`crates/kit-designer`](crates/kit-designer/Cargo.toml) (`kit_designer`) — Desktop visual UI studio with a searchable component palette, interactive outline hierarchy tree, drag-and-drop and canvas resize handles, Design / Live Preview / Split / XML Source modes, a multi-tab Inspector (`Props`, `Layout`, `Style`, `Docs`), Undo/Redo, sample templates, and Light/Dark theme switching.

## Embedding `gxml-render` in Your App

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

You can also embed `GxmlRuntime` directly inside an existing GPUI view, update nodes programmatically (`set_attr`, `set_text`, `set_visible`), register in-memory images (`register_image` / `with_image` with `<Image src="mem://key" />`), implement `GxmlController` for centralized event handling (`Click`, `Bool`, `Text`, `Index`, `Slider`, `Select`), or register custom widget tags via `GxmlRuntime::register_widget`.

## External CSS Stylesheets & Runtime Theming

GXML supports JavaFX-style external `.css` stylesheets via `stylesheets="..."` and `class="..."` / `id="..."` selectors with automatic hot-reload:

```xml
<Gxml version="1" stylesheets="css_theming.css">
  <VStack id="root" class="page-header">
    <Button id="featured_btn" class="cta-primary" label="Apply Theme" />
  </VStack>
</Gxml>
```

- **Selectors**: `#id`, `.class`, `Tag`, `:root`, compound (`Button.cta-primary`), child (`>`), descendant (` `), and `!important`.
- **Runtime theme switching**:
  ```rust
  view.remove_stylesheet_file("css_theming.css", cx);
  view.add_stylesheet_file("css_theming_dark.css", cx);
  // Or inject/append CSS strings directly:
  view.append_css("#featured-card { border-color: #38bdf8; }", cx);
  ```
- See [`docs/SKILL.md`](docs/SKILL.md) for the full CSS specification and [`samples/css_theming.gxml`](samples/css_theming.gxml) for a live example.

## Running the Visual Designer

```sh
cargo run -p kit-designer
# Or open an existing .gxml file directly:
cargo run -p kit-designer -- samples/dashboard.gxml
```

> Note: [`rust-toolchain.toml`](rust-toolchain.toml) pins Rust `1.100.0` via `rustup`. If a standalone `cargo` (such as Homebrew's `/opt/homebrew/bin/cargo`) precedes rustup shims in your `PATH`, put rustup's `bin` directory first (`export PATH="/opt/homebrew/opt/rustup/bin:$PATH"`) or run via `rustup run 1.100.0 cargo ...`.

## Standalone Example Project

See [`examples/counter_app`](examples/counter_app/Cargo.toml) for a complete standalone Cargo binary project that embeds `gxml-render` and binds interactive `GxmlController` events to [`ui/counter.gxml`](examples/counter_app/ui/counter.gxml):

```sh
cargo run --manifest-path examples/counter_app/Cargo.toml
```

## Sample GXML Layouts

- [`samples/login_form.gxml`](samples/login_form.gxml)
- [`samples/dashboard.gxml`](samples/dashboard.gxml)
- [`samples/settings_panel.gxml`](samples/settings_panel.gxml)
- [`samples/ide_workbench.gxml`](samples/ide_workbench.gxml)
- [`samples/ai_chat_workspace.gxml`](samples/ai_chat_workspace.gxml)
- [`samples/onboarding_wizard.gxml`](samples/onboarding_wizard.gxml)
- [`samples/project_kanban_grid.gxml`](samples/project_kanban_grid.gxml)
- [`samples/ecommerce_catalog.gxml`](samples/ecommerce_catalog.gxml)
- [`samples/crm_directory.gxml`](samples/crm_directory.gxml)
- [`samples/analytics_suite.gxml`](samples/analytics_suite.gxml)
- [`samples/css_theming.gxml`](samples/css_theming.gxml) (with [`css_theming.css`](samples/css_theming.css) & [`css_theming_dark.css`](samples/css_theming_dark.css))

## Component Specs & Assets

Component schemas and `gpui-kit 0.13.0` documentation metadata live in [`assets/component-properties.json`](assets/component-properties.json) and [`assets/components/`](assets/components). Regenerate them from the installed Cargo registry crates with:

```sh
python3 tools/generate_component_specs.py
```

## Testing

```sh
cargo test --workspace
```

See [docs/CHANGELOG.md](docs/CHANGELOG.md) for the full release history and recent changes.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
