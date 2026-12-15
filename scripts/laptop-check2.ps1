$ErrorActionPreference = 'Continue'
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
cargo --version 2>&1 | ForEach-Object { Write-Output $_ }
rustc --version 2>&1 | ForEach-Object { Write-Output $_ }
rustup component list --installed 2>&1 | ForEach-Object { Write-Output "COMP: $_" }
foreach ($p in @("C:\Program Files\Microsoft Visual Studio","C:\Program Files (x86)\Microsoft Visual Studio","C:\Program Files (x86)\Windows Kits\10")) {
  Write-Output "$p EXISTS=$(Test-Path $p)"
}
Get-ChildItem "C:\Program Files (x86)\Microsoft Visual Studio" -Recurse -Filter link.exe -ErrorAction SilentlyContinue | Select-Object -First 3 | ForEach-Object { Write-Output "LINK: $($_.FullName)" }
where.exe cl 2>&1 | ForEach-Object { Write-Output "CL: $_" }
where.exe gcc 2>&1 | ForEach-Object { Write-Output "GCC: $_" }
