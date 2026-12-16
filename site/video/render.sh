#!/usr/bin/env bash
# Renders site/assets/film.mp4 and film-poster.webp.
# Needs public/frames/ from the app's renderer: `./render.sh frames` applies frame-exporter.patch, runs the
# ignored export test, then reverts the patch (no app code changes stay behind).
set -euo pipefail
cd "$(dirname "$0")"
assets=../assets

if [[ ${1:-} == frames ]]; then
	# Word-timed lyrics from LastWave, as the app fetches them; the film uses only each song's chorus.
	mkdir -p public/frames/lyrics
	lw() { curl -fsS -m 30 -G https://clashgram.org/v1/lyrics --data-urlencode "title=$2" --data-urlencode "artist=$3" -o "public/frames/lyrics/$1"; }
	lw never-lost.json 'Never Lost' 'Elevation Worship'
	lw great-is.json 'Great Is' 'Elevation Worship'
	lw washed.json 'Washed' 'Elevation Rhythm'
	# The releases' covers (Apple's artwork CDN), as the app would show them from the player.
	mkdir -p public/frames/art
	cover() { curl -fsS -m 30 "https://is1-ssl.mzstatic.com/image/thumb/$2/600x600bb.png" -o "public/frames/art/$1.png"; }
	cover 0 Music124/v4/68/af/3b/68af3bae-1692-fe0e-baa8-d6bd842d0ce8/886448095903.jpg
	cover 1 Music221/v4/09/ed/96/09ed96d1-f44b-68c4-23f6-6e9402254952/196872171969.jpg
	cover 2 Music211/v4/9d/7a/d1/9d7ad145-0308-f659-164b-73713709cce3/196873547404.jpg
	git -C ../.. apply site/video/frame-exporter.patch
	trap 'git -C ../.. apply -R site/video/frame-exporter.patch' EXIT
	(cd ../../desktop && cargo test --release -p lyrics-island export_video_frames -- --ignored)
fi

npx remotion render src/index.ts Film out/film-raw.mp4 --codec=h264 --crf=14 --muted --concurrency="${CONCURRENCY:-2}"
# Flat drawn graphics: x264's animation tuning at CRF 22 keeps the 51 s, 60 fps film near 2 MB (looks the same as CRF 12).
ffmpeg -y -loglevel error -i out/film-raw.mp4 -an -c:v libx264 -preset veryslow -tune animation -crf "${CRF:-22}" \
	-pix_fmt yuv420p -r 60 -movflags +faststart "$assets/film.mp4"
# Poster: the open card mid-chorus (film 22.5 s).
ffmpeg -y -loglevel error -ss 22.5 -i "$assets/film.mp4" -frames:v 1 -c:v libwebp -quality 80 "$assets/film-poster.webp"
ls -l "$assets/film.mp4" "$assets/film-poster.webp"
