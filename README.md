<div align="center">

<h1>opencode-unlimited</h1>

<img src="docs/app-screenshot.png" alt="opencode-unlimited Desktop GUI" width="622">

<p>Reset OpenCode usage limits by rotating your egress IP through a local Unlimited proxy (Cloudflare WARP).</p>

> **Caveat (why “Desktop-only bundled sidecar, no opencode needed” isn’t possible with this app’s current design):**
> - This project is a separate `opencode-unlimited` app; it currently controls OpenCode by invoking the `opencode` CLI. That means `opencode` must be available (we now also resolve common install locations, so GUI PATH issues are fixed).
> - If OpenCode Desktop is running in a separate/private service context (e.g. started with `--standalone` / different service registration/state than the `opencode` CLI we invoke), our commands would configure a different service instance. In that case it would affect CLI but not that Desktop instance.
> - I also can’t safely “use the Desktop’s bundled sidecar” automatically because its location/name varies by OS/install and is not exposed here; guessing the wrong binary could configure the wrong service.

<p>This project follows an OpenCode-style package split:</p>

<p>
  <code>opencode-unlimited</code> = CLI + TUI (one terminal binary)<br>
  <code>opencode-unlimited-desktop</code> = Desktop GUI (separate app/package)<br>
  <code>opencode-unlimited-core</code> = shared Rust core
</p>

<h2>Installation</h2>

<p>Choose your OS:</p>

<table align="center">
  <tr>
    <td align="center"><a href="INSTALL-WINDOWS.md">Windows</a></td>
    <td align="center"><a href="INSTALL-MACOS.md">macOS</a></td>
    <td align="center"><a href="INSTALL-LINUX.md">Linux</a></td>
  </tr>
</table>

<p>
  Each guide has one-line and multi-line commands for both the CLI + TUI binary and the Desktop GUI app.<br>
  Latest release: <a href="https://github.com/JashanSingla/opencode-unlimited/releases/tag/v0.4.12">v0.4.12</a>
</p>

</div>

## How to use

### On Desktop GUI Application (works for `opencode` CLI and OpenCode Desktop app when `opencode` is on PATH)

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
- `opencode` CLI must be installed and on PATH for Connect/Check/Disconnect and live Token Ledger tracking (works for OpenCode CLI and OpenCode Desktop when both use the same shared OpenCode service)
- Historical all-time totals are seeded from the local OpenCode SQLite DB on first run. The ledger is stored in `token-usage.json` beside `config.json`.
