param([ValidateSet('Standard', 'Export', 'Import')][string]$Stage = 'Standard')
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$version = (cargo metadata --locked --format-version 1 --no-deps | ConvertFrom-Json).packages[0].version
if ($LASTEXITCODE -ne 0) { throw 'Cannot read Cargo package version' }
New-Item -ItemType Directory -Path dist/bundle/assets, dist/bundle/scripts -Force | Out-Null
$binary = 'target/release/look-at-the-hand.exe'
$options = @("/DVERSION=$version")
if ($Stage -eq 'Export') {
    New-Item -ItemType Directory -Path dist/components -Force | Out-Null
    Copy-Item $binary dist/components -Force
    $options += "/DEXPORT_UNINSTALLER=$PWD\dist\components\Uninstall.exe"
} elseif ($Stage -eq 'Import') {
    $binary = 'dist/components/look-at-the-hand.exe'
    $options += '/DIMPORT_UNINSTALLER'
}
Copy-Item -Path $binary, LICENSE, README.md, PRIVACY.md, SECURITY.md, docs -Destination dist/bundle -Recurse -Force
Copy-Item -Path assets/icon.svg, assets/Inter-LICENSE.txt, assets/Slint-LICENSE.md -Destination dist/bundle/assets -Force
Copy-Item -Path scripts/install-windows.ps1 -Destination dist/bundle/scripts -Force
python scripts/notices.py > dist/bundle/THIRD-PARTY.txt
if ($LASTEXITCODE -ne 0) { throw 'Cannot generate third-party notices' }
Compress-Archive -Path dist/bundle/* -DestinationPath dist/look-at-the-hand-windows-x86_64.zip -Force
$compiler = Join-Path $env:ProgramFiles "NSIS\makensis.exe"
if (!(Test-Path $compiler)) { $compiler = Join-Path ${env:ProgramFiles(x86)} "NSIS\makensis.exe" }
if (!(Test-Path $compiler)) { $compiler = (Get-Command makensis.exe).Source }
& $compiler @options scripts/windows.nsi
if ($LASTEXITCODE -ne 0) { throw 'NSIS packaging failed' }
if ($Stage -eq 'Export' -and !(Test-Path dist/components/Uninstall.exe)) { throw 'Uninstaller export failed' }
