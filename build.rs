fn main() {
    // GPUI renders nested element trees on the process' main thread. Windows'
    // default executable stack is small enough for a generated design plus
    // syn/GPUI's recursive layout paths to overflow it.
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        println!("cargo:rustc-link-arg=/STACK:33554432");
    }
}
