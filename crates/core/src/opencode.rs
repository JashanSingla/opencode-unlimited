use crate::config::OPENCODE_PROXY;
use crate::platform::command_exists;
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
        Err(if msg.is_empty() {
            format!("{} exited with {}", program, out.status)
        } else {
            msg
        })
    }
}

pub fn connect_opencode_proxy() -> Result<String, String> {
    let proxy = OPENCODE_PROXY;
    run_cmd("opencode", &["service", "set", "env", "HTTP_PROXY", proxy])?;
    run_cmd("opencode", &["service", "set", "env", "HTTPS_PROXY", proxy])?;
    run_cmd("opencode", &["service", "start"])?;
    Ok(format!(
        "Opencode service configured to use proxy {proxy} and started"
    ))
}

pub fn disconnect_opencode_proxy() -> Result<String, String> {
    let _ = run_cmd("opencode", &["service", "unset", "env", "HTTP_PROXY"]);
    let _ = run_cmd("opencode", &["service", "unset", "env", "HTTPS_PROXY"]);
    run_cmd("opencode", &["service", "start"])?;
    Ok("Opencode proxy env removed and service started (normal network)".to_string())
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
            msg.push_str("CONFIGURED - proxy env is set, but socket check unavailable (missing ss/lsof/netstat); send a prompt then recheck");
        } else {
            msg.push_str(
                "NO - proxy env not set; socket check unavailable (missing ss/lsof/netstat)",
            );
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

fn read_pid_environ(pid: u64) -> Result<Vec<String>, String> {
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
        // Best effort: check process-level proxy vars via PowerShell environment (current user/service may differ).
        let out = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-ChildItem Env: | ForEach-Object { \"$($_.Name)=$($_.Value)\" }",
            ])
            .output()
            .map_err(|e| format!("failed to read environment via PowerShell: {e}"))?;
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        return Ok(text
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect());
    }
    #[allow(unreachable_code)]
    Err("Unsupported platform".to_string())
}

fn socket_counts_for_pid(pid: u64) -> (bool, String, usize, usize) {
    if command_exists("ss") {
        let ss_out = Command::new("ss")
            .args(["-tnp"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default();
        let (p, d) = count_proxy_sockets_from_ss(&ss_out, pid);
        return (true, "ss".to_string(), p, d);
    }
    if command_exists("lsof") {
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
        return (true, "lsof".to_string(), proxied, direct);
    }
    #[cfg(windows)]
    {
        if command_exists("netstat") {
            let out = Command::new("netstat")
                .args(["-ano"])
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                .unwrap_or_default();
            let pid_s = pid.to_string();
            let mut proxied = 0usize;
            let mut direct = 0usize;
            for line in out.lines() {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() < 5 {
                    continue;
                }
                if cols[0].to_lowercase() != "tcp" {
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
            return (true, "netstat".to_string(), proxied, direct);
        }
    }
    (false, "none".to_string(), 0, 0)
}

pub fn check_opencode_connection() -> Result<String, String> {
    let info = run_cmd("opencode", &["api", "get", "/api/info"])
        .map_err(|e| format!("opencode service not reachable: {e}"))?;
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
