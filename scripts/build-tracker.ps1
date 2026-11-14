param([switch]$Release)

$cargoArgs = @("build", "-p", "antropic-tracker")
if ($Release) {
    $cargoArgs += "--release"
}
& cargo @cargoArgs
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

$src = if ($Release) { "target/release/antropic-tracker.exe" } else { "target/debug/antropic-tracker.exe" }
New-Item -ItemType Directory -Force src-tauri/binaries | Out-Null
Copy-Item $src "src-tauri/binaries/antropic-tracker-x86_64-pc-windows-msvc.exe" -Force
