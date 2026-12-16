param([Parameter(Mandatory)][ValidateSet('Components','Setup')][string]$Stage)
$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($env:SIGNPATH_SIGNER)) { throw 'Configure the expected certificate subject' }
$names = if ($Stage -eq 'Components') {
    'look-at-the-hand.exe', 'Uninstall.exe'
} else {
    'look-at-the-hand-windows-setup-x86_64.exe'
}
$destination = if ($Stage -eq 'Components') { 'dist/components' } else { 'dist' }
foreach ($name in $names) {
    $file = "dist/signed-$Stage/$name"
    $signature = Get-AuthenticodeSignature -FilePath $file
    if ($signature.Status -ne 'Valid' -or !$signature.TimeStamperCertificate -or
        $signature.SignerCertificate.Subject -ne $env:SIGNPATH_SIGNER) {
        throw "Untrusted signer, signature or timestamp on $name"
    }
    Copy-Item $file $destination -Force
}
