# Fills in the version and the checksum of a published release, and checks the result. Sends nothing.
#   .\packaging\winget\fill.ps1 -Version 0.4.0 -Installer "$HOME\Downloads\ControlCenter-0.4.0-setup.exe"
param(
  [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
  # The file downloaded from the release page, not one built here: only that has the right checksum.
  [Parameter(Mandatory)][string]$Installer
)
$ErrorActionPreference = 'Stop'

if ((Split-Path $Installer -Leaf) -ne "ControlCenter-$Version-setup.exe") { throw "This is not the installer of ${Version}: $Installer" }
$signer = (Get-AuthenticodeSignature -LiteralPath $Installer).SignerCertificate
$ours = New-Object Security.Cryptography.X509Certificates.X509Certificate2 (Resolve-Path "$PSScriptRoot\..\..\signing\ControlCenter.cer").Path
if (-not $signer -or $signer.Thumbprint -ne $ours.Thumbprint) { throw 'The installer is not signed with the certificate of this project' }
$sha256 = (Get-FileHash -LiteralPath $Installer -Algorithm SHA256).Hash

# The folders that winget-pkgs wants. "out" is not in git.
$folder = "$PSScriptRoot\out\manifests\p\prasanna4149\ControlCenter\$Version"
if (Test-Path -LiteralPath $folder) { throw "Output folder already exists; leave it untouched: $folder" }
New-Item -ItemType Directory -Force $folder | Out-Null
$plain = New-Object Text.UTF8Encoding $false
Get-ChildItem $PSScriptRoot -Filter *.yaml | ForEach-Object {
  $text = [IO.File]::ReadAllText($_.FullName).Replace('{version}', $Version).Replace('{sha256}', $sha256)
  [IO.File]::WriteAllText("$folder\$($_.Name)", $text, $plain)
}
"SHA256: $sha256"
winget validate --manifest $folder
if ($LASTEXITCODE) { throw 'winget does not accept the manifest' }
"Ready: $folder"
