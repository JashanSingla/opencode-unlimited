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
  Latest release: <a href="https://github.com/JashanSingla/opencode-unlimited/releases/tag/v0.4.13">v0.4.13</a>
</p>

</div>

## How to use

### On Desktop GUI Application (works for `opencode` CLI and OpenCode Desktop app when `opencode` is on PATH)

1. **Install unlimited** (first-time setup) — installs WARP if needed, enables/configures Unlimited proxy, connects OpenCode, and does one initial **Reset Limit**.
2. **Enable unlimited** — use this when WARP is already installed/manual (or to re-apply setup). It enables/configures Unlimited proxy, connects OpenCode, and does one **Reset Limit**.
3. **Check connection** to make sure Unlimited OpenCode is working.
4. **Reset Limit** whenever you want by clicking the button.
5. **Auto reset** for specific time intervals.
6. **Disconnect opencode** whenever you want to leave or want to use without the App.
7. **Check for update** — checks GitHub releases; if an update is available the button becomes **Install update vX** to install the compatible package/asset.

The Desktop GUI controls the shared OpenCode service proxy routing (used by OpenCode CLI and OpenCode Desktop in normal shared-service mode).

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
- `e` enable Unlimited (also connects OpenCode + resets limit once)
- `i` install Unlimited (installs WARP if needed, then same as enable)
- `u` check for update / install available update
- `q` quit

### Token Ledger

Shown in the CLI as `token-usage`, in the TUI in the **Token Ledger** panel below Status, and in the Desktop GUI between the proxy actions and Auto reset limit. It shows only:

- **Total ( All time )** — Input / Output / Reasoning / Cache read / Cache write
- **Current Limit** — Input / Output / Reasoning / Cache read / Cache write

Token deltas are computed locally from the OpenCode event stream and attributed internally to the current egress IP, so the current-limit bucket resets when the IP changes. No per-IP history is stored or shown.

## Notes

- Proxy endpoint: `http://127.0.0.1:40000`
- CLI/TUI and Desktop are separate packages/binaries (OpenCode-style split)
- `install-unlimited`/`enable-unlimited` may prompt for admin privileges (sudo/pkexec on Linux, macOS admin prompt, Administrator PowerShell on Windows). On Windows, run as Administrator for privileged setup actions.
- `install-unlimited` installs WARP only when needed; `install-unlimited` and `enable-unlimited` both configure proxy mode, connect OpenCode, and perform one initial limit reset.
- `opencode` CLI must be installed and on PATH for Connect/Check/Disconnect and live Token Ledger tracking (works for OpenCode CLI and OpenCode Desktop when both use the same shared OpenCode service; not `--standalone` / separate service contexts).
- Updates: `update --check` (CLI) / Check button/key only checks. If an update is available, run `opencode-unlimited update` or click/press Install update to download and install the compatible release asset. Restart the app after updating. Windows standalone self-replacement may require manual install from the release asset.
- Historical all-time totals are seeded from the local OpenCode SQLite DB on first run. The ledger is stored in `token-usage.json` beside `config.json`.

## Troubleshooting

- Run `opencode-unlimited status` to confirm WARP/proxy/OpenCode dependency status.
- Confirm OpenCode is resolvable: `command -v opencode` (Linux/macOS) or `where opencode` (Windows), then `opencode service status` and `opencode service get env`.
- Confirm WARP is healthy: `warp-cli status` (or `warp-cli --accept-tos status`).
- If OpenCode Desktop is running in `--standalone` / separate service mode, connect/check from opencode-unlimited will affect the shared service it invoked, not that private instance.
