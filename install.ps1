# Installs the release build and creates the desktop and startup shortcuts.
$ErrorActionPreference='Stop'
$dir="$env:LOCALAPPDATA\FocusAwake"; $exe="$dir\FocusAwake.exe"
New-Item -ItemType Directory -Force $dir | Out-Null
Get-Process FocusAwake -ea 0 | ? { $_.Path -eq $exe -or $_.Path -like "$PSScriptRoot*" } | % { Stop-Process -Id $_.Id -Force; $_.WaitForExit() }
if((Test-Path $exe) -and (Get-Item $exe).Length -eq 17920){ Move-Item $exe "$dir\FocusAwake-2.0-old.exe" -Force }
Copy-Item "$PSScriptRoot\target\release\FocusAwake.exe" $exe -Force
$sh=New-Object -ComObject WScript.Shell
function Link($path,$arg){ $l=$sh.CreateShortcut($path); $l.TargetPath=$exe; $l.Arguments=$arg; $l.WorkingDirectory=$dir; $l.IconLocation="$exe,0"; $l.WindowStyle=1; $l.Description='Focus Awake'; $l.Save() }
Link "$([Environment]::GetFolderPath('Desktop'))\Focus Awake.lnk" ''
Link "$dir\startup.lnk" '--hidden'
Copy-Item "$dir\startup.lnk" "$([Environment]::GetFolderPath('Startup'))\FocusAwake.lnk" -Force
'installed'
