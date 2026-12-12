<#
.SYNOPSIS
    Compila CICADA y genera el instalador, dist\cicada-setup-<versión>.exe.

.DESCRIPTION
    Hace falta Inno Setup 6.7 o posterior: winget install JRSoftware.InnoSetup
    La versión sale de Cargo.toml, así que el instalador, la CLI y Studio
    dicen siempre lo mismo.
#>
param(
    # Usar los ejecutables ya compilados en target\<perfil>.
    [switch]$SkipBuild,
    # `dist` (lo que se publica: más pequeño, tarda minutos) o `release`.
    [ValidateSet('dist', 'release')]
    [string]$CargoProfile = 'dist'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot

$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value

$iscc = @(
    (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source,
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
    (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'),
    (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe')
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $iscc) {
    throw 'Hace falta Inno Setup 6.7 o posterior para generar el instalador: winget install JRSoftware.InnoSetup'
}

if (-not $SkipBuild) {
    cargo build --profile $CargoProfile -p cicada-studio -p cicada-cli --manifest-path (Join-Path $root 'Cargo.toml')
    if ($LASTEXITCODE -ne 0) { throw 'La compilación falló: el error está justo encima.' }
}

& $iscc "/DAppVersion=$version" "/DProfile=$CargoProfile" /Q (Join-Path $PSScriptRoot 'cicada.iss')
if ($LASTEXITCODE -ne 0) { throw 'Inno Setup no pudo generar el instalador.' }

$setup = Join-Path $root "dist\cicada-setup-$version.exe"
Write-Host "Instalador: $setup"
$setup
