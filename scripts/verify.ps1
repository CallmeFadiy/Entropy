$ErrorActionPreference = "Stop"

function Assert-Exit {
    if ($LASTEXITCODE -ne 0) {
        throw "command failed with exit code $LASTEXITCODE"
    }
}

Write-Host "== cargo fmt =="
cargo fmt --all -- --check
Assert-Exit

Write-Host "== core =="
cargo test -p antropic-core
Assert-Exit

Write-Host "== tracker =="
cargo test -p antropic-tracker --features test-fixtures
Assert-Exit
cargo test -p antropic-tracker --features test-fixtures --test recovery
Assert-Exit

Write-Host "== launcher backend =="
cargo test -p antropic-launcher
Assert-Exit

Write-Host "== clippy =="
cargo clippy -p antropic-core --all-targets -- -D warnings
Assert-Exit
cargo clippy -p antropic-tracker --features test-fixtures --all-targets -- -D warnings
Assert-Exit
cargo clippy -p antropic-launcher --all-targets -- -D warnings
Assert-Exit

Write-Host "== frontend =="
npm test
Assert-Exit
npm run typecheck
Assert-Exit
npm run build
Assert-Exit

Write-Host "== perf =="
cargo test -p antropic-launcher --release --test perf_scan -- --ignored --nocapture
Assert-Exit

Write-Host "All verification steps passed."
