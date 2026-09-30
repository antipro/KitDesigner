use gpui::*;
use gpui_component::*;

mod render_engine;
mod workbench;

fn main() {
    let file_to_open = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                std::env::current_dir().unwrap_or_default().join(path)
            }
        });
    gpui_platform::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_component::init(cx);
            let bounds = Bounds::centered(None, size(px(1200.), px(760.)), cx);
            cx.spawn(async move |cx| {
                cx.open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        titlebar: Some(TitlebarOptions {
                            title: Some("Kit Designer".into()),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                    |window, cx| {
                        let view = cx.new(|cx| workbench::Workbench::new(window, cx));
                        if let Some(path) = file_to_open.clone() {
                            view.update(cx, |this, cx| this.open_rust_design_path(path, cx));
                        }
                        cx.new(|cx| Root::new(view, window, cx))
                    },
                )
                .expect("failed to open window");
            })
            .detach();
        });
}
