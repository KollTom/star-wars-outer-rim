#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
chmod +x ./starwars-outer-rim
exec ./starwars-outer-rim "$@"
