use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::Duration;

pub const DEFAULT_PROXY: &str = "http://127.0.0.1:40000";
pub const DEFAULT_INTERVAL_SECS: u64 = 180;
pub const TRACE_URL: &str = "https://www.cloudflare.com/cdn-cgi/trace";
pub const MAX_ATTEMPTS: u32 = 15;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub proxy: String,
    pub interval_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            proxy: DEFAULT_PROXY.to_string(),
            interval_secs: DEFAULT_INTERVAL_SECS,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RuntimeState {
    pub pid: Option<u32>,
    pub mode: Option<String>,
    pub running: bool,
    pub interval_secs: Option<u64>,
    pub seconds_left: Option<u64>,
    pub current_ip: Option<String>,
    pub last_status: Option<String>,
    pub updated_at_unix: Option<u64>,
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("warp-ip-rotator")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn state_path() -> PathBuf {
    config_dir().join("state.json")
}

fn ensure_config_dir() -> io::Result<()> {
    fs::create_dir_all(config_dir())
}

pub fn load_config() -> Config {
    let path = config_path();
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(config: &Config) -> io::Result<()> {
    ensure_config_dir()?;
    let data = serde_json::to_string_pretty(config).map_err(io::Error::other)?;
    fs::write(config_path(), data)
}

pub fn load_state() -> RuntimeState {
    let path = state_path();
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_state(state: &RuntimeState) -> io::Result<()> {
    ensure_config_dir()?;
    let data = serde_json::to_string_pretty(state).map_err(io::Error::other)?;
    fs::write(state_path(), data)
}

pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn fetch_ip(proxy: &str) -> Result<String, String> {
    let output = Command::new("curl")
        .args(["-s", "--max-time", "10", "--proxy", proxy, TRACE_URL])
        .output()
        .map_err(|e| format!("failed to run curl: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if stderr.is_empty() {
            return Err(format!("curl exited with status {}", output.status));
        }
        return Err(format!("curl failed: {stderr}"));
    }

    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        if let Some(ip) = line.strip_prefix("ip=") {
            let ip = ip.trim();
            if !ip.is_empty() {
                return Ok(ip.to_string());
            }
        }
    }
    Err("could not parse IP from Cloudflare trace response".to_string())
}

pub fn service_status() -> String {
    let output = Command::new("warp-cli").args(["status"]).output();
    match output {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !text.is_empty() {
                // Keep it compact: first meaningful line.
                text.lines()
                    .find(|l| !l.trim().is_empty())
                    .unwrap_or("unknown")
                    .trim()
                    .to_string()
            } else {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                if err.is_empty() {
                    "unknown".to_string()
                } else {
                    err
                }
            }
        }
        Err(e) => format!("Unlimited service CLI unavailable: {e}"),
    }
}

pub fn rotate_ip(proxy: &str, previous_ip: Option<&str>) -> Result<String, String> {
    if !command_exists("warp-cli") {
        return Err("Unlimited service CLI not found. Install Unlimited first.".to_string());
    }

    let mut last_seen: Option<String> = None;

    for _attempt in 1..=MAX_ATTEMPTS {
        let _ = Command::new("warp-cli").arg("disconnect").output();
        let _ = Command::new("warp-cli").arg("connect").output();
        thread::sleep(Duration::from_secs(1));

        match fetch_ip(proxy) {
            Ok(current) => {
                let changed = match previous_ip {
                    Some(prev) => current != prev,
                    None => true,
                };
                if changed {
                    return Ok(current);
                }
                last_seen = Some(current);
            }
            Err(_) => {
                // retry
            }
        }
    }

    match last_seen {
        Some(ip) => Ok(ip),
        None => {
            fetch_ip(proxy).map_err(|e| format!("failed to fetch IP after rotation attempts: {e}"))
        }
    }
}

pub fn is_pid_running(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    // /proc check is simple and reliable on Linux.
    PathBuf::from(format!("/proc/{pid}")).exists()
}

pub fn stop_running_process() -> Result<Option<u32>, String> {
    let state = load_state();
    let Some(pid) = state.pid else {
        return Ok(None);
    };
    if !state.running && !is_pid_running(pid) {
        return Ok(None);
    }
    if !is_pid_running(pid) {
        // stale state
        let mut s = state;
        s.running = false;
        s.pid = None;
        s.mode = None;
        s.seconds_left = None;
        s.updated_at_unix = Some(now_unix());
        let _ = save_state(&s);
        return Ok(None);
    }

    // SIGTERM
    let status = Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .map_err(|e| format!("failed to send SIGTERM to pid {pid}: {e}"))?;
    if !status.success() {
        return Err(format!(
            "failed to stop pid {pid} (kill exited with {status})"
        ));
    }

    // Give it a moment to exit.
    for _ in 0..20 {
        if !is_pid_running(pid) {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }

    let mut s = load_state();
    s.running = false;
    s.pid = None;
    s.mode = None;
    s.seconds_left = None;
    s.last_status = Some(format!("Stopped process {pid}"));
    s.updated_at_unix = Some(now_unix());
    let _ = save_state(&s);
    Ok(Some(pid))
}


fn command_exists(name: &str) -> bool {
    Command::new("sh")
        .args(["-lc", "command -v \"$1\" >/dev/null 2>&1", "sh", name])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
pub fn format_seconds(secs: u64) -> String {
    let m = secs / 60;
    let s = secs % 60;
    if m > 0 {
        format!("{m}m {s:02}s")
    } else {
        format!("{s}s")
    }
}

pub const OPENCODE_PROXY: &str = "http://127.0.0.1:40000";

fn run_cmd(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("failed to run {}: {e}", program))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(if stdout.is_empty() { stderr } else { stdout })
    } else {
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        Err(if msg.is_empty() { format!("{} exited with {}", program, out.status) } else { msg })
    }
}

pub fn connect_opencode_proxy() -> Result<String, String> {
    let proxy = OPENCODE_PROXY;
    run_cmd("opencode", &["service", "set", "env", "HTTP_PROXY", proxy])?;
    run_cmd("opencode", &["service", "set", "env", "HTTPS_PROXY", proxy])?;
    run_cmd("opencode", &["service", "start"])?;
    Ok(format!("Opencode service configured to use proxy {proxy} and started"))
}

pub fn disconnect_opencode_proxy() -> Result<String, String> {
    let _ = run_cmd("opencode", &["service", "unset", "env", "HTTP_PROXY"]);
    let _ = run_cmd("opencode", &["service", "unset", "env", "HTTPS_PROXY"]);
    run_cmd("opencode", &["service", "start"])?;
    Ok("Opencode proxy env removed and service started (normal network)".to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpencodeConnectionReport {
    pub pid: u64,
    pub env_ok: bool,
    pub proxied: usize,
    pub direct: usize,
    pub socket_check_available: bool,
    pub socket_check_tool: String,
}

pub fn parse_opencode_pid(info_json: &str) -> Result<u64, String> {
    let v: serde_json::Value = serde_json::from_str(info_json)
        .map_err(|e| format!("failed to parse opencode api info: {e}"))?;
    v.get("pid")
        .and_then(|p| p.as_u64().or_else(|| p.as_i64().and_then(|x| u64::try_from(x).ok())))
        .ok_or_else(|| "opencode api info missing pid".to_string())
}

pub fn has_proxy_env(vars: &[String], proxy: &str) -> bool {
    let http = format!("HTTP_PROXY={proxy}");
    let https = format!("HTTPS_PROXY={proxy}");
    vars.iter().any(|v| v == &http) && vars.iter().any(|v| v == &https)
}

pub fn count_proxy_sockets_from_ss(ss_output: &str, pid: u64) -> (usize, usize) {
    let pid_marker = format!("pid={pid},");
    let mut proxied = 0usize;
    let mut direct = 0usize;
    for line in ss_output.lines() {
        if !line.contains(&pid_marker) {
            continue;
        }
        // Heuristic: local proxy endpoint.
        if line.contains("127.0.0.1:40000") || line.contains("[::1]:40000") {
            proxied += 1;
        }
        let is_loopback = line.contains("127.0.0.1") || line.contains("[::1]");
        let is_web_port = line.contains(":443") || line.contains(":80");
        if !is_loopback && is_web_port {
            direct += 1;
        }
    }
    (proxied, direct)
}

pub fn format_opencode_connection_report(r: &OpencodeConnectionReport) -> String {
    let mut msg = format!("service pid={} | ", r.pid);
    if !r.socket_check_available {
        if r.env_ok {
            msg.push_str("CONFIGURED - proxy env is set, but socket check unavailable (missing ss/lsof); send a prompt then recheck");
        } else {
            msg.push_str("NO - proxy env not set; socket check unavailable (missing ss/lsof)");
        }
        return msg;
    }

    if r.env_ok && r.proxied > 0 && r.direct == 0 {
        msg.push_str("YES - model egress is going through Unlimited proxy 127.0.0.1:40000");
    } else if r.env_ok && r.direct == 0 {
        msg.push_str("CONFIGURED - service proxy env set, no active proxy connection (send a prompt then check again)");
    } else if !r.env_ok {
        msg.push_str(&format!(
            "NO - service proxy env not set (proxied={} direct={} tool={})",
            r.proxied, r.direct, r.socket_check_tool
        ));
    } else {
        msg.push_str(&format!(
            "NO - model egress NOT via Unlimited proxy (env_ok={} proxied={} direct={} tool={})",
            r.env_ok, r.proxied, r.direct, r.socket_check_tool
        ));
    }
    msg
}

pub fn check_opencode_connection() -> Result<String, String> {
    let info = run_cmd("opencode", &["api", "get", "/api/info"])
        .map_err(|e| format!("opencode service not reachable: {e}"))?;
    let pid = parse_opencode_pid(&info)?;

    let environ_path = format!("/proc/{pid}/environ");
    let environ = std::fs::read(&environ_path)
        .map_err(|e| format!("failed to read {environ_path}: {e}"))?;
    let vars: Vec<String> = environ
        .split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).to_string())
        .collect();
    let env_ok = has_proxy_env(&vars, OPENCODE_PROXY);

    let (socket_check_available, socket_check_tool, proxied, direct) = if command_exists("ss") {
        let ss_out = Command::new("ss")
            .args(["-tnp"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default();
        let (p, d) = count_proxy_sockets_from_ss(&ss_out, pid);
        (true, "ss".to_string(), p, d)
    } else if command_exists("lsof") {
        // Fallback: lsof output differs from ss; use a simple marker match.
        let out = Command::new("lsof")
            .args(["-nP", "-p", &pid.to_string(), "-iTCP", "-sTCP:ESTABLISHED"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default();
        let mut proxied = 0usize;
        let mut direct = 0usize;
        for line in out.lines() {
            if line.contains("127.0.0.1:40000") || line.contains("[::1]:40000") {
                proxied += 1;
            }
            let is_loopback = line.contains("127.0.0.1") || line.contains("[::1]");
            let is_web_port = line.contains(":443") || line.contains(":80");
            if !is_loopback && is_web_port {
                direct += 1;
            }
        }
        (true, "lsof".to_string(), proxied, direct)
    } else {
        (false, "none".to_string(), 0, 0)
    };

    Ok(format_opencode_connection_report(&OpencodeConnectionReport {
        pid,
        env_ok,
        proxied,
        direct,
        socket_check_available,
        socket_check_tool,
    }))
}




/// Checks whether the local proxy at 127.0.0.1:40000 can serve proxied HTTP and HTTPS requests.
#[allow(dead_code)]
pub fn check_opencode_proxy() -> Result<String, String> {
    let proxy = OPENCODE_PROXY;
    let http_ok = Command::new("curl")
        .args([
            "-s",
            "--max-time",
            "8",
            "--proxy",
            proxy,
            "http://example.com",
        ])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    let https_ok = Command::new("curl")
        .args([
            "-s",
            "--max-time",
            "8",
            "--proxy",
            proxy,
            "https://www.cloudflare.com/cdn-cgi/trace",
        ])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    match (http_ok, https_ok) {
        (true, true) => Ok("Proxy OK on 127.0.0.1:40000 (HTTP + HTTPS)".to_string()),
        (true, false) => Ok("Proxy partial on 127.0.0.1:40000 (HTTP ok, HTTPS failed)".to_string()),
        (false, true) => Ok("Proxy partial on 127.0.0.1:40000 (HTTPS ok, HTTP failed)".to_string()),
        (false, false) => {
            Err("No proxy connection on 127.0.0.1:40000 (HTTP/HTTPS failed)".to_string())
        }
    }
}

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
    Standalone,
}

impl InstallKind {
    pub fn label(self) -> &'static str {
        match self {
            InstallKind::AppImage => "AppImage",
            InstallKind::Deb => "deb package",
            InstallKind::Standalone => "standalone binary",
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

    if let Ok(exe) = std::env::current_exe() {
        if let Ok(out) = Command::new("dpkg").args(["-S"]).arg(&exe).output() {
            if out.status.success() {
                return InstallKind::Deb;
            }
        }
        // Common deb install path fallback.
        if exe.starts_with("/usr/") {
            // If installed via package manager path, prefer deb flow when dpkg exists.
            if Command::new("dpkg").arg("--version").output().is_ok() {
                // But don't force deb if dpkg doesn't own it; standalone is safer.
            }
        }
    }

    InstallKind::Standalone
}

pub fn fetch_latest_release() -> Result<ReleaseInfo, String> {
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: opencode-unlimited-updater",
            RELEASES_API_LATEST,
        ])
        .output()
        .map_err(|e| format!("failed to run curl: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        return Err(format!("failed to fetch latest release: {msg}"));
    }

    serde_json::from_slice::<ReleaseInfo>(&output.stdout)
        .map_err(|e| format!("failed to parse release JSON: {e}"))
}

fn arch_asset_suffixes(kind: InstallKind) -> Vec<&'static str> {
    match kind {
        InstallKind::AppImage => vec!["x86_64.AppImage", "amd64.AppImage"],
        InstallKind::Deb => vec!["_amd64.deb", "amd64.deb", "x86_64.deb"],
        InstallKind::Standalone => vec!["linux-x86_64.tar.gz", "x86_64.tar.gz"],
    }
}

pub fn select_release_asset(release: &ReleaseInfo, kind: InstallKind) -> Option<ReleaseAsset> {
    let suffixes = arch_asset_suffixes(kind);
    for s in suffixes {
        if let Some(a) = release
            .assets
            .iter()
            .find(|a| a.name.ends_with(s) || a.name.contains(s))
        {
            return Some(a.clone());
        }
    }
    None
}

fn download_to(path: &std::path::Path, url: &str) -> Result<(), String> {
    let out = Command::new("curl")
        .args(["-fL", "--retry", "3", "-o"])
        .arg(path)
        .arg(url)
        .output()
        .map_err(|e| format!("failed to run curl: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        return Err(format!("download failed: {msg}"));
    }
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

fn can_write_to(path: &std::path::Path) -> bool {
    if let Some(parent) = path.parent() {
        if std::fs::metadata(parent)
            .map(|m| !m.permissions().readonly())
            .unwrap_or(false)
        {
            // Try a real probe.
            let probe = parent.join(format!(".warp-update-probe-{}", std::process::id()));
            if std::fs::write(&probe, b"").is_ok() {
                let _ = std::fs::remove_file(&probe);
                return true;
            }
        }
    }
    false
}

fn install_file_with_privileges(
    src: &std::path::Path,
    dest: &std::path::Path,
    mode: &str,
) -> Result<(), String> {
    let src_s = src.to_string_lossy().to_string();
    let dest_s = dest.to_string_lossy().to_string();

    // Try direct move/copy first.
    if can_write_to(dest) {
        if std::fs::rename(src, dest).is_err() {
            std::fs::copy(src, dest)
                .map_err(|e| format!("failed to copy to {}: {e}", dest.display()))?;
            let _ = std::fs::remove_file(src);
        }
        make_executable(dest)?;
        return Ok(());
    }

    if command_exists("pkexec") {
        let out = Command::new("pkexec")
            .args(["install", "-m", mode, &src_s, &dest_s])
            .output()
            .map_err(|e| format!("failed to run pkexec: {e}"))?;
        if out.status.success() {
            return Ok(());
        }
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        return Err(format!("privileged install failed (pkexec): {msg}"));
    }

    if command_exists("sudo") {
        let out = Command::new("sudo")
            .args(["-n", "install", "-m", mode, &src_s, &dest_s])
            .output()
            .map_err(|e| format!("failed to run sudo: {e}"))?;
        if out.status.success() {
            return Ok(());
        }
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        if msg.to_lowercase().contains("password is required") {
            return Err(format!(
                "no permission to write {}. Run manually:\n  sudo install -m {} {} {}",
                dest.display(), mode, src.display(), dest.display()
            ));
        }
        return Err(format!("privileged install failed (sudo): {msg}"));
    }

    Err(format!(
        "no permission to write {} and no privilege tool found (pkexec/sudo). Run manually:\n  sudo install -m {} {} {}",
        dest.display(), mode, src.display(), dest.display()
    ))
}

pub fn perform_update() -> Result<String, String> {
    let release = fetch_latest_release()?;
    let latest = normalize_version(&release.tag_name);
    let current = current_version().to_string();

    if !is_newer_version(&release.tag_name, &current) {
        return Ok(format!("Already up to date (v{current})."));
    }

    let kind = detect_install_kind();
    let asset = select_release_asset(&release, kind).ok_or_else(|| {
        format!(
            "No compatible release asset found for {} (v{latest}).",
            kind.label()
        )
    })?;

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
            install_file_with_privileges(&download_path, &dest, "755")?;
            format!("Updated AppImage to v{latest}. Restart the app to use the new version.")
        }
        InstallKind::Deb => {
            // Install deb system-wide. Prefer pkexec, then sudo -n.
            let deb_path = download_path.to_string_lossy().to_string();
            let pkexec = Command::new("pkexec")
                .args(["dpkg", "-i", &deb_path])
                .status();
            let ok = match pkexec {
                Ok(s) if s.success() => true,
                _ => {
                    matches!(Command::new("sudo").args(["-n", "dpkg", "-i", &deb_path]).status(), Ok(s) if s.success())
                }
            };
            if !ok {
                return Err(format!(
                    "Downloaded v{latest} package but could not install it automatically.\nRun:\n  sudo dpkg -i {}",
                    download_path.display()
                ));
            }
            format!("Updated .deb package to v{latest}. Restart the app to use the new version.")
        }
        InstallKind::Standalone => {
            // Extract binary from tar.gz
            let extract_dir = tmp_dir.join("extract");
            std::fs::create_dir_all(&extract_dir)
                .map_err(|e| format!("failed to create extract dir: {e}"))?;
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

            // Find the binary inside extracted folder.
            let mut found: Option<std::path::PathBuf> = None;
            let mut stack = vec![extract_dir.clone()];
            while let Some(dir) = stack.pop() {
                if let Ok(entries) = std::fs::read_dir(&dir) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_dir() {
                            stack.push(p);
                        } else if p.file_name().and_then(|n| n.to_str()) == Some("opencode-unlimited")
                        {
                            found = Some(p);
                            break;
                        }
                    }
                }
                if found.is_some() {
                    break;
                }
            }
            let bin = found.ok_or_else(|| {
                "updated archive did not contain opencode-unlimited binary".to_string()
            })?;
            make_executable(&bin)?;

            let exe = std::env::current_exe()
                .map_err(|e| format!("cannot locate current executable: {e}"))?;
            install_file_with_privileges(&bin, &exe, "755")?;
            format!("Updated binary to v{latest}. Restart the app to use the new version.")
        }
    };

    let _ = std::fs::remove_dir_all(&tmp_dir);
    Ok(result)
}

fn run_privileged_shell(script: &str) -> Result<String, String> {
    // Prefer pkexec for GUI-friendly auth prompt.
    if command_exists("pkexec") {
        let out = Command::new("pkexec")
            .args(["bash", "-lc", script])
            .output()
            .map_err(|e| format!("failed to run pkexec: {e}"))?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
        }
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        return Err(format!("privileged command failed (pkexec): {msg}"));
    }

    if command_exists("sudo") {
        let out = Command::new("sudo")
            .args(["-n", "bash", "-lc", script])
            .output()
            .map_err(|e| format!("failed to run sudo: {e}"))?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
        }
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        if msg.to_lowercase().contains("password is required") || msg.to_lowercase().contains("a password is required") {
            return Err("privileged command requires sudo password. Re-run the action from a terminal with sudo, or install/configure pkexec.".to_string());
        }
        return Err(format!("privileged command failed (sudo): {msg}"));
    }

    Err("No privilege escalation tool found (need pkexec or sudo). Run the command manually as root.".to_string())
}

pub fn enable_unlimited_service() -> Result<String, String> {
    ensure_systemd_available()?;
    run_privileged_shell("systemctl enable --now warp-svc")?;
    // Verify
    let status = Command::new("systemctl")
        .args(["is-active", "warp-svc"])
        .output();
    let active = status
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    if active == "active" {
        Ok("Unlimited service enabled (active).".to_string())
    } else {
        Ok(format!(
            "Enable command completed (service: {}).",
            if active.is_empty() {
                "unknown"
            } else {
                &active
            }
        ))
    }
}

fn run_user_cmd(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("failed to run {program}: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let text = if !stdout.is_empty() {
        stdout
    } else {
        stderr.clone()
    };
    if out.status.success() {
        Ok(text)
    } else {
        Err(if !stderr.is_empty() {
            stderr
        } else {
            format!("{program} exited with {}", out.status)
        })
    }
}

fn svc_cli_try(args_list: &[&[&str]]) -> (bool, String) {
    let mut last = String::new();
    for args in args_list {
        match run_user_cmd("warp-cli", args) {
            Ok(out) => return (true, out),
            Err(e) => last = e,
        }
    }
    (false, last)
}

pub fn install_unlimited() -> Result<String, String> {
    ensure_supported_linux_install_env()?;
    ensure_systemd_available()?;
    // Privileged install script (runs as root via pkexec/sudo).
    let script = r#"
set -Eeuo pipefail
export DEBIAN_FRONTEND=noninteractive
PROXY_PORT=40000

if ! command -v apt-get >/dev/null 2>&1; then
  echo "Error: Ubuntu/Debian-based system required." >&2
  exit 1
fi

ARCH="$(dpkg --print-architecture)"
if [[ "$ARCH" != "amd64" && "$ARCH" != "arm64" ]]; then
  echo "Error: Unsupported architecture: $ARCH" >&2
  exit 1
fi

apt-get update
apt-get install -y curl ca-certificates gnupg lsb-release

install -d -m 0755 /usr/share/keyrings
curl -fsSL https://pkg.cloudflareclient.com/pubkey.gpg \
  | gpg --yes --dearmor --output /usr/share/keyrings/cloudflare-warp-archive-keyring.gpg
chmod 0644 /usr/share/keyrings/cloudflare-warp-archive-keyring.gpg

CODENAME="$(lsb_release -cs)"
echo "deb [signed-by=/usr/share/keyrings/cloudflare-warp-archive-keyring.gpg] https://pkg.cloudflareclient.com/ ${CODENAME} main" \
  > /etc/apt/sources.list.d/cloudflare-client.list

apt-get update
apt-get install -y cloudflare-warp

systemctl enable --now warp-svc
systemctl is-active --quiet warp-svc
"#;
    run_privileged_shell(script)?;

    // Give daemon a moment to come up before client config.
    thread::sleep(Duration::from_secs(1));

    // Register/accept ToS (command name varies across versions; try common forms).
    let (reg_ok, reg_msg) = svc_cli_try(&[
        &["--accept-tos", "registration", "new"],
        &["--accept-tos", "register"],
        &["registration", "new"],
        &["register"],
    ]);

    // Configure proxy mode as the current user (warp-cli client config).
    let (port_ok, port_msg) = svc_cli_try(&[
        &["--accept-tos", "proxy", "port", "40000"],
        &["proxy", "port", "40000"],
    ]);
    let (mode_ok, mode_msg) =
        svc_cli_try(&[&["--accept-tos", "mode", "proxy"], &["mode", "proxy"]]);

    // Best effort connect (not fatal if user/network needs manual step).
    let (connect_ok, _connect_msg) = svc_cli_try(&[&["--accept-tos", "connect"], &["connect"]]);

    let cli_ok = command_exists("warp-cli");
    let svc_ok = command_exists("warp-svc");
    let svc_active = Command::new("systemctl")
        .args(["is-active", "warp-svc"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    if !cli_ok || !svc_ok {
        return Err(format!(
            "Install finished but verification failed (service CLI missing: {}, service daemon missing: {}).",
            if cli_ok { "ok" } else { "missing" },
            if svc_ok { "ok" } else { "missing" }
        ));
    }

    let mut msg = "Installation done. Unlimited installed".to_string();
    if svc_active == "active" {
        msg.push_str(" and service is active");
    } else {
        msg.push_str(&format!(" (service: {svc_active})"));
    }

    if reg_ok {
        msg.push_str(". Registration ok");
    } else {
        msg.push_str(". Registration may need manual step");
    }
    if port_ok && mode_ok {
        msg.push_str(". Proxy set to 127.0.0.1:40000");
    } else {
        msg.push_str(&format!(
            ". Proxy config issue (port: {}, mode: {})",
            if port_ok { "ok" } else { "failed" },
            if mode_ok { "ok" } else { "failed" }
        ));
    }
    if connect_ok {
        msg.push_str(". Connected");
    }

    // Include a short hint only when something failed.
    if !reg_ok || !port_ok || !mode_ok {
        let detail = [
            (!reg_ok).then_some(reg_msg),
            (!port_ok).then_some(port_msg),
            (!mode_ok).then_some(mode_msg),
        ]
        .into_iter()
        .flatten()
        .find(|s| !s.is_empty());
        if let Some(d) = detail {
            msg.push_str(&format!(
                " ({})",
                d.lines().next().unwrap_or("check Unlimited service")
            ));
        }
    }

    msg.push('.');
    Ok(msg)
}


#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyStatus {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

#[allow(dead_code)]
pub fn check_dependencies() -> Vec<DependencyStatus> {
    let mut out = Vec::new();
    for name in ["warp-cli", "warp-svc", "curl", "opencode", "ss"] {
        let ok = command_exists(name);
        out.push(DependencyStatus {
            name: name.to_string(),
            ok,
            detail: if ok { "Installed".to_string() } else { "Missing".to_string() },
        });
    }
    out
}

#[allow(dead_code)]
pub fn missing_dependencies() -> Vec<String> {
    check_dependencies().into_iter().filter(|d| !d.ok).map(|d| d.name).collect()
}

#[allow(dead_code)]
fn ensure_supported_linux_install_env() -> Result<(), String> {
    if !cfg!(target_os = "linux") {
        return Err("Automatic install is supported on Linux only.".to_string());
    }
    if !command_exists("apt-get") || !command_exists("dpkg") {
        return Err("Automatic install currently supports Debian/Ubuntu systems (apt-get + dpkg required).".to_string());
    }
    Ok(())
}

fn ensure_systemd_available() -> Result<(), String> {
    if !command_exists("systemctl") {
        return Err("systemctl is required to manage the Unlimited service.".to_string());
    }
    Ok(())
}

#[allow(dead_code)]
pub fn install_curl() -> Result<String, String> {
    ensure_supported_linux_install_env()?;
    run_privileged_shell("DEBIAN_FRONTEND=noninteractive apt-get update && apt-get install -y curl")?;
    if command_exists("curl") {
        Ok("curl installed.".to_string())
    } else {
        Err("curl install command completed but curl is still missing".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_version_nums_handles_prefix_and_suffix() {
        assert_eq!(parse_version_nums("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_version_nums("1.2"), Some((1, 2, 0)));
        assert_eq!(parse_version_nums("1.2.3-beta"), Some((1, 2, 3)));
    }

    #[test]
    fn newer_version_compare_works() {
        assert!(is_newer_version("v1.2.4", "1.2.3"));
        assert!(!is_newer_version("1.2.3", "1.2.3"));
        assert!(!is_newer_version("1.2.2", "1.2.3"));
    }

    #[test]
    fn select_release_asset_picks_matching_suffix() {
        let release = ReleaseInfo {
            tag_name: "v1.0.0".into(),
            html_url: None,
            assets: vec![
                ReleaseAsset { name: "opencode-unlimited-x86_64.AppImage".into(), browser_download_url: "https://example.com/appimage".into() },
                ReleaseAsset { name: "opencode-unlimited_1.0.0_amd64.deb".into(), browser_download_url: "https://example.com/deb".into() },
            ],
        };
        let asset = select_release_asset(&release, InstallKind::Deb).unwrap();
        assert!(asset.name.ends_with(".deb"));
    }

    #[test]
    fn parse_opencode_pid_accepts_number() {
        let pid = parse_opencode_pid("{\"pid\":12345}").unwrap();
        assert_eq!(pid, 12345);
    }

    #[test]
    fn has_proxy_env_requires_http_and_https() {
        let vars = vec!["HTTP_PROXY=http://127.0.0.1:40000".to_string(), "HTTPS_PROXY=http://127.0.0.1:40000".to_string()];
        assert!(has_proxy_env(&vars, OPENCODE_PROXY));
        let vars = vec!["HTTP_PROXY=http://127.0.0.1:40000".to_string()];
        assert!(!has_proxy_env(&vars, OPENCODE_PROXY));
    }

    #[test]
    fn count_proxy_sockets_detects_proxy_and_direct() {
        let ss = "ESTAB 0 0 10.0.0.2:5555 1.1.1.1:443 users:((\"opencode\",pid=99,fd=3))\nESTAB 0 0 10.0.0.2:5556 127.0.0.1:40000 users:((\"opencode\",pid=99,fd=4))\n";
        let (proxied, direct) = count_proxy_sockets_from_ss(ss, 99);
        assert_eq!(proxied, 1);
        assert_eq!(direct, 1);
    }

    #[test]
    fn format_report_handles_missing_socket_tool() {
        let msg = format_opencode_connection_report(&OpencodeConnectionReport {
            pid: 1,
            env_ok: true,
            proxied: 0,
            direct: 0,
            socket_check_available: false,
            socket_check_tool: "none".into(),
        });
        assert!(msg.contains("socket check unavailable"));
    }

    #[test]
    fn format_report_reports_env_not_set() {
        let msg = format_opencode_connection_report(&OpencodeConnectionReport {
            pid: 2,
            env_ok: false,
            proxied: 0,
            direct: 1,
            socket_check_available: true,
            socket_check_tool: "ss".into(),
        });
        assert!(msg.contains("proxy env not set"));
    }
}
