#!/usr/bin/env bash
# Output tight 576x1024 RGBA frames to stdout. The private FIFO carries H.264.
set -euo pipefail
if [[ $# != 1 || -t 1 ]]; then
    echo 'Usage: capture-physical.sh USB_SERIAL | FRAME_CONSUMER' >&2
    exit 2
fi
root=$(cd -- "$(dirname -- "$0")/../.." && pwd)
tools="$root/build/pengvin/scrcpy-linux-x86_64-v5.1"
export ADB="$tools/adb"
serial=$1
"$ADB" devices -l | awk -v device="$serial" '$1==device && $2=="device" && / usb:/ {found=1} END {exit !found}' || {
    echo 'Selected USB device is absent or unauthorized.' >&2
    exit 1
}
umask 077
tmp=$(mktemp -d)
capture=
cleanup() {
    if [[ -n $capture ]]; then
        kill "$capture" 2>/dev/null || true
        for ((attempt=0; attempt<20; attempt++)); do
            kill -0 "$capture" 2>/dev/null || break
            sleep .1
        done
        kill -KILL "$capture" 2>/dev/null || true
        wait "$capture" 2>/dev/null || true
    fi
    rm -f -- "$tmp/video.mkv"
    rmdir -- "$tmp"
}
trap cleanup EXIT
trap 'exit 130' INT TERM
mkfifo "$tmp/video.mkv"
limit=()
if [[ ${FRUITBRIDGE_CAPTURE_SECONDS:-} =~ ^[1-9][0-9]*$ ]]; then
    limit=(--time-limit="$FRUITBRIDGE_CAPTURE_SECONDS")
fi
"$tools/scrcpy" "${limit[@]}" --serial="$serial" --no-window --no-audio --no-control --video-codec=h264 \
    --max-size=1024 --max-fps=30 --record-format=mkv --record="$tmp/video.mkv" >&2 &
capture=$!
# Open both FIFO ends in the launcher so early scrcpy failure cannot strand the reader.
# Close the temporary writer as soon as scrcpy opens the FIFO.
exec {guard}<>"$tmp/video.mkv"
for ((i=0;i<200;i++)); do
    kill -0 "$capture" 2>/dev/null || exit 1
    if [[ -n $(find "/proc/$capture/fd" -lname "$tmp/video.mkv" -print -quit 2>/dev/null) ]]; then break; fi
    sleep .05
done
((i<200)) || exit 1
exec {video}<"$tmp/video.mkv"
exec {guard}>&-
ffmpeg -hide_banner -loglevel error -threads 2 -probesize 32768 -analyzeduration 0 \
    -i pipe:0 -an -vf 'scale=576:1024:force_original_aspect_ratio=decrease,pad=576:1024:(ow-iw)/2:(oh-ih)/2' \
    -fps_mode passthrough -pix_fmt rgba -f rawvideo pipe:1 <&"$video"
