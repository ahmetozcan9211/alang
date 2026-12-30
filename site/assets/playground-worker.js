// alang playground: derleyici + yorumlayıcı (WebAssembly) bu iş parçacığında çalışır.
// Sayfa donmaz; "Durdur" bu worker'ı sonlandırıp yenisini başlatır.
"use strict";

var modulePromise = WebAssembly.compileStreaming
  ? WebAssembly.compileStreaming(fetch(new URL("alang.wasm", self.location)))
  : fetch(new URL("alang.wasm", self.location)).then(function (r) { return r.arrayBuffer(); }).then(WebAssembly.compile);

var w = null;           // örnek (instance) dışa aktarımları
var pending = "";       // henüz gönderilmemiş çıktı
var lastFlush = 0;
var decoder = new TextDecoder();
var encoder = new TextEncoder();

function flush(force) {
  var now = Date.now();
  if (pending && (force || now - lastFlush > 40 || pending.length > 65536)) {
    self.postMessage({ type: "out", text: pending });
    pending = "";
    lastFlush = now;
  }
}

function instantiate() {
  return modulePromise.then(function (mod) {
    return WebAssembly.instantiate(mod, {
      env: {
        al_now: function () { return Date.now(); },
        al_random: function () { return Math.random(); },
        al_write: function (p, n) {
          pending += decoder.decode(new Uint8Array(w.memory.buffer, p, n), { stream: true });
          flush(false);
        },
      },
    });
  }).then(function (inst) { w = inst.exports; });
}

function put(s) {
  var b = encoder.encode(s);
  var p = w.alloc(b.length);
  new Uint8Array(w.memory.buffer, p, b.length).set(b);
  return [p, b.length];
}

function call(kind, src, input, steps, lang) {
  var a = put(src);
  var b = put(input || "");
  try {
    if (w.set_lang) w.set_lang(lang === "en" ? 1 : 0);
    var r = kind === "run" ? w.run(a[0], a[1], b[0], b[1], steps) : w[kind](a[0], a[1]);
    var out = JSON.parse(decoder.decode(new Uint8Array(w.memory.buffer, r, w.result_len())));
    w.dealloc(a[0], a[1]);
    w.dealloc(b[0], b[1]);
    return out;
  } catch (e) {
    // Tarayıcı yığını doldu (çok derin özyineleme) ya da başka bir tuzak: örnek artık güvenilmez,
    // yenisi oluşturulur. O ana kadarki çıktı zaten gönderildi.
    w = null;
    return { ok: true, crashed: true, overflow: e instanceof RangeError, message: String(e && e.message || e) };
  }
}

var ready = instantiate();

self.onmessage = function (ev) {
  var m = ev.data;
  ready = ready.then(function () { return w ? null : instantiate(); }).then(function () {
    var t0 = performance.now();
    var res = call(m.type, m.src, m.input, m.steps || 3e8, m.lang);
    pending += decoder.decode();
    flush(true);
    res.ms = performance.now() - t0;
    self.postMessage({ type: "done", id: m.id, kind: m.type, result: res });
  }).catch(function (e) {
    self.postMessage({ type: "done", id: m.id, kind: m.type, result: { ok: false, loadError: String(e && e.message || e) } });
  });
};
