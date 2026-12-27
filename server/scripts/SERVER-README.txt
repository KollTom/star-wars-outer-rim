STAR WARS: OUTER RIM — Dedicated Server (1-Click Package)
========================================================

Requirements:
- Node.js 22.5 or newer (https://nodejs.org/)
  (Uses Node 22 built-in SQLite — ZERO compilation needed!)
  OR Docker (docker compose up -d --build)

Linux / VPS Quick Start:
  chmod +x start-server.sh
  ./start-server.sh

Windows Quick Start:
  Double-click start-server.bat

Default Port: TCP 3001 (Open port 3001 in your VPS firewall / router).
Players enter: http://<YOUR-VPS-IP>:3001 on the game's Launch Screen.
All accounts, locked Heroes, ships, planetary builds, and cloud sync saves
persist inside ./data/starwars-outer-rim.sqlite.

Optional Environment Variables:
  PORT=3001
  HOST=0.0.0.0
  DB_PATH=./data/starwars-outer-rim.sqlite
  SERVER_NAME="My Friends Star Wars Server"
