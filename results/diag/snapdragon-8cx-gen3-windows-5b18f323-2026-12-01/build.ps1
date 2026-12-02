. '<home>\code\rind-bench-tools\env.ps1'
$res = (Get-Content -LiteralPath '<home>\code\rind-bench-tools\current-results-dir.txt').Trim()
$env:CARGO_TARGET_DIR = '<home>\code\rind-bench-tools\target-bench'
$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'true'
$env:RUSTFLAGS = '--cfg=codspeed -Cdebuginfo=limited -Cstrip=none'
Set-Location -LiteralPath '<home>\code\rind-bench-tools\rind-src'
"build start $(Get-Date -Format o)" | Out-File -LiteralPath "$res\build.log"
cargo bench --no-run -p rind-bench --target aarch64-pc-windows-msvc --message-format short 2>&1 | ForEach-Object { Add-Content -LiteralPath "$res\build.log" -Value $_.ToString() }
"build exit $LASTEXITCODE $(Get-Date -Format o)" | Out-File -LiteralPath "$res\build.log" -Append
'BUILD-FINISHED'


