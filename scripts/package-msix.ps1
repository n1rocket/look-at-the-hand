# Windows SDK and PowerShell 7. The test key exists only during this invocation.
[CmdletBinding()]
param([ValidateSet('Test','Store')][string]$Mode = 'Test')
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
[xml]$manifest = Get-Content scripts/msix/AppxManifest.xml -Raw
$package = $manifest.Package
if ($Mode -eq 'Store') {
    if ($env:MSIX_NAME -notmatch '^[A-Za-z0-9.-]{3,50}$' -or
        $env:MSIX_NAME -eq $package.Identity.Name -or
        $env:MSIX_PUBLISHER -notmatch '^CN=.+$' -or
        $env:MSIX_PUBLISHER -eq $package.Identity.Publisher -or
        [string]::IsNullOrWhiteSpace($env:MSIX_PUBLISHER_DISPLAY_NAME)) {
        throw 'Set all three Partner Center values. See docs/windows-store.md.'
    }
    $package.Identity.Name = $env:MSIX_NAME
    $package.Identity.Publisher = $env:MSIX_PUBLISHER
    $package.Properties.PublisherDisplayName = $env:MSIX_PUBLISHER_DISPLAY_NAME
}
$metadata = cargo metadata --format-version 1 --locked --no-deps | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Could not read the package version' }
$version = $metadata.packages[0].version
if ($version -notmatch '^(\d+)\.(\d+)\.(\d+)$') { throw 'Expected a stable three-part version' }
# The Store requires a nonzero major number and reserves the final component.
$numbers = @(([int]$Matches[1] + 1), [int]$Matches[2], [int]$Matches[3], 0)
if (($numbers | Measure-Object -Maximum).Maximum -gt 65535) { throw 'Version exceeds MSIX limits' }
$package.Identity.Version = $numbers -join '.'

$kits = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows Kits\Installed Roots').KitsRoot10
$sdk = Get-ChildItem (Join-Path $kits 'bin') -Directory -Filter '10.*' |
    Sort-Object { [version]$_.Name } -Descending |
    ForEach-Object { Join-Path $_.FullName 'x64' } |
    Where-Object { (Test-Path "$_\makeappx.exe") -and (Test-Path "$_\signtool.exe") } |
    Select-Object -First 1
if (!$sdk) { throw 'Install Windows SDK packaging and signing tools' }

$channel = $Mode.ToLowerInvariant()
$out = New-Item -ItemType Directory -Force -Path "dist/msix-$channel"
$base = Join-Path $out.FullName "look-at-the-hand-$version-windows-x64-$channel"
$work = New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))
try {
    $payload = New-Item -ItemType Directory -Path "$work/payload"
    $manifest.Save("$payload/AppxManifest.xml")
    cargo run --release --locked --example icons -- "$payload/Assets"
    if ($LASTEXITCODE -ne 0) { throw 'Cannot render MSIX icons' }
    Copy-Item target/release/look-at-the-hand.exe, LICENSE, PRIVACY.md, SECURITY.md -Destination $payload
    Copy-Item assets/Slint-LICENSE.md, assets/Inter-LICENSE.txt -Destination "$payload/Assets"
    python scripts/notices.py > "$payload/THIRD-PARTY.txt"
    if ($LASTEXITCODE -ne 0) { throw 'Cannot generate third-party notices' }
    & "$sdk/makeappx.exe" pack /o /h SHA256 /d $payload.FullName /p "$work/build.msix"
    if ($LASTEXITCODE -ne 0) { throw 'MSIX validation or packaging failed' }

    $files = @("$base.msix")
    if ($Mode -eq 'Test') {
        $cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject $package.Identity.Publisher `
            -CertStoreLocation Cert:\CurrentUser\My -KeyExportPolicy NonExportable `
            -KeyAlgorithm RSA -KeyLength 2048 -HashAlgorithm SHA256 -NotAfter (Get-Date).AddDays(90)
        try {
            & "$sdk/signtool.exe" sign /fd SHA256 /sha1 $cert.Thumbprint "$work/build.msix"
            if ($LASTEXITCODE -ne 0) { throw 'Test package signing failed' }
            Export-Certificate -Cert $cert -FilePath "$base.cer" -Type CERT | Out-Null
            $files += "$base.cer"
        } finally {
            Remove-Item "Cert:\CurrentUser\My\$($cert.Thumbprint)" -DeleteKey -Force
        }
    }
    & "$sdk/makeappx.exe" unpack /p "$work/build.msix" /d "$work/check" /o
    if ($LASTEXITCODE -ne 0) { throw 'Cannot unpack MSIX for verification' }
    foreach ($file in Get-ChildItem $payload -Recurse -File) {
        $relative = [IO.Path]::GetRelativePath($payload.FullName, $file.FullName)
        if ((Get-FileHash $file.FullName).Hash -ne (Get-FileHash "$work/check/$relative").Hash) {
            throw "MSIX payload mismatch for $relative"
        }
    }
    if ((Test-Path "$work/check/AppxSignature.p7x") -ne ($Mode -eq 'Test')) {
        throw "Unexpected signature state in $Mode MSIX"
    }
    Move-Item "$work/build.msix" "$base.msix" -Force
    $files | ForEach-Object {
        "$((Get-FileHash $_).Hash.ToLowerInvariant())  $([IO.Path]::GetFileName($_))"
    } | Set-Content "$out/SHA256SUMS" -Encoding ascii
    Write-Host "$Mode MSIX $($package.Identity.Version) for $($package.Identity.Name)"
    Get-Content "$out/SHA256SUMS"
} finally {
    Remove-Item -LiteralPath $work.FullName -Recurse -Force
}
