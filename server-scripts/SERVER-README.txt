STAR WARS: OUTER RIM v4.0 — Dedicated Server (Native Rust)
===========================================================

No Node.js, Python, or runtime installation required.

Linux VPS:
  chmod +x start-server.sh starwars-outer-rim-server
  ./start-server.sh

Windows:
  Double-click start-server.bat

Open TCP port 3001 on your firewall/VPS so friends can connect by entering
YOUR_SERVER_IP:3001 on the Launch Screen.

Environment variables (optional):
  PORT=3001
  HOST=0.0.0.0
  DB_PATH=./data/starwars_outer_rim.sqlite
  SERVER_NAME="My Outer Rim Server"
