#!/usr/bin/env bash
# Validate the data, build the SQLite database and the static site, then serve it locally.
# Usage: ./run-site.sh        (PORT=8000 by default)
set -euo pipefail

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
port=${PORT:-8000}
cd "$repo_root"

echo "Site will be at http://127.0.0.1:${port}/ (Ctrl-C to stop)"
cargo run -q -p travlyng-build -- all

exec python3 -m http.server "$port" --bind 127.0.0.1 --directory build/site
