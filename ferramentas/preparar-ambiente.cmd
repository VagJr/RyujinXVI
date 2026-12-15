@echo off
rem RyujinXVI - confere Rust, compilador C++, DXC, Node.js e Git para compilar (nao baixa instaladores).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0preparar-ambiente.ps1" %*
echo.
pause
