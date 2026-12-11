@echo off
rem Joga com o RyujinXVI (o port).
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\ryujinxvi.ps1" -Versao ryujinxvi
pause
