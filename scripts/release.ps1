# Hyper30X: the release package. Builds the launcher (unless -NoBuild), then
# puts what a player needs in dist\Hyper30X-<version>\ and zips it into
# dist\Hyper30X-<version>.zip: Hyper30X.exe, its copy Hyper30X Setup.exe
# (the same program: by that name it opens the setup), LEEME.txt, README.md,
# LICENSE, hyper30x.example.toml, docs\, sonidos\ (Big Picture's sounds,
# from -Engines\sonidos, with their LICENCIA.txt) and, under motores\, the
# engines of other authors the Motor page offers (built from their source
# beside the repository, in -Engines: src\<id> and
# target\<id>\release\<its program>), each with its licence, its credits when
# it has them and where its source is. dist\ is not committed.
param([switch] $NoBuild, [string] $Engines = 'D:\Hyper30X-motores')
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$version = (Select-String -Path "$root\Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
if (-not $NoBuild) {
    Push-Location $root
    try { cargo build --release -p hyper30x; if ($LASTEXITCODE) { throw 'the build failed' } }
    finally { Pop-Location }
}
# Copies a program without this PC's user name: the compiler writes the paths
# of cargo's registry, under the user's folder, into the panic messages. The
# name is written over with as many underscores, so nothing else moves.
function Copy-Program([string] $from, [string] $to) {
    $latin1 = [Text.Encoding]::GetEncoding(28591)
    $user = Split-Path $env:USERPROFILE -Leaf
    $bytes = $latin1.GetBytes($user)
    $text = $latin1.GetString([IO.File]::ReadAllBytes($from))
    $clean = $text.Replace("\Users\$($latin1.GetString($bytes))\", "\Users\$('_' * $bytes.Length)\")
    [IO.File]::WriteAllBytes($to, $latin1.GetBytes($clean))
}
$exe = "$root\target\release\Hyper30X.exe"
$name = "Hyper30X-$version"
$dist = "$root\dist"
$out = "$dist\$name"
if (Test-Path $out) { Remove-Item $out -Recurse -Force }
New-Item -ItemType Directory -Force "$out\docs" | Out-Null
Copy-Program $exe "$out\Hyper30X.exe"
Copy-Item "$out\Hyper30X.exe" "$out\Hyper30X Setup.exe"
Copy-Item "$root\README.md", "$root\LICENSE", "$root\hyper30x.example.toml" $out
Copy-Item "$root\docs\*.md" "$out\docs"
# The engines of other authors: GPL-3.0 like Hyper30X; their source is where
# FUENTE.txt says (Belobug's, whose repository is gone, in this repository's
# motor/belobug branch; Darner's also in its motor/darner branch; the two
# Hyper's, changed here, in motor/hyper-amd and motor/hyper-nvidia). Licences:
# the notices of what is compiled into each. Shaders: its replacement shaders,
# which it reads from shader-replace\ beside it.
$repo = 'https://github.com/andresgonzalezvaldivia-ui/Hyper30X'
$larpLicences = @{
    'D3D12MA-LICENSE.txt' = 'crates\larp-gpu\d3d12ma\LICENSE.txt'
    'D3D12MA-NOTICES.txt' = 'crates\larp-gpu\d3d12ma\NOTICES.txt'
    'NIS-LICENSE.txt'     = 'crates\larp-gpu\src\nis\LICENSE.txt'
}
$vodkaLicences = @{
    'D3D12MA-LICENSE.txt'      = 'crates\larp-gpu\d3d12ma\LICENSE.txt'
    'D3D12MA-NOTICES.txt'      = 'crates\larp-gpu\d3d12ma\NOTICES.txt'
    'VI-Ultrawide-CREDITS.txt' = 'crates\larp-ultrawide\CREDITS.txt'
    'opus-COPYING.txt'         = 'third-party\opus-1.5.2\COPYING'
    'libdeflate-COPYING.txt'   = 'third-party\libdeflate-1.27\COPYING'
}
$bundled = @(
    @{ Id = 'hyper-amd'; Exe = 'larp.exe'; Package = 'larp'; Source = "$repo/tree/motor/hyper-amd"; Shaders = $true; Licences = $larpLicences
        Changed = 'larp 1.3.1 para AMD, de LarpCity (https://github.com/larpcity/larp), con los cambios que cuenta esa rama' },
    @{ Id = 'hyper-nvidia'; Exe = 'vodka.exe'; Package = 'larp'; Source = "$repo/tree/motor/hyper-nvidia"; Shaders = $true; Licences = $vodkaLicences
        Changed = 'vodka 0.6.3, de skuza (https://github.com/skuza-oss/vodka), con los cambios que cuenta esa rama' },
    @{ Id = 'larp-amd'; Exe = 'larp.exe'; Package = 'larp'; Source = 'https://github.com/larpcity/larp'; Shaders = $true; Licences = $larpLicences },
    @{ Id = 'larp-nvidia'; Exe = 'larp.exe'; Package = 'larp'; Source = 'https://github.com/larpcity/larp'; Shaders = $true; Licences = $larpLicences },
    @{ Id = 'minixs'; Exe = 'MiniXS.exe'; Package = 'larp'; Source = 'https://github.com/Androtim/MiniXS'; Licences = $larpLicences + @{ 'NOTICE.txt' = 'NOTICE' } },
    @{ Id = 'vodka'; Exe = 'vodka.exe'; Package = 'larp'; Source = 'https://github.com/skuza-oss/vodka'; Shaders = $true; Licences = $vodkaLicences },
    @{ Id = 'belobug'; Exe = 'victory.exe'; Package = 'victory'; Source = "$repo/tree/motor/belobug"; Build = '--features diagnostics' },
    @{ Id = 'victory-amd'; Exe = 'victory.exe'; Package = 'victory'; Source = 'https://github.com/eikkapine/victory-amd' },
    @{ Id = 'darner'; Exe = 'darner.exe'; Package = 'darner'; Source = "https://codefloe.com/TrustNo1/Darner (también en $repo/tree/motor/darner)" }
)
# The replacement shaders an engine no longer uses (its RETIRED list) are
# left out, as its own package does.
function Get-Retired([string] $src) {
    $code = (Get-Content -Raw "$src\crates\larp-gpu\src\shader_replace.rs") -replace '(?m)//.*$', ''
    $list = [regex]::Match($code, '(?s)const RETIRED:\s*&\[&str\]\s*=\s*&\[(.*?)\];')
    [regex]::Matches($list.Groups[1].Value, '"([^"]+)"') | ForEach-Object { $_.Groups[1].Value }
}
foreach ($e in $bundled) {
    $built = "$Engines\target\$($e.Id)\release\$($e.Exe)"
    $src = "$Engines\src\$($e.Id)"
    if (-not (Test-Path $built) -or -not (Test-Path "$src\LICENSE")) {
        Write-Warning "engine $($e.Id) not built (no $built): left out"
        continue
    }
    $dir = "$out\motores\$($e.Id)"
    New-Item -ItemType Directory -Force $dir | Out-Null
    Copy-Program $built "$dir\$($e.Exe)"
    Copy-Item "$src\LICENSE" "$dir\LICENSE"
    if (Test-Path "$src\CREDITS.md") { Copy-Item "$src\CREDITS.md" "$dir\CREDITS.md" }
    if ($e.Licences) {
        New-Item -ItemType Directory -Force "$dir\licencias" | Out-Null
        foreach ($file in $e.Licences.Keys) { Copy-Item "$src\$($e.Licences[$file])" "$dir\licencias\$file" }
    }
    if ($e.Shaders) {
        $retired = @(Get-Retired $src)
        New-Item -ItemType Directory -Force "$dir\shader-replace" | Out-Null
        Get-ChildItem "$src\target\shader-replace" -File |
            Where-Object { $retired -notcontains [IO.Path]::GetFileNameWithoutExtension($_.Name) } |
            Copy-Item -Destination "$dir\shader-replace"
    }
    $commit = (git -C $src rev-parse HEAD).Trim()
    # Through cmd: a tagless commit's complaint on stderr would stop this
    # script in Windows PowerShell.
    $tag = cmd /c "git -C `"$src`" describe --tags --exact-match 2>nul"
    Set-Content -Path "$dir\FUENTE.txt" -Encoding UTF8 -Value @"
Motor $($e.Id) para Hyper30X: $(if ($e.Changed) { $e.Changed } else { "$($e.Exe) compilado sin cambios de su código fuente" }),
con cargo build --release --locked -p $($e.Package)$(if ($e.Build) { " $($e.Build)" }).
Código fuente: $($e.Source)
Versión: $(if ($tag) { "$tag, " })commit $commit
Licencia: GPL-3.0 (LICENSE, al lado)$(if ($e.Licences) { "; lo que lleva dentro de otros, en licencias\" }).
"@
}
# Big Picture's sounds (Kenney's Interface Sounds, CC0), played from
# sonidos\ beside the exe; they live outside the repository, like the engines.
if (Test-Path "$Engines\sonidos") {
    New-Item -ItemType Directory -Force "$out\sonidos" | Out-Null
    Copy-Item "$Engines\sonidos\*" "$out\sonidos"
} else {
    Write-Warning "no sounds in $Engines\sonidos: Big Picture will be silent"
}
$readme = @"
Hyper30X ${version}: títulos de Xbox Series en Windows, optimizado para AMD

1. Descomprime esta carpeta donde quieras.
2. Abre "Hyper30X Setup.exe": lee y acepta los términos, elige las mejoras
   (lo recomendado para tu PC ya está marcado) y apruébalas dos veces: en el
   setup y en la ventana de permisos de Windows. Si eliges la BIOS, mira los
   pasos que te muestra antes de que el PC se reinicie (o hazles una foto).
3. Abre "Hyper30X.exe", elige el exe de tu juego de Xbox (el que está junto
   a MicrosoftGame.config) y pulsa Jugar. La primera vez el motor prepara
   los shaders en la pantalla de inicio: puede tardar media hora.

Necesitas tu propia copia del juego: Hyper30X no trae ninguno.
Hyper30X es software libre (GPL-3.0, ver LICENSE); créditos en README.md.
Los ajustes y las partidas se guardan en %LOCALAPPDATA%\Hyper30X.
"@
Set-Content -Path "$out\LEEME.txt" -Value $readme -Encoding UTF8
$zip = "$dist\$name.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
# Not Compress-Archive: Windows PowerShell's writes backslashes into the zip,
# which some programs unpack as part of the file's name.
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$archive = [IO.Compression.ZipFile]::Open($zip, 'Create')
try {
    Get-ChildItem $out -Recurse -File | Sort-Object FullName | ForEach-Object {
        $entry = $_.FullName.Substring($dist.Length + 1).Replace('\', '/')
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $_.FullName, $entry, 'Optimal') | Out-Null
    }
} finally { $archive.Dispose() }
Get-Item $zip | Select-Object FullName, Length
