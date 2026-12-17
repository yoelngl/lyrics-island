"use strict";

const REPO = "yoelngl/lyrics-island";
const RELEASES = `https://github.com/${REPO}/releases/latest`;

// Release asset name patterns, one per download link.
const ASSETS = {
  win: /windows-x86_64-setup\.exe$/,
  mac: /macos-arm64\.dmg$/,
  deb: /_amd64\.deb$/,
  rpm: /\.x86_64\.rpm$/,
  arch: /\.pkg\.tar\.zst$/,
  appimage: /\.AppImage$/,
};
const OS = { windows: { asset: "win", label: "Windows" }, mac: { asset: "mac", label: "Mac" }, linux: { asset: "deb", label: "Linux" } };

// Language: English at /, Indonesian at /id/, which build.sh prerenders from this page with the tables below (applying
// them again here is harmless, and translates the source page in local previews). The EN/ID switch remembers the
// choice and opens the other page; the inline script in <head> sends / on to /id/ for those who chose or speak it.
const LANG = document.documentElement.lang === "id" || location.pathname.startsWith("/id/") ? "id" : "en";
const tr = (en, id) => (LANG === "id" ? id : en);
const HEART = '<svg viewBox="0 0 24 24" role="img" aria-label="cinta"><path d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35Z"/></svg>';
const GH = "https://github.com/yoelngl";
const ID_TEXT = [
  [".skip", "Langsung ke konten"],
  [".menu-btn", "Menu"],
  [".nav nav a[href='#tour']", "Tur"],
  [".nav nav a[href='#players']", "Pemutar"],
  [".nav nav a[href='#download']", "Unduh"],
  [".nav nav a[href='#faq']", "Pertanyaan"],
  [".hero h1", '<span class="line">Teman lirik</span> <span class="line">untuk <span class="hl">lagumu</span></span>'],
  ["#pill-help", "Demo Lyrics Island. Klik untuk melihat lebih banyak, atau seret ke mana saja."],
  [".lede", "Lihat lirik lagu apa pun yang sedang kamu putar, menyala saat dinyanyikan, dalam gelembung kaca kecil yang melayang di layarmu."],
  ["#hero-dl, #end-dl", "Unduh gratis"],
  [".cta .btn[href='#tour']", "Tonton turnya"],
  [".fine", "Gratis · Windows, Mac, dan Linux · Tanpa daftar"],
  [".stage-hint", "Gelembung di atas bekerja seperti aplikasinya: arahkan kursor untuk tombol, klik untuk membuka, seret ke mana saja di halaman ini, atau tarik tepi bawahnya untuk baris kedua."],
  ["#tour-h", "Highlight aplikasi"],
  ["#film-play", '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 5v14l11-7z"/></svg>Putar tur'],
  ["#players-h", "Cocok dengan pemutarmu"],
  [".players-note", "dan sebagian besar aplikasi musik dan browser lain di Windows dan Linux. Di Mac, bisa dipakai dengan Spotify dan Apple Music."],
  ["#download-h", "Unduh Lyrics Island"],
  [".dl-sub", "Gratis. Pilih komputermu."],
  ["#dl-state", "Mengambil versi terbaru…"],
  [".dl[data-os='windows'] .btn", "Unduh untuk Windows"],
  [".dl[data-os='windows'] .how", "Buka filenya dan ikuti langkahnya. Selesai."],
  [".dl[data-os='mac'] .btn", "Unduh untuk Mac"],
  [".dl[data-os='mac'] .how", "Buka, lalu seret Lyrics Island ke Applications. Saat pertama kali, klik kanan aplikasinya dan pilih Open."],
  [".dl[data-os='mac'] .size:not([data-size])", "Untuk Mac dengan Apple silicon (M1 dan yang lebih baru) di macOS 11 Big Sur atau yang lebih baru."],
  [".dl[data-os='linux'] .btn", "Unduh untuk Linux"],
  [".dl[data-os='linux'] .how", "Klik dua kali filenya untuk menginstal."],
  [".dl .more summary", "Versi Linux lainnya"],
  ["a[data-asset='appimage']", "AppImage, untuk Linux lainnya"],
  [".dl-foot", `Versi lama dan catatan rilis ada <a href="https://github.com/${REPO}/releases" rel="noopener">di GitHub</a>.`],
  ["#faq-h", "Pertanyaan yang sering diajukan"],
  [".qa details:nth-of-type(1) summary", "Benar-benar gratis?"],
  [".qa details:nth-of-type(1) p", "Ya, sepenuhnya. Tanpa akun, tanpa iklan, dan tidak ada yang perlu dibayar. Aplikasinya open source, jadi siapa pun bisa melihat cara kerjanya."],
  [".qa details:nth-of-type(2) summary", "Apakah bisa dengan aplikasi musikku?"],
  [".qa details:nth-of-type(2) p", "Kemungkinan besar bisa. Di Windows dan Linux, aplikasi ini bekerja dengan hampir semua aplikasi musik atau browser yang sedang memutar lagu. Di Mac, bisa dengan Spotify dan Apple Music."],
  [".qa details:nth-of-type(3) summary", "Liriknya dari mana?"],
  [".qa details:nth-of-type(3) p", "Dari perpustakaan lirik gratis di internet, seperti LRCLIB, NetEase Cloud Music, dan QQ Music, totalnya dua belas. Kalau kamu punya file lirik sendiri, aplikasi ini bisa memakainya lebih dulu."],
  [".qa details:nth-of-type(4) summary", "Bagaimana kalau lagunya tidak punya lirik?"],
  [".qa details:nth-of-type(4) p", "Gelembungnya menampilkan judul lagu dan nama penyanyinya, jadi tidak pernah kosong."],
  [".qa details:nth-of-type(5) summary", "Apakah aplikasi ini mengumpulkan data tentangku?"],
  [".qa details:nth-of-type(5) p", "Tidak. Aplikasi ini hanya mengirim judul dan nama penyanyi lagu yang kamu putar ke perpustakaan lirik, dan mengecek sekali sehari apakah ada versi baru. Tidak ada pelacakan."],
  [".qa details:nth-of-type(6) summary", "Bagaimana cara memperbaruinya?"],
  [".qa details:nth-of-type(6) p", "Kamu tidak perlu mencarinya. Saat versi baru keluar, jendela kecil muncul dan menanyakan apakah kamu mau memperbarui. Klik Update now, sisanya beres."],
  [".qa details:nth-of-type(7) summary", "Mac-ku bilang aplikasinya tidak bisa dibuka"],
  [".qa details:nth-of-type(7) p", "Klik kanan aplikasinya dan pilih Open. Kalau Mac-mu masih tidak mau membukanya, buka System Settings, lalu Privacy &amp; Security, dan klik Open Anyway."],
  ["#end-cta-h", "Ada lagu yang sedang diputar?"],
  [".end-cta > p:not(.fine)", "Tampilkan liriknya di layarmu dalam semenit."],
  [".foot-row p:not(.made)", `<a href="https://github.com/${REPO}" rel="noopener">Kode sumber</a> · <a href="https://github.com/${REPO}/issues" rel="noopener">Laporkan masalah</a>`],
  [".made", `Dibuat dengan ${HEART} oleh <a href="${GH}" rel="noopener">yoelngl</a>`],
  [".credits p:nth-child(1)", "Lirik berkat perpustakaan lirik gratis LRCLIB, Lyrics+, BetterLyrics, Boidu, LiMusic, lrc.red, KuGou, NetEase Cloud Music, QQ Music, LastWave, dan lrc mux."],
  [".credits p:nth-child(2)", "Lagu di tur: Never Lost dan Great Is oleh Elevation Worship, Washed oleh Elevation Rhythm. Lirik dari LastWave."],
  [".guides a[href='/spotify-lyrics-on-desktop/']", "Lirik Spotify di desktop (bahasa Inggris)"],
  [".guides a[href='/youtube-music-lyrics-on-pc/']", "Lirik YouTube Music di PC (bahasa Inggris)"],
  [".guides a[href='/synced-lyrics-on-linux/']", "Lirik sinkron di Linux (bahasa Inggris)"],
];
const ID_ATTR = [
  [".nav nav", "aria-label", "Bagian"],
  [".theme:not(.lang)", "aria-label", "Tema warna"],
  ["[data-theme-choice='system']", "aria-label", "Otomatis: ikuti perangkat"],
  ["[data-theme-choice='system']", "title", "Otomatis: ikuti perangkat"],
  ["[data-theme-choice='light']", "aria-label", "Terang"],
  ["[data-theme-choice='light']", "title", "Terang"],
  ["[data-theme-choice='dark']", "aria-label", "Gelap"],
  ["[data-theme-choice='dark']", "title", "Gelap"],
  [".lang", "aria-label", "Bahasa"],
  [".hero h1", "aria-label", "Teman lirik untuk lagumu"],
  ["#grip", "aria-label", "Baris lirik"],
  ["#grip", "aria-valuetext", "2 baris, baris sekarang dan berikutnya"],
  [".bubbles", "aria-label", "Kontrol pemutaran demo"],
  ["[data-act='prev-song']", "aria-label", "Lagu sebelumnya"],
  ["[data-act='next-song']", "aria-label", "Lagu berikutnya"],
  ["[data-act='play']", "aria-label", "Jeda demo"],
  ["#card", "aria-label", "Kartu demo terbuka. Tekan Escape untuk menutup."],
  ["#track", "aria-label", "Posisi lagu"],
  ["#film", "aria-label", "Tur singkat Lyrics Island"],
  [".guides", "aria-label", "Panduan"],
];

function initLang() {
  document.documentElement.lang = LANG;
  document.querySelectorAll("[data-lang]").forEach((b) => {
    b.setAttribute("aria-checked", String(b.dataset.lang === LANG));
    b.addEventListener("click", () => {
      if (b.dataset.lang === LANG) return;
      try { localStorage.setItem("lang", b.dataset.lang); } catch {}
      location.href = b.dataset.lang === "id" ? "/id/" : "/";
    });
  });
  if (LANG !== "id") return;
  document.title = "Lyrics Island: lirik lagu langsung di desktopmu, gratis";
  for (const [sel, html] of ID_TEXT) document.querySelectorAll(sel).forEach((el) => { el.innerHTML = html; });
  for (const [sel, attr, v] of ID_ATTR) document.querySelectorAll(sel).forEach((el) => el.setAttribute(attr, v));
}

const reduceMotion = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
const mb = (n) => `${(n / 1048576).toFixed(1)} MB`;

function detectOS() {
  const ua = navigator.userAgent.toLowerCase();
  if (/android|iphone|ipad/.test(ua)) return null;
  const p = (navigator.userAgentData?.platform || navigator.platform || ua).toLowerCase();
  if (p.includes("win")) return "windows";
  if (p.includes("mac")) return "mac";
  if (p.includes("linux") || p.includes("x11")) return "linux";
  return null;
}

function initTheme() {
  const root = document.documentElement;
  const buttons = document.querySelectorAll("[data-theme-choice]");
  const show = (choice) => buttons.forEach((b) => b.setAttribute("aria-checked", String(b.dataset.themeChoice === choice)));
  let saved = "system";
  try { saved = localStorage.getItem("theme") || "system"; } catch { /* storage blocked */ }
  show(saved);
  buttons.forEach((b) => b.addEventListener("click", () => {
    const choice = b.dataset.themeChoice;
    if (choice === "system") delete root.dataset.theme; else root.dataset.theme = choice;
    try { localStorage.setItem("theme", choice); } catch { /* storage blocked */ }
    show(choice);
    document.dispatchEvent(new Event("themechange"));
  }));
}

function initMenu() {
  const nav = document.getElementById("nav");
  const btn = nav.querySelector(".menu-btn");
  const set = (open) => {
    nav.classList.toggle("open", open); btn.setAttribute("aria-expanded", String(open)); btn.textContent = open ? tr("Close", "Tutup") : "Menu";
    // The page behind the open menu doesn't scroll (CSS for touch, Lenis for wheel; see initSmoothScroll).
    document.documentElement.classList.toggle("menu-open", open);
    document.dispatchEvent(new CustomEvent("menutoggle", { detail: open }));
  };
  btn.addEventListener("click", () => set(!nav.classList.contains("open")));
  // A tap outside the panel closes it.
  document.addEventListener("pointerdown", (e) => { if (nav.classList.contains("open") && !nav.contains(e.target)) set(false); });
  nav.querySelectorAll("nav a").forEach((a) => a.addEventListener("click", () => set(false)));
  document.addEventListener("keydown", (e) => { if (e.key === "Escape" && nav.classList.contains("open")) { set(false); btn.focus(); } });
}

// Headings fill in word by word, like the app's karaoke highlight. Words are wrapped here; GSAP drives the timing.
function initSing() {
  const heads = document.querySelectorAll(".sing");
  heads.forEach((h) => {
    let i = 0;
    const walk = (node) => {
      for (const child of [...node.childNodes]) {
        if (child.nodeType === Node.TEXT_NODE) {
          const frag = document.createDocumentFragment();
          for (const part of child.textContent.split(/(\s+)/)) {
            if (!part) continue;
            if (/^\s+$/.test(part)) { frag.append(part); continue; }
            const w = document.createElement("span");
            w.className = "w"; w.style.setProperty("--i", i++); w.textContent = part;
            frag.append(w);
          }
          child.replaceWith(frag);
        } else if (child.nodeType === Node.ELEMENT_NODE) walk(child);
      }
    };
    walk(h);
  });
}

// All page motion, through GSAP. With reduced motion (or if GSAP failed to load) everything shows in its final state.
function initMotion() {
  const heads = document.querySelectorAll(".sing");
  const { gsap, ScrollTrigger } = window;
  if (!gsap || !ScrollTrigger) { heads.forEach((h) => h.classList.add("sung")); return; }
  gsap.registerPlugin(ScrollTrigger);
  gsap.config({ nullTargetWarn: false }); // empty selections are expected (no word lit between lines, empty card rows)
  const mm = gsap.matchMedia();
  mm.add("(prefers-reduced-motion: reduce)", () => { heads.forEach((h) => h.classList.add("sung")); });
  mm.add("(prefers-reduced-motion: no-preference)", () => {
    // Hero arrives once: headline words, then copy, then the glass stage.
    const hero = document.querySelector(".hero h1");
    // Starts as the loading screen lifts (its CSS: out at 1.3 s).
    gsap.timeline({ delay: 1.45, defaults: { ease: "power3.out" }, onStart: () => hero.classList.add("sung") })
      .from(hero.querySelectorAll(".w"), { yPercent: 40, opacity: 0, duration: .7, stagger: .08 })
      .from(".hero-copy > *", { y: 18, opacity: 0, duration: .5, stagger: .08 }, "-=.35")
      .from("#demo", { scale: .9, opacity: 0, duration: .6, ease: "back.out(1.6)" }, "-=.45");

    // Other headings sing as they scroll in (colour by CSS so it follows theme changes, lift by GSAP).
    heads.forEach((h) => {
      if (h === hero) return;
      ScrollTrigger.create({ trigger: h, start: "top 85%", once: true, onEnter: () => {
        h.classList.add("sung");
        gsap.from(h.querySelectorAll(".w"), { y: "0.3em", duration: .5, stagger: .09, ease: "back.out(2)" });
      } });
    });

    ScrollTrigger.batch(".apps li", { start: "top 90%", once: true,
      onEnter: (els) => gsap.from(els, { y: 20, scale: .9, opacity: 0, duration: .45, stagger: .07, ease: "back.out(1.8)" }) });
    ScrollTrigger.batch(".dl", { start: "top 88%", once: true,
      onEnter: (els) => gsap.from(els, { y: 50, opacity: 0, duration: .7, stagger: .12, ease: "power3.out" }) });

    // Tour: the film grows to full size as it scrolls in, then its play button pops.
    gsap.fromTo(".film video", { scale: .86, filter: "saturate(.6)" }, { scale: 1, filter: "saturate(1)", ease: "none",
      scrollTrigger: { trigger: ".film", start: "top 95%", end: "top 30%", scrub: .4 } });
    gsap.from(".film-play", { scale: .6, opacity: 0, duration: .5, ease: "back.out(2)", scrollTrigger: { trigger: ".film", start: "top 60%", once: true } });

    // Players: the note follows the chips in.
    gsap.from(".players-note", { y: 16, opacity: 0, duration: .5, ease: "power2.out", scrollTrigger: { trigger: ".players-note", start: "top 92%", once: true } });

    // Download: the fluid drifts behind the floating cards (parallax), the copy and footnote slide in.
    gsap.fromTo(".download .fluid", { yPercent: -8, scale: 1.2 }, { yPercent: 8, scale: 1.2, ease: "none",
      scrollTrigger: { trigger: ".download", start: "top bottom", end: "bottom top", scrub: true } });
    gsap.from([".dl-sub", "#dl-state", ".dl-foot"], { y: 18, opacity: 0, duration: .5, stagger: .1, ease: "power2.out",
      scrollTrigger: { trigger: ".download", start: "top 70%", once: true } });

    // FAQ: questions slide in one after another.
    ScrollTrigger.batch(".qa details", { start: "top 92%", once: true,
      onEnter: (els) => gsap.from(els, { x: -28, opacity: 0, duration: .45, stagger: .06, ease: "power2.out" }) });

    // Footer: the wordmark rises into place with the scroll.
    gsap.from(".wordmark", { yPercent: 45, ease: "none", scrollTrigger: { trigger: ".foot", start: "top bottom", end: "bottom bottom", scrub: true } });

    // Gentle 3D tilt toward the pointer on the demo stage and the download cards.
    if (matchMedia("(hover: hover)").matches) {
      const tilt = (host, target, max, lift) => {
        gsap.set(target, { transformPerspective: 900 });
        const rx = gsap.quickTo(target, "rotationX", { duration: .5, ease: "power3" });
        const ry = gsap.quickTo(target, "rotationY", { duration: .5, ease: "power3" });
        const y = gsap.quickTo(target, "y", { duration: .4, ease: "power3" });
        host.addEventListener("pointermove", (e) => {
          const r = host.getBoundingClientRect();
          ry(((e.clientX - r.left) / r.width - .5) * max);
          rx(-((e.clientY - r.top) / r.height - .5) * max);
          y(-lift);
        });
        host.addEventListener("pointerleave", () => { rx(0); ry(0); y(0); });
      };
      document.querySelectorAll("[data-tilt]").forEach((card) => tilt(card, card, 7, 8));
    }
  });
}

// Smooth scrolling with Lenis, driven by GSAP's ticker so scroll, ScrollTrigger animations and the demo share one
// 60 fps frame clock. Lenis turns its smoothing off by itself when the visitor prefers reduced motion.
function initSmoothScroll() {
  const { Lenis, gsap, ScrollTrigger } = window;
  if (!Lenis || !gsap || !ScrollTrigger) return; // native scrolling still works
  const lenis = new Lenis({ autoRaf: false, lerp: 0.1, anchors: true }); // honours scroll-padding-top, which clears the sticky nav
  lenis.on("scroll", ScrollTrigger.update);
  gsap.ticker.add((time) => lenis.raf(time * 1000));
  gsap.ticker.lagSmoothing(0);
  document.addEventListener("menutoggle", (e) => (e.detail ? lenis.stop() : lenis.start()));
}

// Fluid backdrop behind the glass: one tiny fragment shader per canvas, rendered at half resolution every frame,
// and only while the canvas is on screen and the tab is visible.
const FLUID_LIGHT = ["#8EC5FF", "#FFB38A", "#8EE3BD", "#FFE08A"];
const FLUID_DARK = ["#1E4D8C", "#7A3A22", "#145C43", "#2A2F5C"];
const FRAG = `precision mediump float;
uniform vec2 r; uniform float t; uniform vec3 c0, c1, c2, c3;
void main() {
  vec2 uv = gl_FragCoord.xy / r;
  vec2 p = uv * 2.6;
  p += 0.55 * vec2(sin(p.y * 1.3 + t * 0.35), cos(p.x * 1.1 - t * 0.28));
  p += 0.28 * vec2(sin(p.y * 2.3 - t * 0.22), cos(p.x * 1.9 + t * 0.31));
  float a = 0.5 + 0.5 * sin(p.x + t * 0.18);
  float b = 0.5 + 0.5 * cos(p.y - t * 0.14);
  gl_FragColor = vec4(mix(mix(c0, c1, a), mix(c2, c3, a), b), 1.0);
}`;

function initFluid() {
  const canvases = [...document.querySelectorAll("canvas.fluid")];
  const isDark = () => {
    const t = document.documentElement.dataset.theme;
    return t ? t === "dark" : matchMedia("(prefers-color-scheme: dark)").matches;
  };
  const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
  const views = [];
  for (const canvas of canvases) {
    // failIfMajorPerformanceCaveat: no WebGL when it would run on the CPU (software rendering on old or virtual
    // machines), where the shader would stall the page; the host's CSS gradient stays visible instead.
    const gl = canvas.getContext("webgl", { antialias: false, depth: false, alpha: false, powerPreference: "low-power", failIfMajorPerformanceCaveat: true });
    if (!gl) continue;
    const sh = (type, src) => { const s = gl.createShader(type); gl.shaderSource(s, src); gl.compileShader(s); return s; };
    const prog = gl.createProgram();
    gl.attachShader(prog, sh(gl.VERTEX_SHADER, "attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}"));
    gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, FRAG));
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) continue;
    gl.useProgram(prog);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const loc = gl.getAttribLocation(prog, "p");
    gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
    const u = Object.fromEntries(["r", "t", "c0", "c1", "c2", "c3"].map((n) => [n, gl.getUniformLocation(prog, n)]));
    views.push({ canvas, gl, u, visible: false, seed: Math.random() * 100 });
  }
  if (!views.length) return;

  const setColours = () => {
    const pal = (isDark() ? FLUID_DARK : FLUID_LIGHT).map(rgb);
    for (const v of views) ["c0", "c1", "c2", "c3"].forEach((n, i) => v.gl.uniform3fv(v.u[n], pal[i]));
  };
  // Sized on resize only, never per frame (reading layout every frame forces a reflow).
  const size = (v, cw, ch) => {
    const s = 0.5; // the glass blurs it anyway, so half resolution is plenty
    const w = Math.max(1, Math.round(cw * s)), h = Math.max(1, Math.round(ch * s));
    if (v.canvas.width !== w || v.canvas.height !== h) { v.canvas.width = w; v.canvas.height = h; v.gl.viewport(0, 0, w, h); }
    v.gl.uniform2f(v.u.r, w, h);
  };
  const draw = (v, time) => { v.gl.uniform1f(v.u.t, v.seed + time / 1000); v.gl.drawArrays(v.gl.TRIANGLES, 0, 3); };
  views.forEach((v) => size(v, v.canvas.clientWidth, v.canvas.clientHeight));
  const ro = new ResizeObserver((es) => {
    for (const e of es) { const v = views.find((x) => x.canvas === e.target); if (v) { size(v, e.contentRect.width, e.contentRect.height); draw(v, performance.now()); } }
  });
  views.forEach((v) => ro.observe(v.canvas));

  setColours();
  views.forEach((v) => draw(v, 0));
  document.addEventListener("themechange", () => { setColours(); views.forEach((v) => draw(v, performance.now())); });
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => { setColours(); views.forEach((v) => draw(v, performance.now())); });
  if (reduceMotion()) return; // one still frame

  const io = new IntersectionObserver((entries) => {
    for (const e of entries) { const v = views.find((x) => x.canvas === e.target); if (v) v.visible = e.isIntersecting; }
  });
  views.forEach((v) => io.observe(v.canvas));
  const loop = (time) => { if (!document.hidden) for (const v of views) if (v.visible) draw(v, time); requestAnimationFrame(loop); };
  requestAnimationFrame(loop);
}

// Demo pill: a port of the app's behaviour from desktop/app/src/ui/island.rs and ui/mod.rs (timings, curves,
// anchoring, resize band, scrub). It plays the tour's songs, chorus only, and loops through them forever, as the
// owner asked; it only waits while it's off screen or the tab is hidden. The lyrics load from LastWave when the page
// opens, as the app fetches them, so none are stored here; without them the pill shows title and artist, like the app.
// Covers: the releases' artwork on Apple's image CDN (what the app shows from the player), over a tint while it loads.
const COVER = "https://is1-ssl.mzstatic.com/image/thumb/";
const PLAYLIST = [
  { title: "Never Lost", artist: "Elevation Worship", from: 62000, to: 77000, tint: "#3A3550",
    cover: "Music124/v4/68/af/3b/68af3bae-1692-fe0e-baa8-d6bd842d0ce8/886448095903.jpg" },
  { title: "Great Is", artist: "Elevation Worship", from: 63000, to: 79000, tint: "#B06A3A",
    cover: "Music221/v4/09/ed/96/09ed96d1-f44b-68c4-23f6-6e9402254952/196872171969.jpg" },
  { title: "Washed", artist: "Elevation Rhythm", from: 48000, to: 62000, tint: "#2A6F8F",
    cover: "Music211/v4/9d/7a/d1/9d7ad145-0308-f659-164b-73713709cce3/196873547404.jpg" },
];
// Each song's `lines` stays undefined while loading, [] if it can't load, else [{ text, start }] in ms.
async function loadChorus(s) {
  try {
    const r = await fetch(`https://clashgram.org/v1/lyrics?${new URLSearchParams({ title: s.title, artist: s.artist })}`);
    if (!r.ok) throw new Error(`HTTP ${r.status}`);
    const { lines } = await r.json();
    s.lines = lines.filter((l) => !l.isBg && l.start >= s.from && l.start < s.to).map((l) => ({ text: l.text, start: l.start }));
  } catch {
    s.lines = [];
  }
}

function initDemo() {
  const $ = (id) => document.getElementById(id);
  const stage = $("stage"), demo = $("demo"), pill = $("pill"), card = $("card"), grip = $("grip"), track = $("track");
  const G = window.gsap, still = reduceMotion() || !G;
  const k = () => parseFloat(getComputedStyle(demo).getPropertyValue("--k")) || 1;
  const WORD_MS = 380, GAP_MS = 900, EDGE = 10, DRAG_PX = 7;
  const pillKids = [$("pill-lines"), pill.querySelector(".art"), pill.querySelector(".bars")];
  const cardKids = [...card.children];
  let song = 0, line = 0, word = 0, rows = 2, playing = true, expanded = false, scrubbing = false, onScreen = true;
  let titled = true; // each song opens with its title and artist for 2 s, then the lyrics start
  let timer = 0, collapseTimer = 0;
  // Anchor model, as in the app: the pill keeps one edge (or its centre) fixed and grows away from it.
  // ax: anchored x (left edge, centre or right edge); ay: the pill's top edge, or its bottom edge when it grows up.
  let align = "center", ax = 0, ay = 0, up = false, axFrac = .5; // axFrac keeps the anchor in place when the window resizes
  const root = document.documentElement;

  const cur = () => PLAYLIST[song];
  const lines = () => cur().lines ?? [];
  const words = (n) => lines()[n].text.split(" ");
  // The progress bar spans only the chorus clip (from..to), so every point on it lands on a lyric line.
  // Clip time in seconds: the line's start plus the share of its words sung, up to where the next line starts.
  const clipLen = () => (cur().to - cur().from) / 1000;
  const timeAt = () => {
    const ls = lines(), s = cur();
    if (!ls.length) return 0;
    const end = ls[line + 1]?.start ?? s.to;
    return (ls[line].start - s.from + (word / words(line).length) * (end - ls[line].start)) / 1000;
  };
  const fmt = (s) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}`;
  // The title shows with its artist under it on two rows even on a one-row pill, as the app does (rows_shown).
  const pillH = () => (rows === 2 || demo.hasAttribute("data-titled") ? 50 : 34) * k();
  const sceneW = () => stage.clientWidth, sceneH = () => stage.clientHeight;
  const leftFor = (w) => (align === "left" ? ax : align === "right" ? ax - w : ax - w / 2);
  // Pill's offset inside .demo: 0 normally; below the bubbles' row when the pill grows upward.
  const pillOffset = () => (up ? demo.offsetHeight - pill.offsetHeight : 0);

  const paint = () => {
    const s = cur(), ls = lines();
    $("c-src").textContent = !s.lines ? tr("Finding lyrics", "Mencari lirik") : ls.length ? tr("Lyrics · LastWave", "Lirik · LastWave") : tr("No lyrics found", "Lirik tidak ditemukan");
    demo.toggleAttribute("data-titled", titled || !ls.length);
    if (titled || !ls.length) {
      // As the app between lines or with no lyrics: the title, the artist under it.
      $("pill-cur").textContent = s.title; $("pill-nxt").textContent = s.artist;
      $("card-cur").textContent = `${s.title} · ${s.artist}`;
      $("card-prev").textContent = ""; $("card-nxt").textContent = "";
      if (!scrubbing) showTime(timeAt());
      return;
    }
    const now = playing && !still ? word : -1;
    // Lyrics come from a third-party API: escaped before they go into markup.
    const esc = (t) => t.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
    const html = words(line).map((w, i) => `<span class="w${i < word ? " on" : i === now ? " now" : ""}">${esc(w)}</span>`).join(" ");
    $("pill-cur").innerHTML = html; $("card-cur").innerHTML = html;
    $("pill-nxt").textContent = ls[line + 1]?.text ?? "";
    $("card-prev").textContent = ls[line - 1]?.text ?? "";
    $("card-nxt").textContent = ls[line + 1]?.text ?? "";
    if (!scrubbing) showTime(timeAt());
    // Karaoke: the word being sung fills left to right over its own timing.
    if (now >= 0) G.fromTo(demo.querySelectorAll(".w.now"), { "--p": "0%" }, { "--p": "100%", duration: WORD_MS / 1000, ease: "none" });
  };
  const showTime = (t) => {
    $("t-now").textContent = fmt(t);
    $("bar").style.width = `${(t / clipLen()) * 100}%`;
    $("thumb").style.left = `${(t / clipLen()) * 100}%`;
    track.setAttribute("aria-valuenow", String(Math.round(t)));
    track.setAttribute("aria-valuetext", fmt(t));
  };

  // Pill fit: width and height ease over 240 ms (ease-out-quart), growing away from the anchored edge.
  // Max width is the app's setting (raised for the hero); a line wider than it wraps onto two balanced rows, never truncated.
  const maxW = () => Math.min(720 * k(), sceneW() - 2 * EDGE); // wider than the app default, so chorus lines stay on one row
  // While the pill eases to its new size, its text keeps the final layout (the pill clips it, like the app's shape),
  // so a longer line never wraps and unwraps mid-animation.
  const textRows = [$("pill-cur"), $("pill-nxt")];
  const fit = (instant) => {
    if (expanded) return;
    const fromW = pill.offsetWidth, fromH = pill.offsetHeight;
    for (const r of textRows) r.style.width = "";
    pill.style.width = "auto"; pill.style.height = "auto";
    // +1: offsetWidth rounds down, and losing even 0.4 px wraps the artist row (bounding rects would include the intro's scale)
    const natural = pill.offsetWidth + 1;
    const w = Math.min(natural, maxW()); // a line too long for the max wraps at the full max (rows balanced by CSS)
    pill.style.width = `${w}px`;
    const h = Math.max(pill.offsetHeight, pillH());
    const textW = $("pill-lines").offsetWidth;
    pill.style.width = `${fromW}px`; pill.style.height = `${fromH}px`;
    const left = Math.max(EDGE, Math.min(leftFor(w), sceneW() - EDGE - w));
    const y = (up ? ay - h : ay) - pillOffset();
    // While it is being dragged the pointer owns its position: a line change only resizes it (re-anchored on release).
    const held = drag?.on;
    if (still || instant) {
      pill.style.width = `${w}px`; pill.style.height = `${h}px`;
      if (!held) { demo.style.left = `${left}px`; demo.style.top = `${y}px`; }
      return;
    }
    for (const r of textRows) r.style.width = `${textW}px`;
    G.to(pill, { width: w, height: h, duration: .24, ease: "power4.out", overwrite: "auto",
      onComplete: () => { for (const r of textRows) r.style.width = ""; } });
    if (!held) G.to(demo, { left, top: y, duration: .24, ease: "power4.out", overwrite: "auto" });
  };

  // Line swap: old text slides up 5 px and fades out over 100 ms, the new one rises from 5 px below over 180 ms.
  const swapTargets = [$("pill-lines"), $("card-prev"), $("card-cur"), $("card-nxt")];
  // `song` set: switch tracks too (past the last chorus line the next song starts, so the demo never ends).
  const goLine = (n, toSong = song) => {
    clearTimeout(timer);
    titled = toSong !== song;
    if (titled) setSong(toSong); // now, so quick repeated skips add up
    const apply = () => { line = Math.max(0, Math.min(n, lines().length - 1)); word = 0; paint(); fit(); };
    if (still) apply();
    else G.to(swapTargets, { y: -5 * k(), opacity: 0, duration: .1, ease: "power1.out", overwrite: true, onComplete: () => {
      apply();
      G.fromTo(swapTargets, { y: 5 * k(), opacity: 0 }, { y: 0, opacity: 1, duration: .18, ease: "power1.out" });
    } });
    if (playing) timer = setTimeout(step, titled ? 2000 : WORD_MS);
  };
  const setSong = (n) => {
    song = (n + PLAYLIST.length) % PLAYLIST.length;
    const s = cur();
    card.querySelector(".meta b").textContent = s.title;
    card.querySelector(".meta small").textContent = s.artist;
    demo.style.setProperty("--art", `url("${COVER}${s.cover}/160x160bb.jpg") center / cover, ${s.tint}`);
    $("t-len").textContent = fmt(clipLen());
    track.setAttribute("aria-valuemax", String(clipLen()));
  };
  const step = () => {
    if (!onScreen || document.hidden || !cur().lines) { timer = setTimeout(step, 500); return; } // also while loading
    if (!lines().length) { timer = setTimeout(() => goLine(0, song + 1), 4000); return; } // no lyrics: next song soon
    if (titled) { goLine(0); return; } // title shown long enough: the first line
    const n = words(line).length;
    if (word < n) { word++; paint(); timer = setTimeout(step, word < n ? WORD_MS : GAP_MS); }
    else if (line + 1 < lines().length) goLine(line + 1);
    else goLine(0, song + 1);
  };
  // Repaint once the current song's lyrics arrive (title and artist show until then).
  // Covers are fetched up front too, so a song switch never shows a blank square.
  PLAYLIST.forEach((s) => {
    new Image().src = `${COVER}${s.cover}/160x160bb.jpg`;
    if (!s.ready) s.ready = loadChorus(s);
    s.ready.then(() => { if (cur() === s) { line = word = 0; paint(); fit(); } });
  });
  const setPlaying = (on) => {
    playing = on; demo.classList.toggle("playing", on); clearTimeout(timer);
    demo.querySelectorAll('[data-act="play"]').forEach((b) => b.setAttribute("aria-label", on ? tr("Pause demo", "Jeda demo") : tr("Play demo", "Putar demo")));
    paint();
    if (on) timer = setTimeout(step, titled ? 2000 : WORD_MS);
  };

  // Bars: a new random target every 180 ms, eased over 170 ms (ease-in-out-quad), only while playing and visible.
  const barEls = demo.querySelectorAll(".bars i");
  if (!still) setInterval(() => {
    if (!playing || !onScreen || document.hidden) return;
    barEls.forEach((b) => G.to(b, { scaleY: .25 + Math.random() * .75, duration: .17, ease: "power1.inOut" }));
  }, 180);

  // Expand and collapse morph the glass between the pill's shape and the card's. The card is laid out once at its
  // final size and revealed with a clip-path (GPU, no per-frame layout or re-blur); a transform-scaled shadow follows.
  // Timings from the app: open springs over 310 ms with compact content out in 85 ms and card content in over 180 ms
  // after 55 ms; close eases over 240 ms with card content out in 80 ms and compact content in over 160 ms after 70 ms.
  const shadow = $("card-shadow");
  let geo = null; // card box and the pill's box inside it, for the morph
  const clipFor = (b) => `inset(${b.t}px ${b.r}px ${b.b}px ${b.l}px round ${b.rad}px)`;
  const pillBox = () => {
    const pw = pill.offsetWidth, ph = pill.offsetHeight, px = -geo.left, py = pillOffset() - geo.top;
    return { t: py, l: px, r: geo.W - px - pw, b: geo.H - py - ph, rad: ph / 2, pw, ph, px, py };
  };
  const open = () => {
    if (expanded) return;
    expanded = true; clearTimeout(collapseTimer);
    pill.setAttribute("aria-expanded", "true");
    G?.killTweensOf([card, shadow, pill, ...pillKids, ...cardKids]);
    card.style.clipPath = ""; card.hidden = false; demo.classList.add("open");
    const W = card.offsetWidth, H = card.offsetHeight, ph = pill.offsetHeight;
    const left = Math.max(EDGE, Math.min(leftFor(W), sceneW() - EDGE - W)) - demo.offsetLeft;
    const top = up ? pillOffset() + ph - H : 0; // upward pills open upward, so the card stays on the stage
    geo = { W, H, left, top };
    Object.assign(card.style, { left: `${left}px`, top: `${top}px` });
    Object.assign(shadow.style, { left: `${left}px`, top: `${top}px`, width: `${W}px`, height: `${H}px` });
    if (still) { pill.style.visibility = "hidden"; card.focus({ preventScroll: true }); return; }
    const p = pillBox();
    shadow.hidden = false;
    G.set(cardKids, { opacity: 0 });
    G.fromTo(card, { clipPath: clipFor(p) }, { clipPath: clipFor({ t: 0, r: 0, b: 0, l: 0, rad: 30 * k() }), duration: .31, ease: "expo.out" });
    G.fromTo(shadow, { scaleX: p.pw / W, scaleY: p.ph / H, x: p.px + p.pw / 2 - W / 2, y: p.py + p.ph / 2 - H / 2, opacity: .6 },
      { scaleX: 1, scaleY: 1, x: 0, y: 0, opacity: 1, duration: .31, ease: "expo.out" });
    G.to(pillKids, { opacity: 0, duration: .085 });
    G.to(pill, { opacity: 0, duration: .12, delay: .04, onComplete: () => { pill.style.visibility = "hidden"; } });
    G.to(cardKids, { opacity: 1, duration: .18, delay: .055 });
    card.focus({ preventScroll: true }); // keep the page still: the card opens where the pill is
  };
  const close = (refocus) => {
    if (!expanded) return;
    expanded = false; clearTimeout(collapseTimer);
    pill.setAttribute("aria-expanded", "false");
    const done = () => {
      card.hidden = true; shadow.hidden = true; demo.classList.remove("open");
      card.style.clipPath = "";
      if (refocus) pill.focus({ preventScroll: true });
      fit();
    };
    if (still) { pill.style.visibility = ""; return done(); }
    G.killTweensOf([card, shadow, pill, ...pillKids, ...cardKids]);
    const p = pillBox();
    G.to(cardKids, { opacity: 0, duration: .08 });
    G.to(card, { clipPath: clipFor(p), duration: .24, ease: "power4.out", onComplete: done });
    G.to(shadow, { scaleX: p.pw / geo.W, scaleY: p.ph / geo.H, x: p.px + p.pw / 2 - geo.W / 2, y: p.py + p.ph / 2 - geo.H / 2, opacity: .6, duration: .24, ease: "power4.out" });
    // The pill fades back in over the shrinking card, then the card goes.
    pill.style.visibility = "";
    G.fromTo(pill, { opacity: 0 }, { opacity: 1, duration: .16, delay: .07 });
    G.fromTo(pillKids, { opacity: 0 }, { opacity: 1, duration: .16, delay: .07 });
  };
  // The card closes only on a click elsewhere (150 ms later) or Escape; moving the pointer away keeps it open.
  document.addEventListener("pointerdown", (e) => { if (expanded && !card.contains(e.target)) collapseTimer = setTimeout(() => close(false), 150); });
  document.addEventListener("keydown", (e) => {
    if (!expanded) return;
    if (e.key === "Escape") close(true);
    else if (e.key === "ArrowLeft") goLine(line - 1);
    else if (e.key === "ArrowRight") goLine(line + 1);
  });

  // Drag to move: starts after 7 px of travel. On release the pill picks its anchor by screen third, like the app.
  let drag = null, dragged = false, moved = false;
  pill.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    drag = { x: e.clientX, y: e.clientY, left: demo.offsetLeft, top: demo.offsetTop, on: false };
    dragged = false;
    pill.setPointerCapture(e.pointerId);
  });
  pill.addEventListener("pointermove", (e) => {
    if (!drag) return;
    const dx = e.clientX - drag.x, dy = e.clientY - drag.y;
    if (!drag.on && Math.hypot(dx, dy) < DRAG_PX) return;
    if (!drag.on) {
      // Stop any anchoring ease still running, and start from where the pill is now (not where it was at
      // pointerdown), so the pill never leaps when the drag begins.
      G?.killTweensOf(demo, "left,top");
      drag.left = demo.offsetLeft - dx; drag.top = demo.offsetTop - dy;
    }
    drag.on = true; dragged = true; root.classList.add("li-grabbing");
    const w = pill.offsetWidth, h = demo.offsetHeight;
    // The sticky nav is the page's top panel: like the app with the screen's panels, the pill stays below it.
    const navFloor = document.getElementById("nav").getBoundingClientRect().bottom + EDGE - stage.getBoundingClientRect().top;
    demo.style.left = `${Math.max(EDGE, Math.min(drag.left + dx, sceneW() - EDGE - w))}px`;
    demo.style.top = `${Math.max(EDGE, navFloor - pillOffset(), Math.min(drag.top + dy, sceneH() - EDGE - h))}px`;
  });
  const endDrag = () => {
    const was = drag?.on;
    drag = null; root.classList.remove("li-grabbing");
    // drag is cleared first: fit() leaves the position alone while a drag is held, and the drop must re-anchor it
    // (otherwise flipping to grow upward would shift the pill by the bubbles' row).
    if (was) {
      moved = true;
      const left = demo.offsetLeft, w = pill.offsetWidth, cx = left + w / 2;
      const pillTop = demo.offsetTop + pillOffset(), h = pill.offsetHeight;
      align = cx < sceneW() / 3 ? "left" : cx > (2 * sceneW()) / 3 ? "right" : "center";
      ax = align === "left" ? left : align === "right" ? left + w : cx;
      axFrac = ax / sceneW();
      // The visible window is the "screen": in its lower half the pill grows upward, as the app does near the bottom.
      const vr = pill.getBoundingClientRect();
      up = vr.top + vr.height / 2 > innerHeight / 2;
      ay = up ? pillTop + h : pillTop;
      demo.dataset.align = align;
      if (up) demo.dataset.up = ""; else delete demo.dataset.up;
      fit(true);
    }
    setTimeout(() => { dragged = false; }, 0); // only the click that ends this drag is ignored
  };
  pill.addEventListener("pointerup", endDrag);
  pill.addEventListener("pointercancel", endDrag);
  pill.addEventListener("click", (e) => { if (dragged) { e.preventDefault(); dragged = false; return; } open(); });

  // Resize band: dragging the growing edge away from the pill adds a row per 16 px (one side row at 11 pt), 1 to 2.
  const setRows = (n) => {
    n = Math.max(1, Math.min(2, n));
    if (n === rows) return;
    rows = n; demo.dataset.rows = String(rows);
    grip.setAttribute("aria-valuenow", String(rows));
    grip.setAttribute("aria-valuetext", rows === 2 ? tr("2 rows, current and next line", "2 baris, baris sekarang dan berikutnya") : tr("1 row, current line", "1 baris, baris sekarang"));
    fit();
  };
  let rs = null;
  grip.addEventListener("pointerdown", (e) => { rs = { y: e.clientY, rows }; grip.setPointerCapture(e.pointerId); e.stopPropagation(); root.classList.add("li-resizing"); });
  grip.addEventListener("pointermove", (e) => {
    if (!rs) return;
    const d = (e.clientY - rs.y) * (up ? -1 : 1);
    setRows(rs.rows + Math.round(d / (16 * k())));
  });
  grip.addEventListener("pointerup", () => { rs = null; root.classList.remove("li-resizing"); });
  grip.addEventListener("keydown", (e) => {
    const more = up ? "ArrowUp" : "ArrowDown", less = up ? "ArrowDown" : "ArrowUp";
    if (e.key === more || e.key === "ArrowRight") { setRows(rows + 1); e.preventDefault(); }
    if (e.key === less || e.key === "ArrowLeft") { setRows(rows - 1); e.preventDefault(); }
  });

  // Scrub: dragging the progress bar previews the time; releasing seeks to that line.
  const frac = (e) => { const r = track.getBoundingClientRect(); return r.width ? Math.max(0, Math.min(1, (e.clientX - r.left) / r.width)) : 0; };
  track.addEventListener("pointerdown", (e) => { scrubbing = true; track.classList.add("scrub"); track.setPointerCapture(e.pointerId); showTime(frac(e) * clipLen()); });
  track.addEventListener("pointermove", (e) => { if (scrubbing) showTime(frac(e) * clipLen()); });
  track.addEventListener("pointerup", (e) => {
    if (!scrubbing) return;
    scrubbing = false; track.classList.remove("scrub");
    // Seek to the last line starting before that point of the clip.
    const ms = cur().from + frac(e) * (cur().to - cur().from);
    goLine(Math.max(0, lines().findLastIndex((l) => l.start <= ms)));
  });

  // As in the app: the bubbles and the card's buttons skip songs; the card's previous and next lines seek to them.
  demo.addEventListener("click", (e) => {
    const act = e.target.closest("[data-act]")?.dataset.act;
    if (act === "prev") goLine(line - 1);
    else if (act === "next") goLine(line + 1);
    else if (act === "prev-song") goLine(0, song - 1);
    else if (act === "next-song") goLine(0, song + 1);
    else if (act === "play") setPlaying(!playing);
  });

  new IntersectionObserver((es) => { onScreen = es[0].isIntersecting; }).observe(pill);
  // Start centred under the headline with two rows; it may cover text, like the app over a desktop.
  demo.dataset.rows = "2";
  setSong(0);
  paint();
  // Until it's dragged, the pill stays on its home spot under the headline, including when the window switches
  // between desktop and phone layouts (the spot moves with the layout); once dragged it keeps its screen fraction.
  const home = $("pill-home");
  const goHome = () => { up = false; ax = sceneW() / 2; ay = home.offsetTop + (home.offsetHeight - pillH()) / 2; };
  goHome();
  fit(true);
  addEventListener("resize", () => { if (moved) ax = axFrac * sceneW(); else goHome(); fit(true); });
  document.fonts.addEventListener("loadingdone", () => fit()); // a late font is wider than its fallback: measure again
  setPlaying(true);
  // The loading screen covers the first 1.3 s (none with reduced motion): hold the first title 2 s after it lifts.
  if (!reduceMotion()) { clearTimeout(timer); timer = setTimeout(step, 3300); }
}

// Animated cursor over the demo: the app's cursor rules (open hand on the pill, closed hand while moving it,
// arrows on the resize band, a pointer on controls), drawn bigger and brought to life with GSAP.
// Mouse and trackpad only; reduced motion keeps the system cursors.
function initFunCursor() {
  const G = window.gsap;
  if (!G || reduceMotion() || !matchMedia("(hover: hover) and (pointer: fine)").matches) return;
  const root = document.documentElement, fx = document.getElementById("fx-cursor"), demo = document.getElementById("demo");
  const [openHand, closedHand] = fx.querySelectorAll(".fx-hand");
  root.classList.add("fx");
  const xTo = G.quickTo(fx, "x", { duration: .18, ease: "power3" });
  const yTo = G.quickTo(fx, "y", { duration: .18, ease: "power3" });
  let state = "", wiggle = null, placed = false;

  const stateFor = (t) => {
    if (root.classList.contains("li-resizing")) return "resize";
    if (root.classList.contains("li-grabbing")) return "grabbing";
    if (!t || !demo.contains(t)) return "";
    if (t.closest("#grip")) return "resize";
    if (t.closest(".bubble, .cbtn, .c-line, .track")) return "click";
    if (t.closest("#pill")) return "grab";
    return "dot"; // anywhere else on the open card
  };
  const set = (s, force) => {
    if (s === state && !force) return;
    state = s;
    wiggle?.kill(); wiggle = null;
    if (!s) { G.to(fx, { opacity: 0, scale: .5, duration: .15, overwrite: "auto" }); return; }
    fx.dataset.state = s;
    G.fromTo(fx, { scale: .55 }, { opacity: 1, scale: s === "grabbing" ? .9 : 1, duration: .4, ease: "back.out(2.6)", overwrite: "auto" });
    if (s === "grab") wiggle = G.fromTo(openHand, { rotation: -9 }, { rotation: 9, duration: .5, ease: "sine.inOut", yoyo: true, repeat: -1 });
    if (s === "grabbing") G.fromTo(closedHand, { scaleY: 1.25, scaleX: .85 }, { scaleY: 1, scaleX: 1, duration: .5, ease: "elastic.out(1, .35)" });
  };

  addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse") return;
    if (!placed) { G.set(fx, { x: e.clientX, y: e.clientY }); placed = true; }
    xTo(e.clientX); yTo(e.clientY);
    set(stateFor(e.target));
  }, { passive: true });
  // A press squeezes the cursor, the release pops it back.
  addEventListener("pointerdown", (e) => { if (e.pointerType === "mouse" && state) G.to(fx, { scale: state === "click" ? .7 : .85, duration: .1 }); });
  addEventListener("pointerup", (e) => {
    if (e.pointerType !== "mouse") return;
    // Re-evaluate after the drag or resize classes clear.
    requestAnimationFrame(() => set(stateFor(document.elementFromPoint(e.clientX, e.clientY)), true));
  });
  document.documentElement.addEventListener("pointerleave", () => set(""));
}

// The tour film plays only when asked, and never loops.
function initVideos() {
  const film = document.getElementById("film");
  const filmBox = film.closest(".film");
  const filmBtn = document.getElementById("film-play");
  filmBtn.addEventListener("click", () => { film.controls = true; filmBox.classList.add("playing"); film.play().catch(() => {}); });
  film.addEventListener("ended", () => { film.controls = false; filmBox.classList.remove("playing"); filmBtn.lastChild.textContent = "Play again"; });
  film.querySelector("source").addEventListener("error", () => { filmBtn.hidden = true; });
}

async function latestRelease() {
  const key = "li-release", ttl = 10 * 60 * 1000;
  try {
    const hit = JSON.parse(sessionStorage.getItem(key) || "null");
    if (hit && Date.now() - hit.at < ttl) return hit.data;
  } catch { /* storage blocked */ }
  const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, { headers: { Accept: "application/vnd.github+json" } });
  if (!res.ok) throw new Error(`GitHub answered ${res.status}`);
  const r = await res.json();
  const data = { tag: r.tag_name, assets: r.assets.map((a) => ({ name: a.name, url: a.browser_download_url, size: a.size })) };
  try { sessionStorage.setItem(key, JSON.stringify({ at: Date.now(), data })); } catch { /* storage blocked */ }
  return data;
}

function initDownloads() {
  const os = detectOS();
  const state = document.getElementById("dl-state");
  const heroBtn = document.getElementById("hero-dl");
  if (os) {
    document.querySelector(`.dl[data-os="${os}"]`)?.classList.add("mine");
    heroBtn.textContent = document.getElementById("end-dl").textContent = tr(`Download free for ${OS[os].label}`, `Unduh gratis untuk ${OS[os].label}`);
  }

  const load = () => {
    state.textContent = tr("Getting the latest version…", "Mengambil versi terbaru…");
    latestRelease().then((rel) => {
      const v = rel.tag.replace(/^v/, "");
      let found = 0;
      for (const [id, re] of Object.entries(ASSETS)) {
        const asset = rel.assets.find((a) => re.test(a.name));
        if (!asset) continue;
        found++;
        document.querySelectorAll(`[data-asset="${id}"]`).forEach((a) => { a.href = asset.url; a.title = asset.name; });
        document.querySelectorAll(`[data-size="${id}"]`).forEach((s) => { s.textContent = mb(asset.size); });
        if (os && OS[os].asset === id) heroBtn.href = asset.url;
      }
      if (found) state.textContent = tr(`Version ${v}, the newest one.`, `Versi ${v}, yang terbaru.`);
      else state.innerHTML = tr(`Version ${v} is still being packaged. <a href="https://github.com/${REPO}/releases" rel="noopener">Earlier versions are on GitHub</a>.`,
        `Versi ${v} masih dikemas. <a href="https://github.com/${REPO}/releases" rel="noopener">Versi sebelumnya ada di GitHub</a>.`);
    }).catch(() => {
      // Offline or rate-limited: every button still points at the release page.
      document.querySelectorAll("[data-asset]").forEach((a) => { a.href = RELEASES; });
      state.innerHTML = tr("Couldn't check for the newest version just now. The buttons still work and take you to the download page. ",
        "Belum bisa mengecek versi terbaru. Tombolnya tetap berfungsi dan membawamu ke halaman unduhan. ");
      const retry = document.createElement("button");
      retry.type = "button"; retry.className = "btn"; retry.textContent = tr("Check again", "Cek lagi");
      retry.addEventListener("click", load);
      state.append(retry);
    });
  };
  load();
}

initLang();
initTheme();
initMenu();
initSing();
initMotion();
initSmoothScroll();
initFluid();
initDemo();
initFunCursor();
initVideos();
initDownloads();
