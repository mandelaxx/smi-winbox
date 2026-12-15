$ErrorActionPreference = 'Continue'
Write-Output "HOST=$env:COMPUTERNAME USER=$env:USERNAME"
Write-Output "RUSTUP_HOME=$env:RUSTUP_HOME CARGO_HOME=$env:CARGO_HOME"
foreach ($p in @("$env:USERPROFILE\.cargo\bin\rustup.exe","$env:USERPROFILE\.cargo\bin\cargo.exe","$env:USERPROFILE\.cargo\bin\rustc.exe")) {
  Write-Output "$p EXISTS=$(Test-Path $p)"
}
if (Test-Path "$env:USERPROFILE\.cargo\bin\rustup.exe") {
  & "$env:USERPROFILE\.cargo\bin\rustup.exe" show 2>&1 | ForEach-Object { Write-Output $_ }
  & "$env:USERPROFILE\.cargo\bin\rustup.exe" toolchain list 2>&1 | ForEach-Object { Write-Output "TOOLCHAIN: $_" }
}
if (Test-Path "$env:USERPROFILE\.rustup") {
  Get-ChildItem "$env:USERPROFILE\.rustup\toolchains" -ErrorAction SilentlyContinue | ForEach-Object { Write-Output "TCDIR: $($_.Name)" }
}
$os = Get-CimInstance Win32_OperatingSystem
Write-Output "OS=$($os.Caption) $($os.Version)"
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
Write-Output "CPU=$($cpu.Name) CORES=$($cpu.NumberOfCores) THREADS=$($cpu.NumberOfLogicalProcessors)"
Write-Output "FREE_RAM_GB=$([math]::Round($os.FreePhysicalMemory/1MB,1))"
Get-PSDrive C | ForEach-Object { Write-Output "DISK_C_FREE_GB=$([math]::Round($_.Free/1GB,1))" }
