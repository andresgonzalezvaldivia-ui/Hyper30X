# Hyper30X: the release package. Builds the launcher (unless -NoBuild), then
# puts what a player needs in dist\Hyper30X-<version>\ and zips it into
# dist\Hyper30X-<version>.zip: Hyper30X.exe, its copy Hyper30X Setup.exe
# (the same program: by that name it opens the setup), LEEME.txt, README.md,
# LICENSE, hyper30x.example.toml and docs\. dist\ is not committed.
param([switch] $NoBuild)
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
