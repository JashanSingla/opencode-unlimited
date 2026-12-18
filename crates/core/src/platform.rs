use crate::config::{load_state, now_unix, save_state};
use std::process::Command;
use std::thread;
use std::time::Duration;

pub fn command_exists(name: &str) -> bool {
    #[cfg(windows)]
    {
        Command::new("where")
            .arg(name)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        Command::new("sh")
            .args(["-lc", "command -v \"$1\" >/dev/null 2>&1", "sh", name])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
}

pub fn is_pid_running(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    #[cfg(target_os = "linux")]
    {
        return std::path::PathBuf::from(format!("/proc/{pid}")).exists();
    }
    #[cfg(target_os = "macos")]
    {
        return Command::new("ps")
            .args(["-p", &pid.to_string()])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
    }
    #[cfg(windows)]
    {
        return Command::new("tasklist")
            .args(["/FI", &format!("PID eq {}", pid), "/FO", "CSV", "/NH"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains(&format!("\"{}\"", pid)))
            .unwrap_or(false);
    }
    #[allow(unreachable_code)]
    false
}

pub fn terminate_pid(pid: u32) -> Result<(), String> {
    #[cfg(windows)]
    let status = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T"])
        .status()
        .map_err(|e| format!("failed to stop pid {pid}: {e}"))?;
    #[cfg(not(windows))]
    let status = Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .map_err(|e| format!("failed to send SIGTERM to pid {pid}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("failed to stop pid {pid} (exit status {status})"))
    }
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
        let mut s = state;
        s.running = false;
        s.pid = None;
        s.mode = None;
        s.seconds_left = None;
        s.updated_at_unix = Some(now_unix());
        let _ = save_state(&s);
        return Ok(None);
    }
    terminate_pid(pid)?;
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

pub fn run_privileged_shell(script: &str) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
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
            if msg.to_lowercase().contains("password is required")
                || msg.to_lowercase().contains("a password is required")
            {
                return Err("privileged command requires sudo password. Re-run from a terminal with sudo, or install/configure pkexec.".to_string());
            }
            return Err(format!("privileged command failed (sudo): {msg}"));
        }
        return Err("No privilege escalation tool found (need pkexec or sudo). Run the command manually as root.".to_string());
    }
    #[cfg(target_os = "macos")]
    {
        let escaped = script.replace('\\', "\\\\").replace('"', "\\\"");
        let osa = format!(
            "do shell script \"{}\" with administrator privileges",
            escaped
        );
        let out = Command::new("osascript")
            .args(["-e", &osa])
            .output()
            .map_err(|e| format!("failed to run osascript: {e}"))?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
        }
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        return Err(format!(
            "privileged command failed (macOS admin prompt): {msg}"
        ));
    }
    #[cfg(windows)]
    {
        let out = Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                script,
            ])
            .output()
            .map_err(|e| format!("failed to run PowerShell: {e}"))?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
        }
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        return Err(format!(
            "privileged command failed (PowerShell). Run terminal as Administrator. Details: {msg}"
        ));
    }
    #[allow(unreachable_code)]
    Err("Unsupported platform for privileged command".to_string())
}
