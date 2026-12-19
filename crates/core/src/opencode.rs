use crate::config::OPENCODE_PROXY;
use crate::platform::command_exists;
use std::ffi::OsString;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpencodeConnectionReport {
    pub pid: u64,
    pub env_ok: bool,
    pub proxied: usize,
    pub direct: usize,
    pub socket_check_available: bool,
    pub socket_check_tool: String,
}

fn resolve_on_path(name: &str) -> Option<OsString> {
    #[cfg(windows)]
    {
        let out = Command::new("where").arg(name).output().ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let p = line.trim().trim_matches('"');
            if p.is_empty() {
                continue;
            }
            let path = std::path::PathBuf::from(p);
            if path.exists() {
                return Some(path.into_os_string());
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        let out = Command::new("sh")
            .args(["-lc", "command -v \"$1\"", "sh", name])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if p.is_empty() {
            return None;
        }
        // command -v may return an alias/function name; prefer an actual path.
        let path = std::path::PathBuf::from(&p);
        if path.exists() {
            return Some(path.into_os_string());
        }
        // Fall back to the name so Command can resolve it via PATH.
        Some(OsString::from(name))
    }
}

pub(crate) fn opencode_program() -> OsString {
    if let Some(p) = resolve_on_path("opencode") {
        return p;
    }
    #[cfg(windows)]
    {
        if let Some(home) = dirs::home_dir() {
            let p = home.join(".opencode").join("bin").join("opencode.exe");
            if p.exists() {
                return p.into_os_string();
            }
            let p = home.join(".opencode").join("bin").join("opencode.cmd");
            if p.exists() {
                return p.into_os_string();
            }
        }
        let candidates = [
            r"C:\Program Files\opencode\opencode.exe",
            r"C:\Program Files (x86)\opencode\opencode.exe",
        ];
        for c in candidates {
            if std::path::Path::new(c).exists() {
                return OsString::from(c);
            }
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(home) = dirs::home_dir() {
            for rel in [
                ".opencode/bin/opencode",
                ".local/bin/opencode",
                "bin/opencode",
            ] {
                let p = home.join(rel);
                if p.exists() {
                    return p.into_os_string();
                }
            }
        }
        for c in [
            "/usr/local/bin/opencode",
            "/usr/bin/opencode",
            "/opt/homebrew/bin/opencode",
        ] {
            if std::path::Path::new(c).exists() {
                return OsString::from(c);
            }
        }
    }
    OsString::from("opencode")
}

pub(crate) fn opencode_exists() -> bool {
    let p = opencode_program();
    // If we resolved to a real path, it exists.
    if std::path::Path::new(&p).exists() {
        return true;
    }
    // Otherwise it's the bare name; check PATH.
    command_exists("opencode")
}

pub(crate) fn opencode_program_display() -> String {
    opencode_program().to_string_lossy().to_string()
}

fn run_cmd(program: &OsString, args: &[&str]) -> Result<String, String> {
    let display = program.to_string_lossy().to_string();
    let mut cmd = Command::new(program);
    cmd.args(args);
    // Be tolerant of minimal GUI PATHs: if we resolved a concrete binary path,
    // also prepend its parent dir to PATH for child process resolution.
    if let Some(parent) = std::path::Path::new(program).parent() {
        if !parent.as_os_str().is_empty() {
            let mut paths: Vec<std::ffi::OsString> = vec![parent.as_os_str().to_os_string()];
            if let Some(existing) = std::env::var_os("PATH") {
                paths.extend(std::env::split_paths(&existing).map(|p| p.into_os_string()));
            }
            if let Ok(joined) = std::env::join_paths(paths) {
                cmd.env("PATH", joined);
            }
        }
    }
    let out = cmd
        .output()
        .map_err(|e| format!("failed to run {}: {e}", display))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(if stdout.is_empty() { stderr } else { stdout })
    } else {
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        Err(if msg.is_empty() {
            format!("{} exited with {}", display, out.status)
        } else {
            msg
        })
    }
}

fn run_opencode(args: &[&str]) -> Result<String, String> {
    run_cmd(&opencode_program(), args)
}

pub(crate) fn is_unknown_subcommand(msg: &str) -> bool {
    let m = msg.to_lowercase();
    m.contains("unrecognized subcommand")
        || m.contains("unknown subcommand")
        || m.contains("unknown command")
        || m.contains("unrecognized command")
        || m.contains("no such subcommand")
        || m.contains("unexpected argument")
}

fn run_opencode_try(args_list: &[&[&str]]) -> Result<String, String> {
    let mut last = String::new();
    let mut best_meaningful: Option<String> = None;
    for args in args_list {
        match run_opencode(args) {
            Ok(out) => return Ok(out),
            Err(e) => {
                if !is_unknown_subcommand(&e) && best_meaningful.is_none() {
                    best_meaningful = Some(e.clone());
                }
                last = e;
            }
        }
    }
    Err(best_meaningful.unwrap_or(last))
}

fn set_service_env(name: &str, value: &str) -> Result<String, String> {
    run_opencode_try(&[
        &["service", "set", "env", name, value][..],
        &["service", "env", "set", name, value][..],
        &["service", "set-env", name, value][..],
    ])
}

fn unset_service_env(name: &str) -> Result<String, String> {
    run_opencode_try(&[
        &["service", "unset", "env", name][..],
        &["service", "env", "unset", name][..],
        &["service", "unset-env", name][..],
    ])
}

fn start_service() -> Result<String, String> {
    run_opencode_try(&[&["service", "start"][..], &["service", "restart"][..]])
}

pub fn connect_opencode_proxy() -> Result<String, String> {
    if !opencode_exists() {
        return Err(
            "OpenCode CLI not found. Install `opencode` (needed to configure OpenCode CLI/Desktop service) and make sure it is in PATH.".to_string(),
        );
    }
    let proxy = OPENCODE_PROXY;
    // Configure the shared OpenCode background service (used by OpenCode CLI & Desktop).
    // Try known command shapes across OpenCode versions.
    set_service_env("HTTP_PROXY", proxy).map_err(|e| {
        format!(
            "failed to set OpenCode service HTTP_PROXY (shared CLI/Desktop service) using '{}': {e}. Make sure `opencode` is on PATH and `opencode service set env HTTP_PROXY <url>` works.",
            opencode_program_display()
        )
    })?;
    set_service_env("HTTPS_PROXY", proxy).map_err(|e| {
        format!(
            "failed to set OpenCode service HTTPS_PROXY (shared CLI/Desktop service) using '{}': {e}. Make sure `opencode` is on PATH and `opencode service set env HTTPS_PROXY <url>` works.",
            opencode_program_display()
        )
    })?;
    // Best-effort restart/start so new env is picked up.
    let _ = start_service();
    Ok(format!(
        "OpenCode (CLI/Desktop) connected to opencode unlimited (using '{}')",
        opencode_program_display()
    ))
}

pub fn disconnect_opencode_proxy() -> Result<String, String> {
    if !opencode_exists() {
        return Err(
            "OpenCode CLI not found. Install `opencode` (needed to configure OpenCode CLI/Desktop service) and make sure it is in PATH.".to_string(),
        );
    }
    let _ = unset_service_env("HTTP_PROXY");
    let _ = unset_service_env("HTTPS_PROXY");
    let _ = start_service();
    Ok(format!(
        "OpenCode (CLI/Desktop) disconnected from opencode unlimited (using '{}')",
        opencode_program_display()
    ))
}

pub fn parse_opencode_pid(info_json: &str) -> Result<u64, String> {
    let v: serde_json::Value = serde_json::from_str(info_json)
        .map_err(|e| format!("failed to parse opencode api info: {e}"))?;
    v.get("pid")
        .and_then(|p| {
            p.as_u64()
                .or_else(|| p.as_i64().and_then(|x| u64::try_from(x).ok()))
        })
        .ok_or_else(|| "opencode api info missing pid".to_string())
}

pub fn has_proxy_env(vars: &[String], proxy: &str) -> bool {
    let http = format!("HTTP_PROXY={proxy}");
    let https = format!("HTTPS_PROXY={proxy}");
    let http_l = http.to_lowercase();
    let https_l = https.to_lowercase();
    let has_http = vars
        .iter()
        .any(|v| v == &http || v.to_lowercase() == http_l);
    let has_https = vars
        .iter()
        .any(|v| v == &https || v.to_lowercase() == https_l);
    has_http && has_https
}

pub fn count_proxy_sockets_from_ss(ss_output: &str, pid: u64) -> (usize, usize) {
    let pid_marker = format!("pid={pid},");
    let mut proxied = 0usize;
    let mut direct = 0usize;
    for line in ss_output.lines() {
        if !line.contains(&pid_marker) {
            continue;
        }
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
    let mut msg = format!("service pid={}\n", r.pid);
    if !r.socket_check_available {
        if r.env_ok {
            msg.push_str("FIRST Send A Prompt In Opencode Then Check Again");
        } else {
            msg.push_str("Connect Opencode To Opencode Unlimited");
        }
        return msg;
    }
    if r.env_ok && r.proxied > 0 && r.direct == 0 {
        msg.push_str("YES :  Your Unlimited Connection Is Perfect");
    } else if r.env_ok && r.direct == 0 {
        msg.push_str("FIRST Send A Prompt In Opencode Then Check Again");
    } else {
        // env not set, or direct bypass sockets detected
        msg.push_str("Connect Opencode To Opencode Unlimited");
    }
    msg
}

pub fn parse_env_lines(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw
            .trim()
            .trim_matches(|c| c == '"' || c == ',' || c == '{' || c == '}');
        if line.is_empty() {
            continue;
        }
        // Ignore common pretty-printed separators/noise.
        let lower = line.to_lowercase();
        if lower == "{" || lower == "}" || lower == "[" || lower == "]" {
            continue;
        }

        // KEY=VALUE
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim().trim_matches('"').trim();
            let v = v.trim().trim_matches('"').trim();
            if !k.is_empty() && !v.is_empty() {
                out.push(format!("{k}={v}"));
            }
            continue;
        }

        // KEY: VALUE (or JSON-style "KEY": "VALUE")
        if let Some((k, v)) = line.split_once(':') {
            let k = k.trim().trim_matches('"').trim();
            let v = v.trim().trim_matches('"').trim();
            if !k.is_empty() && !v.is_empty() && !k.contains(' ') {
                out.push(format!("{k}={v}"));
            }
            continue;
        }

        // KEY VALUE
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() == 2 && !parts[0].contains("http") {
            out.push(format!(
                "{}={}",
                parts[0].trim_matches('"'),
                parts[1].trim_matches('"')
            ));
        }
    }
    out
}

fn read_service_env() -> Option<Vec<String>> {
    // Prefer the actual v2 shape: `opencode service get env`
    // Keep fallbacks for other/older builds.
    for args in [
        &["service", "get", "env"][..],
        &["service", "env", "get"][..],
        &["service", "env", "list"][..],
        &["service", "get-env"][..],
    ] {
        let out = Command::new(opencode_program()).args(args).output().ok();
        let Some(out) = out else {
            continue;
        };
        if !out.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        let parsed = parse_env_lines(&text);
        // Return parsed env when command succeeded (including empty config).
        return Some(parsed);
    }
    None
}

fn read_pid_environ(pid: u64) -> Result<Vec<String>, String> {
    // Prefer opencode service env (cross-platform, matches `opencode service set/get env`).
    if let Some(vars) = read_service_env() {
        let _ = pid;
        return Ok(vars);
    }

    #[cfg(target_os = "linux")]
    {
        let environ_path = format!("/proc/{pid}/environ");
        let environ = std::fs::read(&environ_path)
            .map_err(|e| format!("failed to read {environ_path}: {e}"))?;
        return Ok(environ
            .split(|b| *b == 0)
            .filter(|s| !s.is_empty())
            .map(|s| String::from_utf8_lossy(s).to_string())
            .collect());
    }
    #[cfg(target_os = "macos")]
    {
        let out = Command::new("ps")
            .args(["eww", "-p", &pid.to_string()])
            .output()
            .map_err(|e| format!("failed to run ps: {e}"))?;
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        return Ok(text.split_whitespace().map(|s| s.to_string()).collect());
    }
    #[cfg(windows)]
    {
        let _ = pid;
        // Fallback when `opencode service get env` is unavailable.
        // Process env for another PID is not reliably readable without extra tools on Windows.
        return Err("could not read Opencode service env on Windows; ensure `opencode service get env` works".to_string());
    }
    #[allow(unreachable_code)]
    Err("Unsupported platform".to_string())
}

pub fn parse_socket_counts(text: &str, pid: u64, tool: &str) -> (usize, usize) {
    match tool {
        "ss" => count_proxy_sockets_from_ss(text, pid),
        "lsof" => {
            let mut proxied = 0usize;
            let mut direct = 0usize;
            for line in text.lines() {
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
        "netstat" => {
            let pid_s = pid.to_string();
            let mut proxied = 0usize;
            let mut direct = 0usize;
            for line in text.lines() {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() < 5 {
                    continue;
                }
                if cols[0].to_lowercase() != "tcp" {
                    continue;
                }
                if !line.to_uppercase().contains("ESTABLISHED") {
                    continue;
                }
                if cols.last().copied() != Some(pid_s.as_str()) {
                    continue;
                }
                let foreign = cols[2];
                if foreign.contains("127.0.0.1:40000") || foreign.contains("[::1]:40000") {
                    proxied += 1;
                }
                let is_loopback =
                    foreign.starts_with("127.0.0.1:") || foreign.starts_with("[::1]:");
                let is_web = foreign.ends_with(":443") || foreign.ends_with(":80");
                if !is_loopback && is_web {
                    direct += 1;
                }
            }
            (proxied, direct)
        }
        _ => (0, 0),
    }
}

fn socket_counts_for_pid(pid: u64) -> (bool, String, usize, usize) {
    if command_exists("ss") {
        let ss_out = Command::new("ss")
            .args(["-tnp"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default();
        let (p, d) = parse_socket_counts(&ss_out, pid, "ss");
        return (true, "ss".to_string(), p, d);
    }
    if command_exists("lsof") {
        let out = Command::new("lsof")
            .args(["-nP", "-p", &pid.to_string(), "-iTCP", "-sTCP:ESTABLISHED"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default();
        let (p, d) = parse_socket_counts(&out, pid, "lsof");
        return (true, "lsof".to_string(), p, d);
    }
    #[cfg(windows)]
    {
        if command_exists("netstat") {
            let out = Command::new("netstat")
                .args(["-ano"])
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                .unwrap_or_default();
            let (p, d) = parse_socket_counts(&out, pid, "netstat");
            return (true, "netstat".to_string(), p, d);
        }
    }
    (false, "none".to_string(), 0, 0)
}

pub fn check_opencode_connection() -> Result<String, String> {
    // Fast path: check configured service env directly (works even if service isn't currently running).
    if let Some(vars) = read_service_env() {
        let env_ok = has_proxy_env(&vars, OPENCODE_PROXY);
        if env_ok {
            // Try to enrich with live service/socket info when available.
            if let Ok(info) = run_opencode(&["api", "get", "/api/info"]) {
                if let Ok(pid) = parse_opencode_pid(&info) {
                    let (socket_check_available, socket_check_tool, proxied, direct) =
                        socket_counts_for_pid(pid);
                    return Ok(format_opencode_connection_report(
                        &OpencodeConnectionReport {
                            pid,
                            env_ok,
                            proxied,
                            direct,
                            socket_check_available,
                            socket_check_tool,
                        },
                    ));
                }
            }
            return Ok("YES :  Your Unlimited Connection Is Perfect".to_string());
        }
        // env is readable but proxy not set
        return Ok("Connect Opencode To Opencode Unlimited".to_string());
    }

    let info = run_opencode(&["api", "get", "/api/info"]).map_err(|e| {
        format!(
            "opencode service not reachable (using '{}'): {e}",
            opencode_program_display()
        )
    })?;
    let pid = parse_opencode_pid(&info)?;
    let vars = read_pid_environ(pid)?;
    let env_ok = has_proxy_env(&vars, OPENCODE_PROXY);
    let (socket_check_available, socket_check_tool, proxied, direct) = socket_counts_for_pid(pid);
    Ok(format_opencode_connection_report(
        &OpencodeConnectionReport {
            pid,
            env_ok,
            proxied,
            direct,
            socket_check_available,
            socket_check_tool,
        },
    ))
}
