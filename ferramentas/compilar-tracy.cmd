@echo off
rem RyujinXVI - nucleo com o Tracy (medicao por zonas) em saida\RyujinXVI-tracy. Cliente Tracy 0.14.1.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0compilar.ps1" -Modo tracy %*
echo.
pause
