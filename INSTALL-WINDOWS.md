# Install on Windows

Latest release: [v0.4.12](https://github.com/JashanSingla/opencode-unlimited/releases/tag/v0.4.12) · [all assets and SHA256SUMS](https://github.com/JashanSingla/opencode-unlimited/releases/tag/v0.4.12)

Two separate packages are available:

- **CLI + TUI**: `opencode-unlimited`
- **Desktop GUI**: `opencode-unlimited-desktop` (separate portable `.exe`)

[← Back to the main README](README.md)

> 💡 On GitHub, hover any code block and click the copy icon in its top-right corner. Every command group is marked with 📋.

## **CLI + TUI**

### **`opencode-unlimited-windows-x64.zip` (x64)**

📋 **One-line command (PowerShell):**

```powershell
curl.exe -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-windows-x64.zip -o $env:TEMP\opencode-unlimited.zip; Expand-Archive -Force $env:TEMP\opencode-unlimited.zip $env:LOCALAPPDATA\opencode-unlimited; & "$env:LOCALAPPDATA\opencode-unlimited\opencode-unlimited.exe"
```

📋 **Multi-line commands (PowerShell):**

```powershell
curl.exe -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-windows-x64.zip -o $env:TEMP\opencode-unlimited.zip
Expand-Archive -Force $env:TEMP\opencode-unlimited.zip $env:LOCALAPPDATA\opencode-unlimited
& "$env:LOCALAPPDATA\opencode-unlimited\opencode-unlimited.exe"
```

### **`opencode-unlimited-windows-arm64.zip` (ARM64)**

📋 **One-line command (PowerShell):**

```powershell
curl.exe -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-windows-arm64.zip -o $env:TEMP\opencode-unlimited.zip; Expand-Archive -Force $env:TEMP\opencode-unlimited.zip $env:LOCALAPPDATA\opencode-unlimited; & "$env:LOCALAPPDATA\opencode-unlimited\opencode-unlimited.exe"
```

📋 **Multi-line commands (PowerShell):**

```powershell
curl.exe -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-windows-arm64.zip -o $env:TEMP\opencode-unlimited.zip
Expand-Archive -Force $env:TEMP\opencode-unlimited.zip $env:LOCALAPPDATA\opencode-unlimited
& "$env:LOCALAPPDATA\opencode-unlimited\opencode-unlimited.exe"
```

### **`opencode-unlimited-windows-x64-baseline.zip` (older x64 CPUs)**

📋 **One-line command (PowerShell):**

```powershell
curl.exe -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-windows-x64-baseline.zip -o $env:TEMP\opencode-unlimited.zip; Expand-Archive -Force $env:TEMP\opencode-unlimited.zip $env:LOCALAPPDATA\opencode-unlimited; & "$env:LOCALAPPDATA\opencode-unlimited\opencode-unlimited.exe"
```

📋 **Multi-line commands (PowerShell):**

```powershell
curl.exe -fsSL https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-windows-x64-baseline.zip -o $env:TEMP\opencode-unlimited.zip
Expand-Archive -Force $env:TEMP\opencode-unlimited.zip $env:LOCALAPPDATA\opencode-unlimited
& "$env:LOCALAPPDATA\opencode-unlimited\opencode-unlimited.exe"
```

## **Desktop GUI**

### **`opencode-unlimited-desktop-win-x64.exe` (x64 portable app)**

📋 **One-line command (PowerShell):**

```powershell
curl.exe -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-win-x64.exe; .\opencode-unlimited-desktop-win-x64.exe
```

📋 **Multi-line commands (PowerShell):**

```powershell
curl.exe -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-win-x64.exe
# Run the portable app
.\opencode-unlimited-desktop-win-x64.exe
```

### **`opencode-unlimited-desktop-win-arm64.exe` (ARM64 portable app)**

📋 **One-line command (PowerShell):**

```powershell
curl.exe -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-win-arm64.exe; .\opencode-unlimited-desktop-win-arm64.exe
```

📋 **Multi-line commands (PowerShell):**

```powershell
curl.exe -fsSLO https://github.com/JashanSingla/opencode-unlimited/releases/download/v0.4.12/opencode-unlimited-desktop-win-arm64.exe
# Run the portable app
.\opencode-unlimited-desktop-win-arm64.exe
```

## **Cloudflare WARP (Unlimited service dependency)**

The app can install and configure this automatically with `opencode-unlimited install-unlimited` (recommended). Manual install in an elevated PowerShell:

📋 **Commands:**

```powershell
# winget (recommended)
winget install --id Cloudflare.Warp -e

# Official MSI
$msi = "$env:TEMP\Cloudflare_WARP.msi"
Invoke-WebRequest -Uri "https://1111-releases.cloudflareclient.com/windows/latest" -OutFile $msi
Start-Process msiexec.exe -Wait -ArgumentList "/i `"$msi`" /qn"
```

See the [main README](README.md#how-to-use) for what to do after installing.
