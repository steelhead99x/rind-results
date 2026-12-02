. '<home>\code\rind-bench-tools\env.ps1'
$res = (Get-Content -LiteralPath "$t\current-results-dir.txt").Trim()
$env:RIND_BENCH_CPUS = '8'
$deps = "$t\target-bench\aarch64-pc-windows-msvc\release\deps"
$sel = Get-Content -LiteralPath "$res\selected-by-exe.tsv" | % { $p = $_.Split("`t",2); [pscustomobject]@{exe=$p[0]; name=$p[1]} }
$out = "$res\results.jsonl"
"run start $(Get-Date -Format o)" | Set-Content -LiteralPath "$res\run.log"
foreach($g in ($sel | Group-Object exe)){
  $nf = "$res\names-$($g.Name).txt"
  $g.Group.name | Set-Content -LiteralPath $nf
  "$(Get-Date -Format o) start $($g.Name) ($($g.Count) rows)" | Add-Content -LiteralPath "$res\run.log"
  & "$t\swole-lite\target\release\swole-lite.exe" time $out "$deps\$($g.Name)" $nf 2>&1 | ForEach-Object { Add-Content -LiteralPath "$res\run.log" -Value $_.ToString() }
}
"run done $(Get-Date -Format o)" | Add-Content -LiteralPath "$res\run.log"
