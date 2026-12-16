#!/usr/bin/env bash
# Builds the deployable site into site/dist/: index.html, styles.css and main.js minified, assets and vendor copied.
# Sources stay readable; deploy dist/. Needs Node (npx fetches the minifiers on first run).
# SITE_URL=https://example.com/ ./build.sh also adds what needs the public address: canonical link, og:url, hreflang
# links, absolute share image (link previews need it), the Indonesian page at id/ (prerendered, see prerender-id.cjs)
# and sitemap.xml. Guides in guides/<slug>.html become <slug>/index.html.
set -euo pipefail
cd "$(dirname "$0")"
rm -rf dist
mkdir -p dist
# google*.html, BingSiteAuth.xml and the IndexNow key (<32 hex>.txt): search engine ownership files; they must stay online.
cp -r assets vendor llms.txt google*.html BingSiteAuth.xml [0-9a-f]*.txt dist/
npx --yes esbuild@0.25 main.js --minify --target=es2022 --outfile=dist/main.js --log-level=warning
npx --yes esbuild@0.25 styles.css --minify --outfile=dist/styles.css --log-level=warning
html=index.html
printf 'User-agent: *\nAllow: /\n' > dist/robots.txt
minify() { npx --yes html-minifier-terser@7 --collapse-whitespace --conservative-collapse --remove-comments --minify-js true -o "$2" "$1"; }
guides=()
for g in guides/*.html; do
	slug=$(basename "$g" .html)
	guides+=("$slug")
	mkdir -p "dist/$slug"
	minify "$g" "dist/$slug/index.html"
done
mkdir -p dist/guides
npx --yes esbuild@0.25 guides/guide.css --minify --outfile=dist/guides/guide.css --log-level=warning
pages=(dist/index.html)
for slug in "${guides[@]}"; do pages+=("dist/$slug/index.html"); done
if [[ -n ${SITE_URL:-} ]]; then
	url="${SITE_URL%/}/"
	html=$(mktemp)
	alt="<link rel=\"alternate\" hreflang=\"en\" href=\"${url}\">\n<link rel=\"alternate\" hreflang=\"id\" href=\"${url}id/\">\n<link rel=\"alternate\" hreflang=\"x-default\" href=\"${url}\">"
	sed -e "s|content=\"assets/film-poster.webp?v=2\"|content=\"${url}assets/film-poster.webp?v=2\"|" \
		-e "s|</title>|</title>\n<link rel=\"canonical\" href=\"${url}\">\n<meta property=\"og:url\" content=\"${url}\">\n${alt}|" index.html > "$html"
	# Indonesian page: linkedom from a throwaway npm prefix (kept out of the repo).
	dom=$(mktemp -d)
	npm install --silent --no-audit --no-fund --prefix "$dom" linkedom@0.18 >/dev/null
	id_html=$(mktemp)
	NODE_PATH="$dom/node_modules" node prerender-id.cjs "$html" main.js "$id_html" "$url"
	mkdir -p dist/id
	minify "$id_html" dist/id/index.html
	pages+=(dist/id/index.html)
	{
		printf '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n'
		for loc in "$url" "${url}id/"; do
			printf '<url><loc>%s</loc><lastmod>%s</lastmod><xhtml:link rel="alternate" hreflang="en" href="%s"/><xhtml:link rel="alternate" hreflang="id" href="%sid/"/></url>\n' "$loc" "$(date +%F)" "$url" "$url"
		done
		for slug in "${guides[@]}"; do printf '<url><loc>%s%s/</loc><lastmod>%s</lastmod></url>\n' "$url" "$slug" "$(date +%F)"; done
		printf '</urlset>\n'
	} > dist/sitemap.xml
	printf 'Sitemap: %ssitemap.xml\n' "$url" >> dist/robots.txt
fi
minify "$html" dist/index.html
# Content Security Policy, with the hashes of each page's inline scripts as minified; nginx adds frame-ancestors (meta
# can't). Outside: lyrics (clashgram.org), covers (mzstatic.com), the latest release (api.github.com).
for page in "${pages[@]}"; do node -e '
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
if (!/<meta charset="utf-8">/i.test(html)) throw new Error(`${f}: no <meta charset="utf-8"> to put the CSP after`);
html = html.replace(/<meta charset="utf-8">/i, (m) => `${m} <meta http-equiv="Content-Security-Policy" content="${csp}">`);
fs.writeFileSync(f, html);
' "$page"; done
wc -c index.html styles.css main.js | sed 's/^/source /'
wc -c dist/index.html dist/styles.css dist/main.js | sed 's/^/dist   /'
