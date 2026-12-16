# Windows PowerShell 5.1 has the native Appx module on Windows Server.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Only run on a disposable GitHub-hosted Windows runner'
}
$msix = (Get-Item dist/msix-test/*.msix).FullName
$cer = (Get-Item dist/msix-test/*.cer).FullName
$testCert = [System.Security.Cryptography.X509Certificates.X509Certificate2]::new($cer)
if ($testCert.HasPrivateKey -or $testCert.Subject -ne 'CN=Look at the Hand Private Test') {
    throw 'Unexpected test certificate'
}
$thumbprint = $testCert.Thumbprint
if (Test-Path "Cert:\CurrentUser\My\$thumbprint") { throw 'Signing key was not removed' }
$name = 'LookAtTheHand.Preview'
if (Get-AppxPackage -Name $name) { throw 'Preview already installed' }
$store = 'Cert:\LocalMachine\TrustedPeople'
if (Test-Path "$store\$thumbprint") { throw 'Certificate already trusted' }
try {
    Import-Certificate -FilePath $cer -CertStoreLocation $store | Out-Null
    $signature = Get-AuthenticodeSignature -FilePath $msix
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Thumbprint -ne $thumbprint) {
        throw "Unexpected MSIX signature: $($signature.StatusMessage)"
    }
    Add-AppxPackage -Path $msix
    $installed = Get-AppxPackage -Name $name
    if (!$installed -or $installed.Status -ne 'Ok' -or $installed.Architecture -ne 'X64') {
        throw 'Appx registration failed'
    }
    $binary = Join-Path $installed.InstallLocation 'look-at-the-hand.exe'
    if ((Get-FileHash $binary).Hash -ne (Get-FileHash target/release/look-at-the-hand.exe).Hash) {
        throw 'Installed binary mismatch'
    }
    $task = (Get-AppxPackageManifest $installed).Package.Applications.Application.Extensions.Extension.StartupTask
    if ($task.TaskId -ne 'LookAtTheHandStartup' -or $task.Enabled -ne 'false') {
        throw 'Startup task must be registered and initially off'
    }
    Write-Host "Verified installed package $($installed.PackageFullName)"
} finally {
    try {
        Get-AppxPackage -Name $name | Remove-AppxPackage
    } finally {
        Remove-Item "$store\$thumbprint" -Force
    }
}
if ((Get-AppxPackage -Name $name) -or (Test-Path "$store\$thumbprint")) {
    throw 'Test package or temporary trust remains'
}
