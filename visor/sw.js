// F-02: la app abre aunque no haya red; los datos del mundo siempre se piden frescos.
const CAJA = "f02-v2";
self.addEventListener("install", e => { e.waitUntil(caches.open(CAJA).then(c => c.addAll(["./", "manifest.webmanifest", "icono.svg", "icono-192.png"])).then(() => self.skipWaiting())); });
self.addEventListener("activate", e => { e.waitUntil(caches.keys().then(ks => Promise.all(ks.filter(k => k !== CAJA).map(k => caches.delete(k)))).then(() => self.clients.claim())); });
self.addEventListener("fetch", e => {
  if (e.request.method !== "GET") return;
  e.respondWith(fetch(e.request).then(r => {
    const u = new URL(e.request.url);
    if (r.ok && (u.pathname.endsWith("/") || u.pathname.endsWith("index.html"))) { const copia = r.clone(); caches.open(CAJA).then(c => c.put("./", copia)); }
    return r;
  }).catch(() => caches.match(e.request, { ignoreSearch: true }).then(r => r || caches.match("./"))));
});
