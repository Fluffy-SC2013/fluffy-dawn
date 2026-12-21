param(
    [Parameter(Mandatory)][string]$FixtureRoot,
    [Parameter(Mandatory)][string]$GameSource,
    [Parameter(Mandatory)][string]$TargetDir,
    [switch]$EaRetail
)
$ErrorActionPreference='Stop'
$root=(Resolve-Path $FixtureRoot).Path
$dir=Join-Path $root 'SimCity'
$launcher=Join-Path $root 'Dawn-x86-08.exe'
$baseline=(Resolve-Path $GameSource).Path
if($root -eq $baseline){throw 'Expected separate target'}
if($EaRetail){
    $launcher=Join-Path $root 'Dawn-08-EA.exe'
    $expected='4e5f136a7bf58a52c4b97ed9c9a615a118d4a696e13aa8caa6a0a51fd4516d35'
    if($baseline -ne 'D:\real-ea\SimCity' -or (Get-FileHash "$baseline/SimCity/SimCity.exe").Hash -ne $expected){
        throw 'Unexpected EA source installation'
    }
}
if(!(Test-Path "$dir/OpenSCP-map-runtime.ini") -or !(Test-Path "$root/SimCityData")){throw 'Incomplete fixture'}
if(Test-Path "$root/data/config/settings.json"){throw 'Use an unconfigured fixture'}
# A fresh offline installation cannot download missing simulation scripts.
# Only copy the top-level packages. Per-user s* folders contain city data.
$src=Join-Path (Resolve-Path $GameSource).Path 'SimCityUserData/EcoGame'
$dst=Join-Path $root 'SimCityUserData/EcoGame'
$files=@(Get-ChildItem -LiteralPath $src -File -Filter '*-Scripts_*.package')
if(!($files.Name -match '^SimCity-Scripts_[0-9]+\.package$')){throw 'Missing offline SimCity scripts'}
$null=New-Item -ItemType Directory -Force $dst
$ledger=foreach($file in $files){
    $path=Join-Path $dst $file.Name
    $hash=(Get-FileHash -LiteralPath $file.FullName).Hash
    if(!(Test-Path -LiteralPath $path)){[IO.File]::Copy($file.FullName,$path,$false)}
    if((Get-FileHash -LiteralPath $path).Hash -ne $hash){throw "Script mismatch $path"}
    "$hash  $($file.Name)"
}
[IO.File]::WriteAllLines("$root/EcoGame.sha256",[string[]]$ledger)
$exe=(Get-FileHash "$dir/SimCity.exe").Hash.ToLowerInvariant()
$dll=(Get-FileHash "$dir/d3d9.dll").Hash.ToLowerInvariant()
# Internal builds use a clean target and a local, previously exited installation.
# Do not transfer profile, browser, or save data. Require identical assets first.
# The host is an immutable input, including builds without a graphics cache.
if($exe -ne (Get-FileHash "$baseline/SimCity/SimCity.exe").Hash.ToLowerInvariant()){
    throw 'Host executable differs from the unmodified source'
}
function Get-StartupManifest([string]$folder) {
    Get-Content (Join-Path $folder 'SimCityUserData/Preferences/Preferences.prop') |
        Where-Object {$_ -notmatch '^scOfflineLastPlayedBoxId '}
    foreach($relative in 'SimCity/SimCity.exe'){
        "$relative $((Get-FileHash (Join-Path $folder $relative)).Hash)"
    }
    foreach($relative in 'SimCityData','SimCityUserData/Packages'){
        $base=Join-Path $folder $relative
        foreach($item in Get-ChildItem -LiteralPath $base -Filter '*.package' -File -Recurse){
            "$relative/$($item.FullName.Substring($base.Length+1)) $((Get-FileHash -LiteralPath $item.FullName).Hash)"
        }
    }
}
$cache='SimCityUserData/GraphicsCache.package'
$from=Join-Path $baseline $cache
$to=Join-Path $root $cache
if((Test-Path $from) -and !(Test-Path $to)){
    $assets=@(Get-StartupManifest $baseline)
    if(Compare-Object $assets @(Get-StartupManifest $root)){throw 'Cache inputs differ'}
    if((Get-Item $from).Length -gt 64MB){throw 'Unexpected graphics cache size'}
    $bytes=[IO.File]::ReadAllBytes($from)
    $count=[BitConverter]::ToUInt32($bytes,36)
    $size=[BitConverter]::ToUInt32($bytes,40)
    $offset=[BitConverter]::ToUInt64($bytes,56)
    if([Text.Encoding]::ASCII.GetString($bytes,0,4) -ne 'DBBF' -or
       [BitConverter]::ToUInt32($bytes,4) -ne 2 -or $count -eq 0 -or
       $offset -lt 96 -or $offset+$size -gt $bytes.Length -or $size -ne 8+32*$count -or
       [BitConverter]::ToUInt32($bytes,$offset) -ne 4){throw 'Invalid graphics cache index'}
    $hash=(Get-FileHash $from).Hash
    [IO.File]::Copy($from,$to,$false)
    if((Get-FileHash $to).Hash -ne $hash){throw 'Graphics cache changed'}
    Write-Output "Graphics cache $count entries, $hash"
}
$previous=$env:DAWN_INTERNAL_X86_PAIR
Push-Location "$PSScriptRoot/.."
try {
    $env:DAWN_INTERNAL_X86_PAIR="$exe/$dll"
    cargo build --locked --offline --release -p dawn --target-dir $TargetDir
    if($LASTEXITCODE){throw 'Dawn build failed'}
    $save=Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'SimCity/Games'
    $instance=@{id='sdk-08';name='SimCity SDK x86 08';game_root=$root;save_root=$save;version_label='DW-9'}
    if($EaRetail){$instance.name="SimCity Dawn 08-EA";$instance.version_label="08-EA"}
    $config=@{schema=3;onboarding_complete=$true;instances=@($instance);active_instance=$instance.id}
    $null=New-Item -ItemType Directory -Force "$root/data/config"
    [IO.File]::WriteAllText("$root/data/config/settings.json",($config | ConvertTo-Json -Depth 4))
    [IO.File]::WriteAllText("$root/portable.flag",'')
    [IO.File]::Copy("$TargetDir/release/dawn.exe",$launcher,$false)
    if((Get-FileHash $launcher).Hash -ne (Get-FileHash "$TargetDir/release/dawn.exe").Hash){throw 'Launcher mismatch'}
    if($exe -ne (Get-FileHash "$dir/SimCity.exe").Hash.ToLowerInvariant()){
        throw 'Host executable changed during packaging'
    }
    Get-FileHash $launcher,"$dir/SimCity.exe","$dir/d3d9.dll"
} finally {
    $env:DAWN_INTERNAL_X86_PAIR=$previous
    Pop-Location
}
