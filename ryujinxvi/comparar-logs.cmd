@echo off
rem Compara as ultimas partidas na mesma quantidade de draws e da o veredito.
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\comparar-logs.ps1" 
pause
