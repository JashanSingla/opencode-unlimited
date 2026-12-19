use gpui::{
    App, Application, Bounds, Context, CursorStyle, FocusHandle, Focusable, FontWeight,
    KeyDownEvent, MouseButton, Render, Timer, TitlebarOptions, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowOptions, div, prelude::*, px, relative, rgba, size,
};
use std::time::Duration;

use opencode_unlimited_core as core;

// Monochrome glass tokens (mapped from newglassUI.html)
fn fill() -> gpui::Rgba {
    rgba(0xffffff14)
} // ~8%
fn fill_hover() -> gpui::Rgba {
    rgba(0xffffff26)
} // ~15%
fn fill_active() -> gpui::Rgba {
    rgba(0xffffff38)
} // ~22%
fn stroke() -> gpui::Rgba {
    rgba(0xffffff2e)
} // ~18%
fn text_1() -> gpui::Rgba {
    rgba(0xfffffff0)
} // ~94%
fn text_2() -> gpui::Rgba {
    rgba(0xffffff94)
} // ~58%
fn text_3() -> gpui::Rgba {
    rgba(0xffffff5c)
} // ~36%

struct WarpWidget {
    status: String,
    auto_rotate: bool,
    interval_input: String,
    interval_secs: u64,
    seconds_left: u64,
    is_changing: bool,
    is_updating: bool,
    is_installing_unlimited: bool,
    is_enabling_unlimited: bool,
    is_opencode_action: bool,
    is_installing_dep: bool,
    token_stats: core::TokenStats,
    show_settings: bool,
    dep_status: Vec<core::DependencyStatus>,
    input_focused: bool,
    focus_handle: FocusHandle,
    available_update: Option<core::UpdateStatus>,
}

impl WarpWidget {
    fn new(cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        let config = core::load_config();

        core::start_token_tracker();

        // 1s tick for countdown + token stats refresh
        cx.spawn(async move |this, cx: &mut gpui::AsyncApp| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                // Probe egress off the UI thread (rate-limited internally) so external
                // IP changes reset the Current Limit bucket.
                let token_stats = core::refresh_current_limit_from_egress(false);
                let ok = this
                    .update(cx, |this, cx| {
                        this.tick(cx);
                        this.token_stats = token_stats;
                        cx.notify();
                    })
                    .is_ok();
                if !ok {
                    break;
                }
            }
        })
        .detach();

        let interval = config.interval_secs.max(1);
        let dep_status = core::check_dependencies();
        let missing = dep_status.iter().filter(|d| !d.ok).count();
        Self {
            status: if missing == 0 {
                "Ready".to_string()
            } else {
                format!("{missing} dependencies missing (open Settings)")
            },
            auto_rotate: false,
            interval_input: interval.to_string(),
            interval_secs: interval,
            seconds_left: interval,
            is_changing: false,
            is_updating: false,
            is_installing_unlimited: false,
            is_enabling_unlimited: false,
            is_opencode_action: false,
            is_installing_dep: false,
            token_stats: core::TokenStats::default(),
            show_settings: false,
            dep_status,
            input_focused: false,
            focus_handle,
            available_update: None,
        }
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        if self.auto_rotate
            && !self.is_changing
            && !self.is_updating
            && !self.is_installing_unlimited
            && !self.is_enabling_unlimited
            && !self.is_opencode_action
        {
            if self.seconds_left == 0 {
                self.seconds_left = self.interval_secs.max(1);
                self.trigger_rotation(cx, true);
            } else {
                self.seconds_left = self.seconds_left.saturating_sub(1);
            }
        }
    }

    fn parsed_interval(&self) -> u64 {
        self.interval_input
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|v| *v > 0)
            .unwrap_or(180)
    }

    fn sync_interval(&mut self) {
        let secs = self.parsed_interval();
        self.interval_secs = secs;
        if self.seconds_left == 0 || self.seconds_left > secs {
            self.seconds_left = secs;
        }
    }

    fn set_interval_seconds(&mut self, secs: u64, save: bool, cx: &mut Context<Self>) {
        let secs = secs.clamp(5, 86400);
        self.interval_secs = secs;
        self.interval_input = secs.to_string();
        self.seconds_left = secs;
        if save {
            let mut cfg = core::load_config();
            cfg.interval_secs = secs;
            let _ = core::save_config(&cfg);
        }
        cx.notify();
    }

    fn trigger_rotation(&mut self, cx: &mut Context<Self>, from_auto: bool) {
        if self.is_changing
            || self.is_updating
            || self.is_installing_unlimited
            || self.is_enabling_unlimited
            || self.is_opencode_action
        {
            return;
        }
        self.is_changing = true;
        self.status = if from_auto {
            "Auto reset in progress...".to_string()
        } else {
            "Resetting limit (rotating Unlimited IP)...".to_string()
        };

        let proxy = core::load_config().proxy;

        cx.spawn(async move |this, cx: &mut gpui::AsyncApp| {
            let result = cx
                .background_spawn(async move { core::rotate_ip(&proxy, None) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(_new_ip) => {
                        this.status = "Limit reset (IP rotated)".to_string();
                        let mut st = core::load_state();
                        st.last_status = Some(this.status.clone());
                        st.updated_at_unix = Some(core::now_unix());
                        let _ = core::save_state(&st);
                    }
                    Err(e) => {
                        this.status = format!("Error: {e}");
                    }
                }
                this.is_changing = false;
                if this.auto_rotate {
                    this.seconds_left = this.interval_secs.max(1);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn toggle_auto_rotate(&mut self, cx: &mut Context<Self>) {
        self.auto_rotate = !self.auto_rotate;
        if self.auto_rotate {
            self.sync_interval();
            self.seconds_left = self.interval_secs.max(1);
            self.status = "Auto reset limit on".to_string();
            self.trigger_rotation(cx, true);
        } else {
            self.status = "Auto reset limit off".to_string();
        }
        cx.notify();
    }

    fn connect_opencode(&mut self, cx: &mut Context<Self>) {
        if self.is_changing
            || self.is_updating
            || self.is_installing_unlimited
            || self.is_enabling_unlimited
            || self.is_opencode_action
        {
            return;
        }
        self.is_opencode_action = true;
        self.status = "Connecting Opencode to proxy 127.0.0.1:40000...".to_string();
        cx.notify();
        cx.spawn(async move |this, cx: &mut gpui::AsyncApp| {
            let result = cx
                .background_spawn(async move { core::connect_opencode_proxy() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.is_opencode_action = false;
                match result {
                    Ok(msg) => this.status = msg,
                    Err(e) => this.status = format!("Connect failed: {e}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn disconnect_opencode(&mut self, cx: &mut Context<Self>) {
        if self.is_changing
            || self.is_updating
            || self.is_installing_unlimited
            || self.is_enabling_unlimited
            || self.is_opencode_action
        {
            return;
        }
        self.is_opencode_action = true;
        self.status = "Disconnecting Opencode from proxy...".to_string();
        cx.notify();
        cx.spawn(async move |this, cx: &mut gpui::AsyncApp| {
            let result = cx
                .background_spawn(async move { core::disconnect_opencode_proxy() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.is_opencode_action = false;
                match result {
                    Ok(msg) => this.status = msg,
                    Err(e) => this.status = format!("Disconnect failed: {e}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn busy(&self) -> bool {
        self.is_changing
            || self.is_updating
            || self.is_installing_unlimited
            || self.is_enabling_unlimited
            || self.is_opencode_action
            || self.is_installing_dep
    }

    fn check_connection(&mut self, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        self.is_opencode_action = true;
        self.status = "Checking Opencode proxy connection...".to_string();
        cx.notify();
        cx.spawn(async move |this, cx: &mut gpui::AsyncApp| {
            let result = cx
                .background_spawn(async move { core::check_opencode_connection() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.is_opencode_action = false;
                match result {
                    Ok(msg) => this.status = msg,
                    Err(e) => this.status = format!("Check failed: {e}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn check_for_updates(&mut self, cx: &mut Context<Self>) {
        if self.is_updating
            || self.is_changing
            || self.is_installing_unlimited
            || self.is_enabling_unlimited
            || self.is_opencode_action
        {
            return;
        }

        // If we already found an update, this button becomes "Install update".
        if let Some(update) = self.available_update.clone() {
            self.is_updating = true;
            self.status = format!("Installing update v{}...", update.latest);
            cx.notify();
            cx.spawn(async move |this, cx: &mut gpui::AsyncApp| {
                let result = cx
                    .background_spawn(async move { core::install_update(&update) })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.is_updating = false;
                    match result {
                        Ok(msg) => {
                            this.status = msg;
                            this.available_update = None;
                        }
                        Err(e) => {
                            this.status = format!("Update failed: {e}");
                            // Keep available_update so user can retry install.
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
            return;
        }

        self.is_updating = true;
        self.status = "Checking for update...".to_string();
        cx.notify();

        cx.spawn(async move |this, cx: &mut gpui::AsyncApp| {
            let result = cx
                .background_spawn(async move { core::check_update() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.is_updating = false;
                match result {
                    Ok(info) => {
                        if info.available {
                            this.status = core::update_available_message(&info);
                            if info.asset.is_some() {
                                this.status = format!("{} Click Install update.", this.status);
                                this.available_update = Some(info);
                            } else {
                                this.available_update = None;
                            }
                        } else {
                            this.status = core::update_available_message(&info);
                            this.available_update = None;
                        }
                    }
                    Err(e) => {
                        this.status = format!("Update check failed: {e}");
                        this.available_update = None;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn enable_unlimited_service(&mut self, cx: &mut Context<Self>) {
        if self.is_updating
            || self.is_changing
            || self.is_installing_unlimited
            || self.is_enabling_unlimited
            || self.is_opencode_action
        {
            return;
        }
        self.is_enabling_unlimited = true;
        self.status = "Enabling Unlimited...".to_string();
        cx.notify();

        cx.spawn(async move |this, cx: &mut gpui::AsyncApp| {
            let result = cx
                .background_spawn(async move { core::enable_unlimited_service() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.is_enabling_unlimited = false;
                match result {
                    Ok(msg) => this.status = msg,
                    Err(e) => this.status = format!("Enable Unlimited failed: {e}"),
                }
                this.dep_status = core::check_dependencies();
                cx.notify();
            });
        })
        .detach();
    }

    fn install_unlimited(&mut self, cx: &mut Context<Self>) {
        if self.is_updating
            || self.is_changing
            || self.is_installing_unlimited
            || self.is_enabling_unlimited
            || self.is_opencode_action
        {
            return;
        }
        self.is_installing_unlimited = true;
        self.status = "Installing Unlimited...".to_string();
        cx.notify();

        cx.spawn(async move |this, cx: &mut gpui::AsyncApp| {
            let result = cx
                .background_spawn(async move { core::install_unlimited() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.is_installing_unlimited = false;
                match result {
                    Ok(msg) => this.status = msg,
                    Err(e) => this.status = format!("Install Unlimited failed: {e}"),
                }
                this.dep_status = core::check_dependencies();
                cx.notify();
            });
        })
        .detach();
    }

    fn on_input_key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        match key {
            "backspace" => {
                self.interval_input.pop();
                if !self.interval_input.is_empty() {
                    self.sync_interval();
                }
                cx.notify();
            }
            "enter" => {
                let secs = self.parsed_interval().clamp(5, 86400);
                self.set_interval_seconds(secs, true, cx);
                self.status = format!("Interval set to {}s", secs);
                self.input_focused = false;
                cx.notify();
            }
            "escape" => {
                self.input_focused = false;
                cx.notify();
            }
            _ => {
                if key.len() == 1 {
                    let ch = key.chars().next().unwrap();
                    if ch.is_ascii_digit() && self.interval_input.len() < 5 {
                        if self.interval_input == "0" {
                            self.interval_input.clear();
                        }
                        self.interval_input.push(ch);
                        self.sync_interval();
                        cx.notify();
                    }
                }
            }
        }
    }

    fn format_countdown(secs: u64) -> String {
        let m = secs / 60;
        let s = secs % 60;
        format!("{m:02}:{s:02}")
    }

    fn refresh_dependencies(&mut self, cx: &mut Context<Self>) {
        self.dep_status = core::check_dependencies();
        cx.notify();
    }

    fn toggle_settings(&mut self, cx: &mut Context<Self>) {
        self.show_settings = !self.show_settings;
        if self.show_settings {
            self.refresh_dependencies(cx);
        } else {
            cx.notify();
        }
    }

    fn install_dependency(&mut self, dep: String, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        if dep == "curl" {
            self.is_installing_dep = true;
            self.status = "Installing curl...".to_string();
            cx.notify();
            cx.spawn(async move |this, cx: &mut gpui::AsyncApp| {
                let result = cx
                    .background_spawn(async move { core::install_curl() })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.is_installing_dep = false;
                    this.status = match result {
                        Ok(m) => m,
                        Err(e) => format!("Install failed: {e}"),
                    };
                    this.dep_status = core::check_dependencies();
                    cx.notify();
                });
            })
            .detach();
            return;
        }

        // Service dependencies (warp-cli / warp-svc)
        self.install_unlimited(cx);
    }
}

impl Focusable for WarpWidget {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn glass_panel() -> gpui::Div {
    div()
        .rounded(px(16.))
        .bg(fill())
        .border_1()
        .border_color(stroke())
}

fn control_button_base(id: &'static str, label: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .h(px(42.))
        .flex_1()
        .rounded(px(12.))
        .border_1()
        .border_color(stroke())
        .bg(fill())
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(text_1())
        .hover(|s| s.bg(fill_hover()).cursor_pointer())
        .cursor(CursorStyle::PointingHand)
        .child(label)
}

fn window_control(
    symbol: &'static str,
    cx: &mut Context<WarpWidget>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let (id, icon) = match symbol {
        "minimize" => ("wc-min", "—"),
        "maximize" => ("wc-max", "□"),
        "close" => ("wc-close", "×"),
        _ => ("wc-other", "•"),
    };
    div()
        .id(id)
        .size(px(28.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.))
        .text_color(text_2())
        .hover(|s| s.bg(fill_hover()).text_color(text_1()).cursor_pointer())
        .cursor(CursorStyle::PointingHand)
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |_, _, window, cx| on_click(window, cx)),
        )
        .child(icon)
}
impl Render for WarpWidget {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = self.status.clone();
        let auto_on = self.auto_rotate;
        let is_changing = self.is_changing;
        let is_updating = self.is_updating;
        let is_installing_unlimited = self.is_installing_unlimited;
        let is_enabling_unlimited = self.is_enabling_unlimited;
        let is_opencode_action = self.is_opencode_action;
        let is_installing_dep = self.is_installing_dep;
        let busy = is_changing
            || is_updating
            || is_installing_unlimited
            || is_enabling_unlimited
            || is_opencode_action
            || is_installing_dep;
        let show_settings = self.show_settings;
        let dep_status = self.dep_status.clone();
        let seconds_left = self.seconds_left;
        let interval_secs = self.interval_secs.max(1);
        let interval_display = if self.interval_input.is_empty() {
            String::new()
        } else {
            self.interval_input.clone()
        };

        let dot_on = !is_changing;

        let countdown = if auto_on {
            Self::format_countdown(seconds_left)
        } else {
            "--:--".to_string()
        };

        let progress = if auto_on {
            let done = interval_secs.saturating_sub(seconds_left);
            ((done as f32 / interval_secs as f32) * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };

        let status_is_error = status.to_lowercase().contains("error")
            || status.to_lowercase().contains("failed")
            || status.to_lowercase().contains("unavailable");
        let status_color = if status_is_error {
            rgba(0xffffffb3)
        } else {
            text_2()
        };

        let version = format!("v{}", core::current_version());
        let update_label = if is_updating {
            if self.available_update.is_some() {
                "Installing update...".to_string()
            } else {
                "Checking...".to_string()
            }
        } else if let Some(u) = &self.available_update {
            format!("Install update v{}", u.latest)
        } else {
            "Check for update".to_string()
        };
        let token_stats = self.token_stats.clone();
        let fmt = core::format_token_count;

        div()
            .id("root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                if this.input_focused {
                    this.on_input_key_down(event, cx);
                }
            }))
            .size_full()
            .bg(rgba(0x00000000))
            .p(px(0.))
            .child(
                div()
                    .id("win")
                    .size_full()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .rounded(px(22.))
                    .bg(fill())
                    .border_1()
                    .border_color(stroke())
                    // top highlight + shadow feel (GPUI has no inset shadow; use borders/layers)
                    .child(
                        // Title bar (left side draggable, controls clickable)
                        div()
                            .id("titlebar")
                            .h(px(48.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_between()
                            .pl(px(18.))
                            .pr(px(12.))
                            .border_b_1()
                            .border_color(stroke())
                            .child(
                                div()
                                    .id("titlebar-drag")
                                    .flex()
                                    .flex_1()
                                    .items_center()
                                    .gap(px(8.))
                                    .h_full()
                                    .cursor(CursorStyle::OpenHand)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|_, _, window, _cx| {
                                            window.start_window_move();
                                        }),
                                    )
                                    .child(div().size(px(6.)).rounded_full().bg(if dot_on {
                                        text_1()
                                    } else {
                                        text_3()
                                    }))
                                    .child(
                                        div()
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(text_2())
                                            .child("opencode-unlimited"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .child(
                                        div()
                                            .id("btn-settings")
                                            .size(px(28.))
                                            .rounded_full()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_size(px(12.))
                                            .text_color(if show_settings { text_1() } else { text_2() })
                                            .hover(|s| s.bg(fill_hover()).text_color(text_1()).cursor_pointer())
                                            .cursor(CursorStyle::PointingHand)
                                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _w, cx| { this.toggle_settings(cx); }))
                                            .child("⚙"),
                                    )
                                    .child(window_control("minimize", cx, |window, _| {
                                        window.minimize_window()
                                    }))
                                    .child(window_control("maximize", cx, |window, _| {
                                        window.zoom_window()
                                    }))
                                    .child(window_control("close", cx, |window, _| {
                                        window.remove_window()
                                    })),
                            ),
                    )
                    .child(
                        // Main content
                        div()
                            .id("main")
                            .flex_1()
                            .min_h(px(0.))
                            .min_w(px(0.))
                            .overflow_scroll()
                            .p(px(20.))
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .child(
                                // Primary action
                                div().flex().gap(px(8.)).child({
                                    let mut btn =
                                        control_button_base("btn-reset-limit", "Reset limit")
                                            .bg(text_1())
                                            .text_color(rgba(0x000000ff))
                                            .border_color(rgba(0x00000000));
                                    if busy {
                                        btn = btn.opacity(0.4).cursor(CursorStyle::Arrow);
                                    } else {
                                        btn = btn.on_mouse_up(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _w, cx| {
                                                this.trigger_rotation(cx, false);
                                            }),
                                        );
                                    }
                                    btn
                                }),
                            )
                            .when(show_settings, |d| {
                                let mut panel = glass_panel().p(px(16.)).flex().flex_col().gap(px(10.))
                                    .child(div().flex().items_center().justify_between()
                                        .child(div().text_size(px(13.)).text_color(text_1()).child("Settings / Dependencies"))
                                        .child(div().text_size(px(11.)).text_color(text_3()).child("Checks on app open")));
                                for dep in dep_status.clone() {
                                    let ok = dep.ok;
                                    let name = dep.name.clone();
                                    let detail = dep.detail.clone();
                                    let row = div().flex().items_center().justify_between().gap(px(10.))
                                        .child(div().flex().flex_col().gap(px(2.))
                                            .child(div().text_size(px(12.)).text_color(text_1()).child(match name.as_str() {
                                                "warp-cli" => "Unlimited service CLI".to_string(),
                                                "warp-svc" => "Unlimited service daemon".to_string(),
                                                "curl" => "curl".to_string(),
                                                "opencode" => "opencode (optional for connect/check)".to_string(),
                                                "ss" => "iproute2/ss (optional for check)".to_string(),
                                                "lsof" => "lsof (optional for check)".to_string(),
                                                "netstat" => "netstat (optional for check)".to_string(),
                                                _ => name.clone(),
                                            }))
                                            .child(div().text_size(px(11.)).text_color(if ok { text_3() } else { rgba(0xffffffb3) }).child(detail)));
                                    let row = if ok {
                                        row.child(div().text_size(px(11.)).text_color(text_2()).child("Installed"))
                                    } else if matches!(name.as_str(), "warp-cli" | "warp-svc" | "curl") {
                                        let mut btn = div().id(gpui::SharedString::from(format!("dep-install-{}", name)))
                                            .h(px(28.)).px(px(10.)).rounded_full().border_1().border_color(stroke()).bg(fill())
                                            .flex().items_center().justify_center().text_size(px(11.)).font_weight(FontWeight::MEDIUM).text_color(text_1())
                                            .hover(|s| s.bg(fill_hover()).cursor_pointer()).cursor(CursorStyle::PointingHand)
                                            .child("Install");
                                        if busy {
                                            btn = btn.opacity(0.4).cursor(CursorStyle::Arrow);
                                        } else {
                                            let dep_name = name.clone();
                                            btn = btn.on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _w, cx| {
                                                this.install_dependency(dep_name.clone(), cx);
                                            }));
                                        }
                                        row.child(btn)
                                    } else {
                                        row.child(div().text_size(px(11.)).text_color(text_3()).child("Manual install"))
                                    };
                                    panel = panel.child(row);
                                }
                                panel = panel.child(div().text_size(px(11.)).text_color(text_3()).child("Service/curl can be installed here. opencode/ss/lsof/netstat are shown for diagnostics (manual install if missing)."));
                                d.child(panel)
                            })
                            .child(
                                // Opencode proxy actions
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.))
                                    .child({
                                        let mut btn = control_button_base(
                                            "btn-connect-opencode",
                                            "Connect Opencode",
                                        );
                                        if busy {
                                            btn = btn.opacity(0.4).cursor(CursorStyle::Arrow);
                                        } else {
                                            btn = btn.on_mouse_up(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _w, cx| {
                                                    this.connect_opencode(cx);
                                                }),
                                            );
                                        }
                                        btn
                                    })
                                    .child({
                                        let mut btn = control_button_base(
                                            "btn-check-connection",
                                            "Check Connection",
                                        );
                                        if busy {
                                            btn = btn.opacity(0.4).cursor(CursorStyle::Arrow);
                                        } else {
                                            btn = btn.on_mouse_up(MouseButton::Left, cx.listener(|this, _, _w, cx| { this.check_connection(cx); }));
                                        }
                                        btn
                                    })
                                    .child({
                                        let mut btn = control_button_base(
                                            "btn-disconnect-opencode",
                                            "Disconnect Opencode",
                                        );
                                        if busy {
                                            btn = btn.opacity(0.4).cursor(CursorStyle::Arrow);
                                        } else {
                                            btn = btn.on_mouse_up(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _w, cx| {
                                                    this.disconnect_opencode(cx);
                                                }),
                                            );
                                        }
                                        btn
                                    }),
                            )
                            .child(
                                // Token Ledger: all-time total + current-limit bucket, tracked internally per IP
                                glass_panel()
                                    .p(px(16.))
                                    .flex()
                                    .flex_col()
                                    .gap(px(10.))
                                    .child(
                                        div()
                                            .text_size(px(13.))
                                            .text_color(rgba(0xffffffff))
                                            .child("Token Ledger"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .gap(px(18.))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_1()
                                                    .flex_col()
                                                    .gap(px(4.))
                                                    .min_w(px(0.))
                                                    .child(div().text_size(px(11.)).text_color(rgba(0xffffffff)).child("Total ( All time )"))
                                                    .child(div().text_size(px(18.)).font_weight(FontWeight::MEDIUM).text_color(rgba(0xffffffff)).child(fmt(token_stats.all_time.total)))
                                                    .child(div().text_size(px(11.)).text_color(rgba(0xffffffff)).child(format!("Input {}", fmt(token_stats.all_time.input))))
                                                    .child(div().text_size(px(11.)).text_color(rgba(0xffffffff)).child(format!("Output {}", fmt(token_stats.all_time.output))))
                                                    .child(div().text_size(px(11.)).text_color(rgba(0xffffffff)).child(format!("Reasoning {}", fmt(token_stats.all_time.reasoning))))
                                                    .child(div().text_size(px(11.)).text_color(rgba(0xffffffff)).child(format!("Cache read {}", fmt(token_stats.all_time.cache_read))))
                                                    .child(div().text_size(px(11.)).text_color(rgba(0xffffffff)).child(format!("Cache write {}", fmt(token_stats.all_time.cache_write)))),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_1()
                                                    .flex_col()
                                                    .gap(px(4.))
                                                    .min_w(px(0.))
                                                    .child(div().text_size(px(11.)).text_color(rgba(0xffffffff)).child("Current Limit"))
                                                    .child(div().text_size(px(18.)).font_weight(FontWeight::MEDIUM).text_color(rgba(0xffffffff)).child(fmt(token_stats.current_limit.total)))
                                                    .child(div().text_size(px(11.)).text_color(rgba(0xffffffff)).child(format!("Input {}", fmt(token_stats.current_limit.input))))
                                                    .child(div().text_size(px(11.)).text_color(rgba(0xffffffff)).child(format!("Output {}", fmt(token_stats.current_limit.output))))
                                                    .child(div().text_size(px(11.)).text_color(rgba(0xffffffff)).child(format!("Reasoning {}", fmt(token_stats.current_limit.reasoning))))
                                                    .child(div().text_size(px(11.)).text_color(rgba(0xffffffff)).child(format!("Cache read {}", fmt(token_stats.current_limit.cache_read))))
                                                    .child(div().text_size(px(11.)).text_color(rgba(0xffffffff)).child(format!("Cache write {}", fmt(token_stats.current_limit.cache_write)))),
                                            ),
                                    ),
                            )
                            .child(
                                // Auto reset limit / interval panel
                                glass_panel()
                                    .p(px(16.))
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(12.))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(2.))
                                                    .child(
                                                        div()
                                                            .text_size(px(13.))
                                                            .text_color(text_1())
                                                            .child("Auto reset limit"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(11.))
                                                            .text_color(text_3())
                                                            .child("Auto-rotate IP on a timer"),
                                                    ),
                                            )
                                            .child(
                                                // switch
                                                div()
                                                    .id("auto-switch")
                                                    .w(px(44.))
                                                    .h(px(26.))
                                                    .rounded_full()
                                                    .border_1()
                                                    .border_color(stroke())
                                                    .bg(if auto_on {
                                                        fill_active()
                                                    } else {
                                                        fill()
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .cursor(CursorStyle::PointingHand)
                                                    .hover(|s| s.bg(fill_hover()))
                                                    .on_mouse_up(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _, _w, cx| {
                                                            this.toggle_auto_rotate(cx);
                                                        }),
                                                    )
                                                    .child(
                                                        div()
                                                            .size(px(20.))
                                                            .rounded_full()
                                                            .bg(if auto_on {
                                                                text_1()
                                                            } else {
                                                                text_2()
                                                            })
                                                            .ml(if auto_on {
                                                                px(20.)
                                                            } else {
                                                                px(2.)
                                                            })
                                                            .mt(px(2.))
                                                            .mb(px(2.)),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .mt(px(14.))
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(12.))
                                            .flex_wrap()
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(2.))
                                                    .child(
                                                        div()
                                                            .text_size(px(13.))
                                                            .text_color(text_1())
                                                            .child("Interval"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(11.))
                                                            .text_color(text_3())
                                                            .child("Seconds between changes"),
                                                    ),
                                            )
                                            .child(
                                                // interval stepper
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .overflow_hidden()
                                                    .rounded(px(12.))
                                                    .border_1()
                                                    .border_color(stroke())
                                                    .bg(fill())
                                                    .child(
                                                        div()
                                                            .id("dec-interval")
                                                            .w(px(30.))
                                                            .h(px(34.))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .text_size(px(15.))
                                                            .text_color(text_2())
                                                            .hover(|s| {
                                                                s.bg(fill_hover())
                                                                    .text_color(text_1())
                                                                    .cursor_pointer()
                                                            })
                                                            .cursor(CursorStyle::PointingHand)
                                                            .on_mouse_up(
                                                                MouseButton::Left,
                                                                cx.listener(|this, _, _w, cx| {
                                                                    let v = this
                                                                        .parsed_interval()
                                                                        .saturating_sub(5)
                                                                        .max(5);
                                                                    this.set_interval_seconds(
                                                                        v, false, cx,
                                                                    );
                                                                }),
                                                            )
                                                            .child("−"),
                                                    )
                                                    .child(
                                                        div()
                                                            .id("interval-input")
                                                            .w(px(56.))
                                                            .h(px(34.))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .border_l_1()
                                                            .border_r_1()
                                                            .border_color(stroke())
                                                            .cursor(CursorStyle::IBeam)
                                                            .on_mouse_up(
                                                                MouseButton::Left,
                                                                cx.listener(
                                                                    |this, _, window, cx| {
                                                                        this.input_focused = true;
                                                                        this.focus_handle
                                                                            .focus(window);
                                                                        cx.notify();
                                                                    },
                                                                ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_size(px(13.))
                                                                    .font_family("monospace")
                                                                    .font_weight(FontWeight::MEDIUM)
                                                                    .text_color(
                                                                        if self.input_focused
                                                                            || !self
                                                                                .interval_input
                                                                                .is_empty()
                                                                        {
                                                                            text_1()
                                                                        } else {
                                                                            text_3()
                                                                        },
                                                                    )
                                                                    .child(
                                                                        if interval_display
                                                                            .is_empty()
                                                                        {
                                                                            "60".to_string()
                                                                        } else {
                                                                            interval_display
                                                                        },
                                                                    ),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .px(px(8.))
                                                            .text_size(px(11.))
                                                            .text_color(text_3())
                                                            .child("s"),
                                                    )
                                                    .child(
                                                        div()
                                                            .id("inc-interval")
                                                            .w(px(30.))
                                                            .h(px(34.))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .text_size(px(15.))
                                                            .text_color(text_2())
                                                            .hover(|s| {
                                                                s.bg(fill_hover())
                                                                    .text_color(text_1())
                                                                    .cursor_pointer()
                                                            })
                                                            .cursor(CursorStyle::PointingHand)
                                                            .on_mouse_up(
                                                                MouseButton::Left,
                                                                cx.listener(|this, _, _w, cx| {
                                                                    let v = (this
                                                                        .parsed_interval()
                                                                        + 5)
                                                                    .min(86400);
                                                                    this.set_interval_seconds(
                                                                        v, false, cx,
                                                                    );
                                                                }),
                                                            )
                                                            .child("+"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        // progress bar
                                        div()
                                            .mt(px(14.))
                                            .h(px(3.))
                                            .w_full()
                                            .rounded(px(3.))
                                            .bg(fill_hover())
                                            .overflow_hidden()
                                            .child(
                                                div()
                                                    .h_full()
                                                    .rounded(px(3.))
                                                    .bg(text_1())
                                                    .w(relative(progress / 100.0)),
                                            ),
                                    )
                                    .child(
                                        // status / countdown
                                        div()
                                            .mt(px(10.))
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(12.))
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .text_color(status_color)
                                                    .child(status),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(13.))
                                                    .font_family("monospace")
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(text_1())
                                                    .child(countdown),
                                            ),
                                    ),
                            )
                            .child(
                                // Unlimited setup actions
                                div()
                                    .flex()
                                    .gap(px(8.))
                                    .child({
                                        let mut btn = control_button_base(
                                            "btn-enable-warp",
                                            if is_enabling_unlimited {
                                                "Enabling..."
                                            } else {
                                                "Enable Unlimited"
                                            },
                                        );
                                        if busy {
                                            btn = btn.opacity(0.4).cursor(CursorStyle::Arrow);
                                        } else {
                                            btn = btn.on_mouse_up(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _w, cx| {
                                                    this.enable_unlimited_service(cx);
                                                }),
                                            );
                                        }
                                        btn
                                    })
                                    .child({
                                        let mut btn = control_button_base(
                                            "btn-install-warp",
                                            if is_installing_unlimited {
                                                "Installing..."
                                            } else {
                                                "Install Unlimited"
                                            },
                                        );
                                        if busy {
                                            btn = btn.opacity(0.4).cursor(CursorStyle::Arrow);
                                        } else {
                                            btn = btn.on_mouse_up(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _w, cx| {
                                                    this.install_unlimited(cx);
                                                }),
                                            );
                                        }
                                        btn
                                    }),
                            ),
                    )
                    .child(
                        // Footer
                        div()
                            .h(px(48.))
                            .flex_shrink_0()
                            .px(px(20.))
                            .border_t_1()
                            .border_color(stroke())
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_family("monospace")
                                    .text_color(text_3())
                                    .child(version),
                            )
                            .child({
                                let mut btn = div()
                                    .id("btn-update")
                                    .h(px(30.))
                                    .px(px(14.))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(stroke())
                                    .bg(fill())
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(text_1())
                                    .hover(|s| s.bg(fill_hover()).cursor_pointer())
                                    .cursor(CursorStyle::PointingHand)
                                    .child(update_label);
                                if is_updating {
                                    btn = btn.opacity(0.5).cursor(CursorStyle::Arrow);
                                } else {
                                    btn = btn.on_mouse_up(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _w, cx| {
                                            this.check_for_updates(cx);
                                        }),
                                    );
                                }
                                btn
                            }),
                    ),
            )
    }
}

pub fn run() {
    Application::new().run(|cx: &mut App| {
        // Keep the existing default width. Size height to the available display so the
        // full feature set fits without scrolling at launch, while staying on-screen.
        let display = cx
            .primary_display()
            .or_else(|| cx.displays().into_iter().next());
        let (default_w, default_h) = if let Some(display) = display {
            let visible = display.bounds().size;
            let available_h = (f32::from(visible.height) - 72.0).max(560.0);
            (380.0_f32, available_h)
        } else {
            (380.0_f32, 860.0_f32)
        };
        let bounds = Bounds::centered(None, size(px(default_w), px(default_h)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: None,
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                window_min_size: Some(size(px(320.), px(420.))),
                is_resizable: true,
                window_background: WindowBackgroundAppearance::Transparent,
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("opencode-unlimited".to_string()),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("opencode-unlimited");
                let view = cx.new(|cx| WarpWidget::new(cx));
                let focus = view.focus_handle(cx);
                window.focus(&focus);
                view
            },
        )
        .unwrap();
        cx.activate(true);
    });
}

fn main() {
    run();
}
