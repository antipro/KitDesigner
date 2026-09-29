use gpui::*;
use gpui_component::*;

mod render_engine;
mod workbench;

fn main() {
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
                        cx.new(|cx| Root::new(view, window, cx))
                    },
                )
                .expect("failed to open window");
            })
            .detach();
        });
}
