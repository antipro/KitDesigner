//! GitHub Releases upgrade checking, asset downloading, and installer launching.

use serde::Deserialize;
use std::cmp::Ordering;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

/// GitHub Releases Atom feed (not subject to the unauthenticated REST API rate limit).
pub const GITHUB_RELEASES_ATOM: &str = "https://github.com/antipro/KitDesigner/releases.atom";

/// GitHub expanded assets fragment endpoint for a release tag.
pub const GITHUB_EXPANDED_ASSETS_BASE: &str =
    "https://github.com/antipro/KitDesigner/releases/expanded_assets";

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

/// Checks GitHub Releases Atom feed for a newer version of Kit Designer (blocking HTTP).
pub fn check_for_upgrade(current_version: &str) -> Result<UpgradeCheckResult, String> {
    check_for_upgrade_from_atom(
        GITHUB_RELEASES_ATOM,
        GITHUB_EXPANDED_ASSETS_BASE,
        current_version,
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AtomReleaseEntry {
    tag_name: String,
    name: String,
    body: String,
    html_url: String,
}

fn strip_html_to_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    let mut tag_name = String::new();
    let mut collecting_tag_name = false;

    for ch in html.chars() {
        if ch == '<' {
            in_tag = true;
            tag_name.clear();
            collecting_tag_name = true;
            continue;
        }
        if in_tag {
            if ch == '>' {
                in_tag = false;
                collecting_tag_name = false;
                let lower = tag_name.to_ascii_lowercase();
                if matches!(
                    lower.as_str(),
                    "br" | "br/" | "/p" | "/li" | "/h1" | "/h2" | "/h3" | "/h4" | "/tr"
                ) && !out.ends_with('\n')
                {
                    out.push('\n');
                }
                if lower == "li" && (out.is_empty() || out.ends_with('\n')) {
                    out.push_str("- ");
                }
            } else if collecting_tag_name {
                if ch.is_whitespace() {
                    collecting_tag_name = false;
                } else {
                    tag_name.push(ch);
                }
            }
            continue;
        }
        out.push(ch);
    }

    let decoded = out
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");

    let mut lines = Vec::new();
    let mut blank_run = 0usize;
    for line in decoded.lines() {
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            blank_run += 1;
            if blank_run <= 1 && !lines.is_empty() {
                lines.push("");
            }
        } else {
            blank_run = 0;
            lines.push(trimmed);
        }
    }
    lines.join("\n").trim().to_string()
}

fn parse_releases_atom(xml: &str) -> Result<Vec<AtomReleaseEntry>, String> {
    use quick_xml::Reader;
    use quick_xml::events::Event;

    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut entries = Vec::new();
    let mut current: Option<AtomReleaseEntry> = None;
    let mut active_field: Option<&'static str> = None;
    let mut entry_id = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let name = e.name();
                let local = name.local_name();
                match local.as_ref() {
                    "entry" => {
                        current = Some(AtomReleaseEntry {
                            tag_name: String::new(),
                            name: String::new(),
                            body: String::new(),
                            html_url: String::new(),
                        });
                        entry_id.clear();
                    }
                    "title" if current.is_some() => active_field = Some("title"),
                    "content" if current.is_some() => active_field = Some("content"),
                    "id" if current.is_some() => active_field = Some("id"),
                    "link" if current.is_some() => {
                        if let Some(entry) = current.as_mut() {
                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == "href"
                                    && let Ok(val) = attr.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                                {
                                    let href = val.into_owned();
                                    if href.contains("/releases/tag/") {
                                        entry.html_url = href;
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(ref e)) => {
                if e.name().local_name().as_ref() == "link"
                    && let Some(entry) = current.as_mut()
                {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == "href"
                            && let Ok(val) = attr.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        {
                            let href = val.into_owned();
                            if href.contains("/releases/tag/") {
                                entry.html_url = href;
                            }
                        }
                    }
                }
            }
            Ok(Event::Text(e)) => {
                if let (Some(entry), Some(field)) = (current.as_mut(), active_field) {
                    let txt = e.xml_content(quick_xml::XmlVersion::Implicit1_0);
                    match field {
                        "title" => entry.name.push_str(&txt),
                        "content" => entry.body.push_str(&txt),
                        "id" => entry_id.push_str(&txt),
                        _ => {}
                    }
                }
            }
            Ok(Event::GeneralRef(e)) => {
                if let (Some(entry), Some(field)) = (current.as_mut(), active_field) {
                    let decoded = match e.as_ref() {
                        "lt" => "<".to_string(),
                        "gt" => ">".to_string(),
                        "amp" => "&".to_string(),
                        "quot" => "\"".to_string(),
                        "apos" => "'".to_string(),
                        raw => {
                            if let Some(hex) = raw.strip_prefix("#x") {
                                u32::from_str_radix(hex, 16)
                                    .ok()
                                    .and_then(char::from_u32)
                                    .map(|c| c.to_string())
                                    .unwrap_or_default()
                            } else if let Some(dec) = raw.strip_prefix('#') {
                                dec.parse::<u32>()
                                    .ok()
                                    .and_then(char::from_u32)
                                    .map(|c| c.to_string())
                                    .unwrap_or_default()
                            } else {
                                format!("&{raw};")
                            }
                        }
                    };
                    match field {
                        "title" => entry.name.push_str(&decoded),
                        "content" => entry.body.push_str(&decoded),
                        "id" => entry_id.push_str(&decoded),
                        _ => {}
                    }
                }
            }
            Ok(Event::CData(e)) => {
                if let (Some(entry), Some(field)) = (current.as_mut(), active_field) {
                    let txt: &str = e.as_ref();
                    match field {
                        "title" => entry.name.push_str(txt),
                        "content" => entry.body.push_str(txt),
                        "id" => entry_id.push_str(txt),
                        _ => {}
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                let name = e.name();
                let local = name.local_name();
                if local.as_ref() == "entry" {
                    if let Some(mut entry) = current.take() {
                        let tag_from_url = entry
                            .html_url
                            .split("/releases/tag/")
                            .nth(1)
                            .map(|s| s.split(['?', '#']).next().unwrap_or(s).trim().to_string())
                            .filter(|s| !s.is_empty());
                        let tag_from_id = entry_id
                            .rsplit('/')
                            .next()
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(str::to_string);
                        if let Some(tag) = tag_from_url.or(tag_from_id) {
                            entry.tag_name = tag;
                            entry.name = entry.name.trim().to_string();
                            if entry.name.is_empty() {
                                entry.name = entry.tag_name.clone();
                            }
                            if entry.html_url.is_empty() {
                                entry.html_url =
                                    format!("{GITHUB_RELEASES_PAGE}/tag/{}", entry.tag_name);
                            }
                            entry.body = strip_html_to_text(&entry.body);
                            entries.push(entry);
                        }
                    }
                } else if matches!(local.as_ref(), "title" | "content" | "id") {
                    active_field = None;
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(format!("Invalid GitHub releases Atom feed: {err}")),
            _ => {}
        }
    }

    Ok(entries)
}

fn parse_human_size(text: &str) -> Option<u64> {
    let trimmed = text.trim();
    let (num_str, mult) = if let Some(s) = trimmed.strip_suffix("GB") {
        (s.trim(), 1024.0 * 1024.0 * 1024.0)
    } else if let Some(s) = trimmed.strip_suffix("MB") {
        (s.trim(), 1024.0 * 1024.0)
    } else if let Some(s) = trimmed.strip_suffix("KB") {
        (s.trim(), 1024.0)
    } else if let Some(s) = trimmed.strip_suffix("Bytes") {
        (s.trim(), 1.0)
    } else if let Some(s) = trimmed.strip_suffix('B') {
        (s.trim(), 1.0)
    } else {
        return None;
    };
    let val: f64 = num_str.parse().ok()?;
    (val >= 0.0).then_some((val * mult).round() as u64)
}

fn parse_expanded_assets_html(html: &str) -> Vec<ReleaseAsset> {
    let mut assets = Vec::new();
    let mut rest = html;
    while let Some(idx) = rest.find("href=\"") {
        let after_quote = &rest[idx + 6..];
        let Some(end_quote) = after_quote.find('"') else {
            break;
        };
        let href = &after_quote[..end_quote];
        rest = &after_quote[end_quote + 1..];

        if !href.contains("/releases/download/") {
            continue;
        }
        let Some(file_name) = href.rsplit('/').next().filter(|s| !s.is_empty()) else {
            continue;
        };
        let download_url = if href.starts_with("http://") || href.starts_with("https://") {
            href.to_string()
        } else {
            format!("https://github.com{href}")
        };

        // Try to read the human-readable size in the same <li> row before </li>.
        let row_slice = rest.split("</li>").next().unwrap_or("");
        let size = row_slice
            .split('>')
            .filter_map(|seg| seg.split('<').next())
            .find_map(parse_human_size)
            .unwrap_or(0);

        assets.push(ReleaseAsset {
            name: file_name.to_string(),
            download_url,
            size,
        });
    }
    assets
}

fn fetch_expanded_assets(
    client: &reqwest::blocking::Client,
    expanded_assets_base: &str,
    tag_name: &str,
) -> Vec<ReleaseAsset> {
    let assets_url = format!(
        "{}/{}",
        expanded_assets_base.trim_end_matches('/'),
        tag_name
    );
    match client.get(&assets_url).send() {
        Ok(r) if r.status().is_success() => r
            .text()
            .map(|html| parse_expanded_assets_html(&html))
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// Checks a GitHub Releases Atom feed + expanded_assets endpoint for a newer version.
pub fn check_for_upgrade_from_atom(
    atom_url: &str,
    expanded_assets_base: &str,
    current_version: &str,
) -> Result<UpgradeCheckResult, String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(format!("KitDesigner/{current_version}"))
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|err| format!("Failed creating HTTP client: {err}"))?;

    let resp = client
        .get(atom_url)
        .header("Accept", "application/atom+xml, application/xml, text/xml")
        .send()
        .map_err(|err| format!("Failed checking for updates: {err}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().unwrap_or_default();
        return Err(format!("GitHub releases feed returned {status}: {body}"));
    }

    let xml = resp
        .text()
        .map_err(|err| format!("Failed reading GitHub releases feed: {err}"))?;
    let stable_entries: Vec<_> = parse_releases_atom(&xml)?
        .into_iter()
        .filter(|entry| {
            parse_version(&entry.tag_name)
                .map(|v| v.prerelease.is_none())
                .unwrap_or(false)
        })
        .collect();

    if stable_entries.is_empty() {
        return Err("No stable release found in GitHub releases feed".to_string());
    }

    // Skip newly-pushed tags whose release assets have not been published yet.
    for entry in &stable_entries {
        if !is_newer_version(current_version, &entry.tag_name) {
            return Ok(UpgradeCheckResult {
                current_version: current_version.to_string(),
                latest: ReleaseInfo {
                    tag_name: entry.tag_name.clone(),
                    name: entry.name.clone(),
                    body: entry.body.clone(),
                    html_url: entry.html_url.clone(),
                    asset: None,
                },
                has_upgrade: false,
            });
        }

        let assets = fetch_expanded_assets(&client, expanded_assets_base, &entry.tag_name);
        if assets.is_empty() {
            continue;
        }

        return Ok(UpgradeCheckResult {
            current_version: current_version.to_string(),
            latest: ReleaseInfo {
                tag_name: entry.tag_name.clone(),
                name: entry.name.clone(),
                body: entry.body.clone(),
                html_url: entry.html_url.clone(),
                asset: select_platform_asset(&assets),
            },
            has_upgrade: true,
        });
    }

    let first = &stable_entries[0];
    Ok(UpgradeCheckResult {
        current_version: current_version.to_string(),
        latest: ReleaseInfo {
            tag_name: first.tag_name.clone(),
            name: first.name.clone(),
            body: first.body.clone(),
            html_url: first.html_url.clone(),
            asset: None,
        },
        has_upgrade: false,
    })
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

    #[test]
    fn parses_releases_atom_and_expanded_assets_html() {
        let atom = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <entry>
    <id>tag:github.com,2008:Repository/1/v0.7.0-rc.1</id>
    <link rel="alternate" type="text/html" href="https://github.com/antipro/KitDesigner/releases/tag/v0.7.0-rc.1"/>
    <title>Kit Designer v0.7.0-rc.1</title>
    <content type="html">&lt;p&gt;Prerelease&lt;/p&gt;</content>
  </entry>
  <entry>
    <id>tag:github.com,2008:Repository/1/v0.6.0</id>
    <link rel="alternate" type="text/html" href="https://github.com/antipro/KitDesigner/releases/tag/v0.6.0"/>
    <title>Kit Designer v0.6.0</title>
    <content type="html">&lt;h3&gt;Added&lt;/h3&gt;&lt;ul&gt;&lt;li&gt;Auto-completion &amp;amp; charts&lt;/li&gt;&lt;/ul&gt;</content>
  </entry>
</feed>"#;

        let entries = parse_releases_atom(atom).expect("parse atom");
        assert_eq!(entries.len(), 2);
        let stable = entries
            .iter()
            .find(|e| parse_version(&e.tag_name).is_some_and(|v| v.prerelease.is_none()))
            .expect("stable release");
        assert_eq!(stable.tag_name, "v0.6.0");
        assert_eq!(stable.name, "Kit Designer v0.6.0");
        assert!(stable.body.contains("Added"));
        assert!(stable.body.contains("- Auto-completion & charts"));

        let html = r#"
        <ul>
          <li>
            <a href="/antipro/KitDesigner/releases/download/v0.6.0/KitDesigner-0.6.0-macos-universal.dmg">
              <span>KitDesigner-0.6.0-macos-universal.dmg</span>
            </a>
            <span>18.4 MB</span>
          </li>
          <li>
            <a href="/antipro/KitDesigner/releases/download/v0.6.0/KitDesigner-0.6.0-windows-x86_64.msi">
              <span>KitDesigner-0.6.0-windows-x86_64.msi</span>
            </a>
            <span>12.0 MB</span>
          </li>
        </ul>"#;

        let assets = parse_expanded_assets_html(html);
        assert_eq!(assets.len(), 2);
        assert_eq!(assets[0].name, "KitDesigner-0.6.0-macos-universal.dmg");
        assert_eq!(
            assets[0].download_url,
            "https://github.com/antipro/KitDesigner/releases/download/v0.6.0/KitDesigner-0.6.0-macos-universal.dmg"
        );
        assert!(assets[0].size > 18_000_000);
        assert_eq!(assets[1].name, "KitDesigner-0.6.0-windows-x86_64.msi");
    }

    #[test]
    fn skips_newer_tag_without_assets_in_atom_feed() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let atom_body = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <entry>
    <id>tag:github.com,2008:Repository/1/v0.8.0</id>
    <link rel="alternate" type="text/html" href="https://github.com/antipro/KitDesigner/releases/tag/v0.8.0"/>
    <title>v0.8.0</title>
    <content type="html">&lt;p&gt;Release v0.8.0&lt;/p&gt;</content>
  </entry>
  <entry>
    <id>tag:github.com,2008:Repository/1/v0.7.0</id>
    <link rel="alternate" type="text/html" href="https://github.com/antipro/KitDesigner/releases/tag/v0.7.0"/>
    <title>Kit Designer v0.7.0</title>
    <content type="html">&lt;p&gt;Published release&lt;/p&gt;</content>
  </entry>
</feed>"#;

        let v070_assets = r#"<ul><li>
          <a href="/antipro/KitDesigner/releases/download/v0.7.0/KitDesigner-0.7.0-macos-universal.dmg"><span>KitDesigner-0.7.0-macos-universal.dmg</span></a>
          <span>18.4 MB</span>
        </li></ul>"#;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let addr = listener.local_addr().expect("local addr");
        let handle = std::thread::spawn(move || {
            // Serve 3 requests across the two check_for_upgrade_from_atom calls:
            // Call 1 (current=0.7.0): /releases.atom, /expanded_assets/v0.8.0
            // Call 2 (current=0.6.0): /releases.atom, /expanded_assets/v0.8.0, /expanded_assets/v0.7.0
            for _ in 0..5 {
                let (mut stream, _) = listener.accept().expect("accept");
                let mut buf = [0u8; 2048];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req
                    .lines()
                    .next()
                    .and_then(|l| l.split_whitespace().nth(1))
                    .unwrap_or("/");
                let (content_type, body) = match path {
                    "/releases.atom" => ("application/atom+xml", atom_body),
                    "/expanded_assets/v0.7.0" => ("text/html", v070_assets),
                    _ => ("text/html", "<ul></ul>"),
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes());
            }
        });

        let atom_url = format!("http://{addr}/releases.atom");
        let assets_base = format!("http://{addr}/expanded_assets");

        let on_070 = check_for_upgrade_from_atom(&atom_url, &assets_base, "0.7.0")
            .expect("check from 0.7.0");
        assert!(!on_070.has_upgrade);
        assert_eq!(on_070.latest.tag_name, "v0.7.0");

        let on_060 = check_for_upgrade_from_atom(&atom_url, &assets_base, "0.6.0")
            .expect("check from 0.6.0");
        assert!(on_060.has_upgrade);
        assert_eq!(on_060.latest.tag_name, "v0.7.0");

        handle.join().expect("server thread");
    }
}
