$ErrorActionPreference='Continue'
Write-Output "---LOG---"
Get-Content "C:\Users\muham\smi-winbox-build.log" -ErrorAction SilentlyContinue
Write-Output "---ERR TAIL---"
Get-Content "C:\Users\muham\smi-winbox-build.log.err" -Tail 8 -ErrorAction SilentlyContinue
Write-Output "---CARGO PROC---"
Get-Process cargo,rustc -ErrorAction SilentlyContinue | ForEach-Object { Write-Output "$($_.ProcessName) pid=$($_.Id) cpu=$([math]::Round($_.CPU,1))" }
