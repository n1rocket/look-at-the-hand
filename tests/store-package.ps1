# Exercise the Store path with a deliberately fake identity. Never upload this package.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'CI only' }
$env:MSIX_NAME = 'Example.PackageValidation'
$env:MSIX_PUBLISHER = 'CN=00000000-0000-0000-0000-000000000000'
$env:MSIX_PUBLISHER_DISPLAY_NAME = 'Test & Validation'
try {
    ./scripts/package-msix.ps1 -Mode Store
    $archive = [System.IO.Compression.ZipFile]::OpenRead((Get-Item dist/msix-store/*.msix).FullName)
    try {
        $manifest = [xml]::new()
        $manifest.Load($archive.GetEntry('AppxManifest.xml').Open())
        $identity = $manifest.Package.Identity
        if ($identity.Name -ne $env:MSIX_NAME -or $identity.Publisher -ne $env:MSIX_PUBLISHER -or
            $manifest.Package.Properties.PublisherDisplayName -ne $env:MSIX_PUBLISHER_DISPLAY_NAME -or
            $archive.GetEntry('AppxSignature.p7x') -or ([version]$identity.Version).Major -lt 1 -or
            ([version]$identity.Version).Revision -ne 0) { throw 'Store identity or signature mismatch' }
    } finally { $archive.Dispose() }
} finally {
    if (Test-Path dist/msix-store) { Remove-Item dist/msix-store -Recurse -Force }
}
