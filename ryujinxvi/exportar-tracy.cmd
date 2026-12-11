@echo off
rem Resume uma captura do Tracy de Downloads em dois CSV em logs\, com o nome da captura.
rem Sem argumento: a captura .tracy mais nova. Ex.: exportar-tracy.cmd calmo
set TRACY=
for /f "delims=" %%f in ('dir /s /b "%USERPROFILE%\Downloads\tracy-csvexport.exe" 2^>nul') do if not defined TRACY set TRACY=%%f
set CAP=
if not "%~1"=="" set CAP=%USERPROFILE%\Downloads\%~1.tracy
if "%CAP%"=="" for /f "delims=" %%f in ('dir /b /o-d "%USERPROFILE%\Downloads\*.tracy" 2^>nul') do if not defined CAP set CAP=%USERPROFILE%\Downloads\%%f
if not defined TRACY ( echo Nao achei o tracy-csvexport.exe em Downloads ^(Tracy 0.14.1^) & pause & exit /b 1 )
if not exist "%CAP%" ( echo Nao achei a captura %CAP% & pause & exit /b 1 )
for %%n in ("%CAP%") do set NOME=%%~nn
if not exist "%~dp0logs" mkdir "%~dp0logs"
echo Exportando %CAP% ... (pode levar alguns minutos; espere o Tracy terminar de salvar antes)
"%TRACY%" -s ";" "%CAP%" > "%~dp0logs\tracy-total-%NOME%.csv"
"%TRACY%" -e -s ";" "%CAP%" > "%~dp0logs\tracy-self-%NOME%.csv"
echo Pronto: logs\tracy-total-%NOME%.csv e logs\tracy-self-%NOME%.csv
pause
