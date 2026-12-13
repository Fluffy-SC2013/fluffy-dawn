[CmdletBinding()]
param(
    [ValidateSet('zh-CN', 'en-US')][string]$Culture = 'zh-CN',
    [string]$WixBin,
    [string]$VCRuntimeDll,
    [ValidatePattern('^[A-Za-z0-9-]*$')][string]$PackageRevision = '',
    [switch]$SkipBuild
)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$packageBuildDir = Join-Path $projectRoot 'target\msi\build'
$packageOutputDir = Join-Path $projectRoot 'target\msi'
$releaseDir = Join-Path $projectRoot 'target\release'
New-Item -ItemType Directory -Path $packageBuildDir -Force | Out-Null
Push-Location $projectRoot
try {
    if (-not $SkipBuild) {
        & cargo build --locked --release -p dawn
        if ($LASTEXITCODE -ne 0) { throw 'Release build failed' }
    }
    if (-not (Test-Path -LiteralPath (Join-Path $releaseDir 'dawn.exe'))) {
        throw 'target/release/dawn.exe is missing; build the release executable first'
    }
    $metadata = & cargo metadata --no-deps --locked --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Could not read Cargo package metadata' }
    $releaseVersion = ($metadata.packages | Where-Object name -eq 'dawn').version
    if ($releaseVersion -notmatch '^(?<major>\d+)\.(?<minor>\d+)\.(?<patch>\d+)(?:-[0-9A-Za-z.-]+)?$') {
        throw 'Expected a three-part release version with an optional prerelease suffix'
    }
    $productVersion = "$($Matches.major).$($Matches.minor).$($Matches.patch)"
    if ([int]$Matches.major -gt 255 -or [int]$Matches.minor -gt 255 -or [int]$Matches.patch -gt 65535) {
        throw 'MSI version fields exceed Windows Installer limits'
    }
    if (-not $WixBin) {
        $WixBin = Join-Path $projectRoot 'target\tools\wix-3.14.1'
        $archivePath = Join-Path $projectRoot 'target\tools\wix314-binaries.zip'
        $expectedHash = '6ac824e1642d6f7277d0ed7ea09411a508f6116ba6fae0aa5f2c7daa2ff43d31'
        New-Item -ItemType Directory -Path (Split-Path -Parent $archivePath) -Force | Out-Null
        if (-not (Test-Path -LiteralPath $archivePath)) {
            & curl.exe --fail --location --retry 2 --connect-timeout 20 `
                'https://github.com/wixtoolset/wix3/releases/download/wix3141rtm/wix314-binaries.zip' `
                --output $archivePath
            if ($LASTEXITCODE -ne 0) { throw 'WiX download failed' }
        }
        if ((Get-FileHash -LiteralPath $archivePath -Algorithm SHA256).Hash -ne $expectedHash) {
            throw 'WiX archive checksum mismatch'
        }
        Expand-Archive -LiteralPath $archivePath -DestinationPath $WixBin -Force
    }
    $WixBin = (Resolve-Path -LiteralPath $WixBin).Path
    if (-not $VCRuntimeDll) {
        $runtimeCandidates = @(
            Get-ChildItem "${env:ProgramFiles(x86)}\Microsoft Visual Studio\2022\*\VC\Redist\MSVC\*\x64\Microsoft.VC143.CRT\vcruntime140.dll" -ErrorAction SilentlyContinue
            Get-ChildItem "$env:ProgramFiles\Microsoft Visual Studio\2022\*\VC\Redist\MSVC\*\x64\Microsoft.VC143.CRT\vcruntime140.dll" -ErrorAction SilentlyContinue
        )
        $VCRuntimeDll = $runtimeCandidates | Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
    }
    if (-not $VCRuntimeDll -or -not (Test-Path -LiteralPath $VCRuntimeDll)) {
        throw 'Provide -VCRuntimeDll with the x64 vcruntime140.dll from the Visual Studio VC143 redistributable directory'
    }
    $VCRuntimeDll = (Resolve-Path -LiteralPath $VCRuntimeDll).Path
    $runtimeSignature = Get-AuthenticodeSignature -LiteralPath $VCRuntimeDll
    if ($runtimeSignature.Status -ne 'Valid' -or $runtimeSignature.SignerCertificate.Subject -notmatch 'Microsoft') {
        throw 'The Visual C++ runtime must have a valid Microsoft signature'
    }
    $licenseText = [System.IO.File]::ReadAllText((Join-Path $projectRoot 'LICENSE'))
    $escapedLicense = $licenseText.Replace('\', '\\').Replace('{', '\{').Replace('}', '\}').Replace("`r", '').Replace("`n", '\par ')
    $licenseRtf = Join-Path $packageBuildDir 'license.rtf'
    [System.IO.File]::WriteAllText($licenseRtf, ('{\rtf1\ansi\deff0{\fonttbl{\f0 Segoe UI;}}\f0\fs20 ' + $escapedLicense + '}'), [System.Text.Encoding]::ASCII)
    $productLanguage = if ($Culture -eq 'zh-CN') { '2052' } else { '1033' }
    $productCodepage = if ($Culture -eq 'zh-CN') { '936' } else { '1252' }
    # Unlike ordinary Formatted fields, native MSI FormattedSDDLText does not
    # expand public/private properties. Validate before creating another MSI.
    [xml]$installerSource = Get-Content -LiteralPath (Join-Path $projectRoot 'packaging\windows\dawn.wxs') -Raw
    $namespace = New-Object System.Xml.XmlNamespaceManager($installerSource.NameTable)
    $namespace.AddNamespace('w', 'http://schemas.microsoft.com/wix/2006/wi')
    foreach ($permission in $installerSource.SelectNodes('//w:PermissionEx', $namespace)) {
        $sddl = $permission.GetAttribute('Sddl')
        if ($sddl -match '\[(?!%)[^\]]+\]') { throw 'SDDL cannot contain MSI property references; use documented environment-account references' }
        $sid = [System.Security.Principal.WindowsIdentity]::GetCurrent().User.Value
        $resolvedSddl = $sddl.Replace('<[%USERDOMAIN]\[%USERNAME]>', $sid)
        $null = New-Object System.Security.AccessControl.RawSecurityDescriptor($resolvedSddl)
    }
    # Replace only this culture's previous deliverables; preserve the other language.
    Get-ChildItem -LiteralPath $packageOutputDir -File | Where-Object {
        $_.Name -like "DAWN-*-x64-$Culture*.msi" -or
        $_.Name -like "DAWN-*-x64-$Culture*.msi.sha256" -or
        $_.Name -like "DAWN-*-x64-$Culture*.wixpdb"
    } | ForEach-Object {
        Remove-Item -LiteralPath $_.FullName -Force -ErrorAction Stop
    }
    $objectPath = Join-Path $packageBuildDir "dawn-$Culture.wixobj"
    $revisionSuffix = if ($PackageRevision) { "-$PackageRevision" } else { '' }
    $outputPath = Join-Path $packageOutputDir "DAWN-$releaseVersion-x64-$Culture$revisionSuffix.msi"
    & (Join-Path $WixBin 'candle.exe') -nologo -arch x64 `
        "-dProjectRoot=$projectRoot" "-dReleaseDir=$releaseDir" `
        "-dProductVersion=$productVersion" "-dReleaseVersion=$releaseVersion" "-dProductLanguage=$productLanguage" "-dProductCodepage=$productCodepage" "-dLicenseRtf=$licenseRtf" "-dRuntimeDll=$VCRuntimeDll" `
        -out $objectPath (Join-Path $projectRoot 'packaging\windows\dawn.wxs')
    if ($LASTEXITCODE -ne 0) { throw 'WiX compilation failed' }
    & (Join-Path $WixBin 'light.exe') -nologo `
        -ext (Join-Path $WixBin 'WixUIExtension.dll') `
        "-cultures:$Culture" -loc (Join-Path $projectRoot "packaging\windows\strings.$Culture.wxl") `
        -out $outputPath $objectPath
    if ($LASTEXITCODE -ne 0) { throw 'MSI link or validation failed' }
    $hash = (Get-FileHash -LiteralPath $outputPath -Algorithm SHA256).Hash.ToLowerInvariant()
    [System.IO.File]::WriteAllText("$outputPath.sha256", "$hash  $([System.IO.Path]::GetFileName($outputPath))`n", [System.Text.Encoding]::ASCII)
    Write-Output "MSI: $outputPath"
    Write-Output "SHA256: $hash"
} finally {
    Pop-Location
}
