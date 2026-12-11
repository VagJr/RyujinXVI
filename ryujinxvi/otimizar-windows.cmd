@echo off
rem Ajustes do Windows (pede administrador uma vez).
powershell -NoProfile -Command "Start-Process powershell -Verb RunAs -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File \"%~dp0bin\otimizar-windows.ps1\"'"
