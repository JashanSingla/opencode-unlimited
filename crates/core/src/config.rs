use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;

pub const DEFAULT_PROXY: &str = "http://127.0.0.1:40000";
pub const DEFAULT_INTERVAL_SECS: u64 = 180;
pub const TRACE_URL: &str = "https://www.cloudflare.com/cdn-cgi/trace";
pub const MAX_ATTEMPTS: u32 = 15;
pub const OPENCODE_PROXY: &str = "http://127.0.0.1:40000";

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
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    let new = base.join("opencode-unlimited");
    if new.exists() {
        return new;
    }
    let legacy = base.join("warp-ip-rotator");
    if legacy.exists() {
        return legacy;
    }
    new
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
    fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}
pub fn save_config(config: &Config) -> io::Result<()> {
    ensure_config_dir()?;
    fs::write(
        config_path(),
        serde_json::to_string_pretty(config).map_err(io::Error::other)?,
    )
}
pub fn load_state() -> RuntimeState {
    fs::read_to_string(state_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}
pub fn save_state(state: &RuntimeState) -> io::Result<()> {
    ensure_config_dir()?;
    fs::write(
        state_path(),
        serde_json::to_string_pretty(state).map_err(io::Error::other)?,
    )
}
pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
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
