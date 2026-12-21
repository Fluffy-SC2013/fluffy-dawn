param(
    [Parameter(Mandatory)][string]$FixtureRoot,
    [Parameter(Mandatory)][string]$TargetDir
)
$ErrorActionPreference='Stop'
$root=(Resolve-Path $FixtureRoot).Path
$dir=Join-Path $root 'SimCity'
$launcher=Join-Path $root 'Dawn-x86-02.exe'
if(!(Test-Path "$dir/OpenSCP-map-runtime.ini") -or !(Test-Path "$root/SimCityData")){throw 'Incomplete fixture'}
if(Test-Path "$root/data/config/settings.json"){throw 'Use an unconfigured fixture'}
$exe=(Get-FileHash "$dir/SimCity.exe").Hash.ToLowerInvariant()
$dll=(Get-FileHash "$dir/d3d9.dll").Hash.ToLowerInvariant()
$previous=$env:DAWN_INTERNAL_X86_PAIR
Push-Location "$PSScriptRoot/.."
try {
    $env:DAWN_INTERNAL_X86_PAIR="$exe/$dll"
    cargo build --locked --offline --release -p dawn --target-dir $TargetDir
    if($LASTEXITCODE){throw 'Dawn build failed'}
    $save=Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'SimCity/Games'
    $instance=@{id='sdk-02';name='SimCity SDK x86 02';game_root=$root;save_root=$save;version_label='DW-9'}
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
