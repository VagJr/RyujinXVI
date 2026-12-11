@echo off
rem Compila o ryujinxvi.exe para qualquer CPU com AVX2 (o do release).
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\compilar.ps1" -Etapa publico
pause
