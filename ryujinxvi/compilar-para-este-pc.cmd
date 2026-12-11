@echo off
rem Compila o ryujinxvi.exe com as instrucoes do SEU processador (so roda nele).
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\compilar.ps1" -Etapa nativo
pause
