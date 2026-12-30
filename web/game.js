(function () {
    const prefix = "mistral-game-test:";
    const canvas = document.querySelector("#glcanvas");
    let resizePending = false;
    let lastRect = null;

    canvas.addEventListener("contextmenu", function (event) {
        event.preventDefault();
    });

    function touchDevice() {
        const mobile = /Android|iPhone|iPad|iPod|Mobile/i.test(navigator.userAgent);
        const coarse = window.matchMedia && window.matchMedia("(pointer: coarse)").matches;
        return mobile || coarse || navigator.maxTouchPoints > 0 ? 1 : 0;
    }

    function safeArea(variable) {
        const value = getComputedStyle(document.documentElement).getPropertyValue(variable);
        const parsed = parseFloat(value);
        return Number.isFinite(parsed) ? parsed : 0;
    }

    function canvasRect() {
        const viewport = window.visualViewport;
        const viewportWidth = viewport ? viewport.width : window.innerWidth;
        const viewportHeight = viewport ? viewport.height : window.innerHeight;
        const offsetLeft = viewport ? viewport.offsetLeft : 0;
        const offsetTop = viewport ? viewport.offsetTop : 0;
        const leftInset = safeArea("--safe-area-left");
        const rightInset = safeArea("--safe-area-right");
        const topInset = safeArea("--safe-area-top");
        const bottomInset = safeArea("--safe-area-bottom");
        return {
            left: Math.round(offsetLeft + leftInset),
            top: Math.round(offsetTop + topInset),
            width: Math.max(1, Math.round(viewportWidth - leftInset - rightInset)),
            height: Math.max(1, Math.round(viewportHeight - topInset - bottomInset))
        };
    }

    function resizeCanvas(force) {
        if (resizePending) {
            return;
        }
        const rect = canvasRect();
        const changed = !lastRect
            || lastRect.left !== rect.left
            || lastRect.top !== rect.top
            || lastRect.width !== rect.width
            || lastRect.height !== rect.height;
        if (!force && !changed) {
            return;
        }
        lastRect = rect;
        resizePending = true;
        canvas.style.left = rect.left + "px";
        canvas.style.top = rect.top + "px";
        canvas.style.right = "auto";
        canvas.style.bottom = "auto";
        canvas.style.width = rect.width + "px";
        canvas.style.height = rect.height + "px";
        window.dispatchEvent(new Event("resize"));
        resizePending = false;
    }

    function onViewportChange() {
        resizeCanvas(false);
    }

    window.addEventListener("resize", onViewportChange);
    if (window.visualViewport) {
        window.visualViewport.addEventListener("resize", onViewportChange);
        window.visualViewport.addEventListener("scroll", onViewportChange);
    }
    document.addEventListener("fullscreenchange", function () {
        resizeCanvas(true);
    });
    resizeCanvas(true);

    function requestFullscreen() {
        if (document.fullscreenElement) {
            return;
        }
        const request = canvas.requestFullscreen || canvas.webkitRequestFullscreen;
        if (!request) {
            return;
        }
        try {
            const result = request.call(canvas, { navigationUI: "hide" });
            if (result && result.catch) {
                result.catch(function () {});
            }
        } catch (error) {
            return;
        }
    }

    function toggleFullscreen() {
        if (document.fullscreenElement) {
            if (document.exitFullscreen) {
                const result = document.exitFullscreen();
                if (result && result.catch) {
                    result.catch(function () {});
                }
            }
            return;
        }
        requestFullscreen();
    }

    canvas.addEventListener("dblclick", toggleFullscreen);
    canvas.addEventListener("pointerdown", function () {
        if (touchDevice()) {
            requestFullscreen();
        }
    }, { once: true });

    function dailySeed() {
        return Math.floor(Date.now() / 86400000);
    }

    function vibrate(duration) {
        if (navigator.vibrate) {
            navigator.vibrate(duration);
        }
    }

    function storageGet(keyPointer, keyLength, outputPointer, outputLength) {
        try {
            const key = UTF8ToString(keyPointer, keyLength);
            const value = window.localStorage.getItem(prefix + key);
            if (value === null) {
                return -1;
            }
            const bytes = new TextEncoder().encode(value);
            const count = Math.min(bytes.length, outputLength);
            if (count > 0) {
                new Uint8Array(wasm_memory.buffer, outputPointer, count).set(bytes.subarray(0, count));
            }
            return bytes.length <= outputLength ? bytes.length : -2;
        } catch (error) {
            return -1;
        }
    }

    function storageSet(keyPointer, keyLength, valuePointer, valueLength) {
        try {
            const key = UTF8ToString(keyPointer, keyLength);
            const value = UTF8ToString(valuePointer, valueLength);
            window.localStorage.setItem(prefix + key, value);
        } catch (error) {
            return;
        }
    }

    miniquad_add_plugin({
        name: "erica_gaz_game",
        version: 1,
        register_plugin: function (imports) {
            imports.env.erica_gaz_touch_device = touchDevice;
            imports.env.erica_gaz_daily_seed = dailySeed;
            imports.env.erica_gaz_vibrate = vibrate;
            imports.env.erica_gaz_storage_get = storageGet;
            imports.env.erica_gaz_storage_set = storageSet;
        }
    });

    if ("serviceWorker" in navigator && location.protocol !== "file:") {
        window.addEventListener("load", function () {
            navigator.serviceWorker.register("./sw.js").catch(function () {});
        });
    }
})();
