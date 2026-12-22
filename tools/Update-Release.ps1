# Universal GPU Unlock - Get the newest version and start its setup
# Author: BrightRaider
# SPDX-License-Identifier: GPL-2.0-only
#
# Downloads the newest release from GitHub, checks it and puts it into its own new folder next to
# this one. This folder and the unlock on this PC stay as they are until the new setup changes them.

[CmdletBinding()]
param([switch]$FunctionsOnly)

# All texts are in Setup-AdaUnlock.ps1 (English, German, Chinese).
. (Join-Path $PSScriptRoot 'Setup-AdaUnlock.ps1') -LoadOnly
. (Join-Path $PSScriptRoot 'Deploy-UsbCommon.ps1')

$GuReleaseApi = 'https://api.github.com/repos/BrightRaider/universal-gpu-unlock/releases/latest'
$GuReleaseFiles = 'https://github.com/BrightRaider/universal-gpu-unlock/releases/download/'

# The ZIP file of a release. Without a checksum from GitHub nothing is downloaded.
function Get-GuReleaseAsset($Release) {
    $tag = [string]$Release.tag_name
    if ($tag -notmatch '^v\d+\.\d+\.\d+$') { throw "Unexpected version: $tag" }
    $asset = @($Release.assets | Where-Object { $_.name -eq "Universal_GPU_Unlock_$tag.zip" })
    if ($asset.Count -ne 1) { throw "The release $tag has no ZIP file." }
    $url = [string]$asset[0].browser_download_url
    if (-not $url.StartsWith("$GuReleaseFiles$tag/", [StringComparison]::Ordinal)) { throw "Unexpected address: $url" }
    if ([string]$asset[0].digest -notmatch '^sha256:([0-9a-fA-F]{64})$') { throw "GitHub gives no checksum for $($asset[0].name)." }
    [pscustomobject]@{ Tag = $tag; Url = $url; Size = [long]$asset[0].size; Sha256 = $Matches[1] }
}

function Assert-GuReleaseZip([string]$Zip, $Asset) {
    $size = (Get-Item -LiteralPath $Zip).Length
    if ($size -ne $Asset.Size) { throw "The download is incomplete ($size of $($Asset.Size) bytes)." }
    if ((Get-FileHash -LiteralPath $Zip -Algorithm SHA256).Hash -ne $Asset.Sha256) { throw 'The checksum of the download is wrong.' }
}

function Expand-GuRelease([string]$Zip, [string]$Folder) {
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $root = [IO.Path]::GetFullPath($Folder).TrimEnd('\') + '\'
    $archive = [IO.Compression.ZipFile]::OpenRead($Zip)
    try {
        foreach ($entry in $archive.Entries) {
            $target = [IO.Path]::GetFullPath((Join-Path $root $entry.FullName))
            if (-not $target.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) { throw "Unexpected path in the ZIP file: $($entry.FullName)" }
        }
    } finally { $archive.Dispose() }
    [IO.Compression.ZipFile]::ExtractToDirectory($Zip, $root)
}

# The boot files must carry the same signature as the ones in this folder, and the version must fit.
function Assert-GuReleaseFolder([string]$Folder, [string]$Tag, [string]$OwnFolder) {
    foreach ($file in 'Setup.bat', 'bin\gpu-unlock.exe', 'tools\Setup-AdaUnlock.ps1') {
        if (-not (Test-Path -LiteralPath (Join-Path $Folder $file) -PathType Leaf)) { throw "The new version has no $file." }
    }
    if ((Get-GuVersion $Folder) -ne $Tag) { throw "The new version is not $Tag." }
    foreach ($file in 'bin\BOOTX64.EFI', 'bin\AdaUnlockDxe.efi') {
        $own = Get-AuthenticodeSignature -LiteralPath (Join-Path $OwnFolder $file)
        $new = Get-AuthenticodeSignature -LiteralPath (Join-Path $Folder $file)
        # My certificate is not known to Windows, so a good signature has the status UnknownError here.
        if (-not $own.SignerCertificate -or -not $new.SignerCertificate -or $new.Status -notin 'Valid', 'UnknownError' -or
            $new.SignerCertificate.Thumbprint -ne $own.SignerCertificate.Thumbprint) {
            throw "The signature of $file is not mine."
        }
    }
}

function Test-GuFolderWritable([string]$Folder) {
    if (-not $Folder -or -not (Test-Path -LiteralPath $Folder -PathType Container)) { return $false }
    $probe = Join-Path $Folder ('gu-' + [guid]::NewGuid().ToString('N'))
    try { [IO.File]::WriteAllText($probe, ''); [IO.File]::Delete($probe); return $true } catch { return $false }
}

# A new folder next to this one, or in Downloads if this one is on a stick. Never an existing folder.
function Get-GuReleaseFolder([string]$OwnFolder, [string]$Tag, [string]$Downloads) {
    $type = try { ([IO.DriveInfo][IO.Path]::GetPathRoot($OwnFolder)).DriveType } catch { 'Network' }
    $parent = Split-Path -Parent $OwnFolder
    if (-not $parent -or $type -ne 'Fixed' -or -not (Test-GuFolderWritable $parent)) { $parent = $Downloads }
    $folder = Join-Path $parent "Universal_GPU_Unlock_$Tag"
    for ($n = 2; Test-Path -LiteralPath $folder; $n++) { $folder = Join-Path $parent "Universal_GPU_Unlock_${Tag}_$n" }
    $folder
}

if ($FunctionsOnly) { return }

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$repoRoot = Split-Path -Parent $PSScriptRoot
$zip = Join-Path $env:TEMP ('gu-update-' + [guid]::NewGuid().ToString('N') + '.zip')
$staging = $null
Clear-Host
Write-Host ('=' * 74) -ForegroundColor DarkGray
Write-Host "  $(Get-GuText 'new_title' (Get-GuVersion $repoRoot))" -ForegroundColor White
Write-Host ('=' * 74) -ForegroundColor DarkGray
Write-Host ''
try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    $release = Invoke-RestMethod -Uri $GuReleaseApi -UserAgent 'UniversalGpuUnlock' -TimeoutSec 20
    if (-not (Test-GuNewerVersion (Get-GuVersion $repoRoot) ([string]$release.tag_name))) {
        Write-Host "  $(Get-GuText 'new_none')" -ForegroundColor Green
        Write-Host ''
        $null = Read-Host "  $(Get-GuText 'bye')"
        exit 0
    }
    $asset = Get-GuReleaseAsset $release
    Write-Host "  $(Get-GuText 'new_load' @($asset.Tag, [math]::Round($asset.Size / 1MB)))"
    Invoke-WebRequest -Uri $asset.Url -OutFile $zip -UserAgent 'UniversalGpuUnlock' -UseBasicParsing
    Write-Host "  $(Get-GuText 'new_check')"
    Assert-GuReleaseZip $zip $asset
    $downloads = (New-Object -ComObject Shell.Application).Namespace('shell:Downloads').Self.Path
    $folder = Get-GuReleaseFolder $repoRoot $asset.Tag $downloads
    # Under a temporary name until everything is checked, so that nobody starts a broken folder.
    $staging = "$folder.new"
    if (Test-Path -LiteralPath $staging) { throw "$staging already exists." }
    Expand-GuRelease $zip $staging
    Assert-GuReleaseFolder $staging $asset.Tag $repoRoot
    [IO.Directory]::Move($staging, $folder)
    $staging = $null
} catch {
    Write-Host ''
    Write-Host "  $(Get-GuText 'failed' $_.Exception.Message)" -ForegroundColor Red
    Write-Host "  $(Get-GuText 'new_self')" -ForegroundColor Yellow
    Write-Host "  $(Get-GuText 'help_nr' 'E21')" -ForegroundColor Cyan
    Write-Host ''
    $null = Read-Host "  $(Get-GuText 'bye')"
    exit 1
} finally {
    # Only the two things that this run created itself.
    if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force -ErrorAction SilentlyContinue }
    if ($staging -and (Test-Path -LiteralPath $staging)) { Remove-Item -LiteralPath $staging -Recurse -Force -ErrorAction SilentlyContinue }
}
Write-Host ''
Write-Host "  $(Get-GuText 'new_done' $folder)" -ForegroundColor Green
Start-Process -FilePath (Join-Path $folder 'Setup.bat') -WorkingDirectory $folder
Start-Sleep -Seconds 4
exit 0
