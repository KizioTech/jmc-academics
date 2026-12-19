param(
    [string]$Content = "",
    [int]$Port = 4173,
    [switch]$NoOpen
)

$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo

if (-not (Test-Path (Join-Path $repo "node_modules\katex"))) {
    Write-Host "Installing Node packages (npm ci)..."
    & npm ci
    if ($LASTEXITCODE -ne 0) {
        Write-Error "npm ci failed."
        exit 1
    }
}

if ([string]::IsNullOrWhiteSpace($Content)) {
    $realContent = Join-Path $repo "..\jmc-academic-content"
    if (Test-Path $realContent) {
        $Content = $realContent
    } else {
        $Content = Join-Path $repo "samples\content"
    }
}
if (-not (Test-Path $Content)) {
    Write-Error "Content folder not found: $Content"
    exit 1
}
$Content = (Resolve-Path $Content).Path

$jmc = Join-Path $repo "target\release\jmc.exe"
if (-not (Test-Path $jmc)) {
    Write-Host "Building jmc (cargo build --release -p jmc-cli)..."
    & cargo build --release -p jmc-cli
    if ($LASTEXITCODE -ne 0) {
        Write-Error "Could not build jmc."
        exit 1
    }
}

$out = Join-Path $repo "dist"
Write-Host "Building site from $Content ..."
& $jmc build $Content --out $out
if ($LASTEXITCODE -ne 0) {
    Write-Error "Site build failed; see the ERROR lines above."
    exit $LASTEXITCODE
}

$serveArgs = @((Join-Path $repo "scripts\serve.mjs"), $out, "$Port")
if (-not $NoOpen) {
    $serveArgs += "--open"
}
& node @serveArgs
exit $LASTEXITCODE
