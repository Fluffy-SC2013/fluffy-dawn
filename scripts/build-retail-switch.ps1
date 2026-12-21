param([Parameter(Mandatory)][string]$Output,[Parameter(Mandatory)][string]$Runtime10,[Parameter(Mandatory)][string]$Dawn10)
$ErrorActionPreference='Stop'
$root='D:\real-ea\SimCity'
$csc="$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
function Get-BundleDigest([string]$Path){(Get-FileHash -LiteralPath $Path).Hash.ToLowerInvariant()}
$nine=Get-BundleDigest "$root\SimCity\d3d9.dll"
$ten=Get-BundleDigest $Runtime10
if($nine -ne '6871692d70bb58fad39c462af31be3c7845e1dff2f7de15db4dc20ed474ef3e0'){throw 'Expected EA 09'}
foreach($version in '09','10'){
    $runtime=if($version -eq '09'){"$root\SimCity\d3d9.dll"}else{$Runtime10}
    $launcher=if($version -eq '09'){"$root\Dawn-09-EA.exe"}else{$Dawn10}
    $bundle="$Output\Bundle$version.cs"
    @"
internal static class Bundle {
    internal const string Root=@"$root", Version="$version", Launcher="$(Get-BundleDigest $launcher)";
    internal const string Nine="$nine", Ten="$ten", Target="$(Get-BundleDigest $runtime)";
    internal const string Host="4e5f136a7bf58a52c4b97ed9c9a615a118d4a696e13aa8caa6a0a51fd4516d35";
    internal const string Legacy="93a8ebe4c77dd0d56304ee76ab8d457c0ff101577fbb0e6a212a21c4e562f715";
    internal const string Initial="5442a16cc21891c8b377935473239526d6810ab81e738350d71c1352e974d240";
}
"@ | Set-Content $bundle -Encoding utf8
    & $csc /nologo /codepage:65001 /target:winexe /optimize+ "/out:$Output\Start-$version-EA.exe" "/resource:$runtime,runtime" "$PSScriptRoot\RetailSwitch.cs" $bundle
    if($LASTEXITCODE){throw 'Switch build failed'}
}
