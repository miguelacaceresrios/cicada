@echo off
rem Doble clic para instalar CICADA.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1" %*
rem Si algo falla, la ventana espera para poder leer el error. Si va bien,
rem Studio ya se abre solo y basta con dejar ver el resumen unos segundos.
if errorlevel 1 (pause) else (timeout /t 10)
