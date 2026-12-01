#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui_kit::{
    AppContext as _, Bounds, TitlebarOptions, WindowBounds, WindowOptions, application,
    open_window, px, size,
};
use kit_designer::{init, ui::Workbench};
use std::path::PathBuf;

fn main() {
    #[cfg(target_os = "macos")]
    ensure_macos_app_bundle();

    let file_to_open = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                std::env::current_dir().unwrap_or_default().join(path)
            }
        });

    if let Err(err) = kit_designer::prefs::ensure_app_dirs() {
        eprintln!("Warning: could not initialize ~/.kit-designer: {err}");
    }
    kit_designer::logger::init();

    let startup_cfg = kit_designer::prefs::load_config();
    kit_designer::logger::info(
        "config",
        &format!(
            "Loaded config (language={}, theme={}, view_mode={})",
            startup_cfg.language, startup_cfg.theme, startup_cfg.view_mode
        ),
    );

    application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            kit_designer::i18n::set_language(kit_designer::i18n::Language::from_code(
                &startup_cfg.language,
            ));
            init(cx);
            cx.activate(true);
            let bounds = Bounds::centered(None, size(px(1440.), px(900.)), cx);
            let cfg_for_win = startup_cfg.clone();
            let _ = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Kit Designer — GXML Visual Studio".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                cx,
                |window, cx| {
                    let view = cx.new(|cx| Workbench::new(window, cx));
                    let open_last = file_to_open.is_none();
                    view.update(cx, |this, cx| {
                        this.apply_startup_config(&cfg_for_win, open_last, window, cx);
                        if let Some(path) = file_to_open.clone() {
                            this.load_file_path(path, window, cx);
                        }
                        this.set_persist_config(true, cx);
                        this.save_config_if_enabled(cx);
                        #[cfg(not(debug_assertions))]
                        this.check_for_updates(false, window, cx);
                    });
                    view
                },
            );
        });
}

#[cfg(target_os = "macos")]
fn ensure_macos_app_bundle() {
    use std::os::unix::process::CommandExt as _;

    if std::env::var_os("KIT_DESIGNER_BUNDLED").is_some() {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    if exe
        .ancestors()
        .any(|p| p.extension().is_some_and(|ext| ext == "app"))
    {
        return;
    }
    let Some(exe_dir) = exe.parent() else {
        return;
    };

    let bundle_dir = exe_dir.join("Kit Designer.app");
    let Ok(bundled_exe) = kit_designer::file_assoc::prepare_macos_app_bundle(&bundle_dir, &exe)
    else {
        return;
    };

    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let _ = std::process::Command::new(&bundled_exe)
        .args(args)
        .env("KIT_DESIGNER_BUNDLED", "1")
        .env("KIT_DESIGNER_UNBUNDLED_EXE", &exe)
        .exec();
}
