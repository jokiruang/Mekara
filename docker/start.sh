#!/usr/bin/env bash
# Website dan penjadwal dalam satu container. Kalau salah satunya mati, container berhenti supaya dinyalakan ulang.
export SERVER_PORT="${PORT:-8000}"

./mekara schedule:work &
./mekara serve &

trap 'kill $(jobs -p) 2>/dev/null' TERM INT
wait -n
code=$?
kill $(jobs -p) 2>/dev/null
wait
exit "$code"
