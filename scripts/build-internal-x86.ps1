param(
    [Parameter(Mandatory)][string]$FixtureRoot,
    [Parameter(Mandatory)][string]$GameSource,
    [Parameter(Mandatory)][string]$TargetDir
)
$ErrorActionPreference='Stop'
$root=(Resolve-Path $FixtureRoot).Path
$dir=Join-Path $root 'SimCity'
$launcher=Join-Path $root 'Dawn-x86-03.exe'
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
$previous=$env:DAWN_INTERNAL_X86_PAIR
Push-Location "$PSScriptRoot/.."
try {
    $env:DAWN_INTERNAL_X86_PAIR="$exe/$dll"
    cargo build --locked --offline --release -p dawn --target-dir $TargetDir
    if($LASTEXITCODE){throw 'Dawn build failed'}
    $save=Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'SimCity/Games'
    $instance=@{id='sdk-03';name='SimCity SDK x86 03';game_root=$root;save_root=$save;version_label='DW-9'}
    $config=@{schema=3;onboarding_complete=$true;instances=@($instance);active_instance=$instance.id}
    $null=New-Item -ItemType Directory -Force "$root/data/config"
    [IO.File]::WriteAllText("$root/data/config/settings.json",($config | ConvertTo-Json -Depth 4))
    [IO.File]::WriteAllText("$root/portable.flag",'')
    [IO.File]::Copy("$TargetDir/release/dawn.exe",$launcher,$false)
    if((Get-FileHash $launcher).Hash -ne (Get-FileHash "$TargetDir/release/dawn.exe").Hash){throw 'Launcher mismatch'}
    Get-FileHash $launcher,"$dir/SimCity.exe","$dir/d3d9.dll"
} finally {
    $env:DAWN_INTERNAL_X86_PAIR=$previous
    Pop-Location
}
