# Run on a disposable Windows CI runner only.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Use an isolated Actions runner' }
$dir = Join-Path $env:LOCALAPPDATA 'Programs\Look the Hand'
$exe = Join-Path $dir 'look-the-hand.exe'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Look the Hand.lnk'
$setup = Start-Process dist/look-the-hand-windows-setup-x86_64.exe -ArgumentList '/S' -Wait -PassThru
if ($setup.ExitCode -ne 0 -or !(Test-Path $shortcut)) { throw 'Setup failed' }
if ((Get-FileHash $exe).Hash -ne (Get-FileHash target/release/look-the-hand.exe).Hash) { throw 'Binary mismatch' }
$first = Start-Process $exe -ArgumentList '--show' -PassThru
try {
    for ($i = 0; $i -lt 50; $i++) {
        $first.Refresh()
        if ($first.HasExited) { throw 'App did not start' }
        if ($first.MainWindowHandle -ne 0) { break }
        Start-Sleep -Milliseconds 250
    }
    if ($first.MainWindowHandle -eq 0) { throw 'No settings panel' }
    $second = Start-Process $exe -PassThru
    if (!$second.WaitForExit(6000) -or $second.ExitCode -ne 0) { throw 'Second instance did not exit' }
} finally {
    if (!$first.HasExited) { Stop-Process -Id $first.Id -Force; $first.WaitForExit() }
}
$uninstall = Start-Process (Join-Path $dir 'Uninstall.exe') -ArgumentList '/S' -Wait -PassThru
if ($uninstall.ExitCode -ne 0 -or (Test-Path $exe) -or (Test-Path $shortcut)) { throw 'Uninstall failed' }
