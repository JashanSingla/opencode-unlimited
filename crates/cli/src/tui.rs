use crate::core::{self, Config};
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, MouseEventKind,
};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Gauge, Paragraph, Wrap};
use std::io::{self, stdout};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone)]
enum Msg {
    Refreshed { service: String, status: String },
    Rotated { status: String },
    Error(String),
    UpdateDone(String),
    UpdateError(String),
    UpdateAvailable(core::UpdateStatus),
    ActionDone(String),
    ActionError(String),
}

struct AppState {
    config: Config,
    service: String,
    status: String,
    deps: String,
    message: String,
    auto_on: bool,
    interval_secs: u64,
    seconds_left: u64,
    interval_input: String,
    is_changing: bool,
    is_updating: bool,
    is_installing_unlimited: bool,
    is_enabling_unlimited: bool,
    is_opencode_action: bool,
    token_stats: core::TokenStats,
    should_quit: bool,
    help_area: Rect,
    available_update: Option<core::UpdateStatus>,
}

impl AppState {
    fn new() -> Self {
        let config = core::load_config();
        let interval = config.interval_secs.max(1);
        Self {
            config,
            service: "Checking...".to_string(),
            status: "Ready".to_string(),
            deps: format_deps(),
            message: "Keys: c reset | a auto | o connect | k check | d disconnect | u update | e enable | i install | q quit".to_string(),
            auto_on: false,
            interval_secs: interval,
            seconds_left: interval,
            interval_input: interval.to_string(),
            is_changing: false,
            is_updating: false,
            is_installing_unlimited: false,
            is_enabling_unlimited: false,
            is_opencode_action: false,
            token_stats: core::TokenStats::default(),
            should_quit: false,
            help_area: Rect::default(),
            available_update: None,
        }
    }
}

pub fn run() -> Result<(), String> {
    enable_raw_mode().map_err(|e| format!("failed to enable raw mode: {e}"))?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen, EnableMouseCapture)
        .map_err(|e| format!("failed to enter alt screen: {e}"))?;
    let backend = CrosstermBackend::new(out);
    let mut terminal =
        Terminal::new(backend).map_err(|e| format!("failed to create terminal: {e}"))?;

    let result = run_loop(&mut terminal);

    let _ = disable_raw_mode();
    let _ = execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    );
    let _ = terminal.show_cursor();
    result
}

fn run_loop(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<(), String> {
    let (tx, rx) = mpsc::channel::<Msg>();
    let mut app = AppState::new();
    let tick_rate = Duration::from_millis(200);
    let mut last_draw = Instant::now();
    let mut last_second = Instant::now();

    // Initial status + dependency check
    spawn_status(tx.clone());
    core::start_token_tracker();

    loop {
        if last_draw.elapsed() >= tick_rate {
            terminal
                .draw(|f| ui(f, &mut app))
                .map_err(|e| format!("draw failed: {e}"))?;
            last_draw = Instant::now();
        }

        // Drain async messages
        while let Ok(msg) = rx.try_recv() {
            match msg {
                Msg::Refreshed { service, status } => {
                    if !app.is_changing {
                        app.status = status;
                    }
                    app.service = service;
                    app.deps = format_deps();
                    let mut st = core::load_state();
                    st.last_status = Some(app.status.clone());
                    st.updated_at_unix = Some(core::now_unix());
                    let _ = core::save_state(&st);
                }
                Msg::Rotated { status } => {
                    app.service = core::service_status();
                    app.status = status.clone();
                    app.is_changing = false;
                    app.message = status.clone();
                    if app.auto_on {
                        app.seconds_left = app.interval_secs.max(1);
                    }
                    let mut st = core::load_state();
                    st.pid = Some(std::process::id());
                    st.mode = Some("tui".to_string());
                    st.running = app.auto_on;
                    st.interval_secs = Some(app.interval_secs);
                    st.seconds_left = Some(app.seconds_left);
                    st.last_status = Some(status);
                    st.updated_at_unix = Some(core::now_unix());
                    let _ = core::save_state(&st);
                }
                Msg::Error(e) => {
                    app.is_changing = false;
                    app.status = format!("Error: {e}");
                    app.message = app.status.clone();
                    if app.auto_on {
                        app.seconds_left = app.interval_secs.max(1);
                    }
                }
                Msg::UpdateDone(msg) => {
                    app.is_updating = false;
                    app.status = "Update complete".to_string();
                    app.message = msg;
                    app.available_update = None;
                }
                Msg::UpdateError(e) => {
                    app.is_updating = false;
                    app.status = format!("Update failed: {e}");
                    app.message = app.status.clone();
                    // keep available_update so user can retry install
                }
                Msg::UpdateAvailable(info) => {
                    app.is_updating = false;
                    app.status = core::update_available_message(&info);
                    if info.asset.is_some() {
                        app.message =
                            format!("Press 'u' again to install update v{}.", info.latest);
                        app.available_update = Some(info);
                    } else {
                        app.message = "No compatible auto-install asset for this install type. Install manually from the release page.".to_string();
                        app.available_update = None;
                    }
                }
                Msg::ActionDone(msg) => {
                    app.is_installing_unlimited = false;
                    app.is_enabling_unlimited = false;
                    app.is_opencode_action = false;
                    app.status = "Done".to_string();
                    app.message = msg;
                    app.service = core::service_status();
                    app.deps = format_deps();
                }
                Msg::ActionError(e) => {
                    app.is_installing_unlimited = false;
                    app.is_enabling_unlimited = false;
                    app.is_opencode_action = false;
                    app.status = "Action failed".to_string();
                    app.message = e;
                    app.service = core::service_status();
                    app.deps = format_deps();
                }
            }
        }

        // 1-second countdown tick
        if last_second.elapsed() >= Duration::from_secs(1) {
            last_second = Instant::now();
            app.token_stats = core::refresh_current_limit_from_egress(false);
            if app.auto_on
                && !app.is_changing
                && !app.is_updating
                && !app.is_installing_unlimited
                && !app.is_enabling_unlimited
                && !app.is_opencode_action
            {
                if app.seconds_left == 0 {
                    app.seconds_left = app.interval_secs.max(1);
                    start_rotation(&mut app, tx.clone(), true);
                } else {
                    app.seconds_left = app.seconds_left.saturating_sub(1);
                }
            }
        }

        // Input
        let timeout = Duration::from_millis(50);
        if event::poll(timeout).map_err(|e| format!("event poll failed: {e}"))? {
            match event::read().map_err(|e| format!("event read failed: {e}"))? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => {
                            app.should_quit = true;
                        }
                        KeyCode::Char('c') => {
                            if !app.is_changing
                                && !app.is_updating
                                && !app.is_installing_unlimited
                                && !app.is_enabling_unlimited
                            {
                                start_rotation(&mut app, tx.clone(), false);
                            }
                        }
                        KeyCode::Char('u') => {
                            if !app.is_updating
                                && !app.is_installing_unlimited
                                && !app.is_enabling_unlimited
                            {
                                start_update(&mut app, tx.clone());
                            }
                        }
                        KeyCode::Char('e') => {
                            if !app.is_updating
                                && !app.is_changing
                                && !app.is_installing_unlimited
                                && !app.is_enabling_unlimited
                            {
                                start_enable_unlimited_action(&mut app, tx.clone());
                            }
                        }
                        KeyCode::Char('i') => {
                            if !app.is_updating
                                && !app.is_changing
                                && !app.is_installing_unlimited
                                && !app.is_enabling_unlimited
                                && !app.is_opencode_action
                            {
                                start_install_unlimited_action(&mut app, tx.clone());
                            }
                        }
                        KeyCode::Char('o') => {
                            if !app.is_updating
                                && !app.is_changing
                                && !app.is_installing_unlimited
                                && !app.is_enabling_unlimited
                                && !app.is_opencode_action
                            {
                                start_connect_opencode(&mut app, tx.clone());
                            }
                        }
                        KeyCode::Char('k') => {
                            if !app.is_updating
                                && !app.is_changing
                                && !app.is_installing_unlimited
                                && !app.is_enabling_unlimited
                                && !app.is_opencode_action
                            {
                                start_check_opencode(&mut app, tx.clone());
                            }
                        }
                        KeyCode::Char('d') => {
                            if !app.is_updating
                                && !app.is_changing
                                && !app.is_installing_unlimited
                                && !app.is_enabling_unlimited
                                && !app.is_opencode_action
                            {
                                start_disconnect_opencode(&mut app, tx.clone());
                            }
                        }
                        KeyCode::Char('a') => {
                            app.auto_on = !app.auto_on;
                            if app.auto_on {
                                // apply interval input if valid
                                if let Some(v) = parse_interval(&app.interval_input) {
                                    app.interval_secs = v;
                                }
                                app.seconds_left = app.interval_secs.max(1);
                                app.status =
                                    format!("Auto reset limit ON (every {}s)", app.interval_secs);
                                app.message = "Auto reset limit enabled".to_string();
                                // Immediate rotation on enable (same as GUI behavior)
                                start_rotation(&mut app, tx.clone(), true);
                            } else {
                                app.status = "Auto reset limit OFF".to_string();
                                app.message = "Auto reset limit disabled".to_string();
                                let mut st = core::load_state();
                                st.running = false;
                                st.mode = Some("tui".to_string());
                                st.pid = Some(std::process::id());
                                st.updated_at_unix = Some(core::now_unix());
                                let _ = core::save_state(&st);
                            }
                        }
                        KeyCode::Char('s') => {
                            if let Some(v) = parse_interval(&app.interval_input) {
                                app.interval_secs = v;
                                if app.seconds_left == 0 || app.seconds_left > v {
                                    app.seconds_left = v;
                                }
                                app.config.interval_secs = v;
                                let _ = core::save_config(&app.config);
                                app.message = format!("Interval saved: {v}s");
                            } else {
                                app.message = "Invalid interval (use digits > 0)".to_string();
                            }
                        }
                        KeyCode::Backspace => {
                            app.interval_input.pop();
                        }
                        KeyCode::Char(ch) if ch.is_ascii_digit() => {
                            if app.interval_input.len() < 6 {
                                if app.interval_input == "0" {
                                    app.interval_input.clear();
                                }
                                app.interval_input.push(ch);
                            }
                        }
                        KeyCode::Enter => {
                            if let Some(v) = parse_interval(&app.interval_input) {
                                app.interval_secs = v;
                                app.seconds_left = v;
                                app.message = format!("Interval set to {v}s (press 's' to save)");
                            } else {
                                app.message = "Invalid interval".to_string();
                            }
                        }
                        KeyCode::Char('?') => {
                            app.message = "c=reset a=auto o=connect k=check d=disconnect u=update e=enable i=install q=quit".to_string();
                        }
                        _ => {}
                    }
                }
                Event::Mouse(m) => {
                    if let MouseEventKind::Moved = m.kind {
                        let msg = hover_message(&app, m.column, m.row);
                        if let Some(msg) = msg {
                            app.message = msg.to_string();
                        }
                    }
                }
                _ => {}
            }
        }

        if app.should_quit {
            // Mark tui state as not running
            let mut st = core::load_state();
            if st.mode.as_deref() == Some("tui") {
                st.running = false;
                st.updated_at_unix = Some(core::now_unix());
                let _ = core::save_state(&st);
            }
            break;
        }
    }

    Ok(())
}

fn format_deps() -> String {
    let deps = core::check_dependencies();
    let mut parts = Vec::new();
    for d in deps {
        let label = match d.name.as_str() {
            "warp-cli" => "service-cli",
            "warp-svc" => "service-daemon",
            other => other,
        };
        parts.push(format!("{}:{}", label, if d.ok { "ok" } else { "missing" }));
    }
    parts.join("  ")
}
fn parse_interval(s: &str) -> Option<u64> {
    s.trim().parse::<u64>().ok().filter(|v| *v > 0)
}

fn spawn_status(tx: mpsc::Sender<Msg>) {
    thread::spawn(move || {
        let service = core::service_status();
        let _ = tx.send(Msg::Refreshed {
            service,
            status: "Ready".to_string(),
        });
    });
}

fn start_update(app: &mut AppState, tx: mpsc::Sender<Msg>) {
    if app.is_updating
        || app.is_installing_unlimited
        || app.is_enabling_unlimited
        || app.is_opencode_action
    {
        return;
    }

    if let Some(update) = app.available_update.clone() {
        app.is_updating = true;
        app.status = format!("Installing update v{}...", update.latest);
        app.message = "Downloading and installing compatible update...".to_string();
        thread::spawn(move || match core::install_update(&update) {
            Ok(msg) => {
                let _ = tx.send(Msg::UpdateDone(msg));
            }
            Err(e) => {
                let _ = tx.send(Msg::UpdateError(e));
            }
        });
        return;
    }

    app.is_updating = true;
    app.status = "Checking for updates...".to_string();
    app.message = "Checking latest GitHub release...".to_string();
    thread::spawn(move || match core::check_update() {
        Ok(info) => {
            if info.available {
                let _ = tx.send(Msg::UpdateAvailable(info));
            } else {
                let _ = tx.send(Msg::UpdateDone(format!(
                    "Already up to date (v{}).",
                    info.current
                )));
            }
        }
        Err(e) => {
            let _ = tx.send(Msg::UpdateError(e));
        }
    });
}

fn start_enable_unlimited_action(app: &mut AppState, tx: mpsc::Sender<Msg>) {
    if app.is_updating
        || app.is_changing
        || app.is_installing_unlimited
        || app.is_enabling_unlimited
        || app.is_opencode_action
    {
        return;
    }
    app.is_enabling_unlimited = true;
    app.status = "Enabling Unlimited...".to_string();
    app.message =
        "Enabling/configuring Unlimited, connecting OpenCode, resetting limit once...".to_string();
    thread::spawn(move || match core::enable_unlimited_service() {
        Ok(msg) => {
            let _ = tx.send(Msg::ActionDone(msg));
        }
        Err(e) => {
            let _ = tx.send(Msg::ActionError(e));
        }
    });
}

fn start_connect_opencode(app: &mut AppState, tx: mpsc::Sender<Msg>) {
    if app.is_updating
        || app.is_changing
        || app.is_installing_unlimited
        || app.is_enabling_unlimited
        || app.is_opencode_action
    {
        return;
    }
    app.is_opencode_action = true;
    app.status = "Connecting Opencode to proxy...".to_string();
    app.message = "Setting opencode service proxy env and starting service...".to_string();
    thread::spawn(move || match core::connect_opencode_proxy() {
        Ok(msg) => {
            let _ = tx.send(Msg::ActionDone(msg));
        }
        Err(e) => {
            let _ = tx.send(Msg::ActionError(e));
        }
    });
}

fn start_disconnect_opencode(app: &mut AppState, tx: mpsc::Sender<Msg>) {
    if app.is_updating
        || app.is_changing
        || app.is_installing_unlimited
        || app.is_enabling_unlimited
        || app.is_opencode_action
    {
        return;
    }
    app.is_opencode_action = true;
    app.status = "Disconnecting Opencode from proxy...".to_string();
    app.message = "Unsetting opencode service proxy env and starting service...".to_string();
    thread::spawn(move || match core::disconnect_opencode_proxy() {
        Ok(msg) => {
            let _ = tx.send(Msg::ActionDone(msg));
        }
        Err(e) => {
            let _ = tx.send(Msg::ActionError(e));
        }
    });
}

fn start_check_opencode(app: &mut AppState, tx: mpsc::Sender<Msg>) {
    if app.is_updating
        || app.is_changing
        || app.is_installing_unlimited
        || app.is_enabling_unlimited
        || app.is_opencode_action
    {
        return;
    }
    app.is_opencode_action = true;
    app.status = "Checking Opencode connection...".to_string();
    app.message = "Inspecting opencode service env and sockets...".to_string();
    thread::spawn(move || match core::check_opencode_connection() {
        Ok(msg) => {
            let _ = tx.send(Msg::ActionDone(msg));
        }
        Err(e) => {
            let _ = tx.send(Msg::ActionError(e));
        }
    });
}

fn start_install_unlimited_action(app: &mut AppState, tx: mpsc::Sender<Msg>) {
    if app.is_updating
        || app.is_changing
        || app.is_installing_unlimited
        || app.is_enabling_unlimited
        || app.is_opencode_action
    {
        return;
    }
    app.is_installing_unlimited = true;
    app.status = "Installing Unlimited...".to_string();
    app.message = "Installing Unlimited, then enabling/configuring, connecting OpenCode, resetting limit once...".to_string();
    thread::spawn(move || match core::install_unlimited() {
        Ok(msg) => {
            let _ = tx.send(Msg::ActionDone(msg));
        }
        Err(e) => {
            let _ = tx.send(Msg::ActionError(e));
        }
    });
}

fn start_rotation(app: &mut AppState, tx: mpsc::Sender<Msg>, from_auto: bool) {
    if app.is_changing
        || app.is_updating
        || app.is_installing_unlimited
        || app.is_enabling_unlimited
        || app.is_opencode_action
    {
        return;
    }
    app.is_changing = true;
    app.status = if from_auto {
        "Auto reset in progress...".to_string()
    } else {
        "Resetting limit...".to_string()
    };
    app.message = app.status.clone();

    let proxy = app.config.proxy.clone();
    thread::spawn(move || match core::rotate_ip(&proxy, None) {
        Ok(_new_ip) => {
            let _ = tx.send(Msg::Rotated {
                status: "Limit reset completed (IP rotated)".to_string(),
            });
        }
        Err(e) => {
            let _ = tx.send(Msg::Error(e));
        }
    });
}

fn hover_message(_app: &AppState, col: u16, row: u16) -> Option<&'static str> {
    // Help panel is rendered last and sits at bottom; use row-based hints (stable with wrapping).
    // Map by visible control lines in the help panel.
    let h = _app.help_area;
    if h.width == 0
        || h.height == 0
        || row < h.y
        || row >= h.y + h.height
        || col < h.x
        || col >= h.x + h.width
    {
        return None;
    }
    let rel = row.saturating_sub(h.y + 1); // inside border
    match rel {
        0 => Some("Reset limit now (rotate IP once)"),
        1 => Some("Toggle auto reset limit"),
        2 => Some("Connect Opencode service to local proxy 127.0.0.1:40000"),
        3 => Some("Check Opencode connection"),
        4 => Some("Disconnect Opencode service from proxy"),
        5 => Some("Check for update; press again to install if available"),
        6 => Some("Enable Unlimited service"),
        7 => Some("Install Unlimited"),
        8 => Some("Type interval seconds, Enter apply, s save"),
        9 => Some("Quit the TUI dashboard"),
        _ => None,
    }
}

fn ui(f: &mut Frame, app: &mut AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(5),
            Constraint::Length(9),
            Constraint::Length(5),
            Constraint::Length(5),
            Constraint::Min(3),
        ])
        .split(f.area());

    let title = Paragraph::new("opencode-unlimited  •  interactive dashboard")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" opencode-unlimited "),
        );
    f.render_widget(title, chunks[0]);

    let status_style = if app.status.contains("success") || app.status.contains("Ready") {
        Style::default().fg(Color::Green)
    } else if app.status.contains("Error") || app.status.contains("failed") {
        Style::default().fg(Color::Red)
    } else {
        Style::default().fg(Color::Yellow)
    };

    let info = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("Proxy target: ", Style::default().fg(Color::Gray)),
            Span::styled(
                "127.0.0.1:40000",
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Service:      ", Style::default().fg(Color::Gray)),
            Span::raw(&app.service),
        ]),
        Line::from(vec![
            Span::styled("Status:       ", Style::default().fg(Color::Gray)),
            Span::styled(&app.status, status_style),
        ]),
        Line::from(vec![
            Span::styled("Dependencies: ", Style::default().fg(Color::Gray)),
            Span::raw(&app.deps),
        ]),
    ])
    .block(Block::default().borders(Borders::ALL).title(" Status "));
    f.render_widget(info, chunks[1]);

    let ts = &app.token_stats;
    let token_panel = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("Total ( All time ): ", Style::default().fg(Color::Gray)),
            Span::styled(
                core::format_token_count(ts.all_time.total),
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::raw("  Input "),
            Span::raw(core::format_token_count(ts.all_time.input)),
            Span::raw("   Output "),
            Span::raw(core::format_token_count(ts.all_time.output)),
            Span::raw("   Reasoning "),
            Span::raw(core::format_token_count(ts.all_time.reasoning)),
        ]),
        Line::from(vec![
            Span::raw("  Cache read "),
            Span::raw(core::format_token_count(ts.all_time.cache_read)),
            Span::raw("   Cache write "),
            Span::raw(core::format_token_count(ts.all_time.cache_write)),
        ]),
        Line::from(vec![
            Span::styled("Current Limit: ", Style::default().fg(Color::Gray)),
            Span::styled(
                core::format_token_count(ts.current_limit.total),
                Style::default()
                    .fg(Color::Magenta)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::raw("  Input "),
            Span::raw(core::format_token_count(ts.current_limit.input)),
            Span::raw("   Output "),
            Span::raw(core::format_token_count(ts.current_limit.output)),
            Span::raw("   Reasoning "),
            Span::raw(core::format_token_count(ts.current_limit.reasoning)),
        ]),
        Line::from(vec![
            Span::raw("  Cache read "),
            Span::raw(core::format_token_count(ts.current_limit.cache_read)),
            Span::raw("   Cache write "),
            Span::raw(core::format_token_count(ts.current_limit.cache_write)),
        ]),
    ])
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Token Ledger "),
    );
    f.render_widget(token_panel, chunks[2]);

    let auto_label = if app.auto_on { "ON" } else { "OFF" };
    let auto_color = if app.auto_on {
        Color::Green
    } else {
        Color::DarkGray
    };
    let countdown = if app.auto_on {
        format!("Next change in {}", core::format_seconds(app.seconds_left))
    } else {
        format!("Timer idle ({}s configured)", app.interval_secs)
    };
    let controls = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("Auto reset:  ", Style::default().fg(Color::Gray)),
            Span::styled(
                auto_label,
                Style::default().fg(auto_color).add_modifier(Modifier::BOLD),
            ),
            Span::raw("    "),
            Span::styled("Interval: ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{}s", app.interval_input),
                Style::default().fg(Color::Cyan),
            ),
            Span::raw("  (type digits, Enter apply, s save)"),
        ]),
        Line::from(vec![
            Span::styled("Countdown:   ", Style::default().fg(Color::Gray)),
            Span::styled(countdown, Style::default().fg(Color::Magenta)),
        ]),
        Line::from(vec![
            Span::styled("Busy:        ", Style::default().fg(Color::Gray)),
            Span::raw(if app.is_changing {
                "resetting limit"
            } else if app.is_updating {
                "updating"
            } else if app.is_installing_unlimited {
                "installing Unlimited"
            } else if app.is_enabling_unlimited {
                "enabling Unlimited"
            } else if app.is_opencode_action {
                "opencode action"
            } else {
                "no"
            }),
        ]),
    ])
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Auto Reset Limit "),
    );
    f.render_widget(controls, chunks[3]);

    let progress = if app.auto_on && app.interval_secs > 0 {
        let done = app.interval_secs.saturating_sub(app.seconds_left);
        (done as f64 / app.interval_secs as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title(" Countdown "))
        .gauge_style(Style::default().fg(if app.auto_on {
            Color::Green
        } else {
            Color::DarkGray
        }))
        .ratio(progress)
        .label(if app.auto_on {
            format!(
                "{} / {}s",
                app.interval_secs.saturating_sub(app.seconds_left),
                app.interval_secs
            )
        } else {
            "auto reset off".to_string()
        });
    f.render_widget(gauge, chunks[4]);

    let help = Paragraph::new(vec![
        Line::from("c  Reset limit now"),
        Line::from("a  Toggle auto reset limit"),
        Line::from("o  Connect Opencode to proxy 127.0.0.1:40000"),
        Line::from("k  Check Opencode connection"),
        Line::from("d  Disconnect Opencode from proxy"),
        Line::from("u  Check for update / install available update"),
        Line::from("e  Enable Unlimited"),
        Line::from("i  Install Unlimited"),
        Line::from("0-9 + Enter set interval, s save"),
        Line::from("q / Esc  Quit"),
        Line::from(""),
        Line::from(vec![
            Span::styled("Message: ", Style::default().fg(Color::Gray)),
            Span::raw(&app.message),
        ]),
    ])
    .wrap(Wrap { trim: true })
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Controls (hover a line for details) "),
    );
    app.help_area = chunks[5];
    f.render_widget(help, chunks[5]);
}
