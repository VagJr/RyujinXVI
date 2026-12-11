@echo off
rem Joga com a copia com Tracy (rode compilar-tracy.cmd antes e abra o tracy-profiler).
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\ryujinxvi.ps1" -Versao tracy
pause
