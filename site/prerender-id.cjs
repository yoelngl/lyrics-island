// Builds the Indonesian page (/id/) from the English one: the same ID_TEXT / ID_ATTR tables main.js applies in the
// browser, applied here so search engines and visitors get Indonesian HTML without waiting for JavaScript.
// Usage (from build.sh): NODE_PATH=<dir with linkedom> node prerender-id.cjs <english.html> <main.js> <out.html> <site url>
const fs = require("fs");
const { parseHTML } = require("linkedom");

const [src, mainJs, out, url] = process.argv.slice(2);
const js = fs.readFileSync(mainJs, "utf8");
// The tables and the constants they use, cut from main.js and evaluated on their own.
const pick = (re, what) => {
	const m = js.match(re);
	if (!m) throw new Error(`prerender-id: ${what} not found in main.js`);
	return m[0];
};
const code = [pick(/^const REPO = .*$/m, "REPO"), pick(/^const HEART = [\s\S]*?^const ID_ATTR = \[[\s\S]*?^\];$/m, "the ID tables")].join("\n");
const { ID_TEXT, ID_ATTR } = new Function(`${code}\nreturn { ID_TEXT, ID_ATTR };`)();

const { document } = parseHTML(fs.readFileSync(src, "utf8"));
const all = (sel) => document.querySelectorAll(sel);
let missing = 0;
for (const [sel, html] of ID_TEXT) {
	if (!all(sel).length) missing++, console.error(`prerender-id: no element for ${sel}`);
	all(sel).forEach((el) => { el.innerHTML = html; });
}
for (const [sel, attr, v] of ID_ATTR) all(sel).forEach((el) => el.setAttribute(attr, v));
if (missing) process.exit(1);

const title = "Lyrics Island: lirik lagu langsung di desktopmu, gratis";
const desc = "Lihat lirik lagu yang sedang kamu putar, menyala saat dinyanyikan, dalam gelembung kaca kecil di layarmu. Gratis untuk Windows, Mac, dan Linux.";
document.documentElement.setAttribute("lang", "id");
document.querySelector("title").textContent = title;
const meta = (sel, v) => all(sel).forEach((el) => el.setAttribute("content", v));
meta('meta[name="description"]', desc);
meta('meta[property="og:title"], meta[name="twitter:title"]', title);
meta('meta[property="og:description"], meta[name="twitter:description"]', desc);
meta('meta[property="og:locale"]', "id_ID");
meta('meta[property="og:url"]', `${url}id/`);
all('link[rel="canonical"]').forEach((el) => el.setAttribute("href", `${url}id/`));
document.querySelector('[data-lang="en"]').setAttribute("aria-checked", "false");
document.querySelector('[data-lang="id"]').setAttribute("aria-checked", "true");
// Served from /id/: page-relative files move up to the site root.
for (const attr of ["src", "href", "poster", "content"]) {
	all(`[${attr}]`).forEach((el) => {
		const v = el.getAttribute(attr);
		if (/^(assets|vendor)\/|^(styles\.css|main\.js)$/.test(v)) el.setAttribute(attr, `/${v}`);
	});
}
fs.writeFileSync(out, `<!doctype html>\n${document.documentElement.outerHTML}`);
