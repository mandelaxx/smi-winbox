$ErrorActionPreference = 'Continue'
$log = "C:\Users\muham\smi-winbox-build.log"
function L($m) { $m | Out-File -Append -Encoding utf8 $log; Write-Output $m }
"" | Out-File -Encoding utf8 $log
$dest = "C:\Users\muham\smi-winbox"
if (Test-Path $dest) {
  $bak = "C:\Users\muham\smi-winbox-backup-$(Get-Date -Format yyyyMMdd-HHmmss)"
  Move-Item $dest $bak
  L "BACKUP_OLD=$bak"
}
New-Item -ItemType Directory -Force $dest | Out-Null
tar -xzf "C:\Users\muham\smi-winbox-src.tgz" -C $dest
L "EXTRACTED=$(Test-Path $dest\app\Cargo.toml)"
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$env:CARGO_TERM_COLOR = "never"
Set-Location "$dest\app"
$sw = [System.Diagnostics.Stopwatch]::StartNew()
# Prioritas rendah agar tidak mengganggu Del
$p = Start-Process cargo -ArgumentList "build","--release" -NoNewWindow -PassThru -RedirectStandardOutput "$log.out" -RedirectStandardError "$log.err"
try { $p.PriorityClass = 'BelowNormal' } catch {}
$p.WaitForExit()
$sw.Stop()
L "BUILD_EXIT=$($p.ExitCode) BUILD_SECONDS=$([math]::Round($sw.Elapsed.TotalSeconds,1))"
Get-Content "$log.err" -Tail 15 -ErrorAction SilentlyContinue | ForEach-Object { L "ERR: $_" }
$exe = "$dest\app\target\release\smi-winbox.exe"
if (Test-Path $exe) {
  $h = Get-FileHash $exe -Algorithm SHA256
  L "EXE=$exe SIZE=$((Get-Item $exe).Length) SHA256=$($h.Hash)"
}
L "DONE"
