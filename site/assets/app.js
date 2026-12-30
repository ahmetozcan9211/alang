// alang web sitesi: tema, kopyalama, menü ve içindekiler takibi.
(function () {
  var root = document.documentElement;

  // Tema: açık / koyu. Seçim yoksa sistem tercihine uyulur.
  var themeBtn = document.querySelector(".theme-btn");
  function currentTheme() {
    if (root.dataset.theme) return root.dataset.theme;
    return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  }
  if (themeBtn) {
    themeBtn.addEventListener("click", function () {
      var next = currentTheme() === "dark" ? "light" : "dark";
      root.dataset.theme = next;
      try { localStorage.setItem("alang-theme", next); } catch (e) {}
    });
  }

  // Kod kopyalama düğmeleri.
  document.querySelectorAll(".code").forEach(function (block) {
    var btn = block.querySelector(".copy");
    var code = block.querySelector("pre code");
    if (!btn || !code) return;
    var label = btn.textContent;
    var done = root.lang === "tr" ? "Kopyalandı" : "Copied";
    btn.addEventListener("click", function () {
      var text = code.innerText;
      var finish = function () {
        btn.textContent = done;
        btn.classList.add("done");
        setTimeout(function () { btn.textContent = label; btn.classList.remove("done"); }, 1600);
      };
      if (navigator.clipboard && window.isSecureContext) {
        navigator.clipboard.writeText(text).then(finish, function () { fallback(text); finish(); });
      } else {
        fallback(text);
        finish();
      }
    });
  });
  function fallback(text) {
    var ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    try { document.execCommand("copy"); } catch (e) {}
    document.body.removeChild(ta);
  }

  // Mobil kenar çubuğu.
  var menuBtn = document.querySelector(".menu-btn");
  var sidebar = document.querySelector(".sidebar");
  function setNav(open) {
    document.body.classList.toggle("nav-open", open);
    if (menuBtn) menuBtn.setAttribute("aria-expanded", open ? "true" : "false");
  }
  if (menuBtn && sidebar) {
    menuBtn.addEventListener("click", function () {
      setNav(!document.body.classList.contains("nav-open"));
    });
    sidebar.addEventListener("click", function (e) {
      if (e.target.closest("a")) setNav(false);
    });
    document.addEventListener("click", function (e) {
      if (document.body.classList.contains("nav-open") && !e.target.closest(".sidebar") && !e.target.closest(".menu-btn")) {
        setNav(false);
      }
    });
    document.addEventListener("keydown", function (e) {
      if (e.key === "Escape") setNav(false);
    });
  }

  // Etkin kenar çubuğu öğesini görünür alana kaydır.
  if (sidebar) {
    var cur = sidebar.querySelector('[aria-current="page"]:not(.side-title)');
    if (cur && cur.offsetTop > sidebar.clientHeight - 80) {
      sidebar.scrollTop = cur.offsetTop - sidebar.clientHeight / 3;
    }
  }

  // Kaydırırken etkin başlığı işaretle (sayfa içi içindekiler ve sayfa içi kenar çubuğu).
  var spyLinks = Array.prototype.slice.call(
    document.querySelectorAll('.toc a[href^="#"], .sidebar .chapters a[href^="#"]')
  );
  if (spyLinks.length && "IntersectionObserver" in window) {
    var targets = [];
    spyLinks.forEach(function (a) {
      var id = decodeURIComponent(a.getAttribute("href").slice(1));
      var el = document.getElementById(id);
      if (el) targets.push({ el: el, id: id });
    });
    var visible = {};
    var mark = function () {
      var activeId = null;
      for (var i = 0; i < targets.length; i++) {
        if (targets[i].el.getBoundingClientRect().top < 140) activeId = targets[i].id;
      }
      if (!activeId && targets.length) activeId = targets[0].id;
      spyLinks.forEach(function (a) {
        a.classList.toggle("active", decodeURIComponent(a.getAttribute("href").slice(1)) === activeId);
      });
    };
    var obs = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) { visible[e.target.id] = e.isIntersecting; });
      mark();
    }, { rootMargin: "0px 0px -60% 0px" });
    targets.forEach(function (t) { obs.observe(t.el); });
    window.addEventListener("scroll", function () { window.requestAnimationFrame(mark); }, { passive: true });
    mark();
  }
})();
