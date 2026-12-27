#!/usr/bin/env bash
# Czeka, az strona poda wersje z HEAD, i otwiera ja w Chrome. Sama galaz gh-pages nie wystarcza: Pages publikuje ja z opoznieniem.
# Uzycie: tools/wdrozenie.sh zrzut.png [kroki przegladarki...]
set -euo pipefail
cd "$(dirname "$0")/.."
V=$(git rev-parse --short=7 HEAD)
U=https://bzoz.github.io/glebia/
for _ in $(seq 1 60); do
  if curl -s "$U" | grep -q "glebia.js?v=$V"; then
    echo "strona podaje $V"
    exec python tools/przegladarka.py "$1" --adres "$U" "${@:2}"
  fi
  sleep 10
done
echo "strona po 10 minutach nadal nie podaje $V"
exit 1
