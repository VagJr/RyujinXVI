@echo off
rem Compila a copia com o profiler Tracy em app-tracy.
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\compilar.ps1" -Etapa tracy
pause
