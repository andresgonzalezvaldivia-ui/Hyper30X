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
$exe = "$root\target\release\Hyper30X.exe"
$name = "Hyper30X-$version"
$dist = "$root\dist"
$out = "$dist\$name"
if (Test-Path $out) { Remove-Item $out -Recurse -Force }
New-Item -ItemType Directory -Force "$out\docs" | Out-Null
Copy-Item $exe "$out\Hyper30X.exe"
Copy-Item $exe "$out\Hyper30X Setup.exe"
Copy-Item "$root\README.md", "$root\LICENSE", "$root\hyper30x.example.toml" $out
Copy-Item "$root\docs\*.md" "$out\docs"
# The engines of other authors: GPL-3.0 like Hyper30X; their source is where
# FUENTE.txt says (Belobug's, whose repository is gone, in this repository's
# motor/belobug branch; Darner's also in its motor/darner branch).
$bundled = @(
    @{ Id = 'belobug'; Exe = 'victory.exe'; Package = 'victory'; Source = 'https://github.com/andresgonzalezvaldivia-ui/Hyper30X/tree/motor/belobug'; Build = '--features diagnostics' },
    @{ Id = 'victory-amd'; Exe = 'victory.exe'; Package = 'victory'; Source = 'https://github.com/eikkapine/victory-amd'; Build = '' },
    @{ Id = 'darner'; Exe = 'darner.exe'; Package = 'darner'; Source = 'https://codefloe.com/TrustNo1/Darner (también en https://github.com/andresgonzalezvaldivia-ui/Hyper30X/tree/motor/darner)'; Build = '' }
)
foreach ($e in $bundled) {
    $built = "$Engines\target\$($e.Id)\release\$($e.Exe)"
    $src = "$Engines\src\$($e.Id)"
    if (-not (Test-Path $built) -or -not (Test-Path "$src\LICENSE")) {
        Write-Warning "engine $($e.Id) not built (no $built): left out"
        continue
    }
    $dir = "$out\motores\$($e.Id)"
    New-Item -ItemType Directory -Force $dir | Out-Null
    Copy-Item $built "$dir\$($e.Exe)"
    Copy-Item "$src\LICENSE" "$dir\LICENSE"
    if (Test-Path "$src\CREDITS.md") { Copy-Item "$src\CREDITS.md" "$dir\CREDITS.md" }
    $commit = (git -C $src rev-parse HEAD).Trim()
    # Through cmd: a tagless commit's complaint on stderr would stop this
    # script in Windows PowerShell.
    $tag = cmd /c "git -C `"$src`" describe --tags --exact-match 2>nul"
    Set-Content -Path "$dir\FUENTE.txt" -Encoding UTF8 -Value @"
Motor $($e.Id) para Hyper30X: $($e.Exe) compilado sin cambios de su código
fuente, con cargo build --release --locked -p $($e.Package)$(if ($e.Build) { " $($e.Build)" }).
Código fuente: $($e.Source)
Versión: $(if ($tag) { "$tag, " })commit $commit
Licencia: GPL-3.0 (LICENSE, al lado).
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
   a MicrosoftGame.config) y pulsa Jugar. La primera vez, antes, Preparar.

Necesitas tu propia copia del juego: Hyper30X no trae ninguno.
Hyper30X es software libre (GPL-3.0, ver LICENSE); créditos en README.md.
Los ajustes y las partidas se guardan en %LOCALAPPDATA%\Hyper30X.
"@
Set-Content -Path "$out\LEEME.txt" -Value $readme -Encoding UTF8
$zip = "$dist\$name.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path $out -DestinationPath $zip -CompressionLevel Optimal
Get-Item $zip | Select-Object FullName, Length
