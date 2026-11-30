use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_BYTES: u64 = 5 * 1024 * 1024;

static ACTIVE_LOG_FILE: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

fn active_log_slot() -> &'static Mutex<Option<PathBuf>> {
    ACTIVE_LOG_FILE.get_or_init(|| Mutex::new(None))
}

/// Initializes file logging under `~/.kit-designer/logs/kit-designer.log`
/// and installs a panic hook that records unexpected panics into the log file.
pub fn init() {
    let Some(path) = crate::prefs::log_file_path() else {
        return;
    };
    init_with_path(path);
}

pub fn init_with_path(path: PathBuf) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    rotate_if_needed(&path);

    if let Ok(mut guard) = active_log_slot().lock() {
        *guard = Some(path);
    }

    install_panic_hook();
    info(
        "app",
        &format!(
            "Kit Designer v{} started (pid={})",
            env!("CARGO_PKG_VERSION"),
            std::process::id()
        ),
    );
}

fn rotate_if_needed(path: &Path) {
    let Ok(meta) = std::fs::metadata(path) else {
        return;
    };
    if meta.len() < MAX_LOG_BYTES {
        return;
    }
    let backup = path.with_extension("log.1");
    let _ = std::fs::remove_file(&backup);
    let _ = std::fs::rename(path, backup);
}

fn install_panic_hook() {
    static HOOK_SET: OnceLock<()> = OnceLock::new();
    HOOK_SET.get_or_init(|| {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic_info| {
            error("panic", &format!("{panic_info}"));
            prev(panic_info);
        }));
    });
}

pub fn info(target: &str, message: &str) {
    log("INFO", target, message);
}

pub fn warn(target: &str, message: &str) {
    log("WARN", target, message);
}

pub fn error(target: &str, message: &str) {
    log("ERROR", target, message);
}

fn log(level: &str, target: &str, message: &str) {
    let Ok(guard) = active_log_slot().lock() else {
        return;
    };
    let Some(path) = guard.as_ref() else {
        return;
    };
    let _ = write_log_to(path, level, target, message);
}

pub fn write_log_to(
    path: &Path,
    level: &str,
    target: &str,
    message: &str,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create log directory: {e}"))?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("Failed to open log file: {e}"))?;
    let clean_msg = message.replace(['\r', '\n'], " ");
    writeln!(
        file,
        "[{}] [{}] [{}] {}",
        format_timestamp_utc(),
        level,
        target,
        clean_msg
    )
    .map_err(|e| format!("Failed to write log entry: {e}"))
}

/// Formats current UTC time as `YYYY-MM-DDTHH:MM:SS.mmmZ` without external crates.
pub fn format_timestamp_utc() -> String {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format_unix_millis_utc(dur.as_secs(), dur.subsec_millis())
}

pub fn format_unix_millis_utc(total_secs: u64, millis: u32) -> String {
    let secs_of_day = (total_secs % 86_400) as u32;
    let days = (total_secs / 86_400) as i64;
    let (year, month, day) = civil_from_days(days);
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

// Howard Hinnant's civil-from-days algorithm (days since 1970-01-01).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year, m as u32, d as u32)
}
