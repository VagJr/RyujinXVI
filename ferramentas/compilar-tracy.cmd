@echo off
rem RyujinXVI - nucleo com o Tracy (medicao por zonas) na pasta RyujinXVI-tracy ao lado do codigo. Cliente Tracy 0.14.1.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0compilar.ps1" -Modo tracy %*
echo.
pause
