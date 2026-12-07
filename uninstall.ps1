<#
.SYNOPSIS
    Desinstala CICADA. Tus piezas de Documentos\CICADA no se tocan.

.DESCRIPTION
    Lo mismo que Configuración > Aplicaciones > CICADA > Desinstalar: lanza
    el desinstalador que dejó el instalador.
#>

$ErrorActionPreference = 'Stop'
$dest = Join-Path $env:LOCALAPPDATA 'Programs\CICADA'
$uninstaller = Get-ChildItem $dest -Filter 'unins*.exe' -ErrorAction SilentlyContinue | Select-Object -First 1

if (-not $uninstaller) {
    Write-Host ''
    Write-Host '  CICADA no está instalado en esta cuenta.' -ForegroundColor Yellow
    Write-Host ''
    exit 0
}
Start-Process $uninstaller.FullName -Wait
