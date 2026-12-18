# opencode-unlimited

Reset OpenCode usage limits by rotating your egress IP through a local Unlimited proxy.

How it works:
- uses the local Unlimited service/proxy to rotate egress IP
- local proxy mode at `127.0.0.1:40000`
- optional Opencode service proxy wiring so Opencode traffic goes through that proxy

## Features

- **Reset limit** (manual): rotates IP once immediately
- **Auto reset limit**: rotates IP automatically on a configurable interval with countdown
- **Connect Opencode**: sets Opencode service env to use `http://127.0.0.1:40000` (HTTP/HTTPS) and starts the service
- **Check Connection**: verifies Opencode service is using the local proxy (service env + socket check)
- **Disconnect Opencode**: removes proxy env from Opencode service and starts it normally
- **Install Unlimited / Enable Unlimited**: installs/enables the Unlimited service and configures local proxy mode
- **Settings / Dependencies**: checks required dependencies on app open (service CLI/daemon, curl, opencode, ss) and offers install actions where supported
- **GUI / TUI / CLI** interfaces

## Install (Linux x86_64)

Release `v0.3.0` currently ships the `opencode-unlimited` Linux x86_64 binary (TUI/CLI). GUI packaging is pending due a local build-toolchain dependency issue (`xattr`/`libc`) encountered during release packaging.

### Binary (tar.gz)

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.3.0/opencode-unlimited-v0.3.0-linux-x86_64.tar.gz | tar -xz -C /tmp
sudo install -m 755 /tmp/opencode-unlimited-0.3.0-linux-x86_64/opencode-unlimited /usr/local/bin/opencode-unlimited
```

### Debian/Ubuntu (.deb)

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.3.0/opencode-unlimited_0.3.0_amd64.deb
sudo dpkg -i opencode-unlimited_0.3.0_amd64.deb
```

### AppImage

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.3.0/opencode-unlimited-v0.3.0-x86_64.AppImage
chmod +x opencode-unlimited-v0.3.0-x86_64.AppImage
./opencode-unlimited-v0.3.0-x86_64.AppImage
```

## Commands

```bash
# Launch TUI (default)
opencode-unlimited

# GUI
opencode-unlimited gui

# Reset limit now
opencode-unlimited reset-limit  # alias: change

# Auto reset every 180s (foreground)
opencode-unlimited auto --interval 180

# Stop auto reset process
opencode-unlimited stop

# Connect / check / disconnect Opencode proxy routing
opencode-unlimited connect-opencode
opencode-unlimited check-connection
opencode-unlimited disconnect-opencode

# Install / enable Unlimited service + proxy setup
opencode-unlimited install-unlimited
opencode-unlimited enable-unlimited

# Status / config
opencode-unlimited status
opencode-unlimited config --show
```

## TUI keys

- `c` reset limit now
- `a` toggle auto reset limit
- `o` connect Opencode to proxy
- `k` check connection
- `d` disconnect Opencode from proxy
- `e` enable Unlimited
- `i` install Unlimited
- `u` check/install app update
- `q` quit

## Notes

- Proxy endpoint used by this app: `http://127.0.0.1:40000`
- Config/state are stored under `~/.config/opencode-unlimited/` (legacy config path is also read if present).
- `Install Unlimited` may prompt for admin privileges (pkexec/sudo) to install packages and manage system services.
