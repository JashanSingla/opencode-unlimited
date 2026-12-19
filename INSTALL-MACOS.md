# Install on macOS

Latest release: [v0.4.12](https://github.com/JashanSingla/opencode-unlimited/releases/tag/v0.4.12) · [all assets and SHA256SUMS](https://github.com/JashanSingla/opencode-unlimited/releases/tag/v0.4.12)

Two separate packages are available:

- **CLI + TUI**: `opencode-unlimited`
- **Desktop GUI**: `opencode-unlimited-desktop` (separate app)

[← Back to the main README](README.md)

> 💡 On GitHub, hover any code block and click the copy icon in its top-right corner. Every command group is marked with 📋.

## **CLI + TUI**

### **`opencode-unlimited-darwin-arm64.zip` (Apple Silicon)**

📋 **One-line command:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-darwin-arm64.zip -o /tmp/opencode-unlimited.zip && unzip -o /tmp/opencode-unlimited.zip -d /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

📋 **Multi-line commands:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-darwin-arm64.zip -o /tmp/opencode-unlimited.zip
unzip -o /tmp/opencode-unlimited.zip -d /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

### **`opencode-unlimited-darwin-x64.zip` (Intel)**

📋 **One-line command:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-darwin-x64.zip -o /tmp/opencode-unlimited.zip && unzip -o /tmp/opencode-unlimited.zip -d /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

📋 **Multi-line commands:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-darwin-x64.zip -o /tmp/opencode-unlimited.zip
unzip -o /tmp/opencode-unlimited.zip -d /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

### **`opencode-unlimited-darwin-x64-baseline.zip` (older Intel Macs)**

📋 **One-line command:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-darwin-x64-baseline.zip -o /tmp/opencode-unlimited.zip && unzip -o /tmp/opencode-unlimited.zip -d /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

📋 **Multi-line commands:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-darwin-x64-baseline.zip -o /tmp/opencode-unlimited.zip
unzip -o /tmp/opencode-unlimited.zip -d /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

📋 **Run it:**

```bash
opencode-unlimited
```

## **Desktop GUI**

### **`opencode-unlimited-desktop-mac-arm64.dmg` (Apple Silicon)**

📋 **One-line command:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-mac-arm64.dmg && open opencode-unlimited-desktop-mac-arm64.dmg
# Then drag opencode-unlimited-desktop.app into Applications
```

📋 **Multi-line commands:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-mac-arm64.dmg
open opencode-unlimited-desktop-mac-arm64.dmg
```

### **`opencode-unlimited-desktop-mac-x64.dmg` (Intel)**

📋 **One-line command:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-mac-x64.dmg && open opencode-unlimited-desktop-mac-x64.dmg
# Then drag opencode-unlimited-desktop.app into Applications
```

📋 **Multi-line commands:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-mac-x64.dmg
open opencode-unlimited-desktop-mac-x64.dmg
```

### **`opencode-unlimited-desktop-mac-arm64.zip` (Apple Silicon app archive)**

📋 **One-line command:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-mac-arm64.zip -o /tmp/opencode-unlimited-desktop.zip && unzip -o /tmp/opencode-unlimited-desktop.zip -d /Applications
open /Applications/opencode-unlimited-desktop.app
```

📋 **Multi-line commands:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-mac-arm64.zip -o /tmp/opencode-unlimited-desktop.zip
unzip -o /tmp/opencode-unlimited-desktop.zip -d /Applications
open /Applications/opencode-unlimited-desktop.app
```

### **`opencode-unlimited-desktop-mac-x64.zip` (Intel app archive)**

📋 **One-line command:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-mac-x64.zip -o /tmp/opencode-unlimited-desktop.zip && unzip -o /tmp/opencode-unlimited-desktop.zip -d /Applications
```

📋 **Multi-line commands:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-mac-x64.zip -o /tmp/opencode-unlimited-desktop.zip
unzip -o /tmp/opencode-unlimited-desktop.zip -d /Applications
```

## **Cloudflare WARP (Unlimited service dependency)**

The app can install and configure this automatically with `opencode-unlimited install-unlimited` (recommended). Manual install:

📋 **Commands:**

```bash
# Homebrew (recommended)
brew install --cask cloudflare-warp

# Official pkg
curl -fL "https://1111-releases.cloudflareclient.com/mac/latest" -o /tmp/Cloudflare_WARP.pkg
sudo installer -pkg /tmp/Cloudflare_WARP.pkg -target /
```

See the [main README](README.md#how-to-use) for what to do after installing.
