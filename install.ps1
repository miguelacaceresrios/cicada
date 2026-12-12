<#
.SYNOPSIS
    Instala CICADA desde el código: compila, genera el instalador y lo
    ejecuta.

.DESCRIPTION
    Quien no programa no necesita esto: el instalador, cicada-setup-<versión>.exe,
    está en la página de versiones de GitHub y se instala con doble clic.

    Aquí se usa el mismo instalador, para que instalar desde el código y desde
    GitHub den exactamente lo mismo. Hacen falta Rust (https://rustup.rs) e
    Inno Setup 6 (winget install JRSoftware.InnoSetup).
#>
param(
    # Usar los ejecutables ya compilados en target\release.
    [switch]$SkipBuild,
    # No abrir Studio al terminar.
    [switch]$NoLaunch
)

$ErrorActionPreference = 'Stop'
$studio = Join-Path $env:LOCALAPPDATA 'Programs\CICADA\cicada-studio.exe'

Write-Host ''
Write-Host '  CICADA ' -ForegroundColor Red -NoNewline
Write-Host 'instalación desde el código' -ForegroundColor DarkGray
Write-Host ''

try {
    if (-not $SkipBuild -and -not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw 'Hace falta Rust para compilar CICADA: https://rustup.rs. Si no vas a programar, descarga el instalador de GitHub.'
    }
    $build = Join-Path $PSScriptRoot 'installer\build.ps1'
    # El perfil de todos los días: el de publicar es más pequeño pero tarda
    # minutos en compilar.
    $setup = & $build -SkipBuild:$SkipBuild -CargoProfile release | Select-Object -Last 1

    # Studio guarda lo que no se ha guardado en su sesión al cerrarse, así
    # que se le pide que se cierre y vuelve a abrirse igual que estaba.
    $running = { Get-Process cicada-studio -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $studio } }
    $close = {
        $open = @(& $running)
        if ($open.Count -eq 0) { return }
        Write-Host '  Cerrando CICADA Studio (tus pestañas vuelven al abrirlo)...' -ForegroundColor DarkGray
        foreach ($p in $open) { [void]$p.CloseMainWindow() }
        $deadline = (Get-Date).AddSeconds(15)
        while ((& $running) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 200 }
        if (& $running) { throw 'CICADA Studio no se cerró; ciérralo y vuelve a probar.' }
    }

    # Sin preguntas, como cuando Studio se actualiza. Studio se abre aparte:
    # si lo abriera el instalador, `-Wait` esperaría también a que se cerrase.
    $arguments = @('/SILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CLOSEAPPLICATIONS')
    & $close
    $process = Start-Process $setup -ArgumentList $arguments -Wait -PassThru
    # El 5 es que había algo abierto: alguien abrió Studio a mitad. Otra vez.
    if ($process.ExitCode -eq 5) {
        & $close
        $process = Start-Process $setup -ArgumentList $arguments -Wait -PassThru
    }
    if ($process.ExitCode -ne 0) { throw "el instalador terminó con el código $($process.ExitCode)" }
    if (-not $NoLaunch) {
        Start-Process $studio -WorkingDirectory (Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'CICADA')
    }
}
catch {
    Write-Host ''
    Write-Host "  No se pudo instalar: $($_.Exception.Message)" -ForegroundColor Red
    Write-Host ''
    exit 1
}

Write-Host ''
Write-Host '  CICADA está instalado.' -ForegroundColor Green
Write-Host '  Se desinstala desde Configuración > Aplicaciones, como cualquier programa.' -ForegroundColor DarkGray
Write-Host ''
