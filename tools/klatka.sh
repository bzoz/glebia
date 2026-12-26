#!/usr/bin/env bash
# Tasma filmowa z jednej sceny: tools/klatka.sh arkusz.png sekundy ile_klatek "czas:polecenie" ...
# ROZMIAR i GESTOSC ustawia sie zmiennymi, domyslnie stojacy telefon.
set -eu
cd "$(dirname "$0")/.."
out=$1 secs=$2 n=$3; shift 3
v=${out%.png}.mp4
target-gra/release/film.exe "$v" "$secs" --size "${ROZMIAR:-780x1688}" --dpi "${GESTOSC:-2}" --klatki 30 "0.01:ziarno ${ZIARNO:-2}" "0.05:klik Próba" "$@" | tail -1
ffmpeg -v error -y -i "$v" -vf "select='not(mod(n+1\,$((secs * 30 / n))))',scale=$((1800 / n)):-1,tile=${n}x1" -frames:v 1 "$out"
