# Run from the extracted Windows release. No admin rights or startup tasks.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$dest = Join-Path $env:LOCALAPPDATA 'Programs\Look at the Hand'
$exe = Join-Path $root 'look-at-the-hand.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) {
    throw 'Extract the entire Windows release ZIP first.'
}
New-Item -ItemType Directory -Force -Path $dest | Out-Null
foreach ($file in 'look-at-the-hand.exe', 'LICENSE', 'PRIVACY.md', 'SECURITY.md', 'THIRD-PARTY.txt', 'assets') {
    Copy-Item -LiteralPath (Join-Path $root $file) -Destination $dest -Recurse -Force
}
$programs = [Environment]::GetFolderPath('Programs')
$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $programs 'Look at the Hand.lnk'))
$shortcut.TargetPath = Join-Path $dest 'look-at-the-hand.exe'
$shortcut.WorkingDirectory = $dest
$shortcut.Save()
Write-Output "Installed Look at the Hand in $dest"
