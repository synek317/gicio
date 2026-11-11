#!/usr/bin/env bash
# Records one window as numbered JPEG frames, about five a second, until OUT_DIR/stop exists or
# Ctrl+C. OUT_DIR/times.txt gets the time of each frame, for encode.sh.
#
#   demo/record/capture.sh WINDOW_ID OUT_DIR
set -euo pipefail

win=${1:?usage: capture.sh WINDOW_ID OUT_DIR}
out=${2:?usage: capture.sh WINDOW_ID OUT_DIR}
mkdir -p "$out"
rm -f "$out/stop" "$out/times.txt" "$out"/*.jpg
i=0
while [ ! -e "$out/stop" ]; do
  printf -v frame '%s/%06d.jpg' "$out" "$i"
  screencapture -x -o -t jpg -l"$win" "$frame" || break
  perl -MTime::HiRes=time -e 'printf "%.3f\n", time' >> "$out/times.txt"
  i=$((i + 1))
  sleep 0.15
done
echo "$i frames in $out"
