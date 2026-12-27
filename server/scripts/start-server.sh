#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

if ! command -v node >/dev/null 2>&1; then
  echo "ERROR: Node.js 22.5+ is required. Download from https://nodejs.org/"
  exit 1
fi

export PORT="${PORT:-3001}"
export HOST="${HOST:-0.0.0.0}"
export DB_PATH="${DB_PATH:-./data/starwars-outer-rim.sqlite}"
export SERVER_NAME="${SERVER_NAME:-Star Wars: Outer Rim Dedicated Server}"

mkdir -p ./data
echo "Starting ${SERVER_NAME} on port ${PORT}..."
echo "Players connect with: http://<YOUR-VPS-IP>:${PORT}"
exec node server/dist/index.js
