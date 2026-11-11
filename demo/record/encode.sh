#!/usr/bin/env bash
# Turns frames from capture.sh into an H.264 video at their real pace, with every stretch where
# nothing changes for longer than MAX_STILL seconds (waiting for the AI) shortened to that.
#
#   demo/record/encode.sh FRAMES_DIR OUT.mp4 [MAX_STILL]
set -euo pipefail

dir=${1:?usage: encode.sh FRAMES_DIR OUT.mp4 [MAX_STILL]}
out=${2:?usage: encode.sh FRAMES_DIR OUT.mp4 [MAX_STILL]}
max_still=${3:-2.5}
list=$(mktemp)
trap 'rm -f "$list"' EXIT

# A frame that differs from the last kept one only in a few pixels (a spinner, a blinking cursor)
# only lengthens the still; the still is capped at MAX_STILL seconds. Needs Pillow for that; without
# it only identical frames count as still.
python3 -I - "$dir" "$max_still" > "$list" <<'PY'
import hashlib, os, sys
d, cap = sys.argv[1], float(sys.argv[2])
times = [float(t) for t in open(os.path.join(d, 'times.txt'))]
frames = sorted(f for f in os.listdir(d) if f.endswith('.jpg'))[:len(times)]
try:
    from PIL import Image, ImageChops
    def look(f):
        return Image.open(os.path.join(d, f)).convert('L').resize((480, 312))
    def same(a, b):
        hist = ImageChops.difference(a, b).histogram()
        return sum(hist[24:]) < 120  # pixels that changed visibly, out of about 150 000
except ImportError:
    def look(f):
        return hashlib.md5(open(os.path.join(d, f), 'rb').read()).hexdigest()
    def same(a, b):
        return a == b
kept, still, last = [], 0.0, None
for i, f in enumerate(frames):
    dur = (times[i + 1] - times[i]) if i + 1 < len(times) else 0.2
    now = look(f)
    if kept and same(now, last):
        kept[-1][1] += min(dur, max(0.0, cap - still))
        still += dur
    else:
        still, last = 0.0, now
        kept.append([f, dur])
for f, dur in kept:
    print(f"file '{os.path.abspath(os.path.join(d, f))}'\nduration {max(dur, 0.04):.3f}")
print(f"file '{os.path.abspath(os.path.join(d, kept[-1][0]))}'")
PY
ffmpeg -loglevel error -y -f concat -safe 0 -i "$list" -vf "scale=trunc(iw/4)*2:trunc(ih/4)*2,format=yuv420p" -r 30 -c:v libx264 -crf 23 -preset slow -movflags +faststart "$out"
echo "$out"
