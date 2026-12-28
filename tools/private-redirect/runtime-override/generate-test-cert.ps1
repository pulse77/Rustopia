<#
Makes a throwaway self-signed leaf certificate for the runtime-override prototype's mock
login page. No certificate authority, nothing installed to any Windows certificate store,
nothing added to the hosts file. The certificate and its key live only under -OutDir.

Prints the certificate's base64 SPKI pin (for --ignore-certificate-errors-spki-list) and
the PFX path (for the Python HTTPS listener).
#>
param(
    [string]$OutDir = (Join-Path $PSScriptRoot 'out'),
    [string[]]$SubjectAltNameIPs = @('127.0.0.1')
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $OutDir | Out-Null

$pfxPath = Join-Path $OutDir 'mock-login.pfx'
$certPath = Join-Path $OutDir 'mock-login.crt.pem'
$keyPath = Join-Path $OutDir 'mock-login.key.pem'
$pfxPasswordPath = Join-Path $OutDir 'mock-login.pfx.password.txt'

# CurrentUser\My keeps the private key out of any trust store; it is never imported
# anywhere else and this script never calls Import-Certificate.
$old = Get-ChildItem Cert:\CurrentUser\My | Where-Object { $_.Subject -eq 'CN=Growtopia Runtime Override Mock Login' }
$old | Remove-Item -Force -ErrorAction SilentlyContinue

$textExt = @('2.5.29.17={text}' + (($SubjectAltNameIPs | ForEach-Object { "ipaddress=$_" }) -join '&'))
$leaf = New-SelfSignedCertificate -Subject 'CN=Growtopia Runtime Override Mock Login' `
    -CertStoreLocation Cert:\CurrentUser\My -KeyExportPolicy Exportable `
    -KeyAlgorithm RSA -KeyLength 2048 -HashAlgorithm SHA256 -NotAfter (Get-Date).AddDays(30) `
    -TextExtension $textExt

$pfxPass = -join ((48..57) + (97..122) | Get-Random -Count 24 | ForEach-Object { [char]$_ })
Export-PfxCertificate -Cert $leaf -FilePath $pfxPath -Password (ConvertTo-SecureString $pfxPass -AsPlainText -Force) | Out-Null
Set-Content -Path $pfxPasswordPath -Value $pfxPass -Encoding ascii

# PEM copies for the Python listener (ssl.SSLContext wants PEM, not PFX).
$certDer = $leaf.Export('Cert')
$certB64 = [Convert]::ToBase64String($certDer, 'InsertLineBreaks')
Set-Content -Path $certPath -Encoding ascii -Value @("-----BEGIN CERTIFICATE-----", $certB64, "-----END CERTIFICATE-----")

# Export the private key as PKCS#8 PEM via openssl (already a project dependency; see
# tools/private-redirect/README.md's cert tooling and scripts/privacy/README.md).
# Piping openssl-to-openssl through PowerShell's text pipeline corrupts binary output
# (observed: a correct value from the same commands run under bash came out mangled
# here), so the key export goes through a file, never a PowerShell pipe of raw bytes.
openssl pkcs12 -in $pfxPath -nocerts -nodes -passin "pass:$pfxPass" -out $keyPath 2>$null

# SPKI pin: SHA-256 of the certificate's SubjectPublicKeyInfo, base64-encoded. PowerShell
# 5.1's RSA provider lacks ExportSubjectPublicKeyInfo, and chaining openssl-to-openssl
# through a PowerShell pipe corrupts the intermediate binary (observed directly: the
# same commands produced the right answer under bash but a mangled one here) -- each
# openssl step writes to a temp file instead.
$spkiPubPem = Join-Path $OutDir 'mock-login.pubkey.pem.tmp'
$spkiPubDer = Join-Path $OutDir 'mock-login.pubkey.der.tmp'
$spkiDigest = Join-Path $OutDir 'mock-login.spki.sha256.tmp'
openssl x509 -in $certPath -pubkey -noout -out $spkiPubPem
openssl pkey -pubin -in $spkiPubPem -outform der -out $spkiPubDer
openssl dgst -sha256 -binary -out $spkiDigest $spkiPubDer
$spki = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes($spkiDigest))
Remove-Item $spkiPubPem, $spkiPubDer, $spkiDigest -Force -ErrorAction SilentlyContinue

Remove-Item "Cert:\CurrentUser\My\$($leaf.Thumbprint)" -DeleteKey -Force

Write-Output "Leaf certificate: $certPath"
Write-Output "Leaf private key: $keyPath"
Write-Output "PFX (for reference only, not required by mock_login_page.py): $pfxPath"
Write-Output "SPKI pin (pass to launch-real-client.ps1 -SpkiPin): $spki"
