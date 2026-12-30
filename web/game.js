(function () {
    const prefix = "mistral-game-test:";
    const canvas = document.querySelector("#glcanvas");
    canvas.addEventListener("contextmenu", function (event) {
        event.preventDefault();
    });

    function touchDevice() {
        const mobile = /Android|iPhone|iPad|iPod|Mobile/i.test(navigator.userAgent);
        const coarse = window.matchMedia && window.matchMedia("(pointer: coarse)").matches;
        return mobile || coarse ? 1 : 0;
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
            imports.env.erica_gaz_storage_get = storageGet;
            imports.env.erica_gaz_storage_set = storageSet;
        }
    });
})();
