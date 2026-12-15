@echo off
rem RyujinXVI - compila o nucleo e o launcher na pasta RyujinXVI ao lado do codigo (x86-64-v3, a versao de publicar).
rem   compilar.cmd -Nativo                     com as instrucoes do seu processador (so para o seu PC)
rem   compilar.cmd -ShadersDe C:\...\shader-replace   sem o DXC, com os shaders prontos do release
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0compilar.ps1" -Modo normal %*
echo.
pause
