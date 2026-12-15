# [INPUT]: Cargo 工程、Windows 目标和 cargo-about。
# [OUTPUT]: 生成只含程序、许可和空配置目录的 iqpi 便携包。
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

try {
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
        $archive.CreateEntry('iqpi/agent/') | Out-Null
    } finally {
        $archive.Dispose()
    }
    [IO.File]::Move($staged, $asset, $true)
    Write-Output $asset
} finally {
    foreach ($path in $licenses, $staged) {
        if (Test-Path -LiteralPath $path -PathType Leaf) { Remove-Item -LiteralPath $path }
    }
}
