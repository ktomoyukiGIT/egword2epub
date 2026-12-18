#!/bin/bash
# アイコンを作り直す。元は desktop/icons/src/icon.svg
#   アプリ：desktop/icons/（32x32・128x128・128x128@2x・icon.png・icon-1024.png・icon.ico）。Mac の .icns は build_mac.sh が icon-1024.png から作る
#   ブラウザ版：app/static/（icon.png・icon-192.png）。直したら app/ で node build.mjs を実行して dist/ にも写す
# 使うもの：rsvg-convert（librsvg）と ImageMagick（magick か convert）
#   Mac：brew install librsvg imagemagick　　Debian・Ubuntu：sudo apt install librsvg2-bin imagemagick
# 使い方：bash desktop/icons/make_icons.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
SRC=desktop/icons/src/icon.svg
command -v rsvg-convert >/dev/null || { echo "rsvg-convert がありません（librsvg を入れてください）"; exit 1; }
if command -v magick >/dev/null; then IM=magick; elif command -v convert >/dev/null; then IM=convert; else echo "ImageMagick がありません"; exit 1; fi
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
png() { rsvg-convert -w "$1" -h "$1" "$SRC" -o "$2"; }
png 32 desktop/icons/32x32.png
png 128 desktop/icons/128x128.png
png 256 desktop/icons/128x128@2x.png
png 512 desktop/icons/icon.png
png 1024 desktop/icons/icon-1024.png
png 512 app/static/icon.png
png 192 app/static/icon-192.png
for s in 16 24 32 48 64 128 256; do png "$s" "$TMP/$s.png"; done
$IM "$TMP"/16.png "$TMP"/24.png "$TMP"/32.png "$TMP"/48.png "$TMP"/64.png "$TMP"/128.png "$TMP"/256.png desktop/icons/icon.ico
echo "アイコンを作り直しました"
