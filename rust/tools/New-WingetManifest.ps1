<#
.SYNOPSIS
Generate and validate the winget manifest for a published release.
.EXAMPLE
pwsh -File rust/tools/New-WingetManifest.ps1 -Version 0.17.0 -OutputDirectory .\winget
.NOTES
Downloads the MSI of the release tag, checks it against SHA256SUMS and reads
the product code from it: WiX creates a new one for every build. Nothing is
installed or submitted.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [Parameter(Mandatory)][string]$OutputDirectory
)
$ErrorActionPreference = 'Stop'
$id = 'GredesCerber.ClaudeMascot'
$schema = '1.28.0'
$repo = 'https://github.com/GredesCerber/claude-mascot'
$tag = "rust-v$Version"
$name = "claude-mascot-$Version-x64.msi"
$url = "$repo/releases/download/$tag/$name"

$temp = Join-Path ([IO.Path]::GetTempPath()) "claude-mascot-winget-$([guid]::NewGuid())"
New-Item -ItemType Directory -Path $temp | Out-Null
try {
    $msi = Join-Path $temp $name
    $sums = Join-Path $temp 'SHA256SUMS'
    try {
        Invoke-WebRequest -Uri $url -OutFile $msi
        Invoke-WebRequest -Uri "$repo/releases/download/$tag/SHA256SUMS" -OutFile $sums
    }
    catch { throw "Cannot download $name from release $tag" }
    $hash = (Get-FileHash -LiteralPath $msi -Algorithm SHA256).Hash
    $pattern = "^([0-9a-fA-F]{64})\s+\*?$([regex]::Escape($name))$"
    $line = Get-Content -LiteralPath $sums | Where-Object { $_ -match $pattern }
    if (!$line -or ($line -split '\s+')[0] -ne $hash) { throw "$name does not match SHA256SUMS" }

    $installer = New-Object -ComObject WindowsInstaller.Installer
    $database = $installer.OpenDatabase($msi, 0)
    $property = {
        param($key)
        $view = $database.OpenView("SELECT ``Value`` FROM ``Property`` WHERE ``Property``='$key'")
        $null = $view.Execute()
        $record = $view.Fetch()
        if (!$record) { throw "The MSI has no $key" }
        $value = [string]$record.StringData(1)
        $null = $view.Close()
        $value
    }
    $productCode = & $property 'ProductCode'
    $upgradeCode = & $property 'UpgradeCode'
    $displayName = & $property 'ProductName'
    $publisher = & $property 'Manufacturer'
    if ((& $property 'ProductVersion') -ne $Version) { throw 'The MSI has a different version' }
}
finally {
    # Release the COM handles, or Windows keeps the MSI locked.
    $database = $null
    $installer = $null
    [GC]::Collect()
    [GC]::WaitForPendingFinalizers()
    Remove-Item -LiteralPath $temp -Recurse -Force
}

$manifestDirectory = Join-Path $OutputDirectory "manifests/g/GredesCerber/ClaudeMascot/$Version"
New-Item -ItemType Directory -Path $manifestDirectory -Force | Out-Null
function Write-Manifest([string]$File, [string]$Type, [string]$Body) {
    $text = @"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.$Type.$schema.schema.json
PackageIdentifier: $id
PackageVersion: $Version
$Body
ManifestType: $Type
ManifestVersion: $schema
"@
    $path = Join-Path $manifestDirectory $File
    [IO.File]::WriteAllText($path, ($text -replace "`r`n", "`n") + "`n")
}

Write-Manifest "$id.yaml" 'version' 'DefaultLocale: en-US'
# No Scope: the MSI installs per user, but Windows lists it under HKLM, so winget sees
# it as machine-wide. A declared user scope would then block `winget upgrade`.
Write-Manifest "$id.installer.yaml" 'installer' @"
MinimumOSVersion: 10.0.10240.0
InstallerType: wix
UpgradeBehavior: install
RequireExplicitUpgrade: true
Installers:
- Architecture: x64
  InstallerUrl: $url
  InstallerSha256: $hash
  ProductCode: '$productCode'
  AppsAndFeaturesEntries:
  - DisplayName: $displayName
    Publisher: $publisher
    ProductCode: '$productCode'
    UpgradeCode: '$upgradeCode'
"@
Write-Manifest "$id.locale.en-US.yaml" 'defaultLocale' @"
PackageLocale: en-US
Publisher: $publisher
PublisherUrl: https://github.com/GredesCerber
PublisherSupportUrl: $repo/issues
PackageName: $displayName
PackageUrl: $repo
License: MIT
LicenseUrl: $repo/blob/main/LICENSE
ShortDescription: Pixel desktop pets that walk, climb windows and play together. Unofficial community project.
Description: |-
  Up to eight animated pixel pets for Windows 10 and 11. They walk along the taskbar, climb
  window edges, chase the cursor, play together and run dozens of animated activities.
  An unofficial community project, not affiliated with or endorsed by Anthropic.
Tags:
- desktop-pet
- mascot
- pixel-art
- rust
ReleaseNotesUrl: $repo/releases/tag/$tag
"@

$report = winget validate --manifest $manifestDirectory --disable-interactivity
$status = $LASTEXITCODE
$report | Write-Host
# A winget older than the schema only warns that it does not know the header URL
# (0x8A150028, validation warning). Any other warning still fails.
$others = $report | Where-Object { $_ -match 'Manifest (Warning|Error)' -and $_ -notmatch 'schema header URL' }
if ($status -ne 0 -and ($status -ne -1978335192 -or $others)) { throw "winget validate failed ($status)" }
# Accepted: do not leave the warning code behind for the caller.
$global:LASTEXITCODE = 0
Write-Output $manifestDirectory
