# Run on a disposable Windows CI runner only.
param([switch]$Repacked)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Use an isolated Actions runner' }
$dir = Join-Path $env:LOCALAPPDATA 'Programs\Look at the Hand'
$exe = Join-Path $dir 'look-at-the-hand.exe'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Look at the Hand.lnk'
$setup = Start-Process dist/look-at-the-hand-windows-setup-x86_64.exe -ArgumentList '/S' -Wait -PassThru
if ($setup.ExitCode -ne 0 -or !(Test-Path $shortcut)) { throw 'Setup failed' }
$expected = if ($Repacked) { 'dist/components/look-at-the-hand.exe' } else { 'target/release/look-at-the-hand.exe' }
if ((Get-FileHash $exe).Hash -ne (Get-FileHash $expected).Hash) { throw 'Binary mismatch' }
if ($Repacked -and (Get-FileHash (Join-Path $dir 'Uninstall.exe')).Hash -ne (Get-FileHash dist/components/Uninstall.exe).Hash) {
    throw 'Embedded uninstaller mismatch'
}
$target = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut).TargetPath
if ($target -ne $exe) { throw 'Start menu target mismatch' }
if ((Get-Item $exe).VersionInfo.ProductName -ne 'Look at the Hand') { throw 'Wrong product name' }
$imports = & llvm-readobj --coff-imports $exe
if ($LASTEXITCODE -ne 0 -or !($imports -match 'KERNEL32.dll') -or ($imports -match 'VCRUNTIME\d+.*\.dll')) {
    throw 'Expected a self-contained executable without a separate Visual C++ runtime'
}
$first = Start-Process $exe -ArgumentList '--show' -PassThru
try {
    for ($i = 0; $i -lt 50; $i++) {
        $first.Refresh()
        if ($first.HasExited) { throw 'App did not start' }
        if ($first.MainWindowHandle -ne 0) { break }
        Start-Sleep -Milliseconds 250
    }
    if ($first.MainWindowHandle -eq 0) { throw 'No settings panel' }
    if ($first.MainWindowTitle -ne 'Look at the Hand') { throw 'Incorrect window title' }
    $second = Start-Process $exe -PassThru
    if (!$second.WaitForExit(6000) -or $second.ExitCode -ne 0) { throw 'Second instance did not exit' }
} finally {
    if (!$first.HasExited) { Stop-Process -Id $first.Id -Force; $first.WaitForExit() }
}
$uninstall = Start-Process (Join-Path $dir 'Uninstall.exe') -ArgumentList '/S' -Wait -PassThru
if ($uninstall.ExitCode -ne 0 -or (Test-Path $exe) -or (Test-Path $shortcut)) { throw 'Uninstall failed' }
