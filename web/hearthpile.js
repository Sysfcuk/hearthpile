// miniquad plugin: localStorage save + vibration for Hearthpile.
(function () {
  var KEY = "hearthpile_save_v1";
  var pending = null;
  miniquad_add_plugin({
    name: "hearthpile",
    version: 1,
    register_plugin: function (importObject) {
      importObject.env.hp_save = function (ptr, len) {
        try {
          var bytes = new Uint8Array(wasm_memory.buffer, ptr, len);
          localStorage.setItem(KEY, new TextDecoder().decode(bytes));
        } catch (e) { /* private mode / storage full: ignore */ }
      };
      importObject.env.hp_load_len = function () {
        try {
          var s = localStorage.getItem(KEY);
          if (!s) { pending = null; return 0; }
          pending = new TextEncoder().encode(s);
          return pending.length;
        } catch (e) { pending = null; return 0; }
      };
      importObject.env.hp_load = function (ptr, len) {
        if (!pending) return;
        new Uint8Array(wasm_memory.buffer, ptr, len).set(pending.subarray(0, len));
        pending = null;
      };
      importObject.env.hp_now = function () { return Date.now() / 1000; };
      importObject.env.hp_vibrate = function (ms) {
        try { if (navigator.vibrate) navigator.vibrate(ms); } catch (e) {}
      };
    }
  });
})();
