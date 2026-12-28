# Changelog

All notable changes to **Kit Designer** (`kit-designer`) and the **GXML Runtime Engine** (`gxml-render`) are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [v0.13.0] - 2026-12-28

### Added

- **`gpui-kit 1.1.0` Component Features**:
  - Added multi-selection (`multiple="true"`) support on `<DataTable>`, `<List>`, and `<Tree>` in [`state.rs`](../crates/gxml-render/src/state.rs).
  - Added `selectable` attribute support on `<Label>` in [`basic.rs`](../crates/gxml-render/src/components/basic.rs), `accessibility_label` on `<DatePicker>` in [`forms.rs`](../crates/gxml-render/src/components/forms.rs), `on_reorder` (`GxmlEventPayload::Reorder { from, to }`) on `<TabBar>` in [`navigation.rs`](../crates/gxml-render/src/components/navigation.rs) & [`controller.rs`](../crates/gxml-render/src/controller.rs), and `accessibility_id` propagation across `gpui-kit 1.1.0` labelled components.

### Changed

- **Upgraded to `gpui-kit 1.1.0`**: Updated workspace, `gxml-render`, `kit-designer`, and [`examples/counter_app`](../examples/counter_app/Cargo.toml) dependencies from `gpui-kit 1.0.0` to `gpui-kit 1.1.0` (with `gpui-component 1.1.0`, `gpui-base 1.1.0`, `gpui-kit-assets 1.1.0`, and `gpui-fast 0.1.24`), and regenerated all **99** component specs in [`assets/component-properties.json`](../assets/component-properties.json) and [`assets/components/`](../assets/components).
- **Updated Spec Generator & Metadata**: Updated [`tools/generate_component_specs.py`](../tools/generate_component_specs.py), [`catalog.rs`](../crates/kit-designer/src/catalog.rs) (`available_in_1_1_0`), [`i18n.rs`](../crates/kit-designer/src/i18n.rs), [`about.gxml`](../crates/kit-designer/src/ui/about.gxml), [`docs/SKILL.md`](../docs/SKILL.md), and README documentation to target `gpui-kit 1.1.0`.

### Fixed

- **Debug Stack Usage in Style Application**: Refactored `apply_common_style` and `apply_margin` in [`style.rs`](../crates/gxml-render/src/style.rs) to mutate `StyleRefinement` via non-generic helpers and replaced iterator adapter chaining in [`render_all_children`](../crates/gxml-render/src/components/mod.rs) with a direct loop, preventing debug-build stack overflows on deeply nested layouts.

## [v0.12.0] - 2026-12-21

### Changed

- **Upgraded to `gpui-kit 1.0.0`**: Updated workspace, `gxml-render`, `kit-designer`, and [`examples/counter_app`](../examples/counter_app/Cargo.toml) dependencies from `gpui-kit 0.13.0` to `gpui-kit 1.0.0` (which moves the default backend from `gpui-pre` snapshots to official standalone `gpui 0.3.0`, alongside `gpui-component 1.0.0`, `gpui-base 1.0.0`, `gpui-kit-assets 1.0.0`, and `gpui-fast 0.1.23`), and regenerated all **99** component specs in [`assets/component-properties.json`](../assets/component-properties.json) and [`assets/components/`](../assets/components).
- **Updated Spec Generator & Metadata**: Updated [`tools/generate_component_specs.py`](../tools/generate_component_specs.py), [`catalog.rs`](../crates/kit-designer/src/catalog.rs) (`available_in_1_0_0`), [`i18n.rs`](../crates/kit-designer/src/i18n.rs), [`about.gxml`](../crates/kit-designer/src/ui/about.gxml), [`docs/SKILL.md`](../docs/SKILL.md), and README documentation to target `gpui-kit 1.0.0`.

## [v0.11.0] - 2026-12-19

### Added

- **Embedded Fallback Stylesheets**: Added `set_fallback_stylesheet` / `clear_fallback_stylesheets` on [`StylesheetManager`](../crates/gxml-render/src/css.rs) and [`GxmlRuntime`](../crates/gxml-render/src/view.rs) so external `stylesheets="..."` references can fall back to embedded CSS when running outside a local `samples/` directory without recording false file-read errors.

### Fixed

- **CSS Theming Sample in Packaged Builds**: Registered embedded `css_theming.css` and `css_theming_dark.css` fallbacks in [`Workbench::load_sample`](../crates/kit-designer/src/ui/workbench.rs) when no on-disk `samples/` folder is present, surfaced `last_css_errors()` in the workbench status bar, and updated [`samples/css_theming.gxml`](../samples/css_theming.gxml) to use `<Tag variant="success" label="Live CSS" />` instead of `<Badge />`.

## [v0.10.0] - 2026-12-14

### Added

- **Declarative Bindings & Host Event Integration**: Added `{var}` / `{prefix:key}` template interpolation (`BindingStore`, `set_var`, `set_bool`, `register_resolver`), `/alpha` custom opacity syntax on theme/accent/hex colors (e.g. `$secondary/35`), icon-only `<Button icon="..." />` rendering, `Input` lifecycle events (`on_enter`, `on_blur`, `on_focus`), and `bind_host` / `drain_events` on `GxmlRuntime` ([`binding.rs`](../crates/gxml-render/src/binding.rs), [`style.rs`](../crates/gxml-render/src/style.rs), [`state.rs`](../crates/gxml-render/src/state.rs), [`view.rs`](../crates/gxml-render/src/view.rs), [`docs/SKILL.md`](../docs/SKILL.md)).
- **`gpui-kit 0.13.0` Component Support**: Added `TitleBar::window_controls`, `Diff::horizontal_scrollbar_mode`, `Command::aria_label`, and stable `id` propagation on `Table`, `SidebarMenuItem`, and `SettingItem` across `gxml-render`, `kit-designer`, and the regenerated **99** component specs in [`assets/component-properties.json`](../assets/component-properties.json) and [`assets/components/`](../assets/components).

### Changed

- **Upgraded to `gpui-kit 0.13.0`**: Updated workspace, `gxml-render`, `kit-designer`, and [`examples/counter_app`](../examples/counter_app/Cargo.toml) dependencies to `gpui-kit 0.13.0` (with `gpui-pre 0.3.16`, `gpui-fast 0.1.22`, and `taffy 0.16.1`), and adapted `open_window` callers across `kit-designer`, async PNG export (`export.rs` / `ui/workbench.rs`), `examples/counter_app`, and documentation to the async `Task`-based `open_window` API.
- **Declarative Preferences UI**: Refactored the Preferences window body to render via [`prefs.gxml`](../crates/kit-designer/src/ui/prefs.gxml) using declarative bindings ([`ui/prefs.rs`](../crates/kit-designer/src/ui/prefs.rs)).

### Fixed

- **Responsive Canvas Stage Sizing**: Avoided wrapping `ViewportPreset::Responsive` artboards in `.overflow_scrollbar()` so `size_full()` artboards continue to fill the canvas stage properly under `gpui-component 0.13.0` `ScrollbarAxis::Both` layout changes ([`ui/canvas.rs`](../crates/kit-designer/src/ui/canvas.rs)).
- **Example Counter App Test**: Updated `examples/counter_app` test `ElementId` lookups to match standalone GXML `id` naming ([`examples/counter_app/src/main.rs`](../examples/counter_app/src/main.rs)).

## [v0.9.0] - 2026-12-07

### Added

- **External CSS Stylesheets & Runtime Hot-Reload**: Added JavaFX-style external `.css` stylesheet loading via `stylesheets="..."` and `class="..."` / `id="..."` selectors with specificity/cascade resolution, `!important`, runtime APIs (`add_stylesheet_file`, `remove_stylesheet_file`, `apply_css`, `append_css`, `set_stylesheet`), and automatic file-watcher hot-reload ([`css.rs`](../crates/gxml-render/src/css.rs), [`view.rs`](../crates/gxml-render/src/view.rs), [`ui/workbench.rs`](../crates/kit-designer/src/ui/workbench.rs), [`samples/css_theming.gxml`](../samples/css_theming.gxml)).
- **Visibility Control, In-Memory Images & Programmatic Setters**: Added `visible` / `hidden` / `display: none` node visibility filtering without flex gaps, `mem://` in-memory image registration (`register_image` / `with_image`), stable `ElementId` generation from GXML `id` attributes in standalone mode, and `set_attr` / `set_text` / `set_visible` helpers on `GxmlRuntime` ([`ast.rs`](../crates/gxml-render/src/ast.rs), [`lib.rs`](../crates/gxml-render/src/lib.rs), [`components/layout.rs`](../crates/gxml-render/src/components/layout.rs)).
- **`gpui-kit 0.12.0` Component Support**: Added `LiveRegion` (`text`, `assertive`), `SettingSection` inside `Settings`, `Switch::label_side`, `Kbd::label`, and `Diff::sticky_header` across `gxml-render`, `kit-designer`, and the regenerated **99** component specs in [`assets/component-properties.json`](../assets/component-properties.json) and [`assets/components/`](../assets/components).

### Changed

- **Upgraded to `gpui-kit 0.12.0`**: Updated workspace, `gxml-render`, `kit-designer`, and [`examples/counter_app`](../examples/counter_app/Cargo.toml) dependencies to `gpui-kit 0.12.0` (and switched dev-profile optimization from `rustybuzz` to `harfrust` in [`Cargo.toml`](../Cargo.toml) for `resvg 0.49.0`).
- **Declarative About UI**: Refactored the About dialog and window body to render via [`about.gxml`](../crates/kit-designer/src/ui/about.gxml) ([`ui/about.rs`](../crates/kit-designer/src/ui/about.rs)).

### Fixed

- **Theme Toggle Click Handling**: Prevented `TitleBar` window drag from intercepting theme toggle button clicks ([`ui/workbench.rs`](../crates/kit-designer/src/ui/workbench.rs)).
- **Updater Asset Filtering**: Skipped GitHub release tags without published release assets when checking for updates ([`upgrade.rs`](../crates/kit-designer/src/upgrade.rs)).
- **Windows File Association**: Switched Windows `.gxml` file association registration to `winreg` and `SHChangeNotify` ([`file_assoc.rs`](../crates/kit-designer/src/file_assoc.rs)).

## [v0.8.0] - 2026-12-04

### Added

- **Canvas Drag-and-Drop Visual Indicators**: Added a dotted target container highlight, target container label, and directional insertion caret (horizontal or vertical depending on container layout, such as `Toolbar`) during drag-and-drop on the Design canvas ([`decorator.rs`](../crates/kit-designer/src/decorator.rs)).
- **`.gxml` File Association Icons**: Added `.gxml` document icons (`GxmlDocument.icns`, `GxmlDocument.ico`, `GxmlDocument.png`, `gxml-file.svg`, and Linux hicolor/scalable mimetype icons) and wired them into [`packaging/macos/Info.plist`](../packaging/macos/Info.plist), [`file_assoc.rs`](../crates/kit-designer/src/file_assoc.rs), [`build.rs`](../crates/kit-designer/build.rs), [`crates/kit-designer/Cargo.toml`](../crates/kit-designer/Cargo.toml), and [`.github/workflows/release.yml`](../.github/workflows/release.yml).
- **Component Properties & Specs**: Expanded component property schemas and rendering support for `ColorPicker`, `AlertDialog`, `Attachment`, and `Settings` (`SettingPage`, `SettingGroup`, `SettingItem`) across [`assets/component-properties.json`](../assets/component-properties.json), [`catalog.rs`](../crates/kit-designer/src/catalog.rs), and `gxml-render`.
- **Keyboard Delete & Searchable Radius Combobox**: Added `Delete` key support for removing selected nodes ([`lib.rs`](../crates/kit-designer/src/lib.rs), [`ui/workbench.rs`](../crates/kit-designer/src/ui/workbench.rs)) and updated the `Radius` field in the Inspector Style tab to use a searchable `Combobox` ([`ui/inspector.rs`](../crates/kit-designer/src/ui/inspector.rs)).

### Changed

- **Modal Preferences Dialog**: Converted the Preferences window into a modal dialog ([`ui/prefs.rs`](../crates/kit-designer/src/ui/prefs.rs), [`ui/workbench.rs`](../crates/kit-designer/src/ui/workbench.rs)).
- **Dashboard Sample & Skill Docs**: Updated [`samples/dashboard.gxml`](../samples/dashboard.gxml) and [`docs/SKILL.md`](../docs/SKILL.md) to use `AreaChart`.

### Fixed

- **TitleBar Close Behavior on Canvas**: Prevented `TitleBar` close action inside GXML from closing the host Kit Designer window ([`navigation.rs`](../crates/gxml-render/src/components/navigation.rs), [`view.rs`](../crates/gxml-render/src/view.rs), [`lib.rs`](../crates/kit-designer/src/lib.rs), [`ui/workbench.rs`](../crates/kit-designer/src/ui/workbench.rs)).

## [v0.7.0] - 2026-12-02

### Added

- **Separate Chart Components**: Split `Chart` into dedicated **`LineChart`**, **`BarChart`**, **`AreaChart`**, and **`PieChart`** components in [`assets/component-properties.json`](../assets/component-properties.json) and [`catalog.rs`](../crates/kit-designer/src/catalog.rs), each with per-type properties in the Inspector and full rendering support in [`data.rs`](../crates/gxml-render/src/components/data.rs) (`curve`, `dot`, `x_axis`, `y_axis`, `grid`, `grid_dashed`, `tick_margin`, `fill`, `label_axis`, `value_axis`, `padding_inner`, `padding_outer`, `min_length`, `inner_radius`, `outer_radius`, `pad_angle`, `label_gap`, `interactive`).

### Changed

- **Rate-Limit-Free Update Checking**: Switched [`upgrade.rs`](../crates/kit-designer/src/upgrade.rs) from `api.github.com` (60 req/hr unauthenticated limit) to GitHub's `releases.atom` feed paired with `releases/expanded_assets/<tag>`.
- **Documentation**: Renamed `AGENT.md` to [`AGENTS.md`](../AGENTS.md).

### Fixed

- **Update Dialog & Check Coordination**: Unified update check state between [`ui/about.rs`](../crates/kit-designer/src/ui/about.rs) and [`ui/workbench.rs`](../crates/kit-designer/src/ui/workbench.rs) so background and manual update checks no longer conflict or stack duplicate dialogs, and hardened the upgrade modal with `.keyboard(!is_downloading)` and `on_close` state tracking.

## [v0.6.0] - 2026-12-02

### Added

- **XML Editor Auto-Completion**: Added GXML tag/property auto-completion and caret-in-quotes placement in the XML editor ([`ui/xml_editor.rs`](../crates/kit-designer/src/ui/xml_editor.rs), [`ui/workbench.rs`](../crates/kit-designer/src/ui/workbench.rs)).
- **Searchable Inspector Comboboxes**: Updated `font_weight` and `font_family` fields in the Inspector to use searchable `Combobox` dropdowns ([`ui/inspector.rs`](../crates/kit-designer/src/ui/inspector.rs)).

### Changed

- **Startup & Modal Dialogs**: Changed startup to open with a blank document and made the About and Update dialogs modal ([`lib.rs`](../crates/kit-designer/src/lib.rs), [`ui/about.rs`](../crates/kit-designer/src/ui/about.rs), [`ui/workbench.rs`](../crates/kit-designer/src/ui/workbench.rs)).
- **Outline, Sub-Component Inspector & macOS Quit**: Improved document outline collapse/selection sync, sub-component inspector editing, and macOS quit behavior ([`ui/hierarchy.rs`](../crates/kit-designer/src/ui/hierarchy.rs), [`ui/inspector.rs`](../crates/kit-designer/src/ui/inspector.rs), [`ui/workbench.rs`](../crates/kit-designer/src/ui/workbench.rs), [`document.rs`](../crates/kit-designer/src/document.rs)).
- **Dev Build Profile**: Limited dev profile debuginfo to `"limited"`, stripped dependency debuginfo, and enabled `opt-level = 3` for `resvg`, `rustybuzz`, and `taffy` in [`Cargo.toml`](../Cargo.toml).

### Fixed

- **Accordion Collapse**: Persisted `Accordion` toggle state in `gxml-render` so accordion items can collapse properly ([`components/navigation.rs`](../crates/gxml-render/src/components/navigation.rs), [`lib.rs`](../crates/gxml-render/src/lib.rs)).
- **Inspector Child Deletion**: Preserved parent selection when deleting a child option in the Inspector ([`lib.rs`](../crates/kit-designer/src/lib.rs), [`ui/workbench.rs`](../crates/kit-designer/src/ui/workbench.rs)).
- **Updater Crash**: Fixed upgrade `Root` re-entrancy crash when checking/applying updates ([`lib.rs`](../crates/kit-designer/src/lib.rs), [`ui/workbench.rs`](../crates/kit-designer/src/ui/workbench.rs)).

## [v0.5.0] - 2026-12-01

### Fixed

- Synced workspace `Cargo.toml` version (`0.5.0`) with release tags and added automatic `Cargo.toml` version syncing in [`.github/workflows/release.yml`](../.github/workflows/release.yml) so the About window and in-app updater always match the installed package version.
- Updated [`.github/workflows/release.yml`](../.github/workflows/release.yml) to extract release notes directly from `docs/CHANGELOG.md` instead of falling back to commit-only notes.
- Updated [`AGENT.md`](../AGENT.md) to require bumping `[workspace.package] version` in `Cargo.toml` alongside `docs/CHANGELOG.md` before tagging.

## [v0.4.0] - 2026-12-01

### Added

- **GXML Agent Skill & CLI Validator**
  - Added [`docs/SKILL.md`](../docs/SKILL.md) documenting the GXML (`<Gxml version="1">`) specification, canonical component tags & aliases, layout/style attributes, `$theme` color tokens, event bindings, and validation workflow.
  - Added headless `--check <file.gxml>` CLI flag to `kit-designer` ([`check.rs`](../crates/kit-designer/src/check.rs), [`main.rs`](../crates/kit-designer/src/main.rs)) for validating XML syntax, known component/sub-tag names, duplicate `id` attributes, and child-element structure without opening a GUI window.
- **Installer Skill Integration**
  - Updated the Windows `.msi` installer ([`packaging/wix/main.wxs`](../packaging/wix/main.wxs)) and Linux `.deb` / `.rpm` packages ([`packaging/linux/postinst`](../packaging/linux/postinst), [`crates/kit-designer/Cargo.toml`](../crates/kit-designer/Cargo.toml)) to install `SKILL.md` to `~/.agents/skills/gxml/SKILL.md`.
- **Documentation & Crates.io**
  - Published `gxml-render` `v0.3.0` to crates.io.
  - Added desktop studio screenshot ([`kit-designer-screenshot.jpg`](../assets/images/kit-designer-screenshot.jpg)) and animated workflow diagram ([`gxml-workflow.svg`](../assets/images/gxml-workflow.svg)) to [`README.md`](../README.md).

### Fixed

- Synced workspace `Cargo.toml` version with release tags so the About window and in-app updater report the exact installed version, and updated [`.github/workflows/release.yml`](../.github/workflows/release.yml) to extract release notes directly from `docs/CHANGELOG.md`.

## [v0.3.0] - 2026-12-01

### Fixed

- Fixed WiX v5 MSI installer build errors (`WIX0274` nested `<Shortcut>` under `<File>`, `WIX5436` deprecated `<DirectoryRef Id="DesktopFolder">`) in [`packaging/wix/main.wxs`](../packaging/wix/main.wxs) for Windows `x64` and `arm64` releases.

### Removed

- Removed `.github/workflows/ci.yml` and the CI badge from [`README.md`](../README.md).

## [v0.2.0] - 2026-12-01

### Added

- **Cross-Platform Release Packaging & CI**
  - Added [`.github/workflows/release.yml`](../.github/workflows/release.yml) to build and publish **macOS** Universal `.dmg` (`arm64` + `x86_64`), **Windows** `x64` & `arm64` (`.msi` WiX installer + standalone `.exe`), and **Linux** `x64` & `arm64` (`.deb` + `.rpm`) with `SHA256SUMS.txt`.
  - Added [`packaging/macos/Info.plist`](../packaging/macos/Info.plist), [`packaging/wix/main.wxs`](../packaging/wix/main.wxs), [`packaging/wix/license.rtf`](../packaging/wix/license.rtf), [`packaging/linux/kit-designer.desktop`](../packaging/linux/kit-designer.desktop), and `cargo-deb` / `cargo-generate-rpm` metadata in [`crates/kit-designer/Cargo.toml`](../crates/kit-designer/Cargo.toml).
  - Added CI status badge to [`README.md`](../README.md) and [`AGENT.md`](../AGENT.md) release checklist.
- **In-App Upgrade Checker & Installer**
  - Added [`upgrade.rs`](../crates/kit-designer/src/upgrade.rs) for checking GitHub Releases, comparing semver/prerelease tags, selecting OS + architecture-specific installers, streaming downloads with progress tracking, and launching native installers.
  - Added **Check for Updates** button in the About window ([`ui/about.rs`](../crates/kit-designer/src/ui/about.rs)), update dialog in [`ui/workbench.rs`](../crates/kit-designer/src/ui/workbench.rs), and production-only (`not(debug_assertions)`) background update check on startup ([`main.rs`](../crates/kit-designer/src/main.rs)).
- **Collapsible Workbench Panels**
  - Added collapse/expand buttons for Library ([`ui/palette.rs`](../crates/kit-designer/src/ui/palette.rs)), Document Hierarchy Outline ([`ui/hierarchy.rs`](../crates/kit-designer/src/ui/hierarchy.rs)), and Property Panel ([`ui/inspector.rs`](../crates/kit-designer/src/ui/inspector.rs)), shrinking to compact headers or 36px side rails and persisting state in `~/.kit-designer/config.properties` ([`prefs.rs`](../crates/kit-designer/src/prefs.rs)).

### Changed

- Updated About window website link to `https://github.com/antipro/KitDesigner` ([`ui/about.rs`](../crates/kit-designer/src/ui/about.rs)).
- Redesigned [Login Form](../samples/login_form.gxml) sample with a modern card layout, lock icon badge, primary/outline action buttons, and SSO/2FA footer.

### Fixed

- Suppressed the Windows console window on release builds via `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` in [`main.rs`](../crates/kit-designer/src/main.rs).
- Fixed Design vs Preview layout parity for `flex_1` containers (such as `ide_split_main` and `file_tree` in [IDE Workbench](../samples/ide_workbench.gxml)) by using column-flex wrappers and `apply_inner_sizing` in [`decorator.rs`](../crates/kit-designer/src/decorator.rs).

## [v0.1.0] - 2026-12-01

> [!NOTE]
> Major workspace restructuring migrating the codebase from a single-crate prototype on `gpui-kit 0.10.0` to a modular multi-crate Rust workspace on **`gpui-kit 0.11.0`** (`edition = "2024"`, Rust `1.100.0`).

### Added

- **Workspace Architecture & Standalone Example**
  - Split project into [`crates/gxml-render`](../crates/gxml-render/Cargo.toml) (`gxml_render`) and [`crates/kit-designer`](../crates/kit-designer/Cargo.toml) (`kit_designer`), pinned via [`rust-toolchain.toml`](../rust-toolchain.toml) (`1.100.0`).
  - Added standalone example project [`examples/counter_app`](../examples/counter_app/Cargo.toml) demonstrating `gxml-render` + `GxmlController` action bindings against [`ui/counter.gxml`](../examples/counter_app/ui/counter.gxml).
- **Preferences, Persistence & Logging**
  - Added dedicated Preferences window ([`ui/prefs.rs`](../crates/kit-designer/src/ui/prefs.rs)) and About window ([`ui/about.rs`](../crates/kit-designer/src/ui/about.rs)).
  - Added cross-platform `.gxml` default-application registration ([`file_assoc.rs`](../crates/kit-designer/src/file_assoc.rs)) supporting macOS LaunchServices, Windows `HKCU` Registry, and Linux XDG MIME / `.desktop` entries.
  - Added persistent configuration & logs under `~/.kit-designer/` (`~/.kit-designer/config.properties` with legacy `prefs.json` migration in [`prefs.rs`](../crates/kit-designer/src/prefs.rs), and UTC timestamped logs in `~/.kit-designer/logs/kit-designer.log` via [`logger.rs`](../crates/kit-designer/src/logger.rs)).
- **13-Language Localization (`i18n`)**
  - Added runtime locale switching across 13 languages ([`i18n.rs`](../crates/kit-designer/src/i18n.rs)):
    `English`, `Français`, `Deutsch`, `Español`, `Italiano`, `Português`, `Русский`, `العربية`, `Türkçe`, `日本語`, `한국어`, `简体中文`, and `繁體中文` (`zh-TW`, including Traditional Chinese alias matching).
- **Open Recent Dropdown & History Limit**
  - Turned toolbar **Open** into a split `DropdownButton` ([`workbench.rs`](../crates/kit-designer/src/ui/workbench.rs)) with recent `.gxml` files, **Open File…**, and **Clear Recent Files**, while preserving one-click Open.
  - Added configurable recent-files limit (`0–50`, default `10`) in Preferences, synced live to the Open menu and stored as `recent_files_limit` / `recent_file.*` in `config.properties`.
- **Designer Workflow Productivity Tools**
  - Added schema-aware **Copy Style/Props** & **Paste Matched** buttons in the Inspector header ([`catalog.rs`](../crates/kit-designer/src/catalog.rs), [`inspector.rs`](../crates/kit-designer/src/ui/inspector.rs)) to copy properties, layout, and styles across matching target attributes.
  - Added right-click context menus (`Duplicate`, `Wrap in VStack/HStack/GroupBox`, `Move Up/Down`, `Delete`) on both the Workbench Canvas ([`decorator.rs`](../crates/kit-designer/src/decorator.rs)) and Document Hierarchy Outline ([`hierarchy.rs`](../crates/kit-designer/src/ui/hierarchy.rs)).
- **Extended GXML Color Tokens & Multi-Color Charts**
  - Added named accent tokens (`$indigo`, `$violet`, `$purple`, `$emerald`, `$teal`, `$amber`, `$orange`, `$rose`, `$pink`, `$sky`, `$slate`), theme chart tokens (`$chart_1`–`$chart_5`), and light/dark-safe `*_tint`, `*_soft`, and `*_border` modifiers ([`style.rs`](../crates/gxml-render/src/style.rs)).
  - Added multi-color bar/slice rendering and explicit `color` overrides for `BarChart`, `PieChart`, `AreaChart`, and `LineChart` ([`data.rs`](../crates/gxml-render/src/components/data.rs)).
  - Added `ButtonCustomVariant` tinting for `Button` `color` props and initial color swatch support (`value` / `color`) for `ColorPicker` ([`basic.rs`](../crates/gxml-render/src/components/basic.rs), [`state.rs`](../crates/gxml-render/src/state.rs)).
- **Sample Gallery & CI**
  - Added 10 curated GXML sample layouts under [`samples/`](../samples).
  - Added multi-OS GitHub Actions workflow ([`.github/workflows/ci.yml`](../.github/workflows/ci.yml)) running tests and builds on `macos-latest`, `ubuntu-latest`, and `windows-latest`.
- **Cross-Platform Application Icons**
  - Designed and packaged Kit Designer app icons in [`assets/icons/`](../assets/icons): macOS `.icns` ([`KitDesigner.icns`](../assets/icons/KitDesigner.icns)), Windows multi-resolution `.ico` ([`KitDesigner.ico`](../assets/icons/KitDesigner.ico)), Linux XDG `hicolor` PNG/SVG theme icons ([`hicolor/`](../assets/icons/hicolor)), and [`KitDesigner.png`](../assets/icons/KitDesigner.png).
  - Wired `KitDesigner.icns` into macOS bundle metadata ([`build.rs`](../crates/kit-designer/build.rs) & [`file_assoc.rs`](../crates/kit-designer/src/file_assoc.rs)), `KitDesigner.ico` + PE metadata into Windows binaries via `winresource`, XDG `hicolor` app & MIME icons on Linux, and the embedded icon in the About dialog ([`ui/about.rs`](../crates/kit-designer/src/ui/about.rs)) and [`README.md`](../README.md).
- **Apache License 2.0 & `gxml-render` Crate Release Metadata**
  - Added canonical Apache License 2.0 files ([`LICENSE`](../LICENSE), [`crates/gxml-render/LICENSE`](../crates/gxml-render/LICENSE)), [`crates/gxml-render/README.md`](../crates/gxml-render/README.md), and `crates.io` package metadata on [`gxml-render`](../crates/gxml-render/Cargo.toml).

### Changed

- Standardized official display naming to **Kit Designer** across window titles, macOS system menu bar (`Kit Designer.app` bundle wrapper via [`main.rs`](../crates/kit-designer/src/main.rs) & [`build.rs`](../crates/kit-designer/build.rs)), About dialog, logs, OS file-association manifests, and [`README.md`](../README.md).
- Upgraded component metadata catalog ([`assets/component-properties.json`](../assets/component-properties.json) & [`assets/components/`](../assets/components)) and [`tools/generate_component_specs.py`](../tools/generate_component_specs.py) to cover all **91** `gpui-kit 0.11.0` components.
- Refreshed all 10 sample templates in [`samples/`](../samples) with theme-adaptive color accents, semantic button variants, multi-color charts, and valid `gpui-kit` icon names.
- Expanded Preferences window bounds (`540×630`) and `Select` `menu_max_h(400px)` so all 13 language options render without bottom clipping.

### Fixed

- Fixed broken HTTP 404 documentation URLs in `assets/component-properties.json` across `VStack`, `HStack`, `Root`, `ButtonIcon`, `DatePicker`, `TimeField`, `Calendar`, and `Image` specs (`91/91` verified).
- Fixed macOS top application menu bar items (`About Kit Designer`, `Preferences…`, `Services`, `Quit Kit Designer`) via global action handlers and `AppWindowRegistry`, and resolved launch-time `Kit Designer` macOS menu bar branding.
- Fixed `GridLayout` 3-column auto-flow and sizing so cards flow cleanly side-by-side without vertical overlap in [Kanban Project Grid](../samples/project_kanban_grid.gxml).
- Fixed missing `<SidebarHeader>`, `<SidebarGroup>`, `<SidebarMenu>`, `<SidebarMenuItem>`, and `<SidebarFooter>` support causing `"Unknown GXML tag"` errors in [AI Chat Studio](../samples/ai_chat_workspace.gxml), as well as `<InputGroupAddon>` / `<InputGroupText>` handling in [Onboarding Wizard](../samples/onboarding_wizard.gxml).
- Added `.min_w_0()`, `.min_h_0()`, and `.overflow_hidden()` constraints on `ResizablePanel`, `TabBar`, `DataTable`, and `flex_1` containers, and redesigned [CRM Directory](../samples/crm_directory.gxml) to eliminate right-edge overflow and clipping at `1280×800`.
- Fixed `<List>` row text wrapping/overlapping across fixed-height virtualized rows by truncating single-line item titles/subtitles in [`delegates.rs`](../crates/gxml-render/src/delegates.rs), sizing subtitle-bearing lists accurately in [`state.rs`](../crates/gxml-render/src/state.rs), adding `fixed="true"` + flex-column sizing to `<Resizable>` / `<ResizablePanel>` in [`layout.rs`](../crates/gxml-render/src/components/layout.rs), and widening the Accounts sidebar & search input constraints in [CRM Directory](../samples/crm_directory.gxml).
- Fixed re-entrant GPUI entity borrow when opening Preferences directly from the Workbench toolbar.

### Testing

- Added 9 tests in [`crates/gxml-render/src/lib.rs`](../crates/gxml-render/src/lib.rs) covering parsing, serialization, event dispatch, 3-column grid flow, zero unknown tags across samples, and icon/color token resolution across all 10 samples.
- Added 24 headless GPUI and unit tests in [`crates/kit-designer/src/lib.rs`](../crates/kit-designer/src/lib.rs) covering catalog schemas, tree mutations, undo/redo, copy/paste matched attrs, canvas & outline context menus, Preferences/About windows, 13-language switching, Open Recent dropdown & limits, macOS app bundle generation, and sample layout geometry.

[Unreleased]: https://github.com/antipro/KitDesigner/compare/v0.3.0...HEAD
[v0.3.0]: https://github.com/antipro/KitDesigner/compare/v0.2.0...v0.3.0
[v0.2.0]: https://github.com/antipro/KitDesigner/compare/v0.1.0...v0.2.0
[v0.1.0]: https://github.com/antipro/KitDesigner/compare/73a40ff...v0.1.0
