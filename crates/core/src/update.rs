use crate::platform::command_exists;
use serde::{Deserialize, Serialize};
use std::process::Command;

pub const RELEASES_API_LATEST: &str =
    "https://api.github.com/repos/JashanSingla/opencode-unlimited/releases/latest";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub browser_download_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub html_url: Option<String>,
    #[serde(default)]
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKind {
    AppImage,
    Deb,
    Rpm,
    Standalone,
}

impl InstallKind {
    pub fn label(self) -> &'static str {
        match self {
            InstallKind::AppImage => "AppImage",
            InstallKind::Deb => "deb package",
            InstallKind::Rpm => "rpm package",
            InstallKind::Standalone => "standalone binary/archive",
        }
    }
}

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
pub fn normalize_version(v: &str) -> String {
    v.trim().trim_start_matches('v').trim().to_string()
}
fn parse_version_nums(v: &str) -> Option<(u64, u64, u64)> {
    let n = normalize_version(v);
    let mut parts = n.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts
        .next()
        .unwrap_or("0")
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .unwrap_or("0")
        .parse()
        .ok()?;
    Some((major, minor, patch))
}
pub fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_version_nums(latest), parse_version_nums(current)) {
        (Some(l), Some(c)) => l > c,
        _ => normalize_version(latest) != normalize_version(current),
    }
}

pub fn detect_install_kind() -> InstallKind {
    if let Ok(appimage) = std::env::var("APPIMAGE") {
        if !appimage.trim().is_empty() {
            return InstallKind::AppImage;
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(exe) = std::env::current_exe() {
            if let Ok(out) = Command::new("dpkg").args(["-S"]).arg(&exe).output() {
                if out.status.success() {
                    return InstallKind::Deb;
                }
            }
            if let Ok(out) = Command::new("rpm").args(["-qf"]).arg(&exe).output() {
                if out.status.success() {
                    return InstallKind::Rpm;
                }
            }
        }
    }
    InstallKind::Standalone
}

pub fn fetch_latest_release() -> Result<ReleaseInfo, String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("opencode-unlimited-updater")
        .build()
        .map_err(|e| format!("failed to build HTTP client: {e}"))?;
    let resp = client
        .get(RELEASES_API_LATEST)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|e| format!("failed to fetch latest release: {e}"))?;
    let resp = resp
        .error_for_status()
        .map_err(|e| format!("failed to fetch latest release: {e}"))?;
    resp.json::<ReleaseInfo>()
        .map_err(|e| format!("failed to parse release JSON: {e}"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppComponent {
    Cli,
    Desktop,
}

impl AppComponent {
    pub fn name(self) -> &'static str {
        match self {
            AppComponent::Cli => "opencode-unlimited",
            AppComponent::Desktop => "opencode-unlimited-desktop",
        }
    }
}

pub fn detect_component() -> AppComponent {
    let exe = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|s| s.to_string_lossy().to_lowercase()))
        .unwrap_or_default();
    if exe.contains("desktop") {
        AppComponent::Desktop
    } else {
        AppComponent::Cli
    }
}

fn current_target_os() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        "linux"
    }
    #[cfg(target_os = "windows")]
    {
        "windows"
    }
    #[cfg(target_os = "macos")]
    {
        "darwin"
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        "unknown"
    }
}

fn current_target_arch_candidates() -> &'static [&'static str] {
    #[cfg(target_arch = "x86_64")]
    {
        &["x64", "x86_64", "amd64"]
    }
    #[cfg(target_arch = "aarch64")]
    {
        &["arm64", "aarch64"]
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        &[]
    }
}

fn preferred_asset_names(kind: InstallKind, component: AppComponent) -> Vec<String> {
    let os = current_target_os();
    let arches = current_target_arch_candidates();
    let mut out = Vec::new();
    match (component, kind, os) {
        (AppComponent::Cli, InstallKind::Standalone, "linux") => {
            for arch in arches {
                out.push(format!("opencode-unlimited-linux-{arch}.tar.gz"));
                // baseline fallback for x64
                if *arch == "x64" {
                    out.push("opencode-unlimited-linux-x64-baseline.tar.gz".to_string());
                }
            }
        }
        (AppComponent::Cli, InstallKind::Standalone, "windows") => {
            for arch in arches {
                out.push(format!("opencode-unlimited-windows-{arch}.zip"));
                if *arch == "x64" {
                    out.push("opencode-unlimited-windows-x64-baseline.zip".to_string());
                }
            }
        }
        (AppComponent::Cli, InstallKind::Standalone, "darwin") => {
            for arch in arches {
                out.push(format!("opencode-unlimited-darwin-{arch}.zip"));
                if *arch == "x64" {
                    out.push("opencode-unlimited-darwin-x64-baseline.zip".to_string());
                }
            }
        }
        (AppComponent::Desktop, InstallKind::AppImage, "linux") => {
            for arch in arches {
                let a = match *arch {
                    "x64" => "x86_64",
                    "arm64" => "arm64",
                    other => other,
                };
                out.push(format!("opencode-unlimited-desktop-linux-{a}.AppImage"));
            }
        }
        (AppComponent::Desktop, InstallKind::Deb, "linux") => {
            for arch in arches {
                let a = match *arch {
                    "x64" => "amd64",
                    "arm64" => "arm64",
                    other => other,
                };
                out.push(format!("opencode-unlimited-desktop-linux-{a}.deb"));
            }
        }
        (AppComponent::Desktop, InstallKind::Rpm, "linux") => {
            for arch in arches {
                let a = match *arch {
                    "x64" => "x86_64",
                    "arm64" => "aarch64",
                    other => other,
                };
                out.push(format!("opencode-unlimited-desktop-linux-{a}.rpm"));
            }
        }
        (AppComponent::Desktop, InstallKind::Standalone, "windows") => {
            // Prefer installer exe names as published; updater can only report manual install for .exe.
            for arch in arches {
                let a = match *arch {
                    "x64" => "x64",
                    "arm64" => "arm64",
                    other => other,
                };
                out.push(format!("opencode-unlimited-desktop-win-{a}.exe"));
            }
        }
        (AppComponent::Desktop, InstallKind::Standalone, "darwin") => {
            for arch in arches {
                let a = match *arch {
                    "x64" => "x64",
                    "arm64" => "arm64",
                    other => other,
                };
                out.push(format!("opencode-unlimited-desktop-mac-{a}.zip"));
                out.push(format!("opencode-unlimited-desktop-mac-{a}.dmg"));
            }
        }
        _ => {}
    }
    out
}

pub fn select_release_asset_for(
    release: &ReleaseInfo,
    kind: InstallKind,
    component: AppComponent,
) -> Option<ReleaseAsset> {
    let preferred = preferred_asset_names(kind, component);
    for name in &preferred {
        if let Some(a) = release.assets.iter().find(|a| a.name == *name) {
            return Some(a.clone());
        }
    }
    // Fallback: component + extension heuristic.
    let ext = match (component, kind) {
        (AppComponent::Desktop, InstallKind::Standalone) if cfg!(target_os = "windows") => ".exe",
        (_, InstallKind::AppImage) => ".AppImage",
        (_, InstallKind::Deb) => ".deb",
        (_, InstallKind::Rpm) => ".rpm",
        (_, InstallKind::Standalone) if cfg!(target_os = "windows") => ".zip",
        (_, InstallKind::Standalone) if cfg!(target_os = "macos") => ".zip",
        (_, InstallKind::Standalone) => ".tar.gz",
    };
    let matches_component = |name: &str| match component {
        AppComponent::Desktop => name.contains("opencode-unlimited-desktop-"),
        AppComponent::Cli => name.starts_with("opencode-unlimited-") && !name.contains("-desktop-"),
    };
    if let Some(a) = release
        .assets
        .iter()
        .find(|a| matches_component(&a.name) && a.name.ends_with(ext))
    {
        return Some(a.clone());
    }
    release
        .assets
        .iter()
        .find(|a| matches_component(&a.name) && a.name.ends_with(ext))
        .cloned()
}

pub fn select_release_asset(release: &ReleaseInfo, kind: InstallKind) -> Option<ReleaseAsset> {
    select_release_asset_for(release, kind, detect_component())
}

fn download_to(path: &std::path::Path, url: &str) -> Result<(), String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("opencode-unlimited-updater")
        .build()
        .map_err(|e| format!("failed to build HTTP client: {e}"))?;
    let mut resp = client
        .get(url)
        .send()
        .map_err(|e| format!("download failed: {e}"))?
        .error_for_status()
        .map_err(|e| format!("download failed: {e}"))?;
    let mut file = std::fs::File::create(path)
        .map_err(|e| format!("failed to create {}: {e}", path.display()))?;
    std::io::copy(&mut resp, &mut file)
        .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
    let meta = std::fs::metadata(path).map_err(|e| format!("downloaded file missing: {e}"))?;
    if meta.len() == 0 {
        return Err("downloaded file is empty".to_string());
    }
    Ok(())
}

fn make_executable(path: &std::path::Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(path)
            .map_err(|e| format!("failed to stat {}: {e}", path.display()))?
            .permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(path, perms)
            .map_err(|e| format!("failed to chmod {}: {e}", path.display()))?;
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct UpdateStatus {
    pub current: String,
    pub latest: String,
    pub available: bool,
    pub kind: InstallKind,
    pub component: AppComponent,
    pub asset: Option<ReleaseAsset>,
    pub html_url: Option<String>,
}

pub fn check_update() -> Result<UpdateStatus, String> {
    let release = fetch_latest_release()?;
    let latest = normalize_version(&release.tag_name);
    let current = current_version().to_string();
    let kind = detect_install_kind();
    let component = detect_component();
    let asset = select_release_asset_for(&release, kind, component);
    let available = is_newer_version(&release.tag_name, &current);
    Ok(UpdateStatus {
        current,
        latest,
        available,
        kind,
        component,
        asset,
        html_url: release.html_url.clone(),
    })
}

pub fn update_available_message(status: &UpdateStatus) -> String {
    if !status.available {
        return format!("Already up to date (v{}).", status.current);
    }
    if status.asset.is_some() {
        format!(
            "Update available: v{} (current v{}).",
            status.latest, status.current
        )
    } else {
        format!(
            "Update available: v{} (current v{}), but no compatible auto-install asset was found for {} {}. Install manually from the release page.",
            status.latest,
            status.current,
            status.component.name(),
            status.kind.label()
        )
    }
}

pub fn install_update(status: &UpdateStatus) -> Result<String, String> {
    if !status.available {
        return Ok(format!("Already up to date (v{}).", status.current));
    }
    let asset = status.asset.clone().ok_or_else(|| {
        format!(
            "No compatible release asset found for {} {} (v{}).",
            status.component.name(),
            status.kind.label(),
            status.latest
        )
    })?;
    let latest = status.latest.clone();
    let kind = status.kind;
    let component = status.component;

    let tmp_dir =
        std::env::temp_dir().join(format!("opencode-unlimited-update-{}", std::process::id()));
    std::fs::create_dir_all(&tmp_dir).map_err(|e| format!("failed to create temp dir: {e}"))?;
    let download_path = tmp_dir.join(&asset.name);
    download_to(&download_path, &asset.browser_download_url)?;

    let result = match kind {
        InstallKind::AppImage => {
            let appimage = std::env::var("APPIMAGE").map_err(|_| {
                "APPIMAGE env var not set; cannot update AppImage in-place.".to_string()
            })?;
            let dest = std::path::PathBuf::from(appimage);
            make_executable(&download_path)?;
            std::fs::copy(&download_path, &dest)
                .map_err(|e| format!("failed to replace AppImage: {e}"))?;
            make_executable(&dest)?;
            format!("Updated AppImage to v{latest}. Restart the app to use the new version.")
        }
        InstallKind::Deb => {
            let deb_path = download_path.to_string_lossy().to_string();
            let ok = if command_exists("pkexec") {
                Command::new("pkexec")
                    .args(["dpkg", "-i", &deb_path])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            } else if command_exists("sudo") {
                Command::new("sudo")
                    .args(["-n", "dpkg", "-i", &deb_path])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            } else {
                false
            };
            if !ok {
                return Err(format!(
                    "Downloaded v{latest} package but could not install it automatically. Run: sudo dpkg -i {}",
                    download_path.display()
                ));
            }
            format!("Updated .deb package to v{latest}. Restart the app to use the new version.")
        }
        InstallKind::Rpm => {
            let rpm_path = download_path.to_string_lossy().to_string();
            let ok = if command_exists("pkexec") {
                Command::new("pkexec")
                    .args(["rpm", "-Uvh", "--replacepkgs", &rpm_path])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            } else if command_exists("sudo") {
                Command::new("sudo")
                    .args(["-n", "rpm", "-Uvh", "--replacepkgs", &rpm_path])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            } else {
                false
            };
            if !ok {
                return Err(format!(
                    "Downloaded v{latest} package but could not install it automatically. Run: sudo rpm -Uvh --replacepkgs {}",
                    download_path.display()
                ));
            }
            format!("Updated .rpm package to v{latest}. Restart the app to use the new version.")
        }
        InstallKind::Standalone => {
            let name = asset.name.to_lowercase();
            let is_zip = name.ends_with(".zip");
            let is_targz = name.ends_with(".tar.gz") || name.ends_with(".tgz");
            let is_exe = name.ends_with(".exe");

            if is_exe {
                return Err(format!(
                    "Downloaded v{latest} installer to {}. Run it manually to complete the update.",
                    download_path.display()
                ));
            }

            let extract_dir = tmp_dir.join("extract");
            std::fs::create_dir_all(&extract_dir)
                .map_err(|e| format!("failed to create extract dir: {e}"))?;

            if is_zip {
                #[cfg(target_os = "windows")]
                {
                    let out = Command::new("powershell")
                        .args([
                            "-NoProfile",
                            "-Command",
                            &format!(
                                "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
                                download_path.display(),
                                extract_dir.display()
                            ),
                        ])
                        .output()
                        .map_err(|e| format!("failed to run PowerShell Expand-Archive: {e}"))?;
                    if !out.status.success() {
                        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                        return Err(format!("failed to extract update zip: {stderr}"));
                    }
                }
                #[cfg(not(target_os = "windows"))]
                {
                    let out = Command::new("unzip")
                        .args(["-oq"])
                        .arg(&download_path)
                        .arg("-d")
                        .arg(&extract_dir)
                        .output()
                        .map_err(|e| format!("failed to run unzip: {e}"))?;
                    if !out.status.success() {
                        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                        return Err(format!("failed to extract update zip: {stderr}"));
                    }
                }
            } else if is_targz {
                let out = Command::new("tar")
                    .args(["-xzf"])
                    .arg(&download_path)
                    .arg("-C")
                    .arg(&extract_dir)
                    .output()
                    .map_err(|e| format!("failed to run tar: {e}"))?;
                if !out.status.success() {
                    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                    return Err(format!("failed to extract update: {stderr}"));
                }
            } else {
                return Err(format!(
                    "Downloaded v{latest} to {}. Automatic install is not supported for this asset type; install it manually.",
                    download_path.display()
                ));
            }

            let expected = match component {
                AppComponent::Desktop => {
                    if cfg!(target_os = "windows") {
                        "opencode-unlimited-desktop.exe"
                    } else {
                        "opencode-unlimited-desktop"
                    }
                }
                AppComponent::Cli => {
                    if cfg!(target_os = "windows") {
                        "opencode-unlimited.exe"
                    } else {
                        "opencode-unlimited"
                    }
                }
            };

            let mut found: Option<std::path::PathBuf> = None;
            let mut stack = vec![extract_dir.clone()];
            while let Some(dir) = stack.pop() {
                if let Ok(entries) = std::fs::read_dir(&dir) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_dir() {
                            stack.push(p);
                        } else if p.file_name().and_then(|n| n.to_str()) == Some(expected) {
                            found = Some(p);
                            break;
                        }
                    }
                }
                if found.is_some() {
                    break;
                }
            }
            let bin = found.ok_or_else(|| format!("updated archive did not contain {expected}"))?;
            make_executable(&bin)?;
            let exe = std::env::current_exe()
                .map_err(|e| format!("cannot locate current executable: {e}"))?;
            std::fs::copy(&bin, &exe)
                .map_err(|e| format!("failed to replace binary (try with sudo): {e}"))?;
            make_executable(&exe)?;
            format!("Updated binary to v{latest}. Restart the app to use the new version.")
        }
    };
    let _ = std::fs::remove_dir_all(&tmp_dir);
    Ok(result)
}

pub fn perform_update() -> Result<String, String> {
    let status = check_update()?;
    install_update(&status)
}
