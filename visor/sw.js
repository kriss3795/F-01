// App instalable de F-01. El mundo vive en el servidor: aquí solo se guarda la última copia de las
// páginas para que la app abra aunque la conexión falle un momento. Los datos nunca se guardan.
const CAJA = 'f01-v1', PAGINAS = ['/', '/index.html', '/bitacora.html', '/planeta.html', '/icono-192.png'];
self.addEventListener('install', e => { e.waitUntil(caches.open(CAJA).then(c => c.addAll(PAGINAS)).catch(() => {})); self.skipWaiting(); });
self.addEventListener('activate', e => { e.waitUntil(caches.keys().then(k => Promise.all(k.filter(x => x !== CAJA).map(x => caches.delete(x)))).then(() => self.clients.claim())); });
self.addEventListener('fetch', e => {
  const u = new URL(e.request.url);
  if (e.request.method !== 'GET' || u.origin !== location.origin) return;
  const esPagina = e.request.mode === 'navigate' || /\.(html|png|webmanifest)$/.test(u.pathname);
  if (!esPagina) return; // datos del mundo: siempre directo de la red
  e.respondWith(fetch(e.request).then(r => { if (r.ok) { const c = r.clone(); caches.open(CAJA).then(x => x.put(e.request, c)); } return r; })
    .catch(() => caches.match(e.request).then(r => r || caches.match('/index.html'))));
});
