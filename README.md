# opencode-unlimited

![opencode-unlimited Desktop GUI](docs/app-screenshot.png)

Reset OpenCode usage limits by rotating your egress IP through a local Unlimited proxy (Cloudflare WARP).

This project follows an OpenCode-style package split:

- **`opencode-unlimited`** = CLI + TUI (one terminal binary)
- **`opencode-unlimited-desktop`** = Desktop GUI (separate app/package)
- **`opencode-unlimited-core`** = shared Rust core

## Installation

Choose your OS:

- [Windows](INSTALL-WINDOWS.md)
- [macOS](INSTALL-MACOS.md)
- [Linux](INSTALL-LINUX.md)

Each guide has one-line and multi-line commands for both the CLI + TUI binary and the Desktop GUI app. Latest release: [v0.4.9](https://github.com/JashanSingla/opencode-unlimited/releases/tag/v0.4.9).

## How to use

### On Desktop GUI Application (only works for `opencode` CLI)

1. **Install unlimited** (only once)
2. **Connect Opencode** (whenever you want to use unlimited `opencode` CLI)
3. **Check connection** to make sure Unlimited opencode is working
4. **Reset Limit** whenever you want by clicking the button
5. **Auto reset** for specific time intervals
6. **Disconnect opencode** whenever you want to leave or want to use without the App

The Desktop GUI only controls the proxy routing used by the `opencode` CLI.

### CLI + TUI

```bash
# Launch TUI (default)
opencode-unlimited

# Reset limit now
opencode-unlimited reset-limit  # alias: change

# Auto reset every 180s (foreground)
opencode-unlimited auto --interval 180

# Stop auto reset process
opencode-unlimited stop

# Connect / check / disconnect OpenCode proxy routing
opencode-unlimited connect-opencode
opencode-unlimited check-connection
opencode-unlimited disconnect-opencode

# Token Ledger (all-time + current limit token usage)
opencode-unlimited token-usage  # alias: tokens

# Install / enable Unlimited (Cloudflare WARP) service + proxy setup
opencode-unlimited install-unlimited
opencode-unlimited enable-unlimited

# Status / config
opencode-unlimited status
opencode-unlimited config --show

# Desktop package hint
opencode-unlimited desktop   # alias: gui
```

#### TUI keys

- `c` reset limit now
- `a` toggle auto reset limit
- `o` connect OpenCode to proxy
- `k` check connection
- `d` disconnect OpenCode from proxy
- `e` enable Unlimited
- `i` install Unlimited
- `u` check/install app update
- `q` quit

### Token Ledger

Shown in the CLI as `token-usage`, in the TUI in the **Token Ledger** panel below Status, and in the Desktop GUI between the proxy actions and Auto reset limit. It shows only:

- **Total ( All time )** — Input / Output / Reasoning / Cache read / Cache write
- **Current Limit** — Input / Output / Reasoning / Cache read / Cache write

Token deltas are computed locally from the OpenCode event stream and attributed internally to the current egress IP, so the current-limit bucket resets when the IP changes. No per-IP history is stored or shown.

## Notes

- Proxy endpoint: `http://127.0.0.1:40000`
- CLI/TUI and Desktop are separate packages/binaries (OpenCode-style split)
- `install-unlimited` may prompt for admin privileges (sudo/pkexec on Linux, macOS admin prompt, Administrator PowerShell on Windows)
- `opencode` CLI must be installed for Connect/Check/Disconnect and live Token Ledger tracking
- Historical all-time totals are seeded from the local OpenCode SQLite DB on first run. The ledger is stored in `token-usage.json` beside `config.json`.
