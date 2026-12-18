# opencode-unlimited

Reset OpenCode usage limits by rotating your egress IP through a local Unlimited proxy (Cloudflare WARP).

This project follows an OpenCode-style package split:

- **`opencode-unlimited`** = CLI + TUI (one terminal binary)
- **`opencode-unlimited-desktop`** = Desktop GUI (separate app/package)
- **`opencode-unlimited-core`** = shared Rust core

## Quick install (Linux x86_64) — recommended

Installs the prebuilt **CLI + TUI** binary (`opencode-unlimited`). Desktop GUI is a separate package (see below).

One-line command:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.0/opencode-unlimited-linux-x64.tar.gz | tar -xz -C /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

Multi-line commands:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.0/opencode-unlimited-linux-x64.tar.gz -o /tmp/opencode-unlimited.tar.gz
tar -xzf /tmp/opencode-unlimited.tar.gz -C /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

Run:

```bash
opencode-unlimited
```

## Other install options

### Linux (x86_64) — CLI + TUI

**One-line command (`.tar.gz`):**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.0/opencode-unlimited-linux-x64.tar.gz | tar -xz -C /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

**Multi-line commands (`.tar.gz`):**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.0/opencode-unlimited-linux-x64.tar.gz -o /tmp/opencode-unlimited.tar.gz
tar -xzf /tmp/opencode-unlimited.tar.gz -C /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

### Linux (x86_64) — Desktop GUI (separate package)

Desktop packages follow the same release naming scheme (AppImage/deb/rpm). Publish/download the desktop asset for your platform when available.

Build from source (desktop binary):

```bash
cargo build --release -p opencode-unlimited-desktop
./target/release/opencode-unlimited-desktop
```

### Other platforms / architectures

Release asset naming (OpenCode-style):

- **Linux CLI+TUI:** `opencode-unlimited-linux-arm64.tar.gz`, `opencode-unlimited-linux-x64.tar.gz`, `opencode-unlimited-linux-x64-baseline.tar.gz`
- **Linux Desktop:** `opencode-unlimited-desktop-linux-arm64.AppImage`, `opencode-unlimited-desktop-linux-x86_64.AppImage`, `opencode-unlimited-desktop-linux-arm64.deb`, `opencode-unlimited-desktop-linux-amd64.deb`, `opencode-unlimited-desktop-linux-aarch64.rpm`, `opencode-unlimited-desktop-linux-x86_64.rpm`
- **Windows CLI+TUI:** `opencode-unlimited-windows-arm64.zip`, `opencode-unlimited-windows-x64.zip`, `opencode-unlimited-windows-x64-baseline.zip`
- **Windows Desktop:** `opencode-unlimited-desktop-win-arm64.exe`, `opencode-unlimited-desktop-win-x64.exe`
- **macOS CLI+TUI:** `opencode-unlimited-darwin-arm64.zip`, `opencode-unlimited-darwin-x64.zip`, `opencode-unlimited-darwin-x64-baseline.zip`
- **macOS Desktop:** `opencode-unlimited-desktop-mac-arm64.dmg`, `opencode-unlimited-desktop-mac-arm64.zip`, `opencode-unlimited-desktop-mac-x64.dmg`, `opencode-unlimited-desktop-mac-x64.zip`

## Install Cloudflare WARP (Unlimited service dependency)

The app can do this automatically via `opencode-unlimited install-unlimited` (recommended), but you can also install manually.

### Linux (Debian/Ubuntu)

```bash
sudo apt-get update
sudo apt-get install -y curl ca-certificates gnupg lsb-release
sudo install -d -m 0755 /usr/share/keyrings
curl -fsSL https://pkg.cloudflareclient.com/pubkey.gpg | sudo gpg --yes --dearmor --output /usr/share/keyrings/cloudflare-warp-archive-keyring.gpg
sudo chmod 0644 /usr/share/keyrings/cloudflare-warp-archive-keyring.gpg
CODENAME="$(lsb_release -cs)"
echo "deb [signed-by=/usr/share/keyrings/cloudflare-warp-archive-keyring.gpg] https://pkg.cloudflareclient.com/ ${CODENAME} main" | sudo tee /etc/apt/sources.list.d/cloudflare-client.list
sudo apt-get update
sudo apt-get install -y cloudflare-warp
sudo systemctl enable --now warp-svc
```

### macOS

```bash
# Homebrew (recommended)
brew install --cask cloudflare-warp

# Official pkg
curl -fL "https://1111-releases.cloudflareclient.com/mac/latest" -o /tmp/Cloudflare_WARP.pkg
sudo installer -pkg /tmp/Cloudflare_WARP.pkg -target /
```

### Windows (PowerShell / Admin)

```powershell
# winget (recommended)
winget install --id Cloudflare.Warp -e

# Official MSI
$msi = "$env:TEMP\Cloudflare_WARP.msi"
Invoke-WebRequest -Uri "https://1111-releases.cloudflareclient.com/windows/latest" -OutFile $msi
Start-Process msiexec.exe -Wait -ArgumentList "/i `"$msi`" /qn"
```

## Commands (CLI + TUI binary)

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

# Install / enable Unlimited (Cloudflare WARP) service + proxy setup
opencode-unlimited install-unlimited
opencode-unlimited enable-unlimited

# Status / config
opencode-unlimited status
opencode-unlimited config --show

# Desktop package hint
opencode-unlimited desktop   # alias: gui
```

## TUI keys

- `c` reset limit now
- `a` toggle auto reset limit
- `o` connect OpenCode to proxy
- `k` check connection
- `d` disconnect OpenCode from proxy
- `e` enable Unlimited
- `i` install Unlimited
- `u` check/install app update
- `q` quit

## Notes

- Proxy endpoint: `http://127.0.0.1:40000`
- CLI/TUI and Desktop are separate packages/binaries (OpenCode-style split)
- `install-unlimited` may prompt for admin privileges (sudo/pkexec on Linux, macOS admin prompt, Administrator PowerShell on Windows)
- `opencode` CLI must be installed for Connect/Check/Disconnect features
