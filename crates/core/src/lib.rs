pub mod config;
pub mod opencode;
pub mod platform;
pub mod tokens;
pub mod update;
pub mod warp;

pub use config::*;
#[allow(unused_imports)]
pub use opencode::{
    OpencodeConnectionReport, count_proxy_sockets_from_ss, format_opencode_connection_report,
    has_proxy_env, parse_env_lines, parse_opencode_pid, parse_socket_counts,
};
pub use opencode::{check_opencode_connection, connect_opencode_proxy, disconnect_opencode_proxy};
pub use platform::{is_pid_running, stop_running_process};
pub use update::{
    AppComponent, UpdateStatus, check_update, current_version, detect_component,
    detect_install_kind, fetch_latest_release, install_update, is_newer_version, normalize_version,
    perform_update, update_available_message,
};

pub use tokens::{
    TokenCounts, TokenStats, format_token_count, parse_sse_usage,
    refresh_current_limit_from_egress, start_token_tracker, token_stats_snapshot, token_usage_path,
};
#[allow(unused_imports)]
pub use update::{InstallKind, ReleaseAsset, ReleaseInfo, select_release_asset};
#[allow(unused_imports)]
pub use warp::{
    DependencyStatus, check_dependencies, enable_unlimited_service, install_curl,
    install_unlimited, rotate_ip, service_status,
};

// Re-export tests module names used before? no. Keep core tests in warp/update/opencode if needed.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_version_nums_handles_prefix_and_suffix() {
        assert_eq!(super::update::normalize_version("v1.2.3"), "1.2.3");
        assert!(super::update::is_newer_version("v1.2.4", "1.2.3"));
        assert!(!super::update::is_newer_version("1.2.3", "1.2.3"));
    }

    #[test]
    fn select_release_asset_picks_matching_suffix() {
        let release = ReleaseInfo {
            tag_name: "v1.0.0".into(),
            html_url: None,
            assets: vec![
                ReleaseAsset {
                    name: "opencode-unlimited-desktop-linux-x86_64.AppImage".into(),
                    browser_download_url: "https://example.com/appimage".into(),
                },
                ReleaseAsset {
                    name: "opencode-unlimited-desktop-linux-amd64.deb".into(),
                    browser_download_url: "https://example.com/deb".into(),
                },
                ReleaseAsset {
                    name: "opencode-unlimited-linux-x64.tar.gz".into(),
                    browser_download_url: "https://example.com/cli".into(),
                },
            ],
        };
        let asset = super::update::select_release_asset_for(
            &release,
            InstallKind::Deb,
            super::update::AppComponent::Desktop,
        )
        .unwrap();
        assert_eq!(asset.name, "opencode-unlimited-desktop-linux-amd64.deb");
        let cli = super::update::select_release_asset_for(
            &release,
            InstallKind::Standalone,
            super::update::AppComponent::Cli,
        )
        .unwrap();
        assert!(cli.name.starts_with("opencode-unlimited-linux-"));
    }

    #[test]
    fn parse_opencode_pid_accepts_number() {
        let pid = parse_opencode_pid("{\"pid\":12345}").unwrap();
        assert_eq!(pid, 12345);
    }

    #[test]
    fn has_proxy_env_requires_http_and_https() {
        let vars = vec![
            "HTTP_PROXY=http://127.0.0.1:40000".to_string(),
            "HTTPS_PROXY=http://127.0.0.1:40000".to_string(),
        ];
        assert!(has_proxy_env(&vars, OPENCODE_PROXY));
    }

    #[test]
    fn has_proxy_env_is_case_insensitive() {
        let vars = vec![
            "http_proxy=http://127.0.0.1:40000".to_string(),
            "https_proxy=http://127.0.0.1:40000".to_string(),
        ];
        assert!(has_proxy_env(&vars, OPENCODE_PROXY));
    }

    #[test]
    fn parse_env_lines_accepts_json_and_key_value() {
        let vars = parse_env_lines(
            "{\n  \"HTTP_PROXY\": \"http://127.0.0.1:40000\",\n  \"HTTPS_PROXY\": \"http://127.0.0.1:40000\"\n}\n",
        );
        assert!(has_proxy_env(&vars, OPENCODE_PROXY));
        let vars2 = parse_env_lines(
            "HTTP_PROXY=http://127.0.0.1:40000\nHTTPS_PROXY=http://127.0.0.1:40000",
        );
        assert!(has_proxy_env(&vars2, OPENCODE_PROXY));
    }

    #[test]
    fn update_available_message_is_clear_when_no_asset() {
        let status = super::update::UpdateStatus {
            current: "0.4.13".into(),
            latest: "0.4.14".into(),
            available: true,
            kind: super::update::InstallKind::Standalone,
            component: super::update::AppComponent::Cli,
            asset: None,
            html_url: None,
        };
        let msg = super::update::update_available_message(&status);
        assert!(msg.contains("no compatible auto-install asset"));
    }

    #[test]
    fn count_proxy_sockets_detects_proxy_and_direct() {
        let ss = "ESTAB 0 0 10.0.0.2:5555 1.1.1.1:443 users:((\"opencode\",pid=99,fd=3))\nESTAB 0 0 10.0.0.2:5556 127.0.0.1:40000 users:((\"opencode\",pid=99,fd=4))\n";
        let (proxied, direct) = count_proxy_sockets_from_ss(ss, 99);
        assert_eq!(proxied, 1);
        assert_eq!(direct, 1);
    }

    #[test]
    fn format_report_handles_missing_socket_tool() {
        let msg = format_opencode_connection_report(&OpencodeConnectionReport {
            pid: 1,
            env_ok: true,
            proxied: 0,
            direct: 0,
            socket_check_available: false,
            socket_check_tool: "none".into(),
        });
        assert!(msg.contains("FIRST Send A Prompt In Opencode Then Check Again"));
    }

    #[test]
    fn format_report_yes_when_proxy_env_and_proxied_socket() {
        let msg = format_opencode_connection_report(&OpencodeConnectionReport {
            pid: 7,
            env_ok: true,
            proxied: 1,
            direct: 0,
            socket_check_available: true,
            socket_check_tool: "ss".into(),
        });
        assert!(msg.contains("YES :  Your Unlimited Connection Is Perfect"));
    }

    #[test]
    fn format_report_no_when_env_missing() {
        let msg = format_opencode_connection_report(&OpencodeConnectionReport {
            pid: 7,
            env_ok: false,
            proxied: 0,
            direct: 0,
            socket_check_available: true,
            socket_check_tool: "ss".into(),
        });
        assert!(msg.contains("Connect Opencode To Opencode Unlimited"));
    }

    #[test]
    fn parse_env_lines_accepts_service_output() {
        let vars = parse_env_lines(
            "HTTP_PROXY=http://127.0.0.1:40000\nHTTPS_PROXY=http://127.0.0.1:40000\n",
        );
        assert!(has_proxy_env(&vars, OPENCODE_PROXY));
        let vars2 = parse_env_lines(
            "\"HTTP_PROXY\": \"http://127.0.0.1:40000\",\n\"HTTPS_PROXY\": \"http://127.0.0.1:40000\"",
        );
        assert!(has_proxy_env(&vars2, OPENCODE_PROXY));
    }

    #[test]
    fn parse_socket_counts_netstat_detects_proxy_and_direct() {
        let text = "  TCP    10.0.0.2:5555    1.1.1.1:443      ESTABLISHED     99\n  TCP    10.0.0.2:5556    127.0.0.1:40000  ESTABLISHED     99\n";
        let (proxied, direct) = parse_socket_counts(text, 99, "netstat");
        assert_eq!(proxied, 1);
        assert_eq!(direct, 1);
    }
}
