param([Parameter(Mandatory)][string]$Output,[Parameter(Mandatory)][Alias("Runtime10")][string]$Runtime,[Parameter(Mandatory)][Alias("Dawn10")][string]$Dawn,[switch]$From10,[switch]$From11,[switch]$From12,[switch]$From13,[switch]$From14,[switch]$From15,[switch]$From16,[switch]$From16To18,[switch]$From18,[switch]$From19,[switch]$From20,[switch]$From21,[switch]$From22,[switch]$From23,[switch]$From24,[switch]$From25,[switch]$From26,[switch]$From27,[switch]$From28,[switch]$From29,[string]$Rollback19)
$ErrorActionPreference='Stop'
$root='D:\real-ea\SimCity'
$csc="$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
function Get-BundleDigest([string]$Path){(Get-FileHash -LiteralPath $Path).Hash.ToLowerInvariant()}
$old=Get-BundleDigest "$root\SimCity\d3d9.dll"
$new=Get-BundleDigest $Runtime
if(([int]$From10.IsPresent + [int]$From11.IsPresent + [int]$From12.IsPresent + [int]$From13.IsPresent + [int]$From14.IsPresent + [int]$From15.IsPresent + [int]$From16.IsPresent + [int]$From16To18.IsPresent + [int]$From18.IsPresent + [int]$From19.IsPresent + [int]$From20.IsPresent + [int]$From21.IsPresent + [int]$From22.IsPresent + [int]$From23.IsPresent + [int]$From24.IsPresent + [int]$From25.IsPresent + [int]$From26.IsPresent + [int]$From27.IsPresent + [int]$From28.IsPresent + [int]$From29.IsPresent) -gt 1){throw 'Select one installed version'}
$base,$next,$expected=if($From29){
    '29','30','60f04164c3bc77861ddb1334c86055301eaca268ab79b8c28e8f15b273b1ea79'
}elseif($From28){
    '28','29','87c930ed1392c0015c71586a6c5909af999269a033ce749c74474776c6030411'
}elseif($From27){
    '27','28','24ba436345d2d263f90019b806c93824f46ffde258d8f04e93cebc933292ce2d'
}elseif($From26){
    '26','27','b2d32a26c6e0842136ff1346626ec27a1bb1fc0c0944fafb6d703b72b0415f55'
}elseif($From25){
    '25','26','2070dfbd1a02ff396d2142812196e0ddeaca75077554dbba8ce561dd875b2d3e'
}elseif($From24){
    '24','25','4809589d5534800e701b91c33632e61a538f561dbf5b436e6acfd041b3d8b890'
}elseif($From23){
    '23','24','2dfe4482b96fe958303dd3c492a8e8a7184be2ad6c90ca9ff1a8ced77cbca1c5'
}elseif($From22){
    '22','23','fac6cdd53ef628416e1d72196c188960006c15366ce40546c452af0b8d5dc219'
}elseif($From21){
    '21','22','f7f1584bbb893bf73ca72b65b27fb50e56dfa0a1c8c555e7d8c792457327416d'
}elseif($From20){
    '20','21','40a41f5179f5734414fc86e46c378d91aadcc3896381133394317b0a78fd2198'
}elseif($From19){
    '19','20','7a2d950e88a6de50c83c1b590bff0ee726c31a0c87479ce7461f3421c6c05032'
}elseif($From18){
    '18','19','d226da3fec17fd1175c1f347a79af4d6f090aeb937c2b8cddffc200defdf4a1d'
}elseif($From16To18){
    '16','18','812887636d17bdb404e5a4e31d1783d100b4dce19b4156b39bf4846935c1dd2b'
}elseif($From16){
    '16','17','812887636d17bdb404e5a4e31d1783d100b4dce19b4156b39bf4846935c1dd2b'
}elseif($From15){
    '15','16','824bf3f4cb1865ccb199f1c37eccaacae56a5e5c831de9b3f01135443233dcac'
}elseif($From14){
    '14','15','d00edb0dbd6bb6feb3951ad9364a1a6ced1039dff42ac9f2e8e30375fad97960'
}elseif($From13){
    '13','14','1e3401bf1011fc8f39e4ec21ebd995be7f235ac4b5b8b9fee5cc8511c4383d7a'
}elseif($From12){
    '12','13','0e27e7c05cea84014649c4ccf8aaf2dc6ce2e4d0df0ab20fd69eed4706517c6c'
}elseif($From11){
    '11','12','05d93f5bd980057e4fa3eab5b50cbe2914f30efeb3aac2045f42be9054db98bf'
}elseif($From10){
    '10','11','2787edb74dcebdf8571caec96a8a77d52b597ff8644774688528c85442d8a5ea'
}else{
    '09','10','6871692d70bb58fad39c462af31be3c7845e1dff2f7de15db4dc20ed474ef3e0'
}
if($old -ne $expected){throw "Expected EA $base"}
$rollback=$old
$previousRuntime="$root\SimCity\d3d9.dll"
if($From20){
    # Never offer the crashing worker build as a rollback target.
    $rollback=Get-BundleDigest $Rollback19
    if($rollback -ne '7a2d950e88a6de50c83c1b590bff0ee726c31a0c87479ce7461f3421c6c05032'){throw 'Expected verified EA 19 rollback DLL'}
    $base='19'
    $previousRuntime=$Rollback19
}
foreach($version in $base,$next){
    $payload=if($version -eq $base){$previousRuntime}else{$Runtime}
    $launcher=if($version -eq $base){"$root\Dawn-$base-EA.exe"}else{$Dawn}
    $bundle="$Output\Bundle$version.cs"
    @"
internal static class Bundle {
    internal const string Root=@"$root", Version="$version", Launcher="$(Get-BundleDigest $launcher)";
    internal const string Previous="$old", Rollback="$rollback", Next="$new", Target="$(Get-BundleDigest $payload)";
    internal const string Host="4e5f136a7bf58a52c4b97ed9c9a615a118d4a696e13aa8caa6a0a51fd4516d35";
    internal const string Legacy="93a8ebe4c77dd0d56304ee76ab8d457c0ff101577fbb0e6a212a21c4e562f715";
    internal const string Initial="5442a16cc21891c8b377935473239526d6810ab81e738350d71c1352e974d240";
}
"@ | Set-Content $bundle -Encoding utf8
    & $csc /nologo /codepage:65001 /target:winexe /optimize+ "/out:$Output\Start-$version-EA.exe" "/resource:$payload,runtime" "$PSScriptRoot\RetailSwitch.cs" $bundle
    if($LASTEXITCODE){throw 'Switch build failed'}
}
