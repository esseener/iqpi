# [INPUT]: Cargo workspace, PowerShell scripts in script/, and GEB AGENTS.md maps in src/ and script/.
# [OUTPUT]: Runs fmt, clippy, cargo test, brand-icons check, PowerShell syntax parse, and GEB L2 isomorphism audit.
# [POS]: Unified local quality gate before release packaging or commits.
# [PROTOCOL]: Update this header on change, then check AGENTS.md
param(
    [switch]$SkipTests
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root

function Invoke-Step([string]$Name, [scriptblock]$Action) {
    Write-Host "==> $Name" -ForegroundColor Cyan
    & $Action
    if ($LASTEXITCODE -ne 0) {
        throw "Step failed ($LASTEXITCODE): $Name"
    }
}

Invoke-Step 'cargo fmt --check' { cargo fmt --check }
Invoke-Step 'cargo clippy --locked --all-targets -- -D warnings' {
    cargo clippy --locked --all-targets -- -D warnings
}
if (-not $SkipTests) {
    Invoke-Step 'cargo test --locked' { cargo test --locked }
}
Invoke-Step 'brand-icons --check' {
    cargo run --locked --example brand-icons -- --check
}

Write-Host '==> PowerShell syntax check (script/*.ps1)' -ForegroundColor Cyan
$psFiles = Get-ChildItem -Path (Join-Path $root 'script') -Filter '*.ps1' -File
foreach ($f in $psFiles) {
    $tokens = $null
    $errors = $null
    [void][System.Management.Automation.Language.Parser]::ParseFile($f.FullName, [ref]$tokens, [ref]$errors)
    if ($errors -and $errors.Count -gt 0) {
        $msg = ($errors | ForEach-Object { "$($_.Extent.StartLineNumber): $($_.Message)" }) -join '; '
        throw "PowerShell syntax error in $($f.Name): $msg"
    }
}

Write-Host '==> GEB L2 isomorphism audit (AGENTS.md vs filesystem)' -ForegroundColor Cyan
$drift = New-Object System.Collections.Generic.List[string]
$agentsDocs = @()
$agentsDocs += Get-ChildItem -Path (Join-Path $root 'src') -Filter 'AGENTS.md' -Recurse -File
$agentsDocs += Get-Item -LiteralPath (Join-Path $root 'script\AGENTS.md')

foreach ($doc in $agentsDocs) {
    $dir = $doc.DirectoryName
    $text = Get-Content -LiteralPath $doc.FullName -Raw
    $onDiskRs = Get-ChildItem -Path $dir -Filter '*.rs' -File | Select-Object -ExpandProperty Name
    foreach ($rs in $onDiskRs) {
        if ($text -notmatch ('(?m)^-\s+`' + [regex]::Escape($rs) + '`')) {
            $drift.Add("Missing in $($doc.FullName): $rs")
        }
    }
    $matches = [regex]::Matches($text, '(?m)^-\s+`([^`]+\.(?:rs|ps1|sh|py|html))`')
    foreach ($m in $matches) {
        $rel = $m.Groups[1].Value
        if (-not (Test-Path -LiteralPath (Join-Path $dir $rel))) {
            $drift.Add("Ghost entry in $($doc.FullName): $rel")
        }
    }
}

if ($drift.Count -gt 0) {
    $drift | ForEach-Object { Write-Host "  [DRIFT] $_" -ForegroundColor Red }
    throw "GEB isomorphism audit failed with $($drift.Count) issue(s)."
}

Write-Host 'All verification gates passed.' -ForegroundColor Green