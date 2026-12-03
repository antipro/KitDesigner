use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/icons/KitDesigner.ico");
    println!("cargo:rerun-if-changed=../../assets/icons/GxmlDocument.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && let Ok(out_dir) = std::env::var("OUT_DIR")
    {
        let plist_path = PathBuf::from(out_dir).join("Info.plist");
        let plist = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>Kit Designer</string>
  <key>CFBundleDisplayName</key>
  <string>Kit Designer</string>
  <key>CFBundleIdentifier</key>
  <string>com.kitdesigner.app</string>
  <key>CFBundleExecutable</key>
  <string>kit-designer</string>
  <key>CFBundleIconFile</key>
  <string>KitDesigner</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleVersion</key>
  <string>0.1.0</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
"#;
        std::fs::write(&plist_path, plist).expect("write Info.plist for macOS bundle metadata");
        println!(
            "cargo:rustc-link-arg-bin=kit-designer=-Wl,-sectcreate,__TEXT,__info_plist,{}",
            plist_path.display()
        );
    }

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Windows defaults to a 1 MiB main-thread stack, which unoptimized debug
        // builds of gpui / gpui-kit / taffy easily overflow (STATUS_STACK_OVERFLOW).
        match std::env::var("CARGO_CFG_TARGET_ENV").as_deref() {
            Ok("msvc") => println!("cargo:rustc-link-arg=/STACK:16777216"),
            Ok("gnu") => println!("cargo:rustc-link-arg=-Wl,--stack,16777216"),
            _ => {}
        }

        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/icons/KitDesigner.ico")
            .set_icon_with_id("../../assets/icons/GxmlDocument.ico", "2")
            .set("ProductName", "Kit Designer")
            .set(
                "FileDescription",
                "Kit Designer - Visual GXML UI Designer for gpui-kit",
            )
            .set("OriginalFilename", "kit-designer.exe");
        res.compile()
            .expect("compile Windows application icon and metadata resource");
    }
}
