# PowerShell 7. Builds an independent plugin without changing Snowball Lab.
[CmdletBinding()]
param(
    [string]$WorkDir = (Join-Path ([System.IO.Path]::GetTempPath()) ("sunbird-probe-" + [guid]::NewGuid().ToString("N"))),
    [string]$OutputDir = (Join-Path $PSScriptRoot "out")
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$commit = '3c0869fec4353e1dd46355c78f9b515c9eb0ffda'
foreach ($tool in @('git','rustup','cargo','wasm-opt')) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { throw "Missing prerequisite: $tool" }
}
$WorkDir = [IO.Path]::GetFullPath($WorkDir)
$OutputDir = [IO.Path]::GetFullPath($OutputDir)
if (Test-Path -LiteralPath $WorkDir) { throw "Use a fresh WorkDir." }
$file = Join-Path $OutputDir 'sunbird-capability-probe.wasm'
if (Test-Path -LiteralPath $file) { throw "Output already exists; choose a fresh OutputDir." }
git clone --no-checkout https://github.com/sunbird-tools/sunbird.git $WorkDir
git -C $WorkDir checkout --detach $commit
if ((git -C $WorkDir rev-parse HEAD).Trim() -ne $commit) { throw "Unexpected SDK revision." }
$plugin = Join-Path $WorkDir 'plugins/sunbird-capability-probe'
if (Test-Path -LiteralPath $plugin) { throw "Unexpected existing plugin directory." }
New-Item -ItemType Directory -Path (Join-Path $plugin 'src') -Force | Out-Null
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'Cargo.toml') -Destination $plugin
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src/lib.rs') -Destination (Join-Path $plugin 'src/lib.rs')
$manifest = Join-Path $WorkDir 'plugins/Cargo.toml'
$original = Get-Content -LiteralPath $manifest -Raw
$anchor = 'members  = ['
if (-not $original.Contains($anchor)) { throw "Workspace format changed." }
$original.Replace($anchor, ($anchor + [Environment]::NewLine + '  "sunbird-capability-probe",')) | Set-Content -LiteralPath $manifest -Encoding utf8NoBOM
if (-not ((rustup toolchain list) -match '^nightly-2026-11-20-')) {
    rustup toolchain install nightly-2026-11-20 --profile minimal --component rust-src --target wasm32-unknown-unknown
}
New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
Push-Location $WorkDir
try {
    cargo +nightly-2026-11-20 run --release -p plugin-pack -- $plugin --out $OutputDir
} finally {
    Pop-Location
}
if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Expected component not produced." }
Get-Item -LiteralPath $file
Get-FileHash -LiteralPath $file -Algorithm SHA256
Write-Host "SDK checkout kept at $WorkDir"
