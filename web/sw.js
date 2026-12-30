const CACHE_NAME = "ombre-eleveur-v1";
const CORE_ASSETS = [
    "./",
    "./index.html",
    "./game.js",
    "./manifest.webmanifest",
    "./mq_js_bundle.js",
    "./mistral-game-test.wasm",
    "./icons/icon-192.png",
    "./icons/icon-512.png",
    "./icons/icon-maskable-512.png"
];

self.addEventListener("install", function (event) {
    event.waitUntil(
        caches.open(CACHE_NAME)
            .then(function (cache) {
                return cache.addAll(CORE_ASSETS);
            })
            .then(function () {
                return self.skipWaiting();
            })
    );
});

self.addEventListener("activate", function (event) {
    event.waitUntil(
        caches.keys()
            .then(function (names) {
                return Promise.all(names.map(function (name) {
                    return name === CACHE_NAME ? null : caches.delete(name);
                }));
            })
            .then(function () {
                return self.clients.claim();
            })
    );
});

self.addEventListener("fetch", function (event) {
    const request = event.request;
    if (request.method !== "GET") {
        return;
    }
    const url = new URL(request.url);
    if (url.origin !== self.location.origin) {
        return;
    }

    if (request.mode === "navigate") {
        event.respondWith(
            fetch(request)
                .then(function (response) {
                    if (!response.ok) {
                        return response;
                    }
                    return caches.open(CACHE_NAME).then(function (cache) {
                        return cache.put("./index.html", response.clone());
                    }).then(function () {
                        return response;
                    });
                })
                .catch(function () {
                    return caches.match("./index.html");
                })
        );
        return;
    }

    event.respondWith(
        caches.match(request).then(function (cached) {
            const network = fetch(request)
                .then(function (response) {
                    if (!response.ok) {
                        return response;
                    }
                    return caches.open(CACHE_NAME).then(function (cache) {
                        return cache.put(request, response.clone());
                    }).then(function () {
                        return response;
                    });
                })
                .catch(function () {
                    return cached;
                });
            return cached || network;
        })
    );
});
