param(
    [Parameter(Mandatory = $true)][string]$FilePath,
    [string]$ConfigPath,
    [switch]$VerifyOnly,
    [string]$ExpectedPublisher
)
$ErrorActionPreference = 'Stop'

function Assert-Signature([string]$Target, [string]$Publisher) {
    $signature = Get-AuthenticodeSignature -LiteralPath $Target
    if ($signature.Status -ne 'Valid') { throw "Authenticode verification failed: $($signature.Status)" }
    $actualPublisher = $signature.SignerCertificate.GetNameInfo([Security.Cryptography.X509Certificates.X509NameType]::SimpleName, $false)
    if (-not [string]::Equals($actualPublisher, $Publisher, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'The verified certificate publisher does not match the configured publisher.'
    }
    if (-not $signature.TimeStamperCertificate) { throw 'A trusted timestamp is required.' }
}

$target = (Resolve-Path -LiteralPath $FilePath).Path
if ([IO.Path]::GetExtension($target) -ne '.exe') { throw 'Only release executables can be signed with this helper.' }
if ($VerifyOnly) {
    if ([string]::IsNullOrWhiteSpace($ExpectedPublisher)) { throw 'ExpectedPublisher is required for verification.' }
    Assert-Signature $target $ExpectedPublisher
    Write-Output 'Verified publisher, Authenticode signature, and timestamp.'
    exit 0
}
if (-not $ConfigPath) { throw 'A signing configuration is required; signing is never silently skipped.' }
$configFile = (Resolve-Path -LiteralPath $ConfigPath).Path
$config = Get-Content -LiteralPath $configFile -Raw | ConvertFrom-Json
if ([string]::IsNullOrWhiteSpace($config.expectedPublisher)) { throw 'Set the verified legal publisher name in the signing configuration.' }
$tool = $config.signtoolPath
if (-not $tool -or -not (Test-Path -LiteralPath $tool -PathType Leaf)) { throw 'Set signtoolPath to the x64 Windows SDK SignTool executable.' }
$toolSignature = Get-AuthenticodeSignature -LiteralPath $tool
if ($toolSignature.Status -ne 'Valid' -or $toolSignature.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') { throw 'SignTool must have a valid Microsoft signature.' }
$signArguments = @('sign', '/fd', 'SHA256', '/tr', 'http://timestamp.acs.microsoft.com', '/td', 'SHA256', '/d', '3DRC Meetily', '/du', 'https://github.com/ReidTPowell/3drc-meetily')
if ($config.mode -eq 'artifact-signing') {
    if (-not $config.signingClientDll -or -not (Test-Path -LiteralPath $config.signingClientDll -PathType Leaf)) { throw 'Install the Microsoft Artifact Signing client and set signingClientDll.' }
    $clientSignature = Get-AuthenticodeSignature -LiteralPath $config.signingClientDll
    if ($clientSignature.Status -ne 'Valid' -or $clientSignature.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') { throw 'The Artifact Signing client DLL must have a valid Microsoft signature.' }
    if (-not $config.metadataPath) { throw 'Set metadataPath to your Artifact Signing account metadata JSON.' }
    $metadataFile = (Resolve-Path -LiteralPath $config.metadataPath).Path
    $metadata = Get-Content -LiteralPath $metadataFile -Raw | ConvertFrom-Json
    $endpoint = $null
    if (-not [Uri]::TryCreate($metadata.Endpoint, [UriKind]::Absolute, [ref]$endpoint) -or $endpoint.Scheme -ne 'https' -or $endpoint.Host -notmatch '^[a-z0-9-]+\.codesigning\.azure\.net$' -or $endpoint.UserInfo -or $endpoint.Query -or $endpoint.Fragment) { throw 'Use the HTTPS signing endpoint supplied by your Azure account.' }
    if (-not $metadata.CodeSigningAccountName -or -not $metadata.CertificateProfileName) { throw 'Complete identity validation and set the signing account and Public Trust certificate profile names.' }
    $signArguments += @('/dlib', $config.signingClientDll, '/dmdf', $metadataFile)
} elseif ($config.mode -eq 'certificate-store') {
    $thumbprint = ([string]$config.certificateThumbprint).Replace(' ', '')
    if ($thumbprint -notmatch '^[A-Fa-f0-9]{40}$') { throw 'Set an exact code-signing certificate thumbprint.' }
    $certificate = Get-Item -LiteralPath "Cert:\CurrentUser\My\$thumbprint" -ErrorAction Stop
    if (-not $certificate.HasPrivateKey -or $certificate.NotAfter -le (Get-Date)) { throw 'An unexpired signing certificate with access to its private key is required.' }
    $publisher = $certificate.GetNameInfo([Security.Cryptography.X509Certificates.X509NameType]::SimpleName, $false)
    if (-not [string]::Equals($publisher, $config.expectedPublisher, [StringComparison]::OrdinalIgnoreCase)) { throw 'The certificate publisher does not match the configured verified publisher.' }
    if (-not ($certificate.EnhancedKeyUsageList | Where-Object { $_.ObjectId -eq '1.3.6.1.5.5.7.3.3' })) { throw 'The certificate is not enabled for code signing.' }
    $signArguments += @('/s', 'My', '/sha1', $thumbprint)
} else { throw 'Signing mode must be artifact-signing or certificate-store.' }

# No PFX password or private key is read, exported, passed on a command line, or copied into the installer.
& $tool @signArguments $target
if ($LASTEXITCODE -ne 0) { throw "SignTool failed with exit code $LASTEXITCODE." }
Assert-Signature $target $config.expectedPublisher
& $tool verify /pa /all $target
if ($LASTEXITCODE -ne 0) { throw 'The signed executable did not pass Windows Authenticode policy verification.' }
Write-Output 'Signed and verified the release executable.'
