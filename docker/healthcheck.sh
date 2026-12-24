#!/usr/bin/env bash
# Aplikasi hanya menjawab host yang sama dengan APP_URL, jadi host itu dikirim apa adanya.
host="${APP_URL#*://}"
exec 3<>"/dev/tcp/127.0.0.1/${SERVER_PORT}" || exit 1
printf 'GET /up HTTP/1.1\r\nHost: %s\r\nConnection: close\r\n\r\n' "${host%%/*}" >&3
read -r _ status _ <&3
[[ "$status" == 200 ]]
