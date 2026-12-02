# PowerShell 7. Requires git, rustup/cargo, wasm-opt (Binaryen) and Windows Rust linker.
[CmdletBinding()]
param(
    [string]$WorkDir = (Join-Path ([System.IO.Path]::GetTempPath()) ("snowball-ui-" + [guid]::NewGuid().ToString("N"))),
    [string]$OutputDir = (Join-Path $PSScriptRoot "out"),
    [switch]$Reuse
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$commit = '3c0869fec4353e1dd46355c78f9b515c9eb0ffda'
foreach ($tool in @('git','rustup','cargo','wasm-opt')) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { throw "Missing prerequisite: $tool" }
}
if ((Test-Path -LiteralPath $WorkDir) -and -not $Reuse) { throw "WorkDir already exists; use -Reuse for the dedicated SDK checkout." }
$WorkDir = [IO.Path]::GetFullPath($WorkDir)
$OutputDir = [IO.Path]::GetFullPath($OutputDir)
if (-not (Test-Path -LiteralPath $WorkDir)) {
    git clone --no-checkout https://github.com/sunbird-tools/sunbird.git $WorkDir
    git -C $WorkDir checkout --detach $commit
}
$head = (git -C $WorkDir rev-parse HEAD).Trim()
if ($head -ne $commit) { throw "Unexpected SDK revision: $head" }
# Stable plugin identity. A dedicated pinned SDK checkout may be reused.
$plugin = Join-Path $WorkDir 'plugins/snowball-lab'
if (Test-Path -LiteralPath $plugin) {
    foreach ($rel in @('Cargo.toml','src/lib.rs','src/core.rs','src/archive.rs','src/tests.rs','src/board.rs','src/economy.rs','src/history.rs','src/journal.rs','src/storage_codec.rs','src/automation.rs','src/executor.rs')) {
        $existing = Join-Path $plugin $rel
        if ((Test-Path -LiteralPath $existing) -and ((Get-FileHash -LiteralPath $existing).Hash -ne (Get-FileHash -LiteralPath (Join-Path $PSScriptRoot $rel)).Hash)) { throw "Different existing source: $existing" }
    }
}
New-Item -ItemType Directory -Path (Join-Path $plugin 'src') -Force | Out-Null
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'Cargo.toml') -Destination $plugin
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src/lib.rs') -Destination (Join-Path $plugin 'src/lib.rs')
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src/core.rs') -Destination (Join-Path $plugin 'src/core.rs')
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src/archive.rs') -Destination (Join-Path $plugin 'src/archive.rs')
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src/tests.rs') -Destination (Join-Path $plugin 'src/tests.rs')
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src/board.rs') -Destination (Join-Path $plugin 'src/board.rs')
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src/economy.rs') -Destination (Join-Path $plugin 'src/economy.rs')
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src/history.rs') -Destination (Join-Path $plugin 'src/history.rs')
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src/journal.rs') -Destination (Join-Path $plugin 'src/journal.rs')
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src/storage_codec.rs') -Destination (Join-Path $plugin 'src/storage_codec.rs')
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src/automation.rs') -Destination (Join-Path $plugin 'src/automation.rs')
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src/executor.rs') -Destination (Join-Path $plugin 'src/executor.rs')
$manifest = Join-Path $WorkDir 'plugins/Cargo.toml'
$original = Get-Content -LiteralPath $manifest -Raw
$anchor = 'members  = ['
if (-not $original.Contains($anchor)) { throw "Workspace format changed." }
if (-not $original.Contains('"snowball-lab"')) {
    $original.Replace($anchor, ($anchor + [Environment]::NewLine + '  "snowball-lab",')) | Set-Content -LiteralPath $manifest -Encoding utf8NoBOM
}
New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
$file = Join-Path $OutputDir 'snowball-lab.wasm'
if (Test-Path -LiteralPath $file) { throw "Output already exists; choose a fresh OutputDir." }
if (-not ((rustup toolchain list) -match '^nightly-2026-11-20-')) {
    rustup toolchain install nightly-2026-11-20 --profile minimal --component rust-src --target wasm32-unknown-unknown
}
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
