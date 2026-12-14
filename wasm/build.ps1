# PowerShell 7. Requires git, rustup/cargo, wasm-opt (Binaryen) and Windows Rust linker.
[CmdletBinding()]
param(
    [string]$WorkDir = (Join-Path ([System.IO.Path]::GetTempPath()) ("snowball-ui-" + [guid]::NewGuid().ToString("N"))),
    [string]$OutputDir = (Join-Path $PSScriptRoot "out"),
    [switch]$Reuse,
    [string]$CargoLog
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$commit = '1bdb51fca03045775a9509744d8b0505ead288ba'
# Validate package identity and SDK literal before copying sources.
$cargoText = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'Cargo.toml') -Raw
$sourceText = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'src/lib.rs') -Raw
$cargoVersion = [regex]::Match($cargoText, '(?m)^version[ \t]*=[ \t]*"([^"]+)"[ \t]*\r?$')
$package = [regex]::Match($cargoText, '(?m)^name[ \t]*=[ \t]*"([^"]+)"[ \t]*\r?$')
$pluginMeta = [regex]::Match($sourceText, '(?s)#\[sunbird_sdk::plugin\((.*?)\)\]')
$pluginVersion = [regex]::Match($pluginMeta.Groups[1].Value, '(?m)^[ \t]*version:[ \t]*"([^"]+)",[ \t]*\r?$')
if (-not $cargoVersion.Success -or -not $pluginVersion.Success -or
    -not $package.Success -or $package.Groups[1].Value -cne 'snowball-lab' -or
    $cargoVersion.Groups[1].Value -cne $pluginVersion.Groups[1].Value) {
    throw 'Package identity or SDK plugin version does not match Cargo.toml.'
}
Write-Host "Verified package metadata: snowball-lab $($cargoVersion.Groups[1].Value)"
foreach ($tool in @('git','rustup','cargo','wasm-opt')) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { throw "Missing prerequisite: $tool" }
}
if ((Test-Path -LiteralPath $WorkDir) -and -not $Reuse) { throw "WorkDir already exists; use -Reuse for the dedicated SDK checkout." }
$WorkDir = [IO.Path]::GetFullPath($WorkDir)
$OutputDir = [IO.Path]::GetFullPath($OutputDir)
$file = Join-Path $OutputDir 'snowball-lab.wasm'
if (Test-Path -LiteralPath $file) { throw "Output already exists; choose a fresh OutputDir." }
if (-not (Test-Path -LiteralPath $WorkDir)) {
    git clone --no-checkout https://github.com/sunbird-tools/sunbird.git $WorkDir
    git -C $WorkDir checkout --detach $commit
}
$head = (git -C $WorkDir rev-parse HEAD).Trim()
if ($head -ne $commit) { throw "Unexpected SDK revision: $head" }
# Stable plugin identity. A dedicated pinned SDK checkout may be reused.
$plugin = Join-Path $WorkDir 'plugins/snowball-lab'
# Enumerate the complete source tree instead of a manually maintained module list.
$sourceRoot = Join-Path $PSScriptRoot 'src'
$sourceFiles = @(Get-ChildItem -LiteralPath $sourceRoot -File -Recurse | Sort-Object FullName)
$relativeFiles = @('Cargo.toml', 'README.md') + @($sourceFiles | ForEach-Object {
    Join-Path 'src' ([IO.Path]::GetRelativePath($sourceRoot, $_.FullName))
})
if ($sourceFiles.Count -eq 0 -or -not (Test-Path -LiteralPath (Join-Path $sourceRoot 'lib.rs') -PathType Leaf)) {
    throw 'Missing plugin source tree.'
}
# Refuse changed or unexpected files in a reused checkout. Never delete or overwrite
# a differing source; use a new dedicated WorkDir for another revision.
if (Test-Path -LiteralPath $plugin) {
    $expected = [System.Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    foreach ($rel in $relativeFiles) { [void]$expected.Add($rel.Replace([char]92, [char]47)) }
    $existingSource = Join-Path $plugin 'src'
    if (Test-Path -LiteralPath $existingSource) {
        foreach ($existing in Get-ChildItem -LiteralPath $existingSource -File -Recurse) {
            $rel = [IO.Path]::GetRelativePath($plugin, $existing.FullName).Replace([char]92, [char]47)
            if (-not $expected.Contains($rel)) { throw "Unexpected existing source: $($existing.FullName)" }
        }
    }
    foreach ($rel in $relativeFiles) {
        $existing = Join-Path $plugin $rel
        if ((Test-Path -LiteralPath $existing) -and ((Get-FileHash -LiteralPath $existing).Hash -ne (Get-FileHash -LiteralPath (Join-Path $PSScriptRoot $rel)).Hash)) { throw "Different existing source: $existing" }
    }
}
foreach ($rel in $relativeFiles) {
    $source = Join-Path $PSScriptRoot $rel
    $destination = Join-Path $plugin $rel
    New-Item -ItemType Directory -Path (Split-Path -Parent $destination) -Force | Out-Null
    if (-not (Test-Path -LiteralPath $destination)) {
        Copy-Item -LiteralPath $source -Destination $destination
    }
    if ((Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $destination).Hash) {
        throw "Source verification failed: $rel"
    }
}
Write-Host "Verified $($sourceFiles.Count) source files plus Cargo.toml and package README"
$manifest = Join-Path $WorkDir 'plugins/Cargo.toml'
$original = Get-Content -LiteralPath $manifest -Raw
$anchor = 'members  = ['
if (-not $original.Contains($anchor)) { throw "Workspace format changed." }
if (-not $original.Contains('"snowball-lab"')) {
    $original.Replace($anchor, ($anchor + [Environment]::NewLine + '  "snowball-lab",')) | Set-Content -LiteralPath $manifest -Encoding utf8NoBOM
}
New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
if (Test-Path -LiteralPath $file) { throw "Output appeared during preparation; choose a fresh OutputDir." }
if (-not ((rustup toolchain list) -match '^nightly-2026-11-20-')) {
    rustup toolchain install nightly-2026-11-20 --profile minimal --component rust-src --target wasm32-unknown-unknown
}
if ($CargoLog) {
    $CargoLog = [IO.Path]::GetFullPath($CargoLog)
    if (Test-Path -LiteralPath $CargoLog) { throw 'Cargo log already exists.' }
}
Push-Location $WorkDir
try {
    if ($CargoLog) {
        $env:CARGO_TERM_COLOR = 'never'
        cargo +nightly-2026-11-20 run --release -p plugin-pack -- $plugin --out $OutputDir 2>&1 | ForEach-Object {
            $line = $_.ToString()
            Add-Content -LiteralPath $CargoLog -Value $line -Encoding utf8
            Write-Host $line
        }
        if ($LASTEXITCODE -ne 0) { throw 'Plugin build failed.' }
    } else {
        cargo +nightly-2026-11-20 run --release -p plugin-pack -- $plugin --out $OutputDir
    }
} finally {
    Pop-Location
}
if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Expected component not produced." }
Get-Item -LiteralPath $file
Get-FileHash -LiteralPath $file -Algorithm SHA256
Write-Host "SDK checkout kept at $WorkDir"
