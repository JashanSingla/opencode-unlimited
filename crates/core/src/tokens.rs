use crate::config::{config_dir, load_config, load_state, now_unix};
use crate::warp::fetch_ip;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TokenCounts {
    pub input: u64,
    pub output: u64,
    pub reasoning: u64,
    #[serde(default)]
    pub cache_read: u64,
    #[serde(default)]
    pub cache_write: u64,
    pub total: u64,
}

impl TokenCounts {
    pub fn normalized(mut self) -> Self {
        self.total = self
            .input
            .saturating_add(self.output)
            .saturating_add(self.reasoning)
            .saturating_add(self.cache_read)
            .saturating_add(self.cache_write);
        self
    }

    fn saturating_sub(self, prev: Self) -> Self {
        Self {
            input: self.input.saturating_sub(prev.input),
            output: self.output.saturating_sub(prev.output),
            reasoning: self.reasoning.saturating_sub(prev.reasoning),
            cache_read: self.cache_read.saturating_sub(prev.cache_read),
            cache_write: self.cache_write.saturating_sub(prev.cache_write),
            total: self.total.saturating_sub(prev.total),
        }
        .normalized()
    }

    fn is_zero(&self) -> bool {
        self.total == 0
            && self.input == 0
            && self.output == 0
            && self.reasoning == 0
            && self.cache_read == 0
            && self.cache_write == 0
    }

    fn add_assign(&mut self, delta: Self) {
        self.input = self.input.saturating_add(delta.input);
        self.output = self.output.saturating_add(delta.output);
        self.reasoning = self.reasoning.saturating_add(delta.reasoning);
        self.cache_read = self.cache_read.saturating_add(delta.cache_read);
        self.cache_write = self.cache_write.saturating_add(delta.cache_write);
        *self = self.normalized();
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct TokenStore {
    #[serde(default = "default_version")]
    version: u32,
    #[serde(default)]
    all_time: TokenCounts,
    #[serde(default)]
    current_ip: Option<String>,
    #[serde(default)]
    current_limit: TokenCounts,
    #[serde(default)]
    sessions: BTreeMap<String, TokenCounts>,
    #[serde(default)]
    updated_at_unix: u64,
}

fn default_version() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TokenStats {
    pub all_time: TokenCounts,
    pub current_limit: TokenCounts,
}

impl Default for TokenStats {
    fn default() -> Self {
        Self {
            all_time: TokenCounts::default(),
            current_limit: TokenCounts::default(),
        }
    }
}

#[derive(Debug, Clone)]
struct TrackerState {
    store: TokenStore,
    current_ip: String,
    last_error: Option<String>,
    tracking: bool,
}

static TRACKER: OnceLock<Mutex<TrackerState>> = OnceLock::new();
static STARTED: OnceLock<()> = OnceLock::new();

pub fn token_usage_path() -> PathBuf {
    config_dir().join("token-usage.json")
}

fn ensure_dir() -> io::Result<()> {
    fs::create_dir_all(config_dir())
}

fn load_store() -> TokenStore {
    let path = token_usage_path();
    if path.exists() {
        return fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
    }
    // First run: seed all_time from OpenCode sqlite DB (no per-IP attribution).
    let mut store = TokenStore::default();
    if let Some((all_time, sessions)) = seed_from_opencode_db() {
        store.all_time = all_time.normalized();
        store.sessions = sessions;
        store.updated_at_unix = now_unix();
        let _ = save_store(&store);
    }
    store
}

fn save_store(store: &TokenStore) -> io::Result<()> {
    ensure_dir()?;
    let tmp = token_usage_path().with_extension("json.tmp");
    fs::write(
        &tmp,
        serde_json::to_string_pretty(store).map_err(io::Error::other)?,
    )?;
    let _ = fs::remove_file(token_usage_path());
    fs::rename(tmp, token_usage_path())?;
    Ok(())
}

fn tracker() -> &'static Mutex<TrackerState> {
    TRACKER.get_or_init(|| {
        let store = load_store();
        Mutex::new(TrackerState {
            store,
            current_ip: "unknown".to_string(),
            last_error: None,
            tracking: false,
        })
    })
}

pub fn start_token_tracker() {
    if STARTED.set(()).is_err() {
        return;
    }
    let _ = tracker(); // init/load
    thread::spawn(|| {
        let ip = resolve_current_ip();
        {
            let mut st = tracker().lock().unwrap_or_else(|e| e.into_inner());
            st.current_ip = ip;
        }
        loop {
            {
                let mut st = tracker().lock().unwrap_or_else(|e| e.into_inner());
                st.tracking = true;
            }
            let err = run_sse_loop().err().map(|e| e.to_string());
            {
                let mut st = tracker().lock().unwrap_or_else(|e| e.into_inner());
                st.tracking = false;
                st.last_error = err;
            }
            thread::sleep(Duration::from_secs(3));
        }
    });
}

pub fn token_stats_snapshot() -> TokenStats {
    let st = tracker().lock().unwrap_or_else(|e| e.into_inner());
    TokenStats {
        all_time: st.store.all_time,
        current_limit: st.store.current_limit,
    }
}

fn resolve_current_ip() -> String {
    let cfg = load_config();
    // Prefer the IP cached by the rotator; resolve through the local proxy when absent.
    let cached = load_state().current_ip.unwrap_or_default();
    if !cached.trim().is_empty() {
        return cached;
    }
    fetch_ip(&cfg.proxy).unwrap_or_else(|_| "unknown".to_string())
}

struct ChildGuard(Child);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn run_sse_loop() -> Result<(), String> {
    if !crate::platform::command_exists("opencode") {
        return Err("opencode CLI not found; install it for token tracking".to_string());
    }

    // `opencode api get /api/event` discovers the running service URL/port and auth
    // automatically (cross-platform), unlike a hard-coded localhost port.
    let mut child = Command::new("opencode")
        .args(["api", "get", "/api/event"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("failed to start event stream: {e}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "event stream has no stdout".to_string())?;
    let _child = ChildGuard(child);
    let mut reader = BufReader::new(stdout);

    {
        let mut st = tracker().lock().unwrap_or_else(|e| e.into_inner());
        st.last_error = None;
        st.tracking = true;
    }

    let mut block = String::new();
    let mut line = String::new();
    let mut last_ip_check = Instant::now() - Duration::from_secs(999);
    loop {
        line.clear();
        let n = reader
            .read_line(&mut line)
            .map_err(|e| format!("token tracker read: {e}"))?;
        if n == 0 {
            return Err("event stream closed".to_string());
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            if !block.is_empty() {
                if let Some((session_id, counts)) = parse_sse_usage(&block) {
                    let cached_ip = {
                        let st = tracker().lock().unwrap_or_else(|e| e.into_inner());
                        st.current_ip.clone()
                    };
                    if last_ip_check.elapsed() >= Duration::from_secs(5)
                        || cached_ip.trim().is_empty()
                        || cached_ip == "unknown"
                    {
                        let ip = resolve_current_ip();
                        let mut st = tracker().lock().unwrap_or_else(|e| e.into_inner());
                        st.current_ip = ip;
                        last_ip_check = Instant::now();
                    }
                    let ip = {
                        let st = tracker().lock().unwrap_or_else(|e| e.into_inner());
                        st.current_ip.clone()
                    };
                    let ip = if ip.trim().is_empty() {
                        "unknown".to_string()
                    } else {
                        ip
                    };
                    apply_usage(&session_id, counts, &ip);
                }
                block.clear();
            }
            continue;
        }
        block.push_str(line);
        block.push('\n');
        if block.len() > 1024 * 1024 {
            block.clear();
        }
    }
}

pub fn parse_sse_usage(block: &str) -> Option<(String, TokenCounts)> {
    let mut event_name: Option<String> = None;
    let mut data_lines: Vec<String> = Vec::new();
    for line in block.lines() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with(':') {
            continue;
        }
        if let Some(v) = line.strip_prefix("event:") {
            event_name = Some(v.trim().to_string());
            continue;
        }
        if let Some(v) = line.strip_prefix("data:") {
            data_lines.push(v.trim_start().to_string());
        }
    }
    if data_lines.is_empty() {
        return None;
    }
    let data = data_lines.join("\n");
    let v: serde_json::Value = serde_json::from_str(&data).ok()?;

    let typ = event_name.or_else(|| {
        v.get("type")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string())
    })?;
    if typ != "session.usage.updated" {
        return None;
    }
    let payload = v.get("data").unwrap_or(&v);
    let session_id = payload
        .get("sessionID")
        .and_then(|x| x.as_str())?
        .to_string();
    let tokens = payload.get("tokens")?;
    let counts = TokenCounts {
        input: json_u64(tokens.get("input")),
        output: json_u64(tokens.get("output")),
        reasoning: json_u64(tokens.get("reasoning")),
        cache_read: tokens
            .get("cache")
            .and_then(|c| c.get("read"))
            .map(json_u64_value)
            .unwrap_or(0),
        cache_write: tokens
            .get("cache")
            .and_then(|c| c.get("write"))
            .map(json_u64_value)
            .unwrap_or(0),
        total: 0,
    }
    .normalized();
    Some((session_id, counts))
}

fn json_u64(v: Option<&serde_json::Value>) -> u64 {
    v.map(json_u64_value).unwrap_or(0)
}
fn json_u64_value(v: &serde_json::Value) -> u64 {
    v.as_u64()
        .or_else(|| v.as_i64().and_then(|x| u64::try_from(x).ok()))
        .or_else(|| {
            v.as_f64().and_then(|x| {
                if x.is_finite() && x >= 0.0 {
                    Some(x as u64)
                } else {
                    None
                }
            })
        })
        .unwrap_or(0)
}

fn apply_usage(session_id: &str, new_counts: TokenCounts, ip: &str) {
    let mut st = tracker().lock().unwrap_or_else(|e| e.into_inner());
    let prev = st
        .store
        .sessions
        .get(session_id)
        .copied()
        .unwrap_or_default();
    let delta = new_counts.saturating_sub(prev);
    st.store.sessions.insert(session_id.to_string(), new_counts);

    // Internal only: keep the current-IP bucket, never a per-IP history.
    if st.store.current_ip.as_deref() != Some(ip) {
        st.store.current_ip = Some(ip.to_string());
        st.store.current_limit = TokenCounts::default();
    }
    if !delta.is_zero() {
        st.store.all_time.add_assign(delta);
        st.store.current_limit.add_assign(delta);
    }
    st.store.updated_at_unix = now_unix();
    let snapshot = st.store.clone();
    drop(st);
    let _ = save_store(&snapshot);
}

fn opencode_db_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(data) = dirs::data_dir() {
        out.push(data.join("opencode").join("opencode.db"));
    }
    if let Some(home) = dirs::home_dir() {
        out.push(home.join(".local/share/opencode/opencode.db"));
    }
    out
}

fn seed_from_opencode_db() -> Option<(TokenCounts, BTreeMap<String, TokenCounts>)> {
    for db in opencode_db_paths() {
        if !db.exists() {
            continue;
        }
        let conn = Connection::open_with_flags(&db, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
        let table = ["session_v2", "session"].into_iter().find(|t| {
            conn.query_row(
                "select 1 from sqlite_master where type='table' and name=?1",
                [t],
                |_| Ok(()),
            )
            .is_ok()
        })?;
        let mut stmt = conn
            .prepare(&format!(
                "select id, tokens_input, tokens_output, tokens_reasoning, \
                 tokens_cache_read, tokens_cache_write from {table}"
            ))
            .ok()?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<i64>>(1)?.unwrap_or(0).max(0) as u64,
                    row.get::<_, Option<i64>>(2)?.unwrap_or(0).max(0) as u64,
                    row.get::<_, Option<i64>>(3)?.unwrap_or(0).max(0) as u64,
                    row.get::<_, Option<i64>>(4)?.unwrap_or(0).max(0) as u64,
                    row.get::<_, Option<i64>>(5)?.unwrap_or(0).max(0) as u64,
                ))
            })
            .ok()?;

        let mut all_time = TokenCounts::default();
        let mut sessions = BTreeMap::new();
        for row in rows.flatten() {
            let (id, input, output, reasoning, cache_read, cache_write) = row;
            let counts = TokenCounts {
                input,
                output,
                reasoning,
                cache_read,
                cache_write,
                total: 0,
            }
            .normalized();
            if counts.is_zero() {
                continue;
            }
            sessions.insert(id, counts);
            all_time.add_assign(counts);
        }
        if !sessions.is_empty() {
            return Some((all_time.normalized(), sessions));
        }
    }
    None
}

pub fn format_token_count(n: u64) -> String {
    // simple thousands separators
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_usage_event() {
        let block = "event: session.usage.updated\ndata: {\"type\":\"session.usage.updated\",\"data\":{\"sessionID\":\"ses_1\",\"tokens\":{\"input\":100,\"output\":25,\"reasoning\":10,\"cache\":{\"read\":400,\"write\":5}}}}\n";
        let (sid, c) = parse_sse_usage(block).unwrap();
        assert_eq!(sid, "ses_1");
        assert_eq!(c.input, 100);
        assert_eq!(c.output, 25);
        assert_eq!(c.reasoning, 10);
        assert_eq!(c.cache_read, 400);
        assert_eq!(c.cache_write, 5);
        assert_eq!(c.total, 540);
    }

    #[test]
    fn parse_usage_event_without_event_line() {
        let block = r#"data: {"id":"evt_1","type":"session.usage.updated","data":{"sessionID":"ses_x","tokens":{"input":1,"output":2,"reasoning":3,"cache":{"read":4,"write":5}}}}
"#;
        let (sid, c) = parse_sse_usage(block).unwrap();
        assert_eq!(sid, "ses_x");
        assert_eq!(c.total, 15);
    }

    #[test]
    fn delta_subtracts_previous() {
        let prev = TokenCounts {
            input: 10,
            output: 5,
            reasoning: 0,
            cache_read: 20,
            cache_write: 0,
            total: 35,
        };
        let next = TokenCounts {
            input: 12,
            output: 9,
            reasoning: 1,
            cache_read: 25,
            cache_write: 0,
            total: 47,
        };
        let d = next.saturating_sub(prev);
        assert_eq!(d.input, 2);
        assert_eq!(d.output, 4);
        assert_eq!(d.reasoning, 1);
        assert_eq!(d.cache_read, 5);
        assert_eq!(d.total, 12);
    }
}
