param([Parameter(Mandatory)][string]$Output,[Parameter(Mandatory)][Alias("Runtime10")][string]$Runtime,[Parameter(Mandatory)][Alias("Dawn10")][string]$Dawn,[switch]$From10,[switch]$From11)
$ErrorActionPreference='Stop'
$root='D:\real-ea\SimCity'
$csc="$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
function Get-BundleDigest([string]$Path){(Get-FileHash -LiteralPath $Path).Hash.ToLowerInvariant()}
$old=Get-BundleDigest "$root\SimCity\d3d9.dll"
$new=Get-BundleDigest $Runtime
if($From10 -and $From11){throw 'Select one installed version'}
$base,$next,$expected=if($From11){
    '11','12','05d93f5bd980057e4fa3eab5b50cbe2914f30efeb3aac2045f42be9054db98bf'
}elseif($From10){
    '10','11','2787edb74dcebdf8571caec96a8a77d52b597ff8644774688528c85442d8a5ea'
}else{
    '09','10','6871692d70bb58fad39c462af31be3c7845e1dff2f7de15db4dc20ed474ef3e0'
}
if($old -ne $expected){throw "Expected EA $base"}
foreach($version in $base,$next){
    $payload=if($version -eq $base){"$root\SimCity\d3d9.dll"}else{$Runtime}
    $launcher=if($version -eq $base){"$root\Dawn-$base-EA.exe"}else{$Dawn}
    $bundle="$Output\Bundle$version.cs"
    @"
internal static class Bundle {
    internal const string Root=@"$root", Version="$version", Launcher="$(Get-BundleDigest $launcher)";
    internal const string Previous="$old", Next="$new", Target="$(Get-BundleDigest $payload)";
    internal const string Host="4e5f136a7bf58a52c4b97ed9c9a615a118d4a696e13aa8caa6a0a51fd4516d35";
    internal const string Legacy="93a8ebe4c77dd0d56304ee76ab8d457c0ff101577fbb0e6a212a21c4e562f715";
    internal const string Initial="5442a16cc21891c8b377935473239526d6810ab81e738350d71c1352e974d240";
}
"@ | Set-Content $bundle -Encoding utf8
    & $csc /nologo /codepage:65001 /target:winexe /optimize+ "/out:$Output\Start-$version-EA.exe" "/resource:$payload,runtime" "$PSScriptRoot\RetailSwitch.cs" $bundle
    if($LASTEXITCODE){throw 'Switch build failed'}
}
