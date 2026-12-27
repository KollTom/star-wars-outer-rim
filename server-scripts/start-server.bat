@echo off
cd /d "%~dp0"
if "%PORT%"=="" set PORT=3001
if "%HOST%"=="" set HOST=0.0.0.0
if "%DB_PATH%"=="" set DB_PATH=.\data\starwars_outer_rim.sqlite
if "%SERVER_NAME%"=="" set SERVER_NAME=Star Wars: Outer Rim Dedicated Server
echo Starting %SERVER_NAME% on http://%HOST%:%PORT% ...
starwars-outer-rim-server.exe
pause
