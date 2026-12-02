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
$plugin = Join-Path $WorkDir 'plugins/snowball-lab-beta3'
if (Test-Path -LiteralPath $plugin) {
    foreach ($rel in @('Cargo.toml','src/lib.rs','src/core.rs','src/archive.rs','src/tests.rs','src/board.rs')) {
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
$manifest = Join-Path $WorkDir 'plugins/Cargo.toml'
$original = Get-Content -LiteralPath $manifest -Raw
$anchor = 'members  = ['
if (-not $original.Contains($anchor)) { throw "Workspace format changed." }
# Same Cargo package identity as Beta 2; only one member may be active.
$next = $original.Replace('"snowball-lab-beta2"', '"snowball-lab-beta3"')
if (-not $next.Contains('"snowball-lab-beta3"')) {
    $next = $next.Replace($anchor, ($anchor + [Environment]::NewLine + '  "snowball-lab-beta3",'))
}
New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
$file = Join-Path $OutputDir 'snowball-lab-beta2.wasm'
if (Test-Path -LiteralPath $file) { throw "Output already exists; choose a fresh OutputDir." }
if (-not ((rustup toolchain list) -match '^nightly-2026-11-20-')) {
    rustup toolchain install nightly-2026-11-20 --profile minimal --component rust-src --target wasm32-unknown-unknown
}
Push-Location $WorkDir
try {
    $next | Set-Content -LiteralPath $manifest -Encoding utf8NoBOM -NoNewline
    cargo +nightly-2026-11-20 run --release -p plugin-pack -- $plugin --out $OutputDir
} finally {
    $original | Set-Content -LiteralPath $manifest -Encoding utf8NoBOM -NoNewline
    Pop-Location
}
if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Expected component not produced." }
Get-Item -LiteralPath $file
Get-FileHash -LiteralPath $file -Algorithm SHA256
Write-Host "SDK checkout kept at $WorkDir"
