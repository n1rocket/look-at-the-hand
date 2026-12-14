# Run from the extracted Windows release. No admin rights or startup tasks.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$dest = Join-Path $env:LOCALAPPDATA 'Programs\Look the Hand'
$exe = Join-Path $root 'look-the-hand.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) {
    throw 'Extract the entire Windows release ZIP first.'
}
New-Item -ItemType Directory -Force -Path $dest | Out-Null
foreach ($file in 'look-the-hand.exe', 'LICENSE', 'THIRD-PARTY.txt', 'assets') {
    Copy-Item -LiteralPath (Join-Path $root $file) -Destination $dest -Recurse -Force
}
$programs = [Environment]::GetFolderPath('Programs')
$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $programs 'Look the Hand.lnk'))
$shortcut.TargetPath = Join-Path $dest 'look-the-hand.exe'
$shortcut.WorkingDirectory = $dest
$shortcut.Save()
Write-Output "Installed Look the Hand in $dest"
