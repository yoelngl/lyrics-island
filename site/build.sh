#!/usr/bin/env bash
# Builds the deployable site into site/dist/: index.html, styles.css and main.js minified, assets and vendor copied.
# Sources stay readable; deploy dist/. Needs Node (npx fetches the minifiers on first run).
# SITE_URL=https://example.com/ ./build.sh also adds what needs the public address: canonical link, og:url,
# absolute share image (link previews need it) and sitemap.xml.
set -euo pipefail
cd "$(dirname "$0")"
rm -rf dist
mkdir -p dist
cp -r assets vendor llms.txt dist/
npx --yes esbuild@0.25 main.js --minify --target=es2022 --outfile=dist/main.js --log-level=warning
npx --yes esbuild@0.25 styles.css --minify --outfile=dist/styles.css --log-level=warning
html=index.html
printf 'User-agent: *\nAllow: /\n' > dist/robots.txt
if [[ -n ${SITE_URL:-} ]]; then
	url="${SITE_URL%/}/"
	html=$(mktemp)
	sed -e "s|content=\"assets/film-poster.webp\"|content=\"${url}assets/film-poster.webp\"|" \
		-e "s|</title>|</title>\n<link rel=\"canonical\" href=\"${url}\">\n<meta property=\"og:url\" content=\"${url}\">|" index.html > "$html"
	printf '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>%s</loc><lastmod>%s</lastmod></url></urlset>\n' \
		"$url" "$(date +%F)" > dist/sitemap.xml
	printf 'Sitemap: %ssitemap.xml\n' "$url" >> dist/robots.txt
fi
npx --yes html-minifier-terser@7 --collapse-whitespace --conservative-collapse --remove-comments --minify-js true -o dist/index.html "$html"
# Content Security Policy, with the hash of the inline theme script as minified; nginx adds frame-ancestors (meta can't).
# Outside: lyrics (clashgram.org), covers (mzstatic.com), the latest release (api.github.com).
node -e '
const fs = require("fs"), crypto = require("crypto"), f = process.argv[1];
let html = fs.readFileSync(f, "utf8");
const hashes = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)]
	.map((m) => `'"'"'sha256-${crypto.createHash("sha256").update(m[1]).digest("base64")}'"'"'`);
const csp = [
	"default-src '"'"'self'"'"'",
	`script-src '"'"'self'"'"' ${hashes.join(" ")}`,
	"style-src '"'"'self'"'"' '"'"'unsafe-inline'"'"'",
	"img-src '"'"'self'"'"' data: https://*.mzstatic.com",
	"connect-src '"'"'self'"'"' https://api.github.com https://clashgram.org",
	"object-src '"'"'none'"'"'",
	"base-uri '"'"'self'"'"'",
	"form-action '"'"'self'"'"'",
].join("; ");
html = html.replace(/<meta charset="utf-8">/, (m) => `${m} <meta http-equiv="Content-Security-Policy" content="${csp}">`);
fs.writeFileSync(f, html);
' dist/index.html
wc -c index.html styles.css main.js | sed 's/^/source /'
wc -c dist/index.html dist/styles.css dist/main.js | sed 's/^/dist   /'
