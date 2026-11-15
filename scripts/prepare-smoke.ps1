param(
    [string]$Root = (Join-Path $env:TEMP "antropic-smoke"),
    [switch]$Force
)

$ErrorActionPreference = "Stop"

$Root = [System.IO.Path]::GetFullPath($Root)
$tempRoot = [System.IO.Path]::GetFullPath($env:TEMP).TrimEnd('\') + '\'
if (-not $Root.StartsWith($tempRoot, [System.StringComparison]::OrdinalIgnoreCase)) {
    throw "Smoke root must be inside $env:TEMP. Got: $Root"
}

if (Test-Path $Root) {
    if (-not $Force) {
        throw "Smoke root already exists: $Root. Pass -Force to recreate it."
    }
    Remove-Item -LiteralPath $Root -Recurse -Force
}

$games = Join-Path $Root "Games"
$data = Join-Path $Root "LocalAppData"
New-Item -ItemType Directory -Force -Path $games, $data | Out-Null

$fixture = @(
    "target\release\test-game.exe",
    "target\debug\test-game.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $fixture) {
    throw "test-game.exe not found. Build it with: cargo build -p antropic-tracker --features test-fixtures --release --bin test-game"
}
$fixture = (Resolve-Path $fixture).Path

function New-Game([string]$Name, [string[]]$ExeNames) {
    $dir = Join-Path $games $Name
    New-Item -ItemType Directory -Force $dir | Out-Null
    foreach ($exe in $ExeNames) {
        Copy-Item $fixture (Join-Path $dir $exe) -Force
    }
    Set-Content -Path (Join-Path $dir "readme.txt") -Value "smoke fixture: $Name" -Encoding utf8
    return $dir
}

$ashen = New-Game "Ashen Vale" @("AshenVale.exe")
$neon = New-Game "Neon Drift" @("NeonDrift.exe")
$ambiguous = New-Game "Ambiguous" @("Ashen Vale.exe", "AshenVale.exe")
$longDir = Join-Path (Join-Path $games "Long Game") ("nested-" + ("x" * 110))
New-Item -ItemType Directory -Force $longDir | Out-Null
Copy-Item $fixture (Join-Path $longDir "LongGame.exe") -Force
$missing = New-Game "Missing Later" @("Missing.exe")

Add-Type -AssemblyName System.Drawing
$cover = New-Object System.Drawing.Bitmap 600, 800
$graphics = [System.Drawing.Graphics]::FromImage($cover)
$graphics.Clear([System.Drawing.Color]::FromArgb(196, 42, 42))
$brush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 232, 190))
$font = New-Object System.Drawing.Font("Segoe UI", 54, [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
$graphics.DrawString("ASHEN", $font, $brush, 48, 620)
$graphics.Dispose()
$cover.Save((Join-Path $ashen "cover.png"), [System.Drawing.Imaging.ImageFormat]::Png)
$cover.Dispose()

Write-Host "Smoke library: $games"
Write-Host "Isolated app data: $data"
Write-Host ""
Write-Host "Run the launcher with isolated data:"
Write-Host "  `$env:LOCALAPPDATA = '$data'"
Write-Host "  & target\release\antropic-launcher.exe"
Write-Host ""
Write-Host "Then choose '$games' in onboarding, scan, and launch 'Ashen Vale'."
Write-Host "After the first scan, delete '$missing' to test the missing state."
