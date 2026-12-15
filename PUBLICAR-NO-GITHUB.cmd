@echo off
rem RyujinXVI - publica o codigo no seu GitHub e cria a versao que os launchers baixam sozinhos.
rem Na primeira vez pergunta o endereco do repositorio (crie antes um repositorio VAZIO em github.com/new).
rem   PUBLICAR-NO-GITHUB.cmd              codigo + versao compilada (PGO se houver anotacoes)
rem   PUBLICAR-NO-GITHUB.cmd -SoCodigo    so o codigo
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0ferramentas\publicar-github.ps1" %*
echo.
pause
