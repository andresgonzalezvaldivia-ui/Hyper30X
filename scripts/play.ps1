# Starts the title with the settings Hyper30X is played with (README.md, "How to run it").
#   scripts\play.ps1 -Exe <path of your own copy's executable>
# -Safe         without the newer, faster ways (the first thing to try when something is wrong)
# -RayTracing   the title's own ray-traced indirect light: lit interiors, about a third slower
# -Fsr4K        PC FidelityFX 4.1.2 at 3840x2160 (quality, balanced or performance)
# -Build        target\diag (the default, the build all measurements are of) or target\release
# -More         other settings: -More @{HYPER30X_PANEL='1'}
# Run it from a normal window, not as administrator: the driver then keeps its shader cache elsewhere.
param(
    [Parameter(Mandatory)][string]$Exe,
    [switch]$Safe,
    [switch]$RayTracing,
    [ValidateSet('quality', 'balanced', 'performance')][string]$Fsr4K,
    [ValidateSet('diag', 'release')][string]$Build = 'diag',
    [hashtable]$More = @{}
)
$settings = @{
    HYPER30X_TEXTURE_NO_WAIT = '1'; HYPER30X_RELAY = '2'; HYPER30X_WIDE_BACK = '1'; HYPER30X_CARD_REHASH_RUNS = '1'
    HYPER30X_JOIN_COPIES = '1'; HYPER30X_INDIRECT_WINDOW = '1'; HYPER30X_RELAY_COPY = '1'; HYPER30X_CARD_STEPS = '2'
    HYPER30X_INDIRECT_BATCH = '2'; HYPER30X_MAP_THREADS = '1'; HYPER30X_TITLE_PRIORITIES = '0'; HYPER30X_CARD_AWAKE = '1'
    HYPER30X_SHOW_AFTER = '1'; HYPER30X_AMBIENT = '0.8'; HYPER30X_D3D12_DRED = 'light'
}
if ($Safe) {
    $settings.HYPER30X_UNDER_WIDE = '0'; $settings.HYPER30X_LAND_ECHO = '0'
} else {
    $settings.HYPER30X_THIN = '1'; $settings.HYPER30X_JOIN_PARTS = '8'; $settings.HYPER30X_UPLOAD_AHEAD = '1'
}
if ($RayTracing) { $settings.HYPER30X_BVH_BUILDER = '1' }
if ($Fsr4K) { $settings.HYPER30X_FSR_4K = $Fsr4K.ToLowerInvariant() }
foreach ($k in $More.Keys) { $settings[$k] = $More[$k] }

$hyper30x = Join-Path $PSScriptRoot "..\target\$Build\hyper30x.exe"
if (-not (Test-Path $hyper30x)) { Write-Host "No $hyper30x. Build it first (README.md)."; exit 1 }
if (-not (Test-Path $Exe)) { Write-Host "No $Exe."; exit 1 }
# (Other settings left over in this window go; where your files are stays.)
$paths = 'HYPER30X_CONFIG', 'HYPER30X_GAME_DIR', 'HYPER30X_CACHE_DIR', 'HYPER30X_DATA_DIR', 'HYPER30X_FIDELITYFX_DIR'
$inherited = @(Get-ChildItem Env:HYPER30X_* | Where-Object { $_.Name -notin $paths })
foreach ($entry in $inherited) { Remove-Item "Env:$($entry.Name)" }
foreach ($k in $settings.Keys) { Set-Item "Env:$k" $settings[$k] }
$discarded = $inherited | Where-Object {
    $_.Name -notin $More.Keys -and -not $_.Value.Equals([Environment]::GetEnvironmentVariable($_.Name))
} | Sort-Object Name
if ($discarded) {
    Write-Host "Discarded inherited values for $($discarded.Name -join ', '). Use -More to pass them explicitly."
}
$Exe = (Resolve-Path $Exe).Path
Push-Location (Join-Path $PSScriptRoot '..')   # hyper30x.toml is looked for here
try { & $hyper30x run $Exe --execute } finally { Pop-Location }
