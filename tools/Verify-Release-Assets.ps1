# Validates portable build, packaged staged EXE and checksum WITHOUT publishing.
[CmdletBinding()]
param([string]$RepoRoot = (Join-Path $PSScriptRoot '..'))
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
$root=(Resolve-Path -LiteralPath $RepoRoot).Path
$releaseDir=Join-Path $root 'dist\Release-Candidate'
$portableExe=Join-Path $releaseDir 'SwiftTray.exe'
$checksum=Join-Path $releaseDir 'SwiftTray.sha256'
$stage=Join-Path $root 'packaging\msix\Output\stage'
$packagedExe=Join-Path $stage 'VFS\ProgramFilesX64\SwiftTray\SwiftTray.exe'
$stagedManifest=Join-Path $stage 'AppxManifest.xml'
$package=Join-Path $root 'packaging\msix\Output\MohammedAlfehaid.SwiftTray_1.1.0.0_x64.msix'
foreach($file in @($portableExe,$checksum,$packagedExe,$stagedManifest,$package)) {
  if(-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing release artifact: $file" }
}
$hash=(Get-FileHash -LiteralPath $portableExe -Algorithm SHA256).Hash.ToLowerInvariant()
$stageHash=(Get-FileHash -LiteralPath $packagedExe -Algorithm SHA256).Hash.ToLowerInvariant()
if ($hash -cne $stageHash) { throw 'Portable and MSIX-staged executable hashes differ. Stop.' }
$expected="$hash  SwiftTray.exe"
$shaText=(Get-Content -LiteralPath $checksum -Raw).Trim()
if ($shaText -cne $expected) { throw 'Portable EXE checksum does not match SwiftTray.sha256. Stop.' }
[xml]$xml=Get-Content -LiteralPath $stagedManifest -Raw
$ns=New-Object System.Xml.XmlNamespaceManager($xml.NameTable)
$ns.AddNamespace('m','http://schemas.microsoft.com/appx/manifest/foundation/windows10')
$identity=$xml.SelectSingleNode('/m:Package/m:Identity',$ns)
if (-not $identity -or $identity.GetAttribute('Version') -cne '1.1.0.0' -or
  $identity.GetAttribute('Name') -cne 'MohammedAlfehaid.SwiftTray' -or
  $identity.GetAttribute('Publisher') -cne 'CN=AF51EB05-4F62-4CEA-A009-91A47BA6CFD5' -or
  $identity.GetAttribute('ProcessorArchitecture') -cne 'x64') {
  throw 'Generated MSIX identity/version is invalid. Stop.'
}
Write-Host "[PASS] Portable and MSIX-staged EXE match: $hash" -ForegroundColor Green
Write-Host '[PASS] EXE checksum, Store identity and version 1.1.0.0 verified.' -ForegroundColor Green
Write-Host '[REVIEW ONLY] MSIX is UNSIGNED and not a public installer.' -ForegroundColor Yellow
