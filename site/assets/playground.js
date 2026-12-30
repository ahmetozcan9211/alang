// alang playground: editör, canlı hata denetimi, çalıştırma, paylaşma.
(function () {
  "use strict";
  var root = document.querySelector(".pg");
  if (!root) return;
  var L = JSON.parse(document.getElementById("pg-strings").textContent);
  var LANG = document.documentElement.lang === "en" ? "en" : "tr";
  var PANIC = LANG === "en" ? "panic: " : "panik: ";
  var EXAMPLES = JSON.parse(document.getElementById("pg-examples").textContent);
  var workerUrl = root.dataset.worker;

  var ta = root.querySelector(".ed textarea");
  var hl = root.querySelector(".ed pre code");
  var hlPre = root.querySelector(".ed pre");
  var gutter = root.querySelector(".ed .gutter");
  var marks = root.querySelector(".ed .marks");
  var outEl = root.querySelector(".pg-out pre");
  var statusEl = root.querySelector(".pg-status");
  var diagEl = root.querySelector(".pg-diags");
  var inputEl = root.querySelector(".pg-input textarea");
  var exSel = root.querySelector(".pg-examples");
  var runBtn = root.querySelector("[data-act=run]");
  var stopBtn = root.querySelector("[data-act=stop]");
  var cBtn = root.querySelector("[data-act=c]");
  var shareBtn = root.querySelector("[data-act=share]");
  var outTitle = root.querySelector(".pg-out .pg-out-title");

  // ---------------------------------------------------------------- renklendirme
  var KW = /^(fn|let|var|const|struct|enum|impl|trait|import|return|if|else|while|for|in|break|continue|match|inout)$/;
  var KC = /^(true|false|self)$/;
  var TY = /^(int|float|bool|str|void)$/;
  var TOKEN = /(\/\/[^\n]*)|(\/\*[\s\S]*?(?:\*\/|$))|("(?:\\[\s\S]|[^"\\\n])*"?)|(\b\d[\d_]*(?:\.\d+)?(?:[eE][+-]?\d+)?\b)|([A-Za-z_\u00C0-\uFFFF][\w\u00C0-\uFFFF]*)|(=>|->|::|\.\.|[-+*\/%=!<>&|?]+)|(\s+)|([\s\S])/g;

  function esc(s) {
    return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  }
  function span(c, t) { return '<span class="' + c + '">' + esc(t) + "</span>"; }

  function hlString(s) {
    var out = '<span class="s">', i = 0, buf = "";
    while (i < s.length) {
      var c = s[i];
      if (c === "\\" && i + 1 < s.length) {
        out += esc(buf); buf = "";
        out += span("se", s.substr(i, 2)); i += 2;
      } else if (s.substr(i, 2) === "{{" || s.substr(i, 2) === "}}") {
        buf += s.substr(i, 2); i += 2;
      } else if (c === "{") {
        var j = s.indexOf("}", i);
        if (j < 0) { buf += s.slice(i); break; }
        out += esc(buf); buf = "";
        out += '<span class="si">{' + hlCode(s.slice(i + 1, j)) + "}</span>";
        i = j + 1;
      } else { buf += c; i++; }
    }
    return out + esc(buf) + "</span>";
  }

  function hlCode(code) {
    var toks = [], m;
    TOKEN.lastIndex = 0;
    while ((m = TOKEN.exec(code))) toks.push(m);
    var out = "";
    for (var k = 0; k < toks.length; k++) {
      m = toks[k];
      var t = m[0];
      if (m[1] || m[2]) out += span("c", t);
      else if (m[3]) out += hlString(t);
      else if (m[4]) out += span("n", t);
      else if (m[5]) {
        var nxt = "";
        for (var q = k + 1; q < toks.length; q++) if (!toks[q][7]) { nxt = toks[q][0]; break; }
        if (KW.test(t)) out += span("k", t);
        else if (KC.test(t)) out += span("kc", t);
        else if (TY.test(t) || /^[A-Z]/.test(t)) out += span("t", t);
        else if (nxt === "(") out += span("f", t);
        else out += esc(t);
      } else if (m[6]) out += span("o", t);
      else out += esc(t);
    }
    return out;
  }

  // ---------------------------------------------------------------- editör
  var diags = [];
  function lineCount() { return ta.value.split("\n").length; }

  function render() {
    // sondaki satır sonu da görünür bir satır kaplasın
    hl.innerHTML = hlCode(ta.value) + "\n";
    var n = lineCount(), g = "";
    var bad = {};
    diags.forEach(function (d) { bad[d.line] = true; });
    for (var i = 1; i <= n; i++) g += '<span' + (bad[i] ? ' class="bad"' : "") + ">" + i + "</span>";
    gutter.innerHTML = g;
    renderMarks();
    sync();
  }

  function metrics() {
    var cs = getComputedStyle(ta);
    var lh = parseFloat(cs.lineHeight);
    var probe = document.createElement("span");
    probe.textContent = "0000000000";
    probe.style.cssText = "position:absolute;visibility:hidden;white-space:pre;font:" + cs.font;
    document.body.appendChild(probe);
    var cw = probe.getBoundingClientRect().width / 10;
    document.body.removeChild(probe);
    return { lh: lh, cw: cw, pt: parseFloat(cs.paddingTop), pl: parseFloat(cs.paddingLeft) };
  }

  function renderMarks() {
    var mt = metrics(), h = "";
    var lines = ta.value.split("\n");
    diags.forEach(function (d) {
      var top = mt.pt + (d.line - 1) * mt.lh;
      var text = lines[d.line - 1] || "";
      var col = Math.max(0, d.col - 1);
      var rest = text.slice(col).match(/^[\w\u00C0-\uFFFF]+/);
      var w = Math.max(1, rest ? rest[0].length : 1);
      var x = mt.pl + Array.from(text.slice(0, col)).length * mt.cw;
      h += '<div class="mline" style="top:' + top + "px;height:" + mt.lh + 'px"></div>';
      h += '<div class="mword" style="top:' + (top + mt.lh - 3) + "px;left:" + x + "px;width:" + (w * mt.cw) + 'px"></div>';
    });
    marks.innerHTML = h;
  }

  function sync() {
    hlPre.scrollTop = ta.scrollTop;
    hlPre.scrollLeft = ta.scrollLeft;
    gutter.scrollTop = ta.scrollTop;
    marks.style.transform = "translate(" + -ta.scrollLeft + "px," + -ta.scrollTop + "px)";
  }

  function insert(text) {
    ta.focus();
    if (!document.execCommand || !document.execCommand("insertText", false, text)) {
      ta.setRangeText(text, ta.selectionStart, ta.selectionEnd, "end");
      onEdit();
    }
  }

  ta.addEventListener("scroll", sync);
  ta.addEventListener("input", onEdit);
  ta.addEventListener("keydown", function (e) {
    if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
      e.preventDefault();
      run();
      return;
    }
    if (e.key === "Tab" && !e.altKey && !e.ctrlKey && !e.metaKey) {
      e.preventDefault();
      var v = ta.value, s = ta.selectionStart, en = ta.selectionEnd;
      var ls = v.lastIndexOf("\n", s - 1) + 1;
      if (e.shiftKey) {
        var lead = v.slice(ls, ls + 4).match(/^ {1,4}/);
        if (lead) {
          ta.setSelectionRange(ls, ls + lead[0].length);
          insert("");
          ta.setSelectionRange(Math.max(ls, s - lead[0].length), Math.max(ls, en - lead[0].length));
        }
      } else if (s !== en && v.slice(s, en).indexOf("\n") >= 0) {
        // çok satırlı seçim: her satırı içeri al
        var block = v.slice(ls, en);
        ta.setSelectionRange(ls, en);
        insert(block.replace(/^/gm, "    "));
      } else {
        insert("    ");
      }
      return;
    }
    if (e.key === "Enter" && !e.shiftKey) {
      var val = ta.value, pos = ta.selectionStart;
      var lineStart = val.lastIndexOf("\n", pos - 1) + 1;
      var indent = val.slice(lineStart, pos).match(/^\s*/)[0];
      var before = val.slice(lineStart, pos).trimEnd();
      if (/[{(\[]$/.test(before)) indent += "    ";
      e.preventDefault();
      insert("\n" + indent);
      return;
    }
    if (e.key === "}") {
      var v2 = ta.value, p2 = ta.selectionStart;
      var ls2 = v2.lastIndexOf("\n", p2 - 1) + 1;
      var linePart = v2.slice(ls2, p2);
      if (/^ {4,}$/.test(linePart)) {
        e.preventDefault();
        ta.setSelectionRange(p2 - 4, p2);
        insert("}");
      }
    }
  });

  var checkTimer = null, saveTimer = null;
  function onEdit() {
    render();
    clearTimeout(checkTimer);
    checkTimer = setTimeout(check, 350);
    clearTimeout(saveTimer);
    saveTimer = setTimeout(function () {
      try { localStorage.setItem("alang-pg-code", ta.value); } catch (e) {}
    }, 300);
  }
  window.addEventListener("resize", renderMarks);

  // ---------------------------------------------------------------- worker'lar
  var seq = 0;
  function makeWorker(onMsg) {
    var wk = new Worker(workerUrl);
    wk.onmessage = function (ev) { onMsg(ev.data); };
    wk.onerror = function (ev) { setStatus(L.load_error + " " + (ev.message || ""), "err"); };
    return wk;
  }
  var checker = makeWorker(onCheck);
  var runner = null, running = null;

  function check() {
    seq++;
    checker.postMessage({ type: "check", id: seq, src: ta.value, lang: LANG });
  }
  function onCheck(m) {
    if (m.type !== "done") return;
    if (m.kind === "emit_c") return showC(m.result);
    if (m.id !== seq) return;
    if (m.result.loadError) return setStatus(L.load_error + " " + m.result.loadError, "err");
    diags = m.result.diags || [];
    render();
    diagEl.innerHTML = "";
    diagEl.hidden = diags.length === 0;
    diags.forEach(function (d) {
      var b = document.createElement("button");
      b.type = "button";
      b.innerHTML = '<span class="pos">' + L.line + " " + d.line + ":" + d.col + "</span> " + esc(d.msg);
      b.addEventListener("click", function () { jump(d.line, d.col); });
      diagEl.appendChild(b);
    });
  }

  function jump(line, col) {
    var lines = ta.value.split("\n"), off = 0;
    for (var i = 0; i < line - 1 && i < lines.length; i++) off += lines[i].length + 1;
    off += Math.max(0, col - 1);
    ta.focus();
    ta.setSelectionRange(off, off);
    var mt = metrics();
    ta.scrollTop = Math.max(0, (line - 4) * mt.lh);
  }

  // ---------------------------------------------------------------- çalıştırma
  function setStatus(text, cls) {
    statusEl.textContent = text;
    statusEl.className = "pg-status" + (cls ? " " + cls : "");
  }
  function appendOut(text, cls) {
    if (cls) {
      var s = document.createElement("span");
      s.className = cls;
      s.textContent = text;
      outEl.appendChild(s);
    } else {
      outEl.appendChild(document.createTextNode(text));
    }
    outEl.scrollTop = outEl.scrollHeight;
  }

  function run() {
    if (running) stop(true);
    outTitle.textContent = L.output;
    outEl.textContent = "";
    outEl.classList.remove("c-code");
    setStatus(L.running, "busy");
    runBtn.disabled = true;
    stopBtn.hidden = false;
    var id = ++seq;
    var started = performance.now();
    var slow = setTimeout(function () { if (running === id) setStatus(L.running_long, "busy"); }, 3000);
    runner = runner || makeWorker(onRun);
    running = id;
    runner._slow = slow;
    runner.postMessage({ type: "run", id: id, src: ta.value, input: inputEl.value, lang: LANG });
    // derleme hataları için de editör işaretlerini güncelle
    checkTimer = setTimeout(check, 0);
    void started;
  }

  function onRun(m) {
    if (m.type === "out") return appendOut(m.text);
    if (m.type !== "done" || m.id !== running) return;
    clearTimeout(runner._slow);
    running = null;
    runBtn.disabled = false;
    stopBtn.hidden = true;
    var r = m.result, ms = Math.round(r.ms) + " ms";
    if (r.loadError) return setStatus(L.load_error + " " + r.loadError, "err");
    if (!r.ok) {
      appendOut(r.errors, "err");
      return setStatus(L.compile_failed, "err");
    }
    if (r.crashed) {
      appendOut((outEl.textContent && !/\n$/.test(outEl.textContent) ? "\n" : "") +
        PANIC + (r.overflow ? L.overflow : L.crashed + " " + r.message) + "\n", "err");
      return setStatus(L.panicked + " · " + ms, "err");
    }
    var nl = outEl.textContent && !/\n$/.test(outEl.textContent) ? "\n" : "";
    if (r.truncated) appendOut(nl + L.truncated + "\n", "warn");
    if (r.limit) {
      appendOut(nl + PANIC + L.limit + "\n", "err");
      return setStatus(L.stopped_limit + " · " + ms, "err");
    }
    if (r.panic != null) {
      appendOut(nl + PANIC + r.panic + "\n", "err");
      return setStatus(L.panicked + " · " + ms, "err");
    }
    if (!outEl.textContent) appendOut(L.no_output, "muted");
    if (r.exit !== 0) return setStatus(L.exit_code.replace("{n}", r.exit) + " · " + ms, "warn");
    setStatus(L.done + " · " + ms, "ok");
  }

  function stop(silent) {
    if (!runner) return;
    clearTimeout(runner._slow);
    runner.terminate();
    runner = null;
    running = null;
    runBtn.disabled = false;
    stopBtn.hidden = true;
    if (!silent) {
      appendOut((outEl.textContent && !/\n$/.test(outEl.textContent) ? "\n" : "") + L.stopped + "\n", "warn");
      setStatus(L.stopped, "warn");
    }
  }

  function showC(r) {
    if (!r.ok) {
      outTitle.textContent = L.output;
      outEl.textContent = "";
      appendOut(r.errors || r.loadError || "", "err");
      return setStatus(L.compile_failed, "err");
    }
    outTitle.textContent = L.c_title;
    outEl.textContent = r.c;
    outEl.classList.add("c-code");
    outEl.scrollTop = 0;
    setStatus(L.c_note, "");
  }

  // ---------------------------------------------------------------- paylaşma
  function b64url(bytes) {
    var s = "";
    for (var i = 0; i < bytes.length; i++) s += String.fromCharCode(bytes[i]);
    return btoa(s).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  }
  function unb64url(t) {
    t = t.replace(/-/g, "+").replace(/_/g, "/");
    while (t.length % 4) t += "=";
    var s = atob(t), b = new Uint8Array(s.length);
    for (var i = 0; i < s.length; i++) b[i] = s.charCodeAt(i);
    return b;
  }
  function pipe(bytes, stream) {
    return new Response(new Blob([bytes]).stream().pipeThrough(stream)).arrayBuffer().then(function (b) { return new Uint8Array(b); });
  }
  function encode(text) {
    var raw = new TextEncoder().encode(text);
    if (typeof CompressionStream === "undefined") return Promise.resolve("t" + b64url(raw));
    return pipe(raw, new CompressionStream("deflate-raw")).then(function (b) { return b64url(b); });
  }
  function decode(t) {
    if (t[0] === "t") return Promise.resolve(new TextDecoder().decode(unb64url(t.slice(1))));
    return pipe(unb64url(t), new DecompressionStream("deflate-raw")).then(function (b) { return new TextDecoder().decode(b); });
  }

  shareBtn.addEventListener("click", function () {
    encode(ta.value).then(function (t) {
      var url = location.href.split("#")[0] + "#kod=" + t;
      history.replaceState(null, "", url);
      var ok = function () { setStatus(L.link_copied, "ok"); };
      if (navigator.clipboard && window.isSecureContext) navigator.clipboard.writeText(url).then(ok, ok);
      else ok();
    });
  });

  // ---------------------------------------------------------------- başlangıç
  EXAMPLES.forEach(function (ex, i) {
    var o = document.createElement("option");
    o.value = String(i);
    o.textContent = ex.title;
    exSel.appendChild(o);
  });
  exSel.addEventListener("change", function () {
    var ex = EXAMPLES[+exSel.value];
    if (!ex) return;
    ta.value = ex.src;
    ta.scrollTop = 0;
    onEdit();
    exSel.value = "";
    history.replaceState(null, "", location.href.split("#")[0]);
    run();
  });

  runBtn.addEventListener("click", run);
  stopBtn.addEventListener("click", function () { stop(false); });
  cBtn.addEventListener("click", function () {
    seq++;
    checker.postMessage({ type: "emit_c", id: seq, src: ta.value, lang: LANG });
  });

  var hash = location.hash.match(/[#&]kod=([^&]+)/);
  var start = hash
    ? decode(hash[1]).catch(function () { return EXAMPLES[0].src; })
    : Promise.resolve((function () {
        try { var s = localStorage.getItem("alang-pg-code"); if (s) return s; } catch (e) {}
        return EXAMPLES[0].src;
      })());
  start.then(function (src) {
    ta.value = src;
    render();
    check();
    if (hash) run();
    else setStatus(L.ready_hint, "");
  });
})();
