// Keeps the page and its icons for offline play. The page is one file with the game inside it,
// so this is all there is to keep. The network is asked first, so an update is seen as soon as
// there is a connection; the kept copy is what is used without one.
//
// REV names the build: a new build has a new cache, and `activate` drops the old one. The
// Nix build replaces the literal "dev" on the next line with the commit.
const REV = "dev";
const CACHE = "gloam-" + REV;
const FILES = ["./", "./index.html", "./manifest.webmanifest", "./icon.svg", "./icon-180.png",
  "./icon-192.png", "./icon-512.png"];

self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE).then((c) => c.addAll(FILES)).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  );
});

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;
  if (new URL(request.url).origin !== self.location.origin) return;
  event.respondWith(
    fetch(request)
      .then((response) => {
        // Only a good answer is kept: an error page must not replace the page offline.
        if (response.ok) {
          const copy = response.clone();
          event.waitUntil(caches.open(CACHE).then((c) => c.put(request, copy)));
        }
        return response;
      })
      .catch(() => caches.match(request, { ignoreSearch: true }))
  );
});
