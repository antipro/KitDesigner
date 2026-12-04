use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssocStatus {
    Registered(String),
    NotRegistered,
}

impl AssocStatus {
    pub fn is_registered(&self) -> bool {
        matches!(self, Self::Registered(_))
    }
}

pub fn platform_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "macOS (LaunchServices)"
    } else if cfg!(target_os = "windows") {
        "Windows (HKCU Registry)"
    } else {
        "Linux (XDG MIME / Desktop Entry)"
    }
}

pub fn current_exe_path() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("Failed to resolve executable path: {e}"))
}

// ---------------------------------------------------------------------------
// Cross-platform registration payload generators (pure, unit-tested on all OS)
// ---------------------------------------------------------------------------

pub fn macos_wrapper_plist(exe: &Path) -> String {
    let exe_name = exe
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("kit-designer");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key>
  <string>com.kitdesigner.app</string>
  <key>CFBundleName</key>
  <string>Kit Designer</string>
  <key>CFBundleDisplayName</key>
  <string>Kit Designer</string>
  <key>CFBundleExecutable</key>
  <string>{exe_name}</string>
  <key>CFBundleIconFile</key>
  <string>KitDesigner</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleVersion</key>
  <string>0.1.0</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key>
      <string>GXML UI Document</string>
      <key>CFBundleTypeRole</key>
      <string>Editor</string>
      <key>CFBundleTypeIconFile</key>
      <string>GxmlDocument</string>
      <key>LSHandlerRank</key>
      <string>Owner</string>
      <key>CFBundleTypeExtensions</key>
      <array>
        <string>gxml</string>
      </array>
      <key>LSItemContentTypes</key>
      <array>
        <string>com.kitdesigner.gxml</string>
      </array>
    </dict>
  </array>
  <key>UTExportedTypeDeclarations</key>
  <array>
    <dict>
      <key>UTTypeIdentifier</key>
      <string>com.kitdesigner.gxml</string>
      <key>UTTypeDescription</key>
      <string>GXML UI Markup Document</string>
      <key>UTTypeConformsTo</key>
      <array>
        <string>public.xml</string>
        <string>public.text</string>
      </array>
      <key>UTTypeTagSpecification</key>
      <dict>
        <key>public.filename-extension</key>
        <array>
          <string>gxml</string>
        </array>
      </dict>
    </dict>
  </array>
</dict>
</plist>
"#
    )
}

#[cfg(unix)]
const MACOS_ICON_ICNS: &[u8] = include_bytes!("../../../assets/icons/KitDesigner.icns");
#[cfg(unix)]
const MACOS_GXML_ICON_ICNS: &[u8] = include_bytes!("../../../assets/icons/GxmlDocument.icns");

#[cfg(unix)]
fn write_macos_bundle_icon(contents_dir: &Path) -> Result<(), String> {
    let resources_dir = contents_dir.join("Resources");
    std::fs::create_dir_all(&resources_dir)
        .map_err(|e| format!("Failed to create app bundle Resources directory: {e}"))?;
    for (filename, bytes) in [
        ("KitDesigner.icns", MACOS_ICON_ICNS),
        ("GxmlDocument.icns", MACOS_GXML_ICON_ICNS),
    ] {
        let icon_path = resources_dir.join(filename);
        if std::fs::read(&icon_path).ok().as_deref() != Some(bytes) {
            std::fs::write(&icon_path, bytes)
                .map_err(|e| format!("Failed to write {filename}: {e}"))?;
        }
    }
    Ok(())
}

#[cfg(unix)]
pub fn prepare_macos_app_bundle(bundle_dir: &Path, exe: &Path) -> Result<PathBuf, String> {
    use std::os::unix::fs::PermissionsExt as _;

    let exe_name = exe
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("kit-designer");
    let contents_dir = bundle_dir.join("Contents");
    let macos_dir = contents_dir.join("MacOS");
    std::fs::create_dir_all(&macos_dir)
        .map_err(|e| format!("Failed to create app bundle directory: {e}"))?;

    let plist_path = contents_dir.join("Info.plist");
    let plist_content = macos_wrapper_plist(exe);
    if std::fs::read_to_string(&plist_path).ok().as_deref() != Some(plist_content.as_str()) {
        std::fs::write(&plist_path, plist_content)
            .map_err(|e| format!("Failed to write Info.plist: {e}"))?;
    }
    write_macos_bundle_icon(&contents_dir)?;

    let bundled_exe = macos_dir.join(exe_name);
    let _ = std::fs::remove_file(&bundled_exe);
    if std::fs::hard_link(exe, &bundled_exe).is_err() {
        std::fs::copy(exe, &bundled_exe)
            .map_err(|e| format!("Failed to populate app bundle executable: {e}"))?;
        let _ = std::fs::set_permissions(&bundled_exe, std::fs::Permissions::from_mode(0o755));
    }

    Ok(bundled_exe)
}

pub fn linux_desktop_entry(exe: &Path) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=Kit Designer\nComment=GXML Visual UI Designer for gpui-kit\nExec=\"{}\" %f\nIcon=kit-designer\nTerminal=false\nCategories=Development;GUIDesigner;\nMimeType=application/x-gxml;\n",
        exe.display()
    )
}

pub fn linux_mime_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-gxml">
    <comment>GXML UI Document</comment>
    <sub-class-of type="application/xml"/>
    <glob pattern="*.gxml"/>
  </mime-type>
</mime-info>
"#
}

fn windows_reg_entries(exe: &Path) -> [(&'static str, String); 4] {
    let exe_str = exe.display().to_string();
    let open_cmd = format!("\"{exe_str}\" \"%1\"");
    let icon_val = format!("\"{exe_str}\",1");
    [
        (r"Software\Classes\.gxml", "KitDesigner.gxml".to_owned()),
        (
            r"Software\Classes\KitDesigner.gxml",
            "GXML UI Document".to_owned(),
        ),
        (r"Software\Classes\KitDesigner.gxml\DefaultIcon", icon_val),
        (
            r"Software\Classes\KitDesigner.gxml\shell\open\command",
            open_cmd,
        ),
    ]
}

pub fn windows_reg_commands(exe: &Path) -> Vec<Vec<String>> {
    windows_reg_entries(exe)
        .into_iter()
        .map(|(subkey, value)| {
            vec![
                "add".into(),
                format!(r"HKCU\{subkey}"),
                "/ve".into(),
                "/d".into(),
                value,
                "/f".into(),
            ]
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Live OS inspection / registration
// ---------------------------------------------------------------------------

pub fn check_gxml_association() -> AssocStatus {
    let Ok(exe) = current_exe_path() else {
        return AssocStatus::NotRegistered;
    };
    check_gxml_association_impl(&exe)
}

pub fn register_gxml_association() -> Result<String, String> {
    let exe = current_exe_path()?;
    register_gxml_association_impl(&exe)
}

pub fn unregister_gxml_association() -> Result<String, String> {
    unregister_gxml_association_impl()
}

#[cfg(target_os = "macos")]
fn macos_bundle_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("Kit Designer")
            .join("Kit Designer.app"),
    )
}

#[cfg(target_os = "macos")]
fn lsregister_path() -> &'static str {
    "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
}

#[cfg(target_os = "macos")]
fn check_gxml_association_impl(_exe: &Path) -> AssocStatus {
    let Some(bundle) = macos_bundle_path() else {
        return AssocStatus::NotRegistered;
    };
    if bundle.join("Contents/Info.plist").is_file() {
        AssocStatus::Registered(bundle.display().to_string())
    } else {
        AssocStatus::NotRegistered
    }
}

#[cfg(target_os = "macos")]
fn register_gxml_association_impl(exe: &Path) -> Result<String, String> {
    use std::os::unix::fs::PermissionsExt as _;

    let unbundled_exe = std::env::var_os("KIT_DESIGNER_UNBUNDLED_EXE").map(PathBuf::from);
    let target_exe = unbundled_exe.as_deref().unwrap_or(exe);

    // If running inside an existing installed `.app` bundle, register it directly; otherwise create a
    // LaunchServices `.app` shim in `~/Library/Application Support/Kit Designer/Kit Designer.app`.
    let target_bundle = if unbundled_exe.is_none()
        && let Some(ancestor_app) = target_exe
            .ancestors()
            .find(|p| p.extension().is_some_and(|e| e == "app"))
    {
        ancestor_app.to_path_buf()
    } else {
        let bundle = macos_bundle_path().ok_or("HOME environment variable is not set")?;
        let contents = bundle.join("Contents");
        let macos_dir = contents.join("MacOS");
        std::fs::create_dir_all(&macos_dir)
            .map_err(|e| format!("Failed to create app bundle directory: {e}"))?;

        let exe_name = target_exe
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("kit-designer");
        let launcher_path = macos_dir.join(exe_name);
        let script = format!("#!/bin/sh\nexec \"{}\" \"$@\"\n", target_exe.display());
        std::fs::write(&launcher_path, script)
            .map_err(|e| format!("Failed to write app launcher: {e}"))?;
        std::fs::set_permissions(&launcher_path, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("Failed to chmod app launcher: {e}"))?;
        std::fs::write(contents.join("Info.plist"), macos_wrapper_plist(target_exe))
            .map_err(|e| format!("Failed to write Info.plist: {e}"))?;
        write_macos_bundle_icon(&contents)?;
        bundle
    };

    let out = std::process::Command::new(lsregister_path())
        .arg("-f")
        .arg(&target_bundle)
        .output()
        .map_err(|e| format!("Failed to run lsregister: {e}"))?;

    if !out.status.success() {
        return Err(format!(
            "lsregister failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }

    let _ = std::process::Command::new("defaults")
        .args([
            "write",
            "com.apple.LaunchServices/com.apple.launchservices.secure",
            "LSHandlers",
            "-array-add",
            "{LSHandlerContentTag=gxml;LSHandlerContentTagClass=public.filename-extension;LSHandlerRoleAll=com.kitdesigner.app;}",
        ])
        .output();

    Ok(format!(
        "Registered {} via LaunchServices",
        target_bundle.display()
    ))
}

#[cfg(target_os = "macos")]
fn unregister_gxml_association_impl() -> Result<String, String> {
    if let Some(bundle) = macos_bundle_path()
        && bundle.exists()
    {
        let _ = std::process::Command::new(lsregister_path())
            .arg("-u")
            .arg(&bundle)
            .output();
        std::fs::remove_dir_all(&bundle)
            .map_err(|e| format!("Failed to remove app wrapper: {e}"))?;
    }
    Ok("Unregistered .gxml macOS association".to_owned())
}

#[cfg(target_os = "windows")]
fn notify_windows_shell_assoc_changed() {
    const SHCNE_ASSOCCHANGED: i32 = 0x0800_0000;
    const SHCNF_IDLIST: u32 = 0x0000;

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHChangeNotify(
            w_event_id: i32,
            u_flags: u32,
            dw_item1: *const core::ffi::c_void,
            dw_item2: *const core::ffi::c_void,
        );
    }

    // Tell Windows Explorer to refresh file-type icons and associations immediately.
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        );
    }
}

#[cfg(target_os = "windows")]
fn check_gxml_association_impl(_exe: &Path) -> AssocStatus {
    let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey(r"Software\Classes\.gxml") else {
        return AssocStatus::NotRegistered;
    };
    match key.get_value::<String, _>("") {
        Ok(val) if val.contains("KitDesigner.gxml") => {
            AssocStatus::Registered(r"HKCU\Software\Classes\.gxml".to_owned())
        }
        _ => AssocStatus::NotRegistered,
    }
}

#[cfg(target_os = "windows")]
fn register_gxml_association_impl(exe: &Path) -> Result<String, String> {
    let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    for (subkey, value) in windows_reg_entries(exe) {
        let (key, _) = hkcu
            .create_subkey(subkey)
            .map_err(|e| format!("Failed to create registry key HKCU\\{subkey}: {e}"))?;
        key.set_value("", &value)
            .map_err(|e| format!("Failed to set registry value for HKCU\\{subkey}: {e}"))?;
    }
    notify_windows_shell_assoc_changed();
    Ok(r"Registered .gxml under HKCU\Software\Classes".to_owned())
}

#[cfg(target_os = "windows")]
fn unregister_gxml_association_impl() -> Result<String, String> {
    let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    for subkey in [r"Software\Classes\.gxml", r"Software\Classes\KitDesigner.gxml"] {
        match hkcu.delete_subkey_all(subkey) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(format!("Failed to delete registry key HKCU\\{subkey}: {e}"));
            }
        }
    }
    notify_windows_shell_assoc_changed();
    Ok("Unregistered .gxml Windows registry keys".to_owned())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn xdg_data_home() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        return Some(PathBuf::from(dir));
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"))
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn check_gxml_association_impl(_exe: &Path) -> AssocStatus {
    let Some(data_home) = xdg_data_home() else {
        return AssocStatus::NotRegistered;
    };
    let desktop = data_home.join("applications/kit-designer.desktop");
    if desktop.is_file() {
        AssocStatus::Registered(desktop.display().to_string())
    } else {
        AssocStatus::NotRegistered
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const LINUX_PNG_ICONS: &[(&str, &[u8])] = &[
    (
        "16x16",
        include_bytes!("../../../assets/icons/hicolor/16x16/apps/kit-designer.png"),
    ),
    (
        "32x32",
        include_bytes!("../../../assets/icons/hicolor/32x32/apps/kit-designer.png"),
    ),
    (
        "48x48",
        include_bytes!("../../../assets/icons/hicolor/48x48/apps/kit-designer.png"),
    ),
    (
        "128x128",
        include_bytes!("../../../assets/icons/hicolor/128x128/apps/kit-designer.png"),
    ),
    (
        "256x256",
        include_bytes!("../../../assets/icons/hicolor/256x256/apps/kit-designer.png"),
    ),
    (
        "512x512",
        include_bytes!("../../../assets/icons/hicolor/512x512/apps/kit-designer.png"),
    ),
];

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const LINUX_SVG_ICON: &[u8] =
    include_bytes!("../../../assets/icons/hicolor/scalable/apps/kit-designer.svg");

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const LINUX_GXML_PNG_ICONS: &[(&str, &[u8])] = &[
    (
        "16x16",
        include_bytes!("../../../assets/icons/hicolor/16x16/mimetypes/application-x-gxml.png"),
    ),
    (
        "32x32",
        include_bytes!("../../../assets/icons/hicolor/32x32/mimetypes/application-x-gxml.png"),
    ),
    (
        "48x48",
        include_bytes!("../../../assets/icons/hicolor/48x48/mimetypes/application-x-gxml.png"),
    ),
    (
        "128x128",
        include_bytes!("../../../assets/icons/hicolor/128x128/mimetypes/application-x-gxml.png"),
    ),
    (
        "256x256",
        include_bytes!("../../../assets/icons/hicolor/256x256/mimetypes/application-x-gxml.png"),
    ),
    (
        "512x512",
        include_bytes!("../../../assets/icons/hicolor/512x512/mimetypes/application-x-gxml.png"),
    ),
];

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const LINUX_GXML_SVG_ICON: &[u8] =
    include_bytes!("../../../assets/icons/hicolor/scalable/mimetypes/application-x-gxml.svg");

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn linux_icon_targets(data_home: &Path) -> Vec<(PathBuf, &'static [u8])> {
    let hicolor = data_home.join("icons/hicolor");
    let mut targets =
        Vec::with_capacity(LINUX_PNG_ICONS.len() + LINUX_GXML_PNG_ICONS.len() + 2);
    for &(size, bytes) in LINUX_PNG_ICONS {
        targets.push((hicolor.join(size).join("apps/kit-designer.png"), bytes));
    }
    for &(size, bytes) in LINUX_GXML_PNG_ICONS {
        targets.push((
            hicolor.join(size).join("mimetypes/application-x-gxml.png"),
            bytes,
        ));
    }
    targets.push((
        hicolor.join("scalable/apps/kit-designer.svg"),
        LINUX_SVG_ICON,
    ));
    targets.push((
        hicolor.join("scalable/mimetypes/application-x-gxml.svg"),
        LINUX_GXML_SVG_ICON,
    ));
    targets
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn register_gxml_association_impl(exe: &Path) -> Result<String, String> {
    let data_home = xdg_data_home().ok_or("Could not resolve XDG_DATA_HOME / HOME")?;
    let mime_dir = data_home.join("mime/packages");
    let apps_dir = data_home.join("applications");
    std::fs::create_dir_all(&mime_dir).map_err(|e| format!("Failed to create mime dir: {e}"))?;
    std::fs::create_dir_all(&apps_dir).map_err(|e| format!("Failed to create apps dir: {e}"))?;

    for (icon_path, bytes) in linux_icon_targets(&data_home) {
        if let Some(parent) = icon_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create icon dir {}: {e}", parent.display()))?;
        }
        std::fs::write(&icon_path, bytes)
            .map_err(|e| format!("Failed to write icon {}: {e}", icon_path.display()))?;
    }

    let mime_file = mime_dir.join("kitdesigner-gxml.xml");
    let desktop_file = apps_dir.join("kit-designer.desktop");
    std::fs::write(&mime_file, linux_mime_xml())
        .map_err(|e| format!("Failed to write mime definition: {e}"))?;
    std::fs::write(&desktop_file, linux_desktop_entry(exe))
        .map_err(|e| format!("Failed to write desktop entry: {e}"))?;

    let _ = std::process::Command::new("gtk-update-icon-cache")
        .args(["-f", "-t"])
        .arg(data_home.join("icons/hicolor"))
        .output();
    let _ = std::process::Command::new("update-mime-database")
        .arg(data_home.join("mime"))
        .output();
    let _ = std::process::Command::new("update-desktop-database")
        .arg(&apps_dir)
        .output();
    let _ = std::process::Command::new("xdg-mime")
        .args(["default", "kit-designer.desktop", "application/x-gxml"])
        .output();

    Ok(format!("Registered {}", desktop_file.display()))
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn unregister_gxml_association_impl() -> Result<String, String> {
    if let Some(data_home) = xdg_data_home() {
        let mime_dir = data_home.join("mime");
        let apps_dir = data_home.join("applications");
        let _ = std::fs::remove_file(mime_dir.join("packages/kitdesigner-gxml.xml"));
        let _ = std::fs::remove_file(apps_dir.join("kit-designer.desktop"));
        for (icon_path, _) in linux_icon_targets(&data_home) {
            let _ = std::fs::remove_file(icon_path);
        }
        let _ = std::process::Command::new("gtk-update-icon-cache")
            .args(["-f", "-t"])
            .arg(data_home.join("icons/hicolor"))
            .output();
        let _ = std::process::Command::new("update-mime-database")
            .arg(&mime_dir)
            .output();
        let _ = std::process::Command::new("update-desktop-database")
            .arg(&apps_dir)
            .output();
    }
    Ok("Unregistered Linux .gxml MIME & desktop entry".to_owned())
}
