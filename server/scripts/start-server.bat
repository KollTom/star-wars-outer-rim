@echo off
title STAR WARS: OUTER RIM - Dedicated Server
cd /d "%~dp0"

where node >nul 2>nul
if errorlevel 1 (
  echo ERROR: Node.js 22.5+ is required. Download from https://nodejs.org/
  pause
  exit /b 1
)

if "%PORT%"=="" set PORT=3001
if "%HOST%"=="" set HOST=0.0.0.0
if "%DB_PATH%"=="" set DB_PATH=./data/starwars-outer-rim.sqlite
if "%SERVER_NAME%"=="" set SERVER_NAME=Star Wars: Outer Rim Dedicated Server

if not exist data mkdir data
echo Starting %SERVER_NAME% on port %PORT%...
echo Players connect with: http://YOUR-IP:%PORT%
node server\dist\index.js
pause
