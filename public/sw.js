const CACHE_PREFIX = "calcol-";
const CACHE_NAME = "calcol-v0.1.0-alpha.3";
const SCOPE = new URL(self.registration.scope);
const INDEX = new URL("./index.html", SCOPE).href;
const STATIC_ASSETS = [
  "./manifest.webmanifest", "./pwa-update.js", "./icons/icon.svg",
  "./icons/pwa-192x192.png", "./icons/pwa-512x512.png",
  "./icons/pwa-maskable-512x512.png", "./icons/apple-touch-icon.png",
];
const KATEX = "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/";
const CACHEABLE_EXTERNAL_HOSTS = new Set([
  "cdn.jsdelivr.net", "fonts.googleapis.com", "fonts.gstatic.com",
]);

function scoped(url) {
  return url.origin === SCOPE.origin && url.pathname.startsWith(SCOPE.pathname);
}

// Trunk emits hashed CSS, JS and WASM in stylesheet/modulepreload/preload links.
// Discover them from the fetched release HTML so even the first offline launch
// works; don't infer a file name or depend on an online reload after install.
function shellAssets(html) {
  const urls = new Set(STATIC_ASSETS.map((path) => new URL(path, SCOPE).href));
  for (const match of html.matchAll(/(?:href|src)\s*=\s*["']([^"']+)["']/gi)) {
    const url = new URL(match[1], SCOPE);
    if (scoped(url) && /\.(?:css|js|wasm)$/i.test(url.pathname)) urls.add(url.href);
  }
  return [...urls];
}

async function precacheMath(cache) {
  // Network math assets are optional; the Rust calculator has a plain-text
  // fallback. Best effort caches CSS/JS and WOFF2 fonts, bounded in time.
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 8000);
  try {
    const cssUrl = KATEX + "katex.min.css";
    const jsUrl = KATEX + "katex.min.js";
    const [css, js] = await Promise.all([cssUrl, jsUrl].map((url) =>
      fetch(url, { signal: controller.signal, cache: "reload" })));
    if (!css.ok || !js.ok) return;
    const text = await css.clone().text();
    await Promise.all([cache.put(cssUrl, css), cache.put(jsUrl, js)]);
    const fonts = new Set();
    for (const match of text.matchAll(/url\(\s*["']?([^)"']+\.woff2)["']?\s*\)/gi)) {
      const url = new URL(match[1], cssUrl);
      if (url.href.startsWith(KATEX)) fonts.add(url.href);
    }
    await Promise.allSettled([...fonts].map(async (url) => {
      const response = await fetch(url, { signal: controller.signal, cache: "reload" });
      if (response.ok) await cache.put(url, response);
    }));
  } catch (_) {
    // Optional rendering assets must never stop the calculator from installing.
  } finally {
    clearTimeout(timer);
  }
}

self.addEventListener("install", (event) => {
  event.waitUntil((async () => {
    const cache = await caches.open(CACHE_NAME);
    const response = await fetch(INDEX, { cache: "reload" });
    if (!response.ok) throw new Error("Unable to cache app shell");
    const html = await response.clone().text();
    const assets = shellAssets(html);
    if (!assets.some((url) => url.endsWith(".wasm")) ||
        !assets.some((url) => /\/calcol-[^/]+\.js$/.test(new URL(url).pathname))) {
      throw new Error("Incomplete Trunk app shell");
    }
    await cache.addAll(assets.map((url) => new Request(url, { cache: "reload" })));
    await cache.put(INDEX, response.clone());
    await cache.put(SCOPE.href, response);
    await precacheMath(cache);
    // Initial install activates naturally. Updates wait until explicitly
    // requested (or the old clients close), avoiding mid-calculation reloads.
  })());
});

self.addEventListener("message", (event) => {
  if (event.data && event.data.type === "CALCOL_SKIP_WAITING") {
    event.waitUntil(self.skipWaiting());
  }
});

self.addEventListener("activate", (event) => {
  event.waitUntil((async () => {
    const keys = await caches.keys();
    await Promise.all(keys
      .filter((key) => key.startsWith(CACHE_PREFIX) && key !== CACHE_NAME)
      .map((key) => caches.delete(key)));
    await self.clients.claim();
  })());
});

self.addEventListener("fetch", (event) => {
  const { request } = event;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  const local = scoped(url);
  const external = url.protocol === "https:" && CACHEABLE_EXTERNAL_HOSTS.has(url.hostname);
  if (!local && !external) return;

  event.respondWith((async () => {
    // Only read this version's cache, not another application's cache.
    const cache = await caches.open(CACHE_NAME);
    if (local && request.mode === "navigate") {
      // Keep the shell and its hashed assets from the same installed release.
      return (await cache.match(INDEX)) || fetch(request);
    }
    const cached = await cache.match(request);
    if (cached) return cached;
    const response = await fetch(request);
    if (response.ok || response.type === "opaque") {
      await cache.put(request, response.clone()).catch(() => {});
    }
    return response;
  })());
});
