#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p masks
for svg in icons/*.svg; do
  name=$(basename "$svg" .svg | tr - _)
  sed 's/stroke-width="2"/stroke-width="1.8"/' "$svg" | cairosvg - -s 4 -f png | convert png:- -resize 32x32 -alpha extract -depth 8 gray:- > "masks/$name.bin"
  test "$(wc -c < "masks/$name.bin")" -eq 1024
done
for opt in "cup #93969d" "awake #007aff" "logo #ff8022"; do
  set -- $opt
  sed "s/currentColor/$2/g;s/stroke-width=\"2\"/stroke-width=\"2.35\"/" icons/coffee.svg | cairosvg - -s 4 -f png | convert png:- -define icon:auto-resize=32,16 "$1.ico"
done
