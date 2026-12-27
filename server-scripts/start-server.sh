#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PORT="${PORT:-3001}"
export HOST="${HOST:-0.0.0.0}"
export DB_PATH="${DB_PATH:-./data/starwars_outer_rim.sqlite}"
export SERVER_NAME="${SERVER_NAME:-Star Wars: Outer Rim Dedicated Server}"
chmod +x ./starwars-outer-rim-server
echo "Starting $SERVER_NAME on http://$HOST:$PORT ..."
exec ./starwars-outer-rim-server
