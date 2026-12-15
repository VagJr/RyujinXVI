@echo off
rem RyujinXVI - compilacao com PGO: versao de treino, voce joga 10-15 min, versao final otimizada.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0compilar-pgo.ps1" %*
echo.
pause
