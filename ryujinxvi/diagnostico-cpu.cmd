@echo off
rem Mede clock, RAM, VBS e as threads do jogo (rode com o jogo aberto).
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\diagnostico-cpu.ps1" 
pause
