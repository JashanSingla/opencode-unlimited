mod tui;

use clap::{Args, Parser, Subcommand};
use core::Config;
use opencode_unlimited_core as core;
use std::io::{self, Write};
use std::process;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Parser, Debug)]
#[command(
    name = "opencode-unlimited",
    version,
    about = "Reset OpenCode usage limits by rotating Unlimited egress IP (TUI + CLI)",
    long_about = "opencode-unlimited\n\nRun with no arguments to open the interactive TUI dashboard.\nUse subcommands for scriptable CLI operations.\nDesktop GUI is shipped as a separate package (opencode-unlimited-desktop)."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<CommandKind>,
}

#[derive(Subcommand, Debug)]
pub enum CommandKind {
    /// Open interactive terminal dashboard (default)
    Dashboard,
    /// Print where to get the desktop app (separate package)
    #[command(alias = "gui")]
    Desktop,
    /// Show current status (service/proxy/auto-reset/dependencies)
    Status,
    /// Reset limit now (rotate Unlimited IP once)
    #[command(name = "reset-limit", alias = "change")]
    ResetLimit,
    /// Auto reset limit on an interval
    Auto(AutoArgs),
    /// Stop an active auto-reset process
    Stop,
    /// View or modify configuration
    Config(ConfigArgs),
    /// Check for updates and install the latest release
    Update(UpdateArgs),
    /// Enable Unlimited service and configure proxy (127.0.0.1:40000)
    #[command(name = "enable-unlimited")]
    EnableUnlimited,
    /// Install Unlimited and configure local proxy mode (127.0.0.1:40000)
    #[command(name = "install-unlimited")]
    InstallUnlimited,
    /// Connect OpenCode service (CLI & Desktop) to local Unlimited proxy (127.0.0.1:40000)
    ConnectOpencode,
    /// Check whether OpenCode service (CLI & Desktop) is using local Unlimited proxy
    CheckConnection,
    /// Show all-time total and current limit token usage tracked locally
    #[command(name = "token-usage", alias = "tokens")]
    TokenUsage,
    /// Disconnect OpenCode service (CLI & Desktop) from local Unlimited proxy
    DisconnectOpencode,
}

#[derive(Args, Debug)]
pub struct UpdateArgs {
    /// Only check whether an update is available (do not install)
    #[arg(long)]
    pub check: bool,
}

#[derive(Args, Debug)]
pub struct AutoArgs {
    /// Rotation interval in seconds
    #[arg(long, short = 'i')]
    pub interval: Option<u64>,
    /// Number of rotations to perform (default: unlimited)
    #[arg(long, short = 'n')]
    pub count: Option<u64>,
    /// Run quietly (less countdown output)
    #[arg(long, short = 'q')]
    pub quiet: bool,
}

#[derive(Args, Debug)]
pub struct ConfigArgs {
    /// Show current config (default when no setters are provided)
    #[arg(long)]
    pub show: bool,
    /// Set default proxy URL
    #[arg(long)]
    pub proxy: Option<String>,
    /// Set default auto-rotation interval in seconds
    #[arg(long)]
    pub interval: Option<u64>,
    /// Reset config to defaults
    #[arg(long)]
    pub reset: bool,
}

pub fn run() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.command.unwrap_or(CommandKind::Dashboard) {
        CommandKind::Dashboard => tui::run(),
        CommandKind::Desktop => {
            println!(
                "Desktop app is distributed as a separate package: opencode-unlimited-desktop"
            );
            println!(
                "Linux: install .deb/.AppImage package. Windows: install desktop .exe/.msi package. macOS: install .dmg/.pkg package."
            );
            println!("If already installed, run: opencode-unlimited-desktop");
            Ok(())
        }
        CommandKind::Status => cmd_status(),
        CommandKind::ResetLimit => cmd_change(),
        CommandKind::Auto(args) => cmd_auto(args),
        CommandKind::Stop => cmd_stop(),
        CommandKind::Config(args) => cmd_config(args),
        CommandKind::Update(args) => cmd_update(args),
        CommandKind::EnableUnlimited => cmd_enable_warp(),
        CommandKind::InstallUnlimited => cmd_install_unlimited(),
        CommandKind::ConnectOpencode => cmd_connect_opencode(),
        CommandKind::CheckConnection => cmd_check_connection(),
        CommandKind::TokenUsage => cmd_token_usage(),
        CommandKind::DisconnectOpencode => cmd_disconnect_opencode(),
    }
}

fn print_kv(label: &str, value: &str) {
    println!("{:<16} {}", format!("{label}:"), value);
}

fn cmd_status() -> Result<(), String> {
    let config = core::load_config();
    let state = core::load_state();
    let svc = core::service_status();

    println!("opencode-unlimited - Status");
    println!("{}", "-".repeat(60));
    print_kv("Service", &svc);
    print_kv("Proxy", &config.proxy);
    print_kv("Default interval", &format!("{}s", config.interval_secs));
    let deps = core::check_dependencies();
    let deps_summary = deps
        .iter()
        .map(|d| format!("{}={}", d.name, if d.ok { "ok" } else { "missing" }))
        .collect::<Vec<_>>()
        .join(" ");
    print_kv("Dependencies", &deps_summary);

    let auto_status = if state.running {
        let pid = state
            .pid
            .map(|p| p.to_string())
            .unwrap_or_else(|| "?".to_string());
        let mode = state.mode.unwrap_or_else(|| "auto".to_string());
        let left = state
            .seconds_left
            .map(core::format_seconds)
            .unwrap_or_else(|| "-".to_string());
        format!("running (pid {pid}, mode {mode}, next in {left})")
    } else {
        "not running".to_string()
    };
    print_kv("Auto reset", &auto_status);

    if let Some(last) = state.last_status {
        print_kv("Last status", &last);
    }
    if let Some(ts) = state.updated_at_unix {
        print_kv("State updated", &format!("{ts} (unix)"));
    }
    Ok(())
}

fn cmd_change() -> Result<(), String> {
    let config = core::load_config();
    println!("opencode-unlimited - Reset Limit");
    println!("{}", "-".repeat(60));
    println!(
        "Rotating Unlimited connection (up to {} attempts)...",
        core::MAX_ATTEMPTS
    );
    io::stdout().flush().ok();

    match core::rotate_ip(&config.proxy, None) {
        Ok(_new_ip) => {
            println!("Result:           Limit reset completed (IP rotated).");
            let mut state = core::load_state();
            state.last_status = Some("Limit reset completed (IP rotated)".to_string());
            state.updated_at_unix = Some(core::now_unix());
            let _ = core::save_state(&state);
            Ok(())
        }
        Err(e) => Err(e),
    }
}

fn cmd_auto(args: AutoArgs) -> Result<(), String> {
    let config = core::load_config();
    let interval = args.interval.unwrap_or(config.interval_secs).max(1);

    // If another auto process is running, refuse.
    let existing = core::load_state();
    if existing.running {
        if let Some(pid) = existing.pid {
            if core::is_pid_running(pid) && pid != process::id() {
                return Err(format!(
                    "Auto reset is already running (pid {pid}). Use `opencode-unlimited stop` first."
                ));
            }
        }
    }

    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .map_err(|e| format!("failed to install signal handler: {e}"))?;

    println!("opencode-unlimited - Auto Reset Limit");
    println!("{}", "-".repeat(60));
    print_kv("Interval", &format!("{interval}s"));
    print_kv(
        "Count",
        &args
            .count
            .map(|c| c.to_string())
            .unwrap_or_else(|| "unlimited".to_string()),
    );
    print_kv("Proxy", &config.proxy);
    println!("Press Ctrl+C to stop.");
    println!();

    let mut rotations_done: u64 = 0;
    let mut next_due_in = 0u64; // rotate immediately on start

    save_auto_state(
        &None,
        interval,
        next_due_in,
        true,
        Some("Auto reset limit started".to_string()),
    );

    while running.load(Ordering::SeqCst) {
        if next_due_in == 0 {
            if !args.quiet {
                println!("[{}] Resetting limit...", now_hms());
                io::stdout().flush().ok();
            }
            let result = core::rotate_ip(&config.proxy, None);
            match result {
                Ok(_new_ip) => {
                    println!("[{}] Limit reset completed", now_hms());
                    rotations_done += 1;
                    save_auto_state(
                        &None,
                        interval,
                        interval,
                        true,
                        Some("Limit reset completed".to_string()),
                    );
                }
                Err(e) => {
                    println!("[{}] Rotation failed: {}", now_hms(), e);
                    save_auto_state(
                        &None,
                        interval,
                        interval,
                        true,
                        Some(format!("Rotation failed: {e}")),
                    );
                }
            }

            if let Some(max) = args.count {
                if rotations_done >= max {
                    println!();
                    println!("Completed {rotations_done}/{max} rotations.");
                    break;
                }
            }

            next_due_in = interval;
        } else {
            save_auto_state(&None, interval, next_due_in, true, None);
            if !args.quiet {
                print!(
                    "\r[{}] Next rotation in {}     ",
                    now_hms(),
                    core::format_seconds(next_due_in)
                );
                io::stdout().flush().ok();
            }
            sleep_one_second(&running);
            if !running.load(Ordering::SeqCst) {
                break;
            }
            next_due_in = next_due_in.saturating_sub(1);
            if !args.quiet && next_due_in == 0 {
                print!("\r{}\r", " ".repeat(72));
                io::stdout().flush().ok();
            }
        }
    }

    save_auto_state(
        &None,
        interval,
        0,
        false,
        Some("Auto reset limit stopped".to_string()),
    );
    println!();
    println!("Auto reset limit stopped.");
    Ok(())
}

fn save_auto_state(
    current_ip: &Option<String>,
    interval: u64,
    seconds_left: u64,
    running: bool,
    status: Option<String>,
) {
    let mut state = core::load_state();
    state.pid = Some(process::id());
    state.mode = Some("auto".to_string());
    state.running = running;
    state.interval_secs = Some(interval);
    state.seconds_left = Some(seconds_left);
    if let Some(ip) = current_ip {
        state.current_ip = Some(ip.clone());
    }
    if let Some(s) = status {
        state.last_status = Some(s);
    }
    state.updated_at_unix = Some(core::now_unix());
    let _ = core::save_state(&state);
}

fn sleep_one_second(running: &Arc<AtomicBool>) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(1) {
        if !running.load(Ordering::SeqCst) {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn now_hms() -> String {
    let secs = core::now_unix() % 86_400;
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    format!("{h:02}:{m:02}:{s:02} UTC")
}

fn cmd_stop() -> Result<(), String> {
    match core::stop_running_process()? {
        Some(pid) => {
            println!("Stopped auto reset process (pid {pid}).");
            Ok(())
        }
        None => {
            println!("No active auto reset process found.");
            Ok(())
        }
    }
}

fn cmd_enable_warp() -> Result<(), String> {
    println!("opencode-unlimited - Enable Unlimited");
    println!("{}", "-".repeat(60));
    println!("Enabling Unlimited, connecting OpenCode, and resetting limit once...");
    let msg = core::enable_unlimited_service()?;
    println!("{msg}");
    Ok(())
}

fn cmd_install_unlimited() -> Result<(), String> {
    println!("opencode-unlimited - Install Unlimited");
    println!("{}", "-".repeat(60));
    println!(
        "Installing Unlimited, then enabling/configuring, connecting OpenCode, and resetting limit once (may prompt for admin password)..."
    );
    let msg = core::install_unlimited()?;
    println!("{msg}");
    Ok(())
}

fn cmd_update(args: UpdateArgs) -> Result<(), String> {
    let current = core::current_version().to_string();
    let kind = core::detect_install_kind();
    println!("opencode-unlimited - Update");
    println!("{}", "-".repeat(60));
    print_kv("Current version", &format!("v{current}"));
    print_kv("Install type", kind.label());

    let status = core::check_update()?;
    print_kv("Latest version", &format!("v{}", status.latest));

    if !status.available {
        println!("Status:           Already up to date.");
        return Ok(());
    }

    if status.asset.is_none() {
        println!(
            "Status:           Update available, but no compatible auto-install asset was found for {} {}.",
            status.component.name(),
            status.kind.label()
        );
        if let Some(url) = status.html_url.as_ref() {
            print_kv("Release", url);
        }
        println!("Install manually from the release page.");
        return Ok(());
    }

    if args.check {
        println!("Status:           Update available.");
        if let Some(asset) = status.asset.as_ref() {
            print_kv("Asset", &asset.name);
        }
        if let Some(url) = status.html_url.as_ref() {
            print_kv("Release", url);
        }
        println!("Run `opencode-unlimited update` (without --check) to install it.");
        return Ok(());
    }

    println!("Status:           Update available. Downloading and installing...");
    let msg = core::install_update(&status)?;
    println!();
    println!("{msg}");
    Ok(())
}

fn cmd_config(args: ConfigArgs) -> Result<(), String> {
    let mut config = core::load_config();
    let mut changed = false;

    if args.reset {
        config = Config::default();
        changed = true;
    }
    if let Some(proxy) = args.proxy {
        config.proxy = proxy;
        changed = true;
    }
    if let Some(interval) = args.interval {
        config.interval_secs = interval.max(1);
        changed = true;
    }

    if changed {
        core::save_config(&config).map_err(|e| format!("failed to save config: {e}"))?;
        println!("Configuration saved to {}", core::config_path().display());
    }

    if args.show || !changed {
        // Always show config after changes too (useful feedback).
    }

    println!("opencode-unlimited - Config");
    println!("{}", "-".repeat(60));
    print_kv("Proxy", &config.proxy);
    print_kv("Interval", &format!("{}s", config.interval_secs));
    print_kv("Config file", &core::config_path().display().to_string());
    print_kv("State file", &core::state_path().display().to_string());
    Ok(())
}

fn cmd_connect_opencode() -> Result<(), String> {
    println!("opencode-unlimited - Connect OpenCode (CLI & Desktop)");
    println!("{}", "-".repeat(60));
    let msg = core::connect_opencode_proxy()?;
    println!("{msg}");
    Ok(())
}

fn cmd_disconnect_opencode() -> Result<(), String> {
    println!("opencode-unlimited - Disconnect OpenCode (CLI & Desktop)");
    println!("{}", "-".repeat(60));
    let msg = core::disconnect_opencode_proxy()?;
    println!("{msg}");
    Ok(())
}

fn cmd_check_connection() -> Result<(), String> {
    println!("opencode-unlimited - Check Connection");
    println!("{}", "-".repeat(60));
    let msg = core::check_opencode_connection()?;
    println!("{msg}");
    Ok(())
}

fn cmd_token_usage() -> Result<(), String> {
    let s = core::refresh_current_limit_from_egress(true);
    println!("opencode-unlimited - Token Usage");
    println!("{}", "-".repeat(60));
    println!();
    println!("Total ( All time )");
    println!("{}", core::format_token_count(s.all_time.total));
    println!(
        "  Input       {}",
        core::format_token_count(s.all_time.input)
    );
    println!(
        "  Output      {}",
        core::format_token_count(s.all_time.output)
    );
    println!(
        "  Reasoning   {}",
        core::format_token_count(s.all_time.reasoning)
    );
    println!(
        "  Cache read  {}",
        core::format_token_count(s.all_time.cache_read)
    );
    println!(
        "  Cache write {}",
        core::format_token_count(s.all_time.cache_write)
    );
    println!();
    println!("Current Limit");
    println!("{}", core::format_token_count(s.current_limit.total));
    println!(
        "  Input       {}",
        core::format_token_count(s.current_limit.input)
    );
    println!(
        "  Output      {}",
        core::format_token_count(s.current_limit.output)
    );
    println!(
        "  Reasoning   {}",
        core::format_token_count(s.current_limit.reasoning)
    );
    println!(
        "  Cache read  {}",
        core::format_token_count(s.current_limit.cache_read)
    );
    println!(
        "  Cache write {}",
        core::format_token_count(s.current_limit.cache_write)
    );
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("opencode-unlimited: {e}");
        std::process::exit(1);
    }
}
