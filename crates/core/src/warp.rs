use crate::config::{MAX_ATTEMPTS, TRACE_URL, load_state, now_unix, save_state};
use crate::platform::{command_exists, run_privileged_shell};
#[allow(unused_imports)]
use std::ffi::{OsStr, OsString};
use std::process::Command;
use std::thread;
use std::time::Duration;

pub fn fetch_ip(proxy: &str) -> Result<String, String> {
    let client = reqwest::blocking::Client::builder()
        .proxy(reqwest::Proxy::all(proxy).map_err(|e| format!("invalid proxy {proxy}: {e}"))?)
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| format!("failed to build HTTP client: {e}"))?;
    let text = client
        .get(TRACE_URL)
        .send()
        .map_err(|e| format!("failed to fetch trace: {e}"))?
        .error_for_status()
        .map_err(|e| format!("trace request failed: {e}"))?
        .text()
        .map_err(|e| format!("failed to read trace body: {e}"))?;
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
    let output = Command::new(warp_cli_program()).args(["status"]).output();
    match output {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !text.is_empty() {
                return text
                    .lines()
                    .find(|l| !l.trim().is_empty())
                    .unwrap_or("unknown")
                    .trim()
                    .to_string();
            }
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if !err.is_empty() {
                return err;
            }
            "unknown".to_string()
        }
        Err(e) => format!("Unlimited service CLI unavailable: {e}"),
    }
}

pub fn rotate_ip(proxy: &str, previous_ip: Option<&str>) -> Result<String, String> {
    if !warp_cli_exists() {
        return Err("Unlimited service CLI not found. Install Unlimited first.".to_string());
    }
    // Manual-first: if warp-svc is already active (user-managed), do not block on
    // enable/start commands; just rotate via warp-cli.
    #[cfg(target_os = "linux")]
    {
        let active = Command::new("systemctl")
            .args(["is-active", "warp-svc"])
            .output()
            .ok()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if !active {
            // Best-effort enable/start for the button-click workflow.
            let _ = run_privileged_shell("systemctl enable --now warp-svc");
        }
    }
    let mut last_seen: Option<String> = None;
    for _attempt in 1..=MAX_ATTEMPTS {
        let _ = Command::new(warp_cli_program()).arg("disconnect").output();
        let _ = Command::new(warp_cli_program()).arg("connect").output();
        thread::sleep(Duration::from_secs(1));
        match fetch_ip(proxy) {
            Ok(current) => {
                let changed = match previous_ip {
                    Some(prev) => current != prev,
                    None => true,
                };
                if changed {
                    remember_ip(&current);
                    return Ok(current);
                }
                last_seen = Some(current);
            }
            Err(_) => {}
        }
    }
    match last_seen {
        Some(ip) => {
            remember_ip(&ip);
            Ok(ip)
        }
        None => {
            let ip = fetch_ip(proxy)
                .map_err(|e| format!("failed to fetch IP after rotation attempts: {e}"))?;
            remember_ip(&ip);
            Ok(ip)
        }
    }
}

fn remember_ip(ip: &str) {
    let mut state = load_state();
    state.current_ip = Some(ip.to_string());
    state.updated_at_unix = Some(now_unix());
    let _ = save_state(&state);
}

fn warp_cli_program() -> std::ffi::OsString {
    if command_exists("warp-cli") {
        return std::ffi::OsString::from("warp-cli");
    }
    #[cfg(windows)]
    {
        let candidates = [
            r"C:\Program Files\Cloudflare\Cloudflare WARP\warp-cli.exe",
            r"C:\Program Files (x86)\Cloudflare\Cloudflare WARP\warp-cli.exe",
        ];
        for c in candidates {
            if std::path::Path::new(c).exists() {
                return std::ffi::OsString::from(c);
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let candidates = [
            "/Applications/Cloudflare WARP.app/Contents/Resources/warp-cli",
            "/usr/local/bin/warp-cli",
            "/opt/homebrew/bin/warp-cli",
        ];
        for c in candidates {
            if std::path::Path::new(c).exists() {
                return std::ffi::OsString::from(c);
            }
        }
    }
    std::ffi::OsString::from("warp-cli")
}

fn warp_cli_exists() -> bool {
    let p = warp_cli_program();
    if p == std::ffi::OsString::from("warp-cli") {
        return command_exists("warp-cli");
    }
    std::path::Path::new(&p).exists()
}

fn warp_svc_installed() -> bool {
    #[cfg(target_os = "linux")]
    {
        return command_exists("warp-svc")
            || std::path::Path::new("/usr/bin/warp-svc").exists()
            || std::path::Path::new("/bin/warp-svc").exists();
    }
    #[cfg(target_os = "macos")]
    {
        return std::path::Path::new("/Applications/Cloudflare WARP.app").exists()
            || std::path::Path::new(
                "/Library/LaunchDaemons/com.cloudflare.1dot1dot1dot1.macos.plist",
            )
            .exists();
    }
    #[cfg(windows)]
    {
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", "Get-Service | Where-Object { $_.Name -match 'Cloudflare.*WARP|WARP' } | Select-Object -First 1 -ExpandProperty Name"])
            .output();
        if let Ok(o) = out {
            if o.status.success() {
                let name = String::from_utf8_lossy(&o.stdout).trim().to_string();
                return !name.is_empty();
            }
        }
        return false;
    }
    #[allow(unreachable_code)]
    false
}

fn run_user_cmd(program: &std::ffi::OsStr, args: &[&str]) -> Result<String, String> {
    let display = program.to_string_lossy().to_string();
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("failed to run {display}: {e}"))?;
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
            format!("{display} exited with {}", out.status)
        })
    }
}

fn svc_cli_try(args_list: &[&[&str]]) -> (bool, String) {
    let mut last = String::new();
    let program = warp_cli_program();
    for args in args_list {
        match run_user_cmd(program.as_os_str(), args) {
            Ok(out) => return (true, out),
            Err(e) => last = e,
        }
    }
    (false, last)
}

fn ensure_systemd_available() -> Result<(), String> {
    if !command_exists("systemctl") {
        return Err("systemctl is required to manage the Unlimited service on Linux.".to_string());
    }
    Ok(())
}

fn configure_unlimited_proxy() -> Result<String, String> {
    // Give the service a moment to come up before client config.
    // If it's already up (manual warp-svc), this is harmless.
    thread::sleep(Duration::from_secs(1));

    let (reg_ok, reg_msg) = svc_cli_try(&[
        &["--accept-tos", "registration", "new"],
        &["--accept-tos", "register"],
        &["registration", "new"],
        &["register"],
    ]);
    let (port_ok, port_msg) = svc_cli_try(&[
        &["--accept-tos", "proxy", "port", "40000"],
        &["proxy", "port", "40000"],
    ]);
    let (mode_ok, mode_msg) =
        svc_cli_try(&[&["--accept-tos", "mode", "proxy"], &["mode", "proxy"]]);
    let (connect_ok, _connect_msg) = svc_cli_try(&[&["--accept-tos", "connect"], &["connect"]]);

    if !warp_cli_exists() {
        return Err("`warp-cli` was not found. Install Unlimited first.".to_string());
    }

    let mut msg = String::new();
    msg.push_str(if reg_ok {
        "Registration ok."
    } else {
        "Registration may need manual step."
    });
    msg.push_str(if port_ok && mode_ok {
        " Proxy set to 127.0.0.1:40000."
    } else {
        " Proxy config may need manual step."
    });
    if connect_ok {
        msg.push_str(" Connected.");
    }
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
                d.lines().next().unwrap_or("check service")
            ));
        }
    }
    Ok(msg)
}

pub fn enable_unlimited_service() -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        ensure_systemd_available()?;

        // Manual-first: if warp-svc is already active (e.g. user runs it manually as root),
        // don't require sudo/systemctl; just configure the local proxy.
        let already_active = Command::new("systemctl")
            .args(["is-active", "warp-svc"])
            .output()
            .ok()
            .map(|o| o.status.success())
            .unwrap_or(false);

        if already_active {
            let config_msg = configure_unlimited_proxy()?;
            return Ok(format!(
                "Unlimited service already active (manual/system). {config_msg}"
            ));
        }

        run_privileged_shell("systemctl enable --now warp-svc")?;
        let active = Command::new("systemctl")
            .args(["is-active", "warp-svc"])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        let service_msg = if active == "active" {
            "Unlimited service enabled (active).".to_string()
        } else {
            format!(
                "Unlimited service enable command completed (service: {}).",
                if active.is_empty() {
                    "unknown"
                } else {
                    &active
                }
            )
        };
        let config_msg = configure_unlimited_proxy()?;
        return Ok(format!("{service_msg} {config_msg}"));
    }
    #[cfg(target_os = "macos")]
    {
        run_privileged_shell(
            "launchctl enable system/com.cloudflare.1dot1dot1dot1.macos 2>/dev/null || true; launchctl kickstart -k system/com.cloudflare.1dot1dot1dot1.macos 2>/dev/null || true",
        )?;
        let config_msg = configure_unlimited_proxy()?;
        return Ok(format!(
            "Unlimited service enabled/started (macOS). {config_msg}"
        ));
    }
    #[cfg(windows)]
    {
        let _ = run_privileged_shell(
            "$svc = Get-Service | Where-Object { $_.Name -match 'Cloudflare.*WARP|WARP' } | Select-Object -First 1; if ($null -eq $svc) { throw 'Cloudflare WARP service not found' }; Set-Service -Name $svc.Name -StartupType Automatic; Start-Service -Name $svc.Name -ErrorAction SilentlyContinue",
        );
        let config_msg = configure_unlimited_proxy()?;
        return Ok(format!(
            "Enable/start command sent for Cloudflare WARP service (Windows). {config_msg}"
        ));
    }
    #[allow(unreachable_code)]
    Err("Unsupported platform".to_string())
}

pub fn install_unlimited() -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        // Manual-first: if WARP CLI+service are already installed (e.g. user manages
        // warp-svc manually with systemctl/sudo), skip package installation and just
        // ensure the service is enabled + proxy is configured.
        if warp_cli_exists() && warp_svc_installed() {
            let enabled = enable_unlimited_service()?;
            return Ok(format!("Unlimited already installed. {enabled}"));
        }

        if !command_exists("apt-get") || !command_exists("dpkg") {
            return Err("Automatic install currently supports Debian/Ubuntu systems (apt-get + dpkg required).".to_string());
        }
        ensure_systemd_available()?;
        let script = r#"
set -Eeuo pipefail
export DEBIAN_FRONTEND=noninteractive
if ! command -v apt-get >/dev/null 2>&1; then echo "Error: Ubuntu/Debian-based system required." >&2; exit 1; fi
apt-get update
apt-get install -y curl ca-certificates gnupg lsb-release
install -d -m 0755 /usr/share/keyrings
curl -fsSL https://pkg.cloudflareclient.com/pubkey.gpg | gpg --yes --dearmor --output /usr/share/keyrings/cloudflare-warp-archive-keyring.gpg
chmod 0644 /usr/share/keyrings/cloudflare-warp-archive-keyring.gpg
CODENAME="$(lsb_release -cs)"
echo "deb [signed-by=/usr/share/keyrings/cloudflare-warp-archive-keyring.gpg] https://pkg.cloudflareclient.com/ ${CODENAME} main" > /etc/apt/sources.list.d/cloudflare-client.list
apt-get update
apt-get install -y cloudflare-warp
systemctl enable --now warp-svc
"#;
        run_privileged_shell(script)?;
    }
    #[cfg(target_os = "macos")]
    {
        let script = r#"
set -Eeuo pipefail
TMP="/tmp/Cloudflare_WARP.pkg"
curl -fL "https://1111-releases.cloudflareclient.com/mac/latest" -o "$TMP"
installer -pkg "$TMP" -target /
rm -f "$TMP"
launchctl kickstart -k system/com.cloudflare.1dot1dot1dot1.macos 2>/dev/null || true
"#;
        run_privileged_shell(script)?;
    }
    #[cfg(windows)]
    {
        let script = r#"
$ErrorActionPreference = "Stop"
$tmp = Join-Path $env:TEMP "Cloudflare_WARP.msi"
Invoke-WebRequest -Uri "https://1111-releases.cloudflareclient.com/windows/latest" -OutFile $tmp
Start-Process msiexec.exe -Wait -ArgumentList "/i `"$tmp`" /qn"
Remove-Item $tmp -Force -ErrorAction SilentlyContinue
$svc = Get-Service | Where-Object { $_.Name -match 'Cloudflare.*WARP|WARP' } | Select-Object -First 1
if ($null -ne $svc) { Start-Service -Name $svc.Name -ErrorAction SilentlyContinue }
"#;
        run_privileged_shell(script)?;
    }

    let config_msg = configure_unlimited_proxy()?;
    Ok(format!(
        "Installation done. Unlimited installed. {config_msg}"
    ))
}

#[allow(dead_code)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DependencyStatus {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

#[allow(dead_code)]
pub fn check_dependencies() -> Vec<DependencyStatus> {
    let mut out = Vec::new();
    let cli_ok = warp_cli_exists();
    out.push(DependencyStatus {
        name: "warp-cli".to_string(),
        ok: cli_ok,
        detail: if cli_ok {
            "Installed".to_string()
        } else {
            "Missing".to_string()
        },
    });

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    {
        let svc_ok = warp_svc_installed();
        out.push(DependencyStatus {
            name: "warp-svc".to_string(),
            ok: svc_ok,
            detail: if svc_ok {
                "Installed".to_string()
            } else {
                "Missing".to_string()
            },
        });
    }

    for name in ["curl", "opencode"] {
        let ok = command_exists(name);
        out.push(DependencyStatus {
            name: name.to_string(),
            ok,
            detail: if ok {
                "Installed".to_string()
            } else {
                "Missing".to_string()
            },
        });
    }

    #[cfg(target_os = "linux")]
    {
        let ok = command_exists("ss");
        out.push(DependencyStatus {
            name: "ss".to_string(),
            ok,
            detail: if ok {
                "Installed".to_string()
            } else {
                "Missing".to_string()
            },
        });
    }
    #[cfg(target_os = "macos")]
    {
        let ok = command_exists("lsof");
        out.push(DependencyStatus {
            name: "lsof".to_string(),
            ok,
            detail: if ok {
                "Installed".to_string()
            } else {
                "Missing".to_string()
            },
        });
    }
    #[cfg(windows)]
    {
        let ok = command_exists("netstat");
        out.push(DependencyStatus {
            name: "netstat".to_string(),
            ok,
            detail: if ok {
                "Installed".to_string()
            } else {
                "Missing".to_string()
            },
        });
    }
    out
}

#[allow(dead_code)]
pub fn install_curl() -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        if !command_exists("apt-get") || !command_exists("dpkg") {
            return Err("Automatic install currently supports Debian/Ubuntu systems (apt-get + dpkg required).".to_string());
        }
        run_privileged_shell(
            "DEBIAN_FRONTEND=noninteractive apt-get update && apt-get install -y curl",
        )?;
        if command_exists("curl") {
            return Ok("curl installed.".to_string());
        }
        return Err("curl install command completed but curl is still missing".to_string());
    }
    #[cfg(target_os = "macos")]
    {
        return Err(
            "curl is usually preinstalled on macOS. Install Xcode Command Line Tools if missing."
                .to_string(),
        );
    }
    #[cfg(windows)]
    {
        return Err(
            "curl is usually preinstalled on Windows 10+. Install curl manually if missing."
                .to_string(),
        );
    }
    #[allow(unreachable_code)]
    Err("Unsupported platform".to_string())
}
