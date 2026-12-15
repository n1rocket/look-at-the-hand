$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$version = (cargo metadata --locked --format-version 1 --no-deps | ConvertFrom-Json).packages[0].version
if ($LASTEXITCODE -ne 0) { throw 'Cannot read Cargo package version' }
New-Item -ItemType Directory -Path dist/bundle/assets, dist/bundle/scripts -Force | Out-Null
Copy-Item -Path target/release/look-at-the-hand.exe, LICENSE, README.md, docs -Destination dist/bundle -Recurse -Force
Copy-Item -Path assets/icon.svg, assets/Inter-LICENSE.txt, assets/Slint-LICENSE.md -Destination dist/bundle/assets -Force
Copy-Item -Path scripts/install-windows.ps1 -Destination dist/bundle/scripts -Force
python scripts/notices.py > dist/bundle/THIRD-PARTY.txt
if ($LASTEXITCODE -ne 0) { throw 'Cannot generate third-party notices' }
Compress-Archive -Path dist/bundle/* -DestinationPath dist/look-at-the-hand-windows-x86_64.zip -Force
$compiler = Join-Path $env:ProgramFiles "NSIS\makensis.exe"
if (!(Test-Path $compiler)) { $compiler = Join-Path ${env:ProgramFiles(x86)} "NSIS\makensis.exe" }
if (!(Test-Path $compiler)) { $compiler = (Get-Command makensis.exe).Source }
& $compiler "/DVERSION=$version" scripts/windows.nsi
if ($LASTEXITCODE -ne 0) { throw 'NSIS packaging failed' }
