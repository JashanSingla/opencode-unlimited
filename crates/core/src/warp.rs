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
    let program = warp_cli_program();
    let output = Command::new(&program).args(["status"]).output();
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
        Err(e) => format!(
            "Unlimited service CLI unavailable (using '{}'): {e}",
            program.to_string_lossy()
        ),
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

fn run_user_cmd_with_input(
    program: &std::ffi::OsStr,
    args: &[&str],
    input: &str,
) -> Result<String, String> {
    let display = program.to_string_lossy().to_string();
    let mut child = Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to run {display}: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        let _ = stdin.write_all(input.as_bytes());
    }
    let out = child
        .wait_with_output()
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

fn is_unknown_subcommand(msg: &str) -> bool {
    crate::opencode::is_unknown_subcommand(msg)
}

fn svc_cli_try(args_list: &[&[&str]]) -> (bool, String) {
    let mut last = String::new();
    let mut best_meaningful: Option<String> = None;
    let program = warp_cli_program();
    for args in args_list {
        match run_user_cmd(program.as_os_str(), args) {
            Ok(out) => return (true, out),
            Err(e) => {
                if !is_unknown_subcommand(&e) && best_meaningful.is_none() {
                    best_meaningful = Some(e.clone());
                }
                last = e;
            }
        }
    }
    (false, best_meaningful.unwrap_or(last))
}

fn looks_like_tos_prompt(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("accept terms of service")
        || t.contains("terms of service and privacy policy")
        || t.contains("[y/n]")
}

fn accept_tos_prompt() -> (bool, String) {
    let program = warp_cli_program();
    // Some warp-cli versions prompt for ToS on first interactive command even with
    // --accept-tos on registration. Feed "y" to accept non-interactively.
    for args in [
        &["--accept-tos", "status"][..],
        &["status"][..],
        &["--accept-tos", "registration", "new"][..],
        &["--accept-tos", "register"][..],
    ] {
        match run_user_cmd_with_input(program.as_os_str(), args, "y\n") {
            Ok(out) => return (true, out),
            Err(e) => {
                // If it succeeded in effect but command returned oddly, keep last; we'll retry.
                let _ = e;
            }
        }
    }
    (
        false,
        "could not auto-accept Terms of Service prompt".to_string(),
    )
}

fn ensure_systemd_available() -> Result<(), String> {
    if !command_exists("systemctl") {
        return Err("systemctl is required to manage the Unlimited service on Linux.".to_string());
    }
    Ok(())
}

fn registration_needs_reset(msg: &str) -> bool {
    let m = msg.to_lowercase();
    // Only delete when warp-cli explicitly indicates the existing registration is stale/broken
    // or must be removed. Do NOT delete for "already registered" healthy states.
    m.contains("delete existing registration")
        || m.contains("delete your existing registration")
        || (m.contains("registration")
            && m.contains("delete")
            && (m.contains("missing")
                || m.contains("invalid")
                || m.contains("expired")
                || m.contains("corrupt")))
        || m.contains("missing registration")
        || m.contains("registration missing")
        || m.contains("invalid registration")
        || m.contains("expired registration")
}

fn registration_already_ok(msg: &str) -> bool {
    let m = msg.to_lowercase();
    m.contains("already registered")
        || m.contains("existing registration")
        || m.contains("registration already exists")
        || m.contains("already exists")
        || (m.contains("registered")
            && !m.contains("not registered")
            && !m.contains("unregistered"))
}

#[cfg(test)]
mod tests {
    use super::{is_unknown_subcommand, registration_already_ok, registration_needs_reset};

    #[test]
    fn unknown_subcommand_detects_legacy_register_error() {
        assert!(is_unknown_subcommand(
            "error: unrecognized subcommand 'register'"
        ));
        assert!(is_unknown_subcommand("unknown command: foo"));
        assert!(!is_unknown_subcommand("permission denied"));
    }

    #[test]
    fn registration_needs_reset_only_for_stale_states() {
        assert!(registration_needs_reset("Missing registration"));
        assert!(registration_needs_reset(
            "Please delete existing registration"
        ));
        assert!(!registration_needs_reset("already registered"));
        assert!(!registration_needs_reset(
            "error: unrecognized subcommand 'register'"
        ));
    }

    #[test]
    fn registration_already_ok_detects_registered_states() {
        assert!(registration_already_ok("This device is already registered"));
        assert!(registration_already_ok("existing registration"));
        assert!(!registration_already_ok("not registered"));
        assert!(!registration_already_ok("missing registration"));
    }
}

fn warp_status_looks_ready() -> bool {
    let program = warp_cli_program();
    // If status works, service/CLI are responsive. This is used as a fallback when
    // registration subcommand probing is inconclusive across warp-cli versions.
    let check = |out: String| {
        let l = out.to_lowercase();
        !l.trim().is_empty() && !l.contains("missing registration") && !l.contains("not registered")
    };
    if let Ok(out) = run_user_cmd(program.as_os_str(), &["--accept-tos", "status"]) {
        if check(out.clone()) {
            return true;
        }
        // A real status response (even "missing registration") means CLI is responsive.
        let l = out.to_lowercase();
        if l.contains("missing registration") || l.contains("not registered") {
            return false;
        }
        if !l.trim().is_empty() {
            return true;
        }
    }
    if let Ok(out) = run_user_cmd(program.as_os_str(), &["status"]) {
        return check(out);
    }
    false
}

fn ensure_registration() -> (bool, String) {
    // Manual/already-configured setups: if warp-cli is already responsive and not missing
    // registration, don't churn registration (and don't surface version-specific subcommand errors).
    if warp_status_looks_ready() {
        return (true, String::new());
    }

    // Try to create/register first (works for fresh installs).
    let (ok, msg) = svc_cli_try(&[
        &["--accept-tos", "registration", "new"],
        &["--accept-tos", "register"],
        &["registration", "new"],
        &["register"],
    ]);
    if ok {
        return (true, msg);
    }

    // Already registered / not an error that needs a new registration.
    if registration_already_ok(&msg) {
        return (true, msg);
    }

    // If a stale/expired registration exists, warp-cli may require deleting it first.
    if registration_needs_reset(&msg) {
        let _ = svc_cli_try(&[
            &["--accept-tos", "registration", "delete"],
            &["registration", "delete"],
        ]);
        let (ok2, msg2) = svc_cli_try(&[
            &["--accept-tos", "registration", "new"],
            &["--accept-tos", "register"],
            &["registration", "new"],
            &["register"],
        ]);
        if ok2 || registration_already_ok(&msg2) {
            return (true, msg2);
        }
        return (false, msg2);
    }

    // Unknown subcommand / version mismatch: if status is healthy, don't fail setup.
    if is_unknown_subcommand(&msg) && warp_status_looks_ready() {
        return (true, String::new());
    }

    // If the client is already connected/ready (manual setup), don't fail.
    if warp_status_looks_ready() {
        return (true, msg);
    }

    (false, msg)
}

fn configure_unlimited_proxy() -> Result<String, String> {
    // Give the service a moment to come up before client config.
    // If it's already up (manual warp-svc), this is harmless.
    thread::sleep(Duration::from_secs(1));

    let (mut reg_ok, mut reg_msg) = ensure_registration();
    let (mut port_ok, mut port_msg) = svc_cli_try(&[
        &["--accept-tos", "proxy", "port", "40000"],
        &["proxy", "port", "40000"],
    ]);
    let (mut mode_ok, mut mode_msg) =
        svc_cli_try(&[&["--accept-tos", "mode", "proxy"], &["mode", "proxy"]]);
    let (mut connect_ok, _connect_msg) = svc_cli_try(&[&["--accept-tos", "connect"], &["connect"]]);

    // Some warp-cli builds prompt for ToS interactively (blocking in GUI/no-tty).
    // Auto-accept once, then retry configuration.
    let needs_tos = [&reg_msg, &port_msg, &mode_msg]
        .iter()
        .any(|m| looks_like_tos_prompt(m))
        || (!reg_ok && !port_ok && !mode_ok && !connect_ok);
    if needs_tos && (!reg_ok || !port_ok || !mode_ok) {
        let _ = accept_tos_prompt();
        if !reg_ok {
            let (ok, msg) = ensure_registration();
            reg_ok = ok;
            reg_msg = msg;
        }
        if !port_ok {
            let (ok, msg) = svc_cli_try(&[
                &["--accept-tos", "proxy", "port", "40000"],
                &["proxy", "port", "40000"],
            ]);
            port_ok = ok;
            port_msg = msg;
        }
        if !mode_ok {
            let (ok, msg) = svc_cli_try(&[&["--accept-tos", "mode", "proxy"], &["mode", "proxy"]]);
            mode_ok = ok;
            mode_msg = msg;
        }
        if !connect_ok {
            let (ok, msg) = svc_cli_try(&[&["--accept-tos", "connect"], &["connect"]]);
            connect_ok = ok;
            let _ = msg;
        }
    }

    // If warp-cli is already registered/connected (manual setup), don't treat
    // an unknown "register" subcommand as a hard failure.
    if !reg_ok && (is_unknown_subcommand(&reg_msg) || registration_already_ok(&reg_msg)) {
        if let Ok(status) = run_user_cmd(warp_cli_program().as_os_str(), &["status"]) {
            let sl = status.to_lowercase();
            if sl.contains("connected")
                || sl.contains("status update")
                || sl.contains("success")
                || (!sl.contains("missing registration")
                    && !sl.contains("not registered")
                    && !sl.trim().is_empty())
            {
                reg_ok = true;
                reg_msg.clear();
            }
        }
    }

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

#[cfg(target_os = "linux")]
fn disable_warp_taskbar_autostart() {
    // Best-effort: Cloudflare WARP ships a GUI taskbar autostart entry; we only need warp-svc/warp-cli.
    let script = r#"
for f in /etc/xdg/autostart/*warp*taskbar*.desktop /etc/xdg/autostart/*WarpTaskbar*.desktop /etc/xdg/autostart/com.cloudflare.WarpTaskbar.desktop; do
  [ -f "$f" ] || continue
  if grep -q '^Hidden=' "$f" 2>/dev/null; then
    sed -i 's/^Hidden=.*/Hidden=true/' "$f" 2>/dev/null || true
  else
    printf '\nHidden=true\n' >> "$f" 2>/dev/null || true
  fi
done
pkill -x warp-taskbar >/dev/null 2>&1 || true
"#;
    let _ = run_privileged_shell(script);
}

#[cfg(target_os = "macos")]
fn disable_warp_taskbar_autostart() {
    // Best-effort: disable Cloudflare WARP GUI app autostart/keepalive; keep the system service.
    let script = r#"
for label in com.cloudflare.1dot1dot1dot1.macos.loginlauncherapp com.cloudflare.1dot1dot1dot1.macos.loginlauncheraapp; do
  launchctl bootout gui/$(id -u)/$label >/dev/null 2>&1 || true
  launchctl disable gui/$(id -u)/$label >/dev/null 2>&1 || true
done
pkill -f 'Cloudflare WARP' >/dev/null 2>&1 || true
pkill -f 'CloudflareWARP' >/dev/null 2>&1 || true
exit 0
"#;
    let _ = run_privileged_shell(script);
}

#[cfg(windows)]
fn disable_warp_taskbar_autostart() {
    // Best-effort: stop/disable GUI taskbar autostarts; do not touch WARP service.
    let script = r#"
$ErrorActionPreference = "SilentlyContinue"
Get-Process | Where-Object { $_.ProcessName -match 'Cloudflare.*WARP|warp-taskbar' -and $_.ProcessName -notmatch 'warp-svc' } | Stop-Process -Force
$runBases = @(
  'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run',
  'HKLM:\Software\Microsoft\Windows\CurrentVersion\Run',
  'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run'
)
foreach ($base in $runBases) {
  if (-not (Test-Path $base)) { continue }
  Get-ItemProperty -Path $base | Get-Member -MemberType NoteProperty | ForEach-Object {
    $name = $_.Name
    if ($name -match '^(PSPath|PSParentPath|PSChildName|PSDrive|PSProvider)$') { return }
    $val = (Get-ItemProperty -Path $base -Name $name -ErrorAction SilentlyContinue).$name
    if ($val -is [string] -and $val -match 'Cloudflare.*WARP|warp-taskbar') {
      Remove-ItemProperty -Path $base -Name $name -ErrorAction SilentlyContinue
    }
  }
}
$startup = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Startup'
if (Test-Path $startup) {
  Get-ChildItem -Path $startup -Filter '*Cloudflare*WARP*' -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
  Get-ChildItem -Path $startup -Filter '*warp-taskbar*' -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
}
"#;
    let _ = run_privileged_shell(script);
}

fn post_enable_setup() -> String {
    // Steps requested for both install/enable flows:
    // 2) enable unlimited (already done by caller)  3) connect opencode  4) reset limit once
    let mut parts: Vec<String> = Vec::new();

    match crate::opencode::connect_opencode_proxy() {
        Ok(msg) => parts.push(msg),
        Err(e) => parts.push(format!("OpenCode connect step failed: {e}")),
    }

    let proxy = crate::config::OPENCODE_PROXY.to_string();
    match rotate_ip(&proxy, None) {
        Ok(new_ip) => parts.push(format!("Limit reset once (IP rotated to {new_ip}).")),
        Err(e) => parts.push(format!("Initial limit reset failed: {e}")),
    }

    parts.join(" ")
}

pub fn enable_unlimited_service() -> Result<String, String> {
    enable_unlimited_service_inner(false)
}

pub(crate) fn enable_unlimited_service_inner(fresh_install: bool) -> Result<String, String> {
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
            disable_warp_taskbar_autostart();
            let config_msg = configure_unlimited_proxy()?;
            let setup_msg = post_enable_setup();
            let prefix = if fresh_install {
                "Unlimited service installed and active."
            } else {
                "Unlimited service already active (manual/system)."
            };
            return Ok(format!("{prefix} {config_msg} {setup_msg}"));
        }

        run_privileged_shell("systemctl enable --now warp-svc")?;
        disable_warp_taskbar_autostart();
        let active = Command::new("systemctl")
            .args(["is-active", "warp-svc"])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        let service_msg = if active == "active" {
            if fresh_install {
                "Unlimited service installed and enabled (active).".to_string()
            } else {
                "Unlimited service enabled (active).".to_string()
            }
        } else {
            format!(
                "Unlimited service {} command completed (service: {}).",
                if fresh_install {
                    "install/enable"
                } else {
                    "enable"
                },
                if active.is_empty() {
                    "unknown"
                } else {
                    &active
                }
            )
        };
        let config_msg = configure_unlimited_proxy()?;
        let setup_msg = post_enable_setup();
        return Ok(format!("{service_msg} {config_msg} {setup_msg}"));
    }
    #[cfg(target_os = "macos")]
    {
        run_privileged_shell(
            "launchctl enable system/com.cloudflare.1dot1dot1dot1.macos 2>/dev/null || true; launchctl kickstart -k system/com.cloudflare.1dot1dot1dot1.macos 2>/dev/null || true",
        )?;
        disable_warp_taskbar_autostart();
        let config_msg = configure_unlimited_proxy()?;
        let setup_msg = post_enable_setup();
        let prefix = if fresh_install {
            "Unlimited service installed and started (macOS)."
        } else {
            "Unlimited service enabled/started (macOS)."
        };
        return Ok(format!("{prefix} {config_msg} {setup_msg}"));
    }
    #[cfg(windows)]
    {
        let _ = run_privileged_shell(
            "$svc = Get-Service | Where-Object { $_.Name -match 'Cloudflare.*WARP|WARP' } | Select-Object -First 1; if ($null -eq $svc) { throw 'Cloudflare WARP service not found' }; Set-Service -Name $svc.Name -StartupType Automatic; Start-Service -Name $svc.Name -ErrorAction SilentlyContinue",
        );
        disable_warp_taskbar_autostart();
        let config_msg = configure_unlimited_proxy()?;
        let setup_msg = post_enable_setup();
        let prefix = if fresh_install {
            "Unlimited installed; start command sent for Cloudflare WARP service (Windows)."
        } else {
            "Enable/start command sent for Cloudflare WARP service (Windows)."
        };
        return Ok(format!("{prefix} {config_msg} {setup_msg}"));
    }
    #[allow(unreachable_code)]
    Err("Unsupported platform".to_string())
}

pub fn install_unlimited() -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        // Manual-first: if WARP CLI+service are already installed (e.g. user manages
        // warp-svc manually with systemctl/sudo), skip package installation and just
        // run the same enable+connect+reset flow as "Enable Unlimited".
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
# Prevent the WARP GUI taskbar from auto-starting (we only need warp-svc/warp-cli).
for f in /etc/xdg/autostart/*warp*taskbar*.desktop /etc/xdg/autostart/*WarpTaskbar*.desktop /etc/xdg/autostart/com.cloudflare.WarpTaskbar.desktop; do
  [ -f "$f" ] || continue
  if grep -q '^Hidden=' "$f" 2>/dev/null; then
    sed -i 's/^Hidden=.*/Hidden=true/' "$f" 2>/dev/null || true
  else
    printf '\nHidden=true\n' >> "$f" 2>/dev/null || true
  fi
done
pkill -x warp-taskbar >/dev/null 2>&1 || true
"#;
        run_privileged_shell(script)?;
        // Step 1 done (install). Now run the same 2/3/4 flow as Enable Unlimited:
        // enable/configure, connect opencode, reset limit once.
        let enabled = enable_unlimited_service_inner(true)?;
        return Ok(format!("Installation done. {enabled}"));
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
        // Step 1 done (install). Now run the same 2/3/4 flow as Enable Unlimited.
        let enabled = enable_unlimited_service_inner(true)?;
        return Ok(format!("Installation done. {enabled}"));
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
        // Step 1 done (install). Now run the same 2/3/4 flow as Enable Unlimited.
        let enabled = enable_unlimited_service_inner(true)?;
        return Ok(format!("Installation done. {enabled}"));
    }

    #[allow(unreachable_code)]
    Err("Unsupported platform".to_string())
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
