# [INPUT]: 固定的 Node.js 压缩包和 Pi 发布清单。可复用本机 npm 缓存。
# [OUTPUT]: 为无网络的 Windows x64 电脑生成离线安装包和 SHA-256。
# [POS]: 只打包锁定的原始下载文件。用户目录、会话和 npm 配置不入包。
# [PROTOCOL]: Update this header on change, then check AGENTS.md
#requires -Version 7.2
param(
    [string]$OutputDirectory = (Join-Path $PSScriptRoot '..\target\release'),
    [string]$NodeZip,
    [string]$NpmCache
)
$ErrorActionPreference = 'Stop'
$manifest = Get-Content -LiteralPath "$PSScriptRoot\..\resources\windows\pi-package-lock.json" -Raw |
    ConvertFrom-Json -AsHashtable
$nodeHash = '97CDE0E6F2BFC44422CDB37EA507CA06F257B8BD70852EE532D44684E46561FC'
$nodeUrl = 'https://nodejs.org/dist/v24.24.0/node-v24.24.0-win-x64.zip'
$folder = [IO.Directory]::CreateDirectory($OutputDirectory).FullName
$target = Join-Path $folder "pi-$($manifest.version)-windows-x64-offline.zip"
$stage = Join-Path $folder "$([guid]::NewGuid().ToString('N')).partial"

function Add-PiPayload([string]$Name, [string]$Url, [string]$File, [string]$Algorithm, [string]$Digest) {
    if ($File -and (Test-Path -LiteralPath $File -PathType Leaf)) {
        $bytes = [IO.File]::ReadAllBytes($File)
    } else {
        $bytes = $client.GetByteArrayAsync($Url).GetAwaiter().GetResult()
    }
    $hash = if ($Algorithm -eq 'SHA512') {
        [Security.Cryptography.SHA512]::HashData($bytes)
    } else {
        [Security.Cryptography.SHA256]::HashData($bytes)
    }
    if ([Convert]::ToHexString($hash) -ne $Digest) { throw "Hash mismatch for $Name" }
    $entry = $archive.CreateEntry($Name, [IO.Compression.CompressionLevel]::NoCompression)
    $entry.LastWriteTime = [DateTimeOffset]::new(2000, 1, 1, 0, 0, 0, [TimeSpan]::Zero)
    $entry.ExternalAttributes = 0
    $stream = $entry.Open()
    try { $stream.Write($bytes, 0, $bytes.Length) } finally { $stream.Dispose() }
}

$client = [Net.Http.HttpClient]::new()
try {
    $archive = [IO.Compression.ZipFile]::Open($stage, [IO.Compression.ZipArchiveMode]::Create)
    try {
        Add-PiPayload 'node.zip' $nodeUrl $NodeZip SHA256 $nodeHash
        $written = [Collections.Generic.HashSet[string]]::new()
        foreach ($pkg in $manifest.packages.Values) {
            if ($pkg -eq $manifest.packages['']) { continue }
            if ($pkg.resolved -cnotlike 'https://registry.npmjs.org/*' -or $pkg.integrity -cnotlike 'sha512-*') {
                throw 'Unpinned npm package'
            }
            $hex = [Convert]::ToHexString([Convert]::FromBase64String($pkg.integrity.Substring(7))).ToLowerInvariant()
            if (!$written.Add($hex)) { continue }
            $cached = if ($NpmCache) {
                Join-Path $NpmCache "_cacache\content-v2\sha512\$($hex.Substring(0,2))\$($hex.Substring(2,2))\$($hex.Substring(4))"
            }
            Add-PiPayload "files/$($hex.Substring(0,32)).tgz" $pkg.resolved $cached SHA512 $hex
        }
    } finally { $archive.Dispose() }
    [IO.File]::Move($stage, $target, $true)
    Get-FileHash -LiteralPath $target -Algorithm SHA256 | Format-List Hash, Path
} finally {
    $client.Dispose()
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage }
}
