//! GitHub Releases upgrade checking, asset downloading, and installer launching.

use serde::Deserialize;
use std::cmp::Ordering;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

/// GitHub REST API endpoint for the latest Kit Designer release.
pub const GITHUB_RELEASES_LATEST_API: &str =
    "https://api.github.com/repos/antipro/KitDesigner/releases/latest";

/// Public GitHub Releases page used as a fallback link.
pub const GITHUB_RELEASES_PAGE: &str = "https://github.com/antipro/KitDesigner/releases";

/// Metadata for a single downloadable release asset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseAsset {
    pub name: String,
    pub download_url: String,
    pub size: u64,
}

/// Summary of the latest GitHub release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub body: String,
    pub html_url: String,
    pub asset: Option<ReleaseAsset>,
}

/// Result of comparing the running version against the latest GitHub release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeCheckResult {
    pub current_version: String,
    pub latest: ReleaseInfo,
    pub has_upgrade: bool,
}

/// UI state machine for in-app update checking and downloading.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpgradeStatus {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseInfo),
    Downloading {
        release: ReleaseInfo,
        downloaded: u64,
        total: Option<u64>,
    },
    ReadyToInstall {
        release: ReleaseInfo,
        installer_path: PathBuf,
    },
    Error {
        release: Option<ReleaseInfo>,
        message: String,
    },
}

impl UpgradeStatus {
    pub fn active_release(&self) -> Option<&ReleaseInfo> {
        match self {
            Self::Available(r)
            | Self::Downloading { release: r, .. }
            | Self::ReadyToInstall { release: r, .. } => Some(r),
            Self::Error { release, .. } => release.as_ref(),
            Self::Idle | Self::Checking | Self::UpToDate => None,
        }
    }
}

/// Thread-safe download progress tracker shared between the downloader and UI.
#[derive(Debug, Default)]
pub struct DownloadProgressState {
    pub downloaded: AtomicU64,
    pub total: AtomicU64,
}

impl DownloadProgressState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> (u64, Option<u64>) {
        let downloaded = self.downloaded.load(AtomicOrdering::Relaxed);
        let total = self.total.load(AtomicOrdering::Relaxed);
        (downloaded, (total > 0).then_some(total))
    }
}

#[derive(Debug, Deserialize)]
struct GitHubReleasePayload {
    tag_name: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GitHubAssetPayload>,
}

#[derive(Debug, Deserialize)]
struct GitHubAssetPayload {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedVersion {
    major: u64,
    minor: u64,
    patch: u64,
    prerelease: Option<String>,
}

fn parse_version(raw: &str) -> Option<ParsedVersion> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    if stripped.is_empty() {
        return None;
    }
    let (core, prerelease) = match stripped.split_once('-') {
        Some((c, pre)) => (c, Some(pre.trim().to_string()).filter(|s| !s.is_empty())),
        None => (stripped, None),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts
        .next()
        .map(|s| s.parse::<u64>())
        .transpose()
        .ok()?
        .unwrap_or(0);
    let patch = parts
        .next()
        .map(|s| s.parse::<u64>())
        .transpose()
        .ok()?
        .unwrap_or(0);

    Some(ParsedVersion {
        major,
        minor,
        patch,
        prerelease,
    })
}

fn compare_prerelease(a: &str, b: &str) -> Ordering {
    let mut a_parts = a.split('.');
    let mut b_parts = b.split('.');
    loop {
        match (a_parts.next(), b_parts.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(ap), Some(bp)) => {
                let ord = match (ap.parse::<u64>(), bp.parse::<u64>()) {
                    (Ok(an), Ok(bn)) => an.cmp(&bn),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => ap.cmp(bp),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

/// Returns `true` when `latest` represents a strictly newer version than `current`.
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    let Some(cur) = parse_version(current) else {
        return false;
    };
    let Some(lat) = parse_version(latest) else {
        return false;
    };

    match (lat.major, lat.minor, lat.patch).cmp(&(cur.major, cur.minor, cur.patch)) {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => match (cur.prerelease.as_deref(), lat.prerelease.as_deref()) {
            (Some(_), None) => true,
            (None, Some(_)) | (None, None) => false,
            (Some(cp), Some(lp)) => compare_prerelease(lp, cp) == Ordering::Greater,
        },
    }
}

fn linux_prefers_deb() -> bool {
    Path::new("/etc/debian_version").exists() || Path::new("/usr/bin/dpkg").exists()
}

/// Selects the most appropriate installer asset for the current OS and CPU architecture.
pub fn select_platform_asset(assets: &[ReleaseAsset]) -> Option<ReleaseAsset> {
    select_asset_for_platform(
        assets,
        std::env::consts::OS,
        std::env::consts::ARCH,
        linux_prefers_deb(),
    )
}

pub fn select_asset_for_platform(
    assets: &[ReleaseAsset],
    target_os: &str,
    target_arch: &str,
    prefer_deb: bool,
) -> Option<ReleaseAsset> {
    let find_matching = |arch_token: &str, ext: &str| -> Option<ReleaseAsset> {
        assets
            .iter()
            .find(|a| {
                let lower = a.name.to_ascii_lowercase();
                lower.contains(arch_token) && lower.ends_with(ext)
            })
            .cloned()
    };
    let find_ext = |ext: &str| -> Option<ReleaseAsset> {
        assets
            .iter()
            .find(|a| a.name.to_ascii_lowercase().ends_with(ext))
            .cloned()
    };

    match target_os {
        "macos" => find_matching("universal", ".dmg").or_else(|| find_ext(".dmg")),
        "windows" => {
            let arch_tok = match target_arch {
                "aarch64" => "arm64",
                _ => "x86_64",
            };
            find_matching(arch_tok, ".msi")
                .or_else(|| find_matching(arch_tok, ".exe"))
                .or_else(|| find_ext(".msi"))
                .or_else(|| find_ext(".exe"))
        }
        "linux" => {
            let (deb_arch, rpm_arch) = match target_arch {
                "aarch64" => ("arm64", "aarch64"),
                _ => ("amd64", "x86_64"),
            };
            if prefer_deb {
                find_matching(deb_arch, ".deb")
                    .or_else(|| find_matching(rpm_arch, ".rpm"))
                    .or_else(|| find_ext(".deb"))
                    .or_else(|| find_ext(".rpm"))
            } else {
                find_matching(rpm_arch, ".rpm")
                    .or_else(|| find_matching(deb_arch, ".deb"))
                    .or_else(|| find_ext(".rpm"))
                    .or_else(|| find_ext(".deb"))
            }
        }
        _ => None,
    }
}

fn parse_release_payload(payload: GitHubReleasePayload) -> Option<ReleaseInfo> {
    if payload.draft || payload.prerelease {
        return None;
    }
    let assets: Vec<ReleaseAsset> = payload
        .assets
        .into_iter()
        .map(|a| ReleaseAsset {
            name: a.name,
            download_url: a.browser_download_url,
            size: a.size,
        })
        .collect();
    let asset = select_platform_asset(&assets);
    let html_url = if payload.html_url.trim().is_empty() {
        GITHUB_RELEASES_PAGE.to_string()
    } else {
        payload.html_url
    };
    let name = if payload.name.trim().is_empty() {
        payload.tag_name.clone()
    } else {
        payload.name
    };
    Some(ReleaseInfo {
        tag_name: payload.tag_name,
        name,
        body: payload.body,
        html_url,
        asset,
    })
}

/// Checks GitHub Releases for a newer version of Kit Designer (blocking HTTP).
pub fn check_for_upgrade(current_version: &str) -> Result<UpgradeCheckResult, String> {
    check_for_upgrade_from_url(GITHUB_RELEASES_LATEST_API, current_version)
}

/// Checks a specific GitHub Releases JSON endpoint for a newer version (blocking HTTP).
pub fn check_for_upgrade_from_url(
    api_url: &str,
    current_version: &str,
) -> Result<UpgradeCheckResult, String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(format!("KitDesigner/{current_version}"))
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|err| format!("Failed creating HTTP client: {err}"))?;

    let resp = client
        .get(api_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|err| format!("Failed checking for updates: {err}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().unwrap_or_default();
        return Err(format!("GitHub API returned {status}: {body}"));
    }

    let payload: GitHubReleasePayload = resp
        .json()
        .map_err(|err| format!("Invalid GitHub release payload: {err}"))?;

    let release = parse_release_payload(payload)
        .ok_or_else(|| "Latest GitHub release is a draft or prerelease".to_string())?;
    let has_upgrade = is_newer_version(current_version, &release.tag_name);

    Ok(UpgradeCheckResult {
        current_version: current_version.to_string(),
        latest: release,
        has_upgrade,
    })
}

/// Downloads a release asset into a temporary updates directory while updating `progress`.
pub fn download_release_asset(
    url: &str,
    file_name: &str,
    progress: Arc<DownloadProgressState>,
) -> Result<PathBuf, String> {
    let safe_name = Path::new(file_name)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .ok_or_else(|| "Invalid release asset filename".to_string())?;

    let updates_dir = std::env::temp_dir().join("kit-designer-updates");
    std::fs::create_dir_all(&updates_dir)
        .map_err(|err| format!("Failed creating updates directory: {err}"))?;

    let dest_path = updates_dir.join(safe_name);
    let part_path = updates_dir.join(format!("{safe_name}.part"));

    let client = reqwest::blocking::Client::builder()
        .user_agent("KitDesigner-Updater")
        .build()
        .map_err(|err| format!("Failed creating download client: {err}"))?;

    let mut resp = client
        .get(url)
        .send()
        .map_err(|err| format!("Failed downloading update: {err}"))?;

    if !resp.status().is_success() {
        return Err(format!("Download failed with HTTP {}", resp.status()));
    }

    if let Some(len) = resp.content_length() {
        progress.total.store(len, AtomicOrdering::Relaxed);
    }
    progress.downloaded.store(0, AtomicOrdering::Relaxed);

    let mut file = std::fs::File::create(&part_path)
        .map_err(|err| format!("Failed creating installer file: {err}"))?;

    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = resp
            .read(&mut buf)
            .map_err(|err| format!("Failed reading download stream: {err}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .map_err(|err| format!("Failed writing installer file: {err}"))?;
        progress
            .downloaded
            .fetch_add(n as u64, AtomicOrdering::Relaxed);
    }

    file.flush()
        .map_err(|err| format!("Failed flushing installer file: {err}"))?;
    drop(file);

    if dest_path.exists() {
        let _ = std::fs::remove_file(&dest_path);
    }
    std::fs::rename(&part_path, &dest_path)
        .map_err(|err| format!("Failed finalizing installer file: {err}"))?;

    Ok(dest_path)
}

/// Launches the downloaded installer using the host OS's native mechanism.
pub fn launch_installer(installer_path: &Path) -> Result<(), String> {
    if !installer_path.exists() {
        return Err(format!(
            "Installer file does not exist: {}",
            installer_path.display()
        ));
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(installer_path)
            .spawn()
            .map_err(|err| format!("Failed opening DMG installer: {err}"))?;
        Ok(())
    }

    #[cfg(target_os = "windows")]
    {
        let is_msi = installer_path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("msi"));
        if is_msi {
            std::process::Command::new("msiexec")
                .arg("/i")
                .arg(installer_path)
                .spawn()
                .map_err(|err| format!("Failed starting MSI installer: {err}"))?;
        } else {
            std::process::Command::new(installer_path)
                .spawn()
                .map_err(|err| format!("Failed starting installer executable: {err}"))?;
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(installer_path)
            .spawn()
            .map_err(|err| format!("Failed opening package installer: {err}"))?;
        Ok(())
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = installer_path;
        Err("Automatic installer launch is not supported on this platform".to_string())
    }
}

/// Formats a byte count into a human-readable string.
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_including_v_prefix_and_prerelease() {
        assert!(is_newer_version("v0.1.0", "v0.2.0"));
        assert!(is_newer_version("0.1.0", "v0.1.1"));
        assert!(is_newer_version("v0.1.0-rc.1", "v0.1.0"));
        assert!(is_newer_version("v0.1.0-beta.1", "v0.1.0-beta.2"));
        assert!(!is_newer_version("v0.2.0", "v0.2.0"));
        assert!(!is_newer_version("v0.2.0", "v0.1.9"));
        assert!(!is_newer_version("v0.2.0", "v0.2.0-rc.1"));
    }

    #[test]
    fn selects_expected_asset_per_os_and_arch() {
        let assets = vec![
            ReleaseAsset {
                name: "KitDesigner-0.2.0-macos-universal.dmg".to_string(),
                download_url: "https://example.com/mac.dmg".to_string(),
                size: 100,
            },
            ReleaseAsset {
                name: "KitDesigner-0.2.0-windows-x86_64.msi".to_string(),
                download_url: "https://example.com/win-x64.msi".to_string(),
                size: 200,
            },
            ReleaseAsset {
                name: "KitDesigner-0.2.0-windows-arm64.msi".to_string(),
                download_url: "https://example.com/win-arm64.msi".to_string(),
                size: 200,
            },
            ReleaseAsset {
                name: "KitDesigner-0.2.0-linux-amd64.deb".to_string(),
                download_url: "https://example.com/linux-amd64.deb".to_string(),
                size: 120,
            },
            ReleaseAsset {
                name: "KitDesigner-0.2.0-linux-arm64.deb".to_string(),
                download_url: "https://example.com/linux-arm64.deb".to_string(),
                size: 120,
            },
            ReleaseAsset {
                name: "KitDesigner-0.2.0-linux-x86_64.rpm".to_string(),
                download_url: "https://example.com/linux-x86_64.rpm".to_string(),
                size: 130,
            },
            ReleaseAsset {
                name: "KitDesigner-0.2.0-linux-aarch64.rpm".to_string(),
                download_url: "https://example.com/linux-aarch64.rpm".to_string(),
                size: 130,
            },
        ];

        assert_eq!(
            select_asset_for_platform(&assets, "macos", "aarch64", true)
                .unwrap()
                .name,
            "KitDesigner-0.2.0-macos-universal.dmg"
        );
        assert_eq!(
            select_asset_for_platform(&assets, "windows", "x86_64", true)
                .unwrap()
                .name,
            "KitDesigner-0.2.0-windows-x86_64.msi"
        );
        assert_eq!(
            select_asset_for_platform(&assets, "windows", "aarch64", true)
                .unwrap()
                .name,
            "KitDesigner-0.2.0-windows-arm64.msi"
        );
        assert_eq!(
            select_asset_for_platform(&assets, "linux", "x86_64", true)
                .unwrap()
                .name,
            "KitDesigner-0.2.0-linux-amd64.deb"
        );
        assert_eq!(
            select_asset_for_platform(&assets, "linux", "aarch64", true)
                .unwrap()
                .name,
            "KitDesigner-0.2.0-linux-arm64.deb"
        );
        assert_eq!(
            select_asset_for_platform(&assets, "linux", "x86_64", false)
                .unwrap()
                .name,
            "KitDesigner-0.2.0-linux-x86_64.rpm"
        );
        assert_eq!(
            select_asset_for_platform(&assets, "linux", "aarch64", false)
                .unwrap()
                .name,
            "KitDesigner-0.2.0-linux-aarch64.rpm"
        );
    }
}
