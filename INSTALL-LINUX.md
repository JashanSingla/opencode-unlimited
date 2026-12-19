# Install on Linux

Latest release: [v0.4.12](https://github.com/JashanSingla/opencode-unlimited/releases/tag/v0.4.12) · [all assets and SHA256SUMS](https://github.com/JashanSingla/opencode-unlimited/releases/tag/v0.4.12)

Two separate packages are available:

- **CLI + TUI**: `opencode-unlimited`
- **Desktop GUI**: `opencode-unlimited-desktop` (separate app)

[← Back to the main README](README.md)

> 💡 On GitHub, hover any code block and click the copy icon in its top-right corner. Every command group is marked with 📋.

## **CLI + TUI**

### **`opencode-unlimited-linux-x64.tar.gz` (x86_64)**

📋 **One-line command:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-linux-x64.tar.gz | tar -xz -C /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

📋 **Multi-line commands:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-linux-x64.tar.gz -o /tmp/opencode-unlimited.tar.gz
tar -xzf /tmp/opencode-unlimited.tar.gz -C /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

### **`opencode-unlimited-linux-arm64.tar.gz` (ARM64)**

📋 **One-line command:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-linux-arm64.tar.gz | tar -xz -C /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

📋 **Multi-line commands:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-linux-arm64.tar.gz -o /tmp/opencode-unlimited.tar.gz
tar -xzf /tmp/opencode-unlimited.tar.gz -C /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

### **`opencode-unlimited-linux-x64-baseline.tar.gz` (older x86_64 CPUs)**

📋 **One-line command:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-linux-x64-baseline.tar.gz | tar -xz -C /tmp && sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

📋 **Multi-line commands:**

```bash
curl -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-linux-x64-baseline.tar.gz -o /tmp/opencode-unlimited.tar.gz
tar -xzf /tmp/opencode-unlimited.tar.gz -C /tmp
sudo install -m 755 /tmp/opencode-unlimited /usr/local/bin/opencode-unlimited
```

📋 **Run it:**

```bash
opencode-unlimited
```

## **Desktop GUI**

### **`opencode-unlimited-desktop-linux-x86_64.AppImage` (x86_64)**

📋 **One-line command:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-linux-x86_64.AppImage && chmod +x opencode-unlimited-desktop-linux-x86_64.AppImage && ./opencode-unlimited-desktop-linux-x86_64.AppImage
```

📋 **Multi-line commands:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-linux-x86_64.AppImage
chmod +x opencode-unlimited-desktop-linux-x86_64.AppImage
./opencode-unlimited-desktop-linux-x86_64.AppImage
```

### **`opencode-unlimited-desktop-linux-arm64.AppImage` (ARM64)**

📋 **One-line command:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-linux-arm64.AppImage && chmod +x opencode-unlimited-desktop-linux-arm64.AppImage && ./opencode-unlimited-desktop-linux-arm64.AppImage
```

📋 **Multi-line commands:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-linux-arm64.AppImage
chmod +x opencode-unlimited-desktop-linux-arm64.AppImage
./opencode-unlimited-desktop-linux-arm64.AppImage
```

### **`opencode-unlimited-desktop-linux-amd64.deb` (Debian/Ubuntu x86_64)**

📋 **One-line command:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-linux-amd64.deb && sudo dpkg -i opencode-unlimited-desktop-linux-amd64.deb
opencode-unlimited-desktop
```

📋 **Multi-line commands:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-linux-amd64.deb
sudo dpkg -i opencode-unlimited-desktop-linux-amd64.deb
```

### **`opencode-unlimited-desktop-linux-arm64.deb` (Debian/Ubuntu ARM64)**

📋 **One-line command:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-linux-arm64.deb && sudo dpkg -i opencode-unlimited-desktop-linux-arm64.deb
opencode-unlimited-desktop
```

📋 **Multi-line commands:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-linux-arm64.deb
sudo dpkg -i opencode-unlimited-desktop-linux-arm64.deb
```

### **`opencode-unlimited-desktop-linux-x86_64.rpm` (Fedora/RHEL x86_64)**

📋 **One-line command:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-linux-x86_64.rpm && sudo rpm -Uvh opencode-unlimited-desktop-linux-x86_64.rpm
opencode-unlimited-desktop
```

📋 **Multi-line commands:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-linux-x86_64.rpm
sudo rpm -Uvh opencode-unlimited-desktop-linux-x86_64.rpm
```

### **`opencode-unlimited-desktop-linux-aarch64.rpm` (Fedora/RHEL ARM64)**

📋 **One-line command:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-linux-aarch64.rpm && sudo rpm -Uvh opencode-unlimited-desktop-linux-aarch64.rpm
opencode-unlimited-desktop
```

📋 **Multi-line commands:**

```bash
curl -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-linux-aarch64.rpm
sudo rpm -Uvh opencode-unlimited-desktop-linux-aarch64.rpm
```

## **Cloudflare WARP (Unlimited service dependency)**

The app can install and configure this automatically with `opencode-unlimited install-unlimited` (recommended). Manual install on Debian/Ubuntu:

📋 **Commands:**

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

See the [main README](README.md#how-to-use) for what to do after installing.
