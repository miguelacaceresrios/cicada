@echo off
rem Doble clic para desinstalar CICADA. Tus piezas de Documentos\CICADA no se tocan.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0uninstall.ps1"
