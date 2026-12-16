# [INPUT]: 本地 iqpi 便携目录或便携包（默认取脚本同目录或当前目录）。
# [OUTPUT]: 免管理员轻量安装到 %LOCALAPPDATA%\Programs\iqpi，创建桌面/开始菜单快捷方式与系统卸载项；支持一键卸载。
# [POS]: 与便携版共用同一份 iqpi.exe 与应用内自更新流程；升级与默认卸载均保留用户 data 目录。
# [PROTOCOL]: Update this header on change, then check AGENTS.md
param(
    [string]$SourceDir = "",
    [string]$InstallDir = "",
    [switch]$NoDesktopShortcut,
    [switch]$NoStartMenu,
    [switch]$Uninstall,
    [switch]$RemoveData,
    [switch]$Launch
)

$ErrorActionPreference = 'Stop'

if ([string]::IsNullOrWhiteSpace($InstallDir)) {
    $InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\iqpi'
}

$desktopLink = Join-Path ([Environment]::GetFolderPath('Desktop')) 'iqpi.lnk'
$startMenuDir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
$startMenuLink = Join-Path $startMenuDir 'iqpi.lnk'
$uninstallReg = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\iqpi'

function Stop-RunningIqpi([string]$TargetExe) {
    $norm = [IO.Path]::GetFullPath($TargetExe)
    $procs = Get-Process -Name iqpi -ErrorAction SilentlyContinue | Where-Object {
        try { [IO.Path]::GetFullPath($_.Path) -ieq $norm } catch { $false }
    }
    foreach ($p in $procs) {
        if ($p.MainWindowHandle -ne 0) { $null = $p.CloseMainWindow() }
    }
    $deadline = (Get-Date).AddSeconds(5)
    while ((Get-Date) -lt $deadline) {
        $alive = $procs | Where-Object { -not $_.HasExited }
        if (-not $alive) { break }
        Start-Sleep -Milliseconds 200
    }
    foreach ($p in ($procs | Where-Object { -not $_.HasExited })) {
        Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
    }
}

function New-Shortcut([string]$LinkPath, [string]$TargetExe, [string]$WorkDir) {
    $shell = New-Object -ComObject WScript.Shell
    $sc = $shell.CreateShortcut($LinkPath)
    $sc.TargetPath = $TargetExe
    $sc.WorkingDirectory = $WorkDir
    $sc.IconLocation = "$TargetExe,0"
    $sc.Description = 'iqpi - Native Rust Desktop Assistant for Pi'
    $sc.Save()
}

if ($Uninstall) {
    $installedExe = Join-Path $InstallDir 'iqpi.exe'
    if (Test-Path -LiteralPath $installedExe) {
        Stop-RunningIqpi $installedExe
    }
    foreach ($lnk in $desktopLink, $startMenuLink) {
        if (Test-Path -LiteralPath $lnk) {
            Remove-Item -LiteralPath $lnk -Force -ErrorAction SilentlyContinue
        }
    }
    if (Test-Path -LiteralPath $uninstallReg) {
        Remove-Item -LiteralPath $uninstallReg -Recurse -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path -LiteralPath $InstallDir) {
        if ($RemoveData) {
            Remove-Item -LiteralPath $InstallDir -Recurse -Force
        } else {
            foreach ($name in 'iqpi.exe', 'LICENSE', 'JetBrainsMono-OFL.txt', 'THIRD_PARTY_LICENSES.txt', 'install-iqpi.ps1', '.iqpi.exe.old') {
                $p = Join-Path $InstallDir $name
                if (Test-Path -LiteralPath $p) {
                    Remove-Item -LiteralPath $p -Force -ErrorAction SilentlyContinue
                }
            }
            $staged = Join-Path $InstallDir '.iqpi.update'
            if (Test-Path -LiteralPath $staged) {
                Remove-Item -LiteralPath $staged -Recurse -Force -ErrorAction SilentlyContinue
            }
            # 若目录已空则顺便清理
            if (-not (Get-ChildItem -LiteralPath $InstallDir -Force -ErrorAction SilentlyContinue)) {
                Remove-Item -LiteralPath $InstallDir -Force -ErrorAction SilentlyContinue
            }
        }
    }
    Write-Output "iqpi uninstalled from $InstallDir"
    exit 0
}

# 定位来源 iqpi.exe（优先显式 SourceDir，其次脚本同目录、当前目录、仓库上层目录）
$candidates = @()
if (-not [string]::IsNullOrWhiteSpace($SourceDir)) { $candidates += $SourceDir }
if ($PSScriptRoot) {
    $candidates += $PSScriptRoot
    $candidates += (Split-Path -Parent $PSScriptRoot)
}
$candidates += (Get-Location).Path

$sourceExe = $null
foreach ($dir in ($candidates | Where-Object { $_ } | Select-Object -Unique)) {
    $probe = Join-Path $dir 'iqpi.exe'
    if (Test-Path -LiteralPath $probe -PathType Leaf) {
        $sourceExe = (Resolve-Path -LiteralPath $probe).Path
        $SourceDir = Split-Path -Parent $sourceExe
        break
    }
}
if (-not $sourceExe) {
    throw "Could not find iqpi.exe. Pass -SourceDir <folder containing iqpi.exe>."
}

$versionText = (cmd /c "`"$sourceExe`" --version" | Out-String).Trim()
$version = if ($versionText -match '(\d+\.\d+\.\d+)') { $Matches[1] } else { '1.0.0' }

New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $InstallDir 'data') -Force | Out-Null

$targetExe = Join-Path $InstallDir 'iqpi.exe'
if ([IO.Path]::GetFullPath($sourceExe) -ine [IO.Path]::GetFullPath($targetExe)) {
    Stop-RunningIqpi $targetExe
    Copy-Item -LiteralPath $sourceExe -Destination $targetExe -Force
    foreach ($name in 'LICENSE', 'JetBrainsMono-OFL.txt', 'THIRD_PARTY_LICENSES.txt') {
        $src = Join-Path $SourceDir $name
        if (Test-Path -LiteralPath $src -PathType Leaf) {
            Copy-Item -LiteralPath $src -Destination (Join-Path $InstallDir $name) -Force
        }
    }
}

$installedScript = Join-Path $InstallDir 'install-iqpi.ps1'
if ($PSCommandPath -and ([IO.Path]::GetFullPath($PSCommandPath) -ine [IO.Path]::GetFullPath($installedScript))) {
    Copy-Item -LiteralPath $PSCommandPath -Destination $installedScript -Force
}

if (-not $NoDesktopShortcut) {
    New-Shortcut -LinkPath $desktopLink -TargetExe $targetExe -WorkDir $InstallDir
}
if (-not $NoStartMenu) {
    New-Item -ItemType Directory -Path $startMenuDir -Force | Out-Null
    New-Shortcut -LinkPath $startMenuLink -TargetExe $targetExe -WorkDir $InstallDir
}

# 写入标准用户级「应用和功能」卸载信息（免管理员权限）
New-Item -Path $uninstallReg -Force | Out-Null
$sizeKb = [int][Math]::Ceiling(((Get-Item -LiteralPath $targetExe).Length) / 1KB)
Set-ItemProperty -Path $uninstallReg -Name 'DisplayName' -Value 'iqpi'
Set-ItemProperty -Path $uninstallReg -Name 'DisplayVersion' -Value $version
Set-ItemProperty -Path $uninstallReg -Name 'Publisher' -Value 'iqpi'
Set-ItemProperty -Path $uninstallReg -Name 'DisplayIcon' -Value "$targetExe,0"
Set-ItemProperty -Path $uninstallReg -Name 'InstallLocation' -Value $InstallDir
Set-ItemProperty -Path $uninstallReg -Name 'EstimatedSize' -Value $sizeKb -Type DWord
Set-ItemProperty -Path $uninstallReg -Name 'NoModify' -Value 1 -Type DWord
Set-ItemProperty -Path $uninstallReg -Name 'NoRepair' -Value 1 -Type DWord
Set-ItemProperty -Path $uninstallReg -Name 'UninstallString' -Value "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$installedScript`" -Uninstall -InstallDir `"$InstallDir`""

Write-Output "Installed iqpi $version to $InstallDir"
if (-not $NoDesktopShortcut) { Write-Output "Desktop shortcut: $desktopLink" }
if (-not $NoStartMenu) { Write-Output "Start Menu shortcut: $startMenuLink (right-click to pin to Taskbar)" }

if ($Launch) {
    Start-Process -FilePath $targetExe -WorkingDirectory $InstallDir
}
