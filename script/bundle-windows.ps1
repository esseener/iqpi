# [INPUT]: Cargo 工程、Windows 目标和 cargo-about。
# [OUTPUT]: 只归档程序、许可和空 data 目录。Pi 配置由终端提供。
# [POS]: 本地打包与 Windows CI 使用同一入口。
# [PROTOCOL]: Update this header on change, then check AGENTS.md
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)

cargo build --release --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$version = [regex]::Match(
    (Get-Content Cargo.toml -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
$triple = ((& rustc -vV | Select-String '^host:').ToString() -replace '^host: ', '').Trim()
$arch = $triple -replace '-.*$', ''
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
$release = (Resolve-Path -LiteralPath (Join-Path $target 'release')).Path
$binary = Join-Path $release 'iqpi.exe'
$asset = Join-Path $release "iqpi-$version-$arch-windows.zip"
$job = [guid]::NewGuid().ToString('N')
$licenses = Join-Path $release "$job-licenses.txt"
$staged = Join-Path $release "$job.zip"
$certFile = Join-Path $release "$job-cert.pfx"

try {
    # 若提供代码签名证书（环境变量 WINDOWS_SIGN_CERT_PFX 为 Base64 PFX），在打包前签名并验证。
    if (-not [string]::IsNullOrWhiteSpace($env:WINDOWS_SIGN_CERT_PFX)) {
        $signtool = (Get-Command signtool.exe -ErrorAction SilentlyContinue)?.Source
        if (-not $signtool) {
            $kit = Get-ChildItem -Path "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" `
                -ErrorAction SilentlyContinue | Sort-Object FullName -Descending | Select-Object -First 1
            $signtool = $kit?.FullName
        }
        if (-not $signtool) { throw 'signtool.exe not found while WINDOWS_SIGN_CERT_PFX is set' }
        $timestamp = if ([string]::IsNullOrWhiteSpace($env:WINDOWS_SIGN_TIMESTAMP_URL)) {
            'http://timestamp.digicert.com'
        } else {
            $env:WINDOWS_SIGN_TIMESTAMP_URL
        }
        [IO.File]::WriteAllBytes($certFile, [Convert]::FromBase64String($env:WINDOWS_SIGN_CERT_PFX))
        $signArgs = @('sign', '/f', $certFile, '/fd', 'SHA256', '/tr', $timestamp, '/td', 'SHA256', '/d', 'iqpi')
        if (-not [string]::IsNullOrEmpty($env:WINDOWS_SIGN_CERT_PASSWORD)) {
            $signArgs += @('/p', $env:WINDOWS_SIGN_CERT_PASSWORD)
        }
        $signArgs += $binary
        & $signtool @signArgs
        if ($LASTEXITCODE -ne 0) { throw 'signtool sign failed' }
        & $signtool verify /pa $binary
        if ($LASTEXITCODE -ne 0) { throw 'signtool verify failed' }
    }
    # 只收集本次 Windows 构建的依赖许可。
    cargo about generate --locked --fail --target $triple about.hbs -o $licenses
    if ($LASTEXITCODE -ne 0) { throw 'cargo-about failed' }
    $syntax = & $binary --syntax-licenses | Out-String
    if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($syntax)) {
        throw 'No syntax licenses returned by iqpi'
    }
    Add-Content -LiteralPath $licenses -Encoding utf8 -Value @(
        '', 'Syntax definitions for code highlighting (two-face, from bat)', '', $syntax
    )

    # 使用文件白名单，避免打包调用者放在程序目录中的配置、插件和会话。
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [IO.Compression.ZipFile]::Open($staged, [IO.Compression.ZipArchiveMode]::Create)
    try {
        $files = [ordered]@{
            'iqpi/iqpi.exe' = $binary
            'iqpi/LICENSE' = (Resolve-Path -LiteralPath LICENSE).Path
            'iqpi/JetBrainsMono-OFL.txt' = (Resolve-Path -LiteralPath 'assets\fonts\OFL.txt').Path
            'iqpi/THIRD_PARTY_LICENSES.txt' = $licenses
        }
        foreach ($file in $files.GetEnumerator()) {
            [IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                $archive, $file.Value, $file.Key, [IO.Compression.CompressionLevel]::Optimal
            ) | Out-Null
        }
        $archive.CreateEntry('iqpi/data/') | Out-Null
    } finally {
        $archive.Dispose()
    }
    [IO.File]::Move($staged, $asset, $true)
    Write-Output $asset
} finally {
    foreach ($path in $licenses, $staged, $certFile) {
        if (Test-Path -LiteralPath $path -PathType Leaf) { Remove-Item -LiteralPath $path }
    }
}
