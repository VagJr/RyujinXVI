@echo off
rem RyujinXVI - para quem mexe na interface do launcher: refaz launcher\dist-pronto (precisa do Node.js).
cd /d "%~dp0..\launcher"
call corepack pnpm install --frozen-lockfile || goto :erro
call corepack pnpm run build || goto :erro
if exist dist-pronto rmdir /s /q dist-pronto
xcopy /e /i /q dist dist-pronto >nul
echo Pronto: launcher\dist-pronto atualizado.
pause
exit /b 0
:erro
echo Falhou. Instale o Node.js LTS (nodejs.org) e rode "corepack enable".
pause
exit /b 1
