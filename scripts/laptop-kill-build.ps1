Get-Process cargo,rustc -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep 2
Write-Output "REMAINING=$((Get-Process cargo,rustc -ErrorAction SilentlyContinue | Measure-Object).Count)"
