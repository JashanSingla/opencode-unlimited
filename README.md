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
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-linux-x64.tar.gz | tar -xz -C /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

Multi-line commands:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-linux-x64.tar.gz -o /tmp/opencode-unlimited.tar.gz
tar -xzf /tmp/opencode-unlimited.tar.gz -C /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

Run:

```bash
opencode-unlimited
```

## Other install options

### Linux — CLI + TUI

#### `opencode-unlimited-linux-x64.tar.gz` (x86_64)

One-line command:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-linux-x64.tar.gz | tar -xz -C /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

Multi-line commands:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-linux-x64.tar.gz -o /tmp/opencode-unlimited.tar.gz
tar -xzf /tmp/opencode-unlimited.tar.gz -C /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

#### `opencode-unlimited-linux-arm64.tar.gz` (ARM64)

One-line command:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-linux-arm64.tar.gz | tar -xz -C /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

Multi-line commands:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-linux-arm64.tar.gz -o /tmp/opencode-unlimited.tar.gz
tar -xzf /tmp/opencode-unlimited.tar.gz -C /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

#### `opencode-unlimited-linux-x64-baseline.tar.gz` (older x86_64 CPUs)

One-line command:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-linux-x64-baseline.tar.gz | tar -xz -C /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

Multi-line commands:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-linux-x64-baseline.tar.gz -o /tmp/opencode-unlimited.tar.gz
tar -xzf /tmp/opencode-unlimited.tar.gz -C /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

### Linux — Desktop GUI (separate package)

#### `opencode-unlimited-desktop-linux-x86_64.AppImage` (x86_64)

One-line command:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-linux-x86_64.AppImage && chmod +x opencode-unlimited-desktop-linux-x86_64.AppImage && ./opencode-unlimited-desktop-linux-x86_64.AppImage
```

Multi-line commands:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-linux-x86_64.AppImage
chmod +x opencode-unlimited-desktop-linux-x86_64.AppImage
./opencode-unlimited-desktop-linux-x86_64.AppImage
```

#### `opencode-unlimited-desktop-linux-arm64.AppImage` (ARM64)

One-line command:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-linux-arm64.AppImage && chmod +x opencode-unlimited-desktop-linux-arm64.AppImage && ./opencode-unlimited-desktop-linux-arm64.AppImage
```

Multi-line commands:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-linux-arm64.AppImage
chmod +x opencode-unlimited-desktop-linux-arm64.AppImage
./opencode-unlimited-desktop-linux-arm64.AppImage
```

#### `opencode-unlimited-desktop-linux-amd64.deb` (Debian/Ubuntu x86_64)

One-line command:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-linux-amd64.deb && sudo dpkg -i opencode-unlimited-desktop-linux-amd64.deb
```

Multi-line commands:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-linux-amd64.deb
sudo dpkg -i opencode-unlimited-desktop-linux-amd64.deb
```

#### `opencode-unlimited-desktop-linux-arm64.deb` (Debian/Ubuntu ARM64)

One-line command:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-linux-arm64.deb && sudo dpkg -i opencode-unlimited-desktop-linux-arm64.deb
```

Multi-line commands:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-linux-arm64.deb
sudo dpkg -i opencode-unlimited-desktop-linux-arm64.deb
```

#### `opencode-unlimited-desktop-linux-x86_64.rpm` (Fedora/RHEL x86_64)

One-line command:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-linux-x86_64.rpm && sudo rpm -Uvh opencode-unlimited-desktop-linux-x86_64.rpm
```

Multi-line commands:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-linux-x86_64.rpm
sudo rpm -Uvh opencode-unlimited-desktop-linux-x86_64.rpm
```

#### `opencode-unlimited-desktop-linux-aarch64.rpm` (Fedora/RHEL ARM64)

One-line command:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-linux-aarch64.rpm && sudo rpm -Uvh opencode-unlimited-desktop-linux-aarch64.rpm
```

Multi-line commands:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-linux-aarch64.rpm
sudo rpm -Uvh opencode-unlimited-desktop-linux-aarch64.rpm
```

### Windows — CLI + TUI

#### `opencode-unlimited-windows-x64.zip` (x64)

One-line command (PowerShell):

```powershell
curl.exe -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-windows-x64.zip -o $env:TEMP\opencode-unlimited.zip; Expand-Archive -Force $env:TEMP\opencode-unlimited.zip $env:LOCALAPPDATA\opencode-unlimited; & "$env:LOCALAPPDATA\opencode-unlimited\opencode-unlimited.exe"
```

Multi-line commands (PowerShell):

```powershell
curl.exe -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-windows-x64.zip -o $env:TEMP\opencode-unlimited.zip
Expand-Archive -Force $env:TEMP\opencode-unlimited.zip $env:LOCALAPPDATA\opencode-unlimited
& "$env:LOCALAPPDATA\opencode-unlimited\opencode-unlimited.exe"
```

#### `opencode-unlimited-windows-arm64.zip` (ARM64)

One-line command (PowerShell):

```powershell
curl.exe -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-windows-arm64.zip -o $env:TEMP\opencode-unlimited.zip; Expand-Archive -Force $env:TEMP\opencode-unlimited.zip $env:LOCALAPPDATA\opencode-unlimited; & "$env:LOCALAPPDATA\opencode-unlimited\opencode-unlimited.exe"
```

Multi-line commands (PowerShell):

```powershell
curl.exe -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-windows-arm64.zip -o $env:TEMP\opencode-unlimited.zip
Expand-Archive -Force $env:TEMP\opencode-unlimited.zip $env:LOCALAPPDATA\opencode-unlimited
& "$env:LOCALAPPDATA\opencode-unlimited\opencode-unlimited.exe"
```

#### `opencode-unlimited-windows-x64-baseline.zip` (older x64 CPUs)

One-line command (PowerShell):

```powershell
curl.exe -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-windows-x64-baseline.zip -o $env:TEMP\opencode-unlimited.zip; Expand-Archive -Force $env:TEMP\opencode-unlimited.zip $env:LOCALAPPDATA\opencode-unlimited; & "$env:LOCALAPPDATA\opencode-unlimited\opencode-unlimited.exe"
```

Multi-line commands (PowerShell):

```powershell
curl.exe -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-windows-x64-baseline.zip -o $env:TEMP\opencode-unlimited.zip
Expand-Archive -Force $env:TEMP\opencode-unlimited.zip $env:LOCALAPPDATA\opencode-unlimited
& "$env:LOCALAPPDATA\opencode-unlimited\opencode-unlimited.exe"
```

### Windows — Desktop GUI (separate package)

#### `opencode-unlimited-desktop-win-x64.exe` (x64 installer)

One-line command (PowerShell):

```powershell
curl.exe -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-win-x64.exe; .\opencode-unlimited-desktop-win-x64.exe
```

Multi-line commands (PowerShell):

```powershell
curl.exe -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-win-x64.exe
.\opencode-unlimited-desktop-win-x64.exe
```

#### `opencode-unlimited-desktop-win-arm64.exe` (ARM64 installer)

One-line command (PowerShell):

```powershell
curl.exe -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-win-arm64.exe; .\opencode-unlimited-desktop-win-arm64.exe
```

Multi-line commands (PowerShell):

```powershell
curl.exe -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-win-arm64.exe
.\opencode-unlimited-desktop-win-arm64.exe
```

### macOS — CLI + TUI

#### `opencode-unlimited-darwin-arm64.zip` (Apple Silicon)

One-line command:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-darwin-arm64.zip -o /tmp/opencode-unlimited.zip && unzip -o /tmp/opencode-unlimited.zip -d /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

Multi-line commands:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-darwin-arm64.zip -o /tmp/opencode-unlimited.zip
unzip -o /tmp/opencode-unlimited.zip -d /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

#### `opencode-unlimited-darwin-x64.zip` (Intel)

One-line command:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-darwin-x64.zip -o /tmp/opencode-unlimited.zip && unzip -o /tmp/opencode-unlimited.zip -d /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

Multi-line commands:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-darwin-x64.zip -o /tmp/opencode-unlimited.zip
unzip -o /tmp/opencode-unlimited.zip -d /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

#### `opencode-unlimited-darwin-x64-baseline.zip` (older Intel Macs)

One-line command:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-darwin-x64-baseline.zip -o /tmp/opencode-unlimited.zip && unzip -o /tmp/opencode-unlimited.zip -d /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

Multi-line commands:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-darwin-x64-baseline.zip -o /tmp/opencode-unlimited.zip
unzip -o /tmp/opencode-unlimited.zip -d /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

### macOS — Desktop GUI (separate package)

#### `opencode-unlimited-desktop-mac-arm64.dmg` (Apple Silicon)

One-line command:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-mac-arm64.dmg && open opencode-unlimited-desktop-mac-arm64.dmg
```

Multi-line commands:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-mac-arm64.dmg
open opencode-unlimited-desktop-mac-arm64.dmg
```

#### `opencode-unlimited-desktop-mac-x64.dmg` (Intel)

One-line command:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-mac-x64.dmg && open opencode-unlimited-desktop-mac-x64.dmg
```

Multi-line commands:

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-mac-x64.dmg
open opencode-unlimited-desktop-mac-x64.dmg
```

#### `opencode-unlimited-desktop-mac-arm64.zip` (Apple Silicon app archive)

One-line command:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-mac-arm64.zip -o /tmp/opencode-unlimited-desktop.zip && unzip -o /tmp/opencode-unlimited-desktop.zip -d /Applications
```

Multi-line commands:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-mac-arm64.zip -o /tmp/opencode-unlimited-desktop.zip
unzip -o /tmp/opencode-unlimited-desktop.zip -d /Applications
```

#### `opencode-unlimited-desktop-mac-x64.zip` (Intel app archive)

One-line command:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-mac-x64.zip -o /tmp/opencode-unlimited-desktop.zip && unzip -o /tmp/opencode-unlimited-desktop.zip -d /Applications
```

Multi-line commands:

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.8/opencode-unlimited-desktop-mac-x64.zip -o /tmp/opencode-unlimited-desktop.zip
unzip -o /tmp/opencode-unlimited-desktop.zip -d /Applications
```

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
- `opencode` CLI must be installed for Connect/Check/Disconnect and live Token Ledger tracking
- Token Ledger watches the local OpenCode event stream (`/api/event`) and computes token deltas from cumulative session usage. Each delta is attributed internally to the current egress IP so the current-limit bucket resets when the IP changes; only `Total ( All time )` and `Current Limit` are shown. It never asks OpenCode or a server for token totals.
- Historical all-time totals are seeded from the local OpenCode SQLite DB on first run. The ledger is stored in `token-usage.json` beside `config.json`.
- Desktop: the **Token Ledger** panel sits between proxy actions and Auto reset limit. TUI: the **Token Ledger** panel sits below Status.
