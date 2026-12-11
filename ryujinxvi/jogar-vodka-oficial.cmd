@echo off
rem Joga com o vodka.exe 0.5.4 oficial, para comparar com o port.
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\ryujinxvi.ps1" -Versao oficial
pause
