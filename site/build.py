#!/usr/bin/env python3
"""alang web sitesi üreticisi / website generator.

docs/ altındaki markdown belgelerinden ve examples/ altındaki örneklerden
statik bir site üretir. Yalnızca Python standart kütüphanesini kullanır.

    python3 site/build.py            # site/_site/ altına üretir
    python3 site/build.py -o çıktı   # başka bir klasöre üretir

Bağlantıların hepsi görelidir; site hem https://<kullanıcı>.github.io/alang/
altında hem de doğrudan dosya sisteminden (file://) çalışır.
"""

import html
import os
import re
import zlib
import base64
import json
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SITE = os.path.join(ROOT, "site")

# ---------------------------------------------------------------------------
# Yardımcılar
# ---------------------------------------------------------------------------

TR_ASCII = str.maketrans("çğıöşüÇĞİÖŞÜâîû", "cgiosucgiosuaiu")


def gh_slug(text):
    """GitHub'ın başlık bağlantısı kuralı (belgelerdeki #bağlantılar bununla yazıldı)."""
    text = re.sub(r"<[^>]+>", "", html.unescape(text)).lower()
    text = re.sub(r"[^\w\- ]", "", text)
    return text.replace(" ", "-")


def file_slug(text):
    """Dosya adları için ASCII kısa ad."""
    text = html.unescape(text).replace("'", "").replace("’", "").translate(TR_ASCII).lower()
    text = re.sub(r"[^a-z0-9]+", "-", text).strip("-")
    return text


def esc(s):
    return html.escape(s, quote=False)


def esc_attr(s):
    return html.escape(s, quote=True)


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


# ---------------------------------------------------------------------------
# Sözdizimi renklendirme
# ---------------------------------------------------------------------------

AL_KEYWORDS = {
    "fn", "let", "var", "const", "struct", "enum", "impl", "trait", "import", "return",
    "if", "else", "while", "loop", "for", "in", "break", "continue", "match", "inout", "pub",
}
AL_CONSTS = {"true", "false", "self"}
AL_TYPES = {"int", "float", "bool", "str", "void", "i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64"}

AL_TOKEN = re.compile(
    r"(?P<lcom>//[^\n]*)"
    r"|(?P<bcom>/\*.*?\*/)"
    r"|(?P<str>\"(?:\\.|[^\"\\])*\")"
    r"|(?P<num>\b0[xX][0-9a-fA-F_]+\b|\b0[oObB][0-9_]+\b|\b\d[\d_]*(?:\.\d+)?(?:[eE][+-]?\d+)?\b)"
    r"|(?P<id>[^\W\d]\w*)"
    r"|(?P<op>=>|->|::|\.\.|[-+*/%=!<>&|?]+)"
    r"|(?P<ws>\s+)"
    r"|(?P<other>.)",
    re.S,
)


def span(cls, text):
    return f'<span class="{cls}">{esc(text)}</span>'


def hl_string(s):
    """Metin sabiti; {ifade} kısımları ayrıca renklendirilir."""
    out = ['<span class="s">']
    i, n = 0, len(s)
    buf = ""
    while i < n:
        c = s[i]
        if c == "\\" and i + 1 < n:
            if buf:
                out.append(esc(buf))
                buf = ""
            out.append(span("se", s[i : i + 2]))
            i += 2
        elif s.startswith("{{", i) or s.startswith("}}", i):
            buf += s[i : i + 2]
            i += 2
        elif c == "{":
            j = s.find("}", i)
            if j == -1:
                buf += s[i:]
                break
            if buf:
                out.append(esc(buf))
                buf = ""
            out.append('<span class="si">{')
            out.append(hl_alang(s[i + 1 : j], inner=True))
            out.append("}</span>")
            i = j + 1
        else:
            buf += c
            i += 1
    if buf:
        out.append(esc(buf))
    out.append("</span>")
    return "".join(out)


def hl_alang(code, inner=False):
    out = []
    toks = list(AL_TOKEN.finditer(code))
    for k, m in enumerate(toks):
        kind, text = m.lastgroup, m.group()
        if kind in ("lcom", "bcom"):
            out.append(span("c", text))
        elif kind == "str":
            out.append(hl_string(text))
        elif kind == "num":
            out.append(span("n", text))
        elif kind == "id":
            nxt = ""
            for t in toks[k + 1 :]:
                if t.lastgroup != "ws":
                    nxt = t.group()
                    break
            if text in AL_KEYWORDS:
                out.append(span("k", text))
            elif text in AL_CONSTS:
                out.append(span("kc", text))
            elif text in AL_TYPES:
                out.append(span("t", text))
            elif text[0].isupper():
                out.append(span("t", text))
            elif nxt == "(" or nxt == "<" and k > 0 and toks[k - 2].group() == "fn":
                out.append(span("f", text))
            else:
                out.append(esc(text))
        elif kind == "op":
            out.append(span("o", text))
        else:
            out.append(esc(text))
    return "".join(out)


def hl_sh(code):
    out = []
    for line in code.split("\n"):
        m = re.match(r"^(\s*)(.*?)(\s*#.*)?$", line)
        lead, body, com = m.group(1), m.group(2), m.group(3) or ""
        body_html = esc(body)
        body_html = re.sub(
            r"^(\S+)",
            lambda mm: f'<span class="f">{mm.group(1)}</span>',
            body_html,
            count=1,
        )
        body_html = re.sub(r"(&quot;.*?&quot;|\"[^\"]*\")", r'<span class="s">\1</span>', body_html)
        out.append(esc(lead) + body_html + (span("c", com) if com else ""))
    return "\n".join(out)


def highlight(code, lang):
    if lang == "alang":
        return hl_alang(code)
    if lang in ("sh", "bash", "shell"):
        return hl_sh(code)
    return esc(code)


# ---------------------------------------------------------------------------
# Markdown → HTML (belgelerde kullanılan alt küme)
# ---------------------------------------------------------------------------

RAW_HTML = re.compile(r"^\s*</?(details|summary)\b.*$")


class Md:
    """Belgelerde kullanılan markdown alt kümesini HTML'e çevirir.

    link_fn: (href) -> href  bağlantı yeniden yazıcı
    """

    def __init__(self, link_fn, lang):
        self.link_fn = link_fn
        self.lang = lang

    # -- satır içi ---------------------------------------------------------
    def inline(self, text):
        codes = []

        def keep_code(m):
            codes.append(f"<code>{esc(m.group(1))}</code>")
            return f"\x00{len(codes) - 1}\x00"

        text = re.sub(r"`([^`]+)`", keep_code, text)
        # HTML kaçışı: var olan &varlıklar; korunur.
        text = re.sub(r"&(?![a-zA-Z]+;|#\d+;)", "&amp;", text)
        text = text.replace("<", "&lt;").replace(">", "&gt;")

        def link(m):
            label, href = m.group(1), m.group(2)
            href = self.link_fn(href)
            ext = href.startswith("http")
            attrs = ' rel="noopener"' if ext else ""
            return f'<a href="{esc_attr(href)}"{attrs}>{label}</a>'

        text = re.sub(r"\[([^\]]+)\]\(([^)\s]+)\)", link, text)
        text = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", text)
        text = re.sub(r"(?<![\w*])\*(?!\s)(.+?)(?<!\s)\*(?![\w*])", r"<em>\1</em>", text)
        text = re.sub(r"\x00(\d+)\x00", lambda m: codes[int(m.group(1))], text)
        return text

    # -- blok --------------------------------------------------------------
    def render(self, src):
        lines = src.split("\n")
        out = []
        i = 0
        n = len(lines)
        while i < n:
            line = lines[i]
            s = line.strip()
            if not s:
                i += 1
                continue
            # kod bloğu
            m = re.match(r"^```(\w*)\s*$", s)
            if m:
                lang = m.group(1) or "text"
                body = []
                i += 1
                while i < n and lines[i].strip() != "```":
                    body.append(lines[i])
                    i += 1
                i += 1
                out.append(self.code_block("\n".join(body), lang))
                continue
            # ham HTML (details/summary)
            if RAW_HTML.match(s):
                sm = re.match(r"^<summary>(.*)</summary>$", s)
                if sm:
                    out.append(f"<summary>{self.inline(sm.group(1))}</summary>")
                elif s == "<details>":
                    out.append('<details class="solution">')
                else:
                    out.append(s)
                i += 1
                continue
            # başlık
            m = re.match(r"^(#{1,6})\s+(.*)$", s)
            if m:
                level = len(m.group(1))
                text = m.group(2).strip()
                out.append(self.heading(level, text))
                i += 1
                continue
            # yatay çizgi
            if re.match(r"^(-{3,}|\*{3,})$", s):
                out.append("<hr>")
                i += 1
                continue
            # tablo
            if s.startswith("|") and i + 1 < n and re.match(r"^\|?\s*:?-{2,}", lines[i + 1].strip()):
                rows = []
                while i < n and lines[i].strip().startswith("|"):
                    rows.append(lines[i].strip())
                    i += 1
                out.append(self.table(rows))
                continue
            # alıntı
            if s.startswith(">"):
                body = []
                while i < n and lines[i].strip().startswith(">"):
                    body.append(re.sub(r"^\s*>\s?", "", lines[i]))
                    i += 1
                out.append(f'<blockquote class="note">{self.render(chr(10).join(body))}</blockquote>')
                continue
            # liste
            m = re.match(r"^(\s*)([-*]|\d+\.)\s+(.*)$", line)
            if m:
                ordered = m.group(2)[0].isdigit()
                items = []
                while i < n:
                    mm = re.match(r"^(\s*)([-*]|\d+\.)\s+(.*)$", lines[i])
                    if mm and (mm.group(2)[0].isdigit()) == ordered:
                        items.append(mm.group(3))
                        i += 1
                    elif lines[i].strip() and not self.starts_block(lines[i]) and items:
                        items[-1] += " " + lines[i].strip()
                        i += 1
                    else:
                        break
                tag = "ol" if ordered else "ul"
                lis = "".join(f"<li>{self.inline(it)}</li>" for it in items)
                out.append(f"<{tag}>{lis}</{tag}>")
                continue
            # paragraf
            para = []
            while i < n and lines[i].strip() and not self.starts_block(lines[i]):
                para.append(lines[i].strip())
                i += 1
            if not para:  # tanınmayan blok başı: tek satırlık paragraf
                para.append(s)
                i += 1
            out.append(f"<p>{self.inline(' '.join(para))}</p>")
        return "\n".join(out)

    def starts_block(self, line):
        s = line.strip()
        return bool(
            s.startswith("```")
            or re.match(r"^#{1,6}\s", s)
            or re.match(r"^(-{3,}|\*{3,})$", s)
            or s.startswith("|")
            or s.startswith(">")
            or re.match(r"^([-*]|\d+\.)\s+", s)
            or RAW_HTML.match(s)
        )

    def heading(self, level, text):
        hid = gh_slug(text)
        inner = self.inline(text)
        if level == 1:
            return f"<h1>{inner}</h1>"
        return (
            f'<h{level} id="{esc_attr(hid)}">{inner}'
            f'<a class="anchor" href="#{esc_attr(hid)}" aria-label="#">#</a></h{level}>'
        )

    def table(self, rows):
        def cells(row):
            row = row.strip()
            if row.startswith("|"):
                row = row[1:]
            if row.endswith("|"):
                row = row[:-1]
            out, cur, in_code = [], "", False
            for ch in row:
                if ch == "`":
                    in_code = not in_code
                if ch == "|" and not in_code:
                    out.append(cur.strip())
                    cur = ""
                else:
                    cur += ch
            out.append(cur.strip())
            return [c.replace("\\|", "|") for c in out]

        head = cells(rows[0])
        body = [cells(r) for r in rows[2:]]
        h = "".join(f"<th>{self.inline(c)}</th>" for c in head)
        b = "".join("<tr>" + "".join(f"<td>{self.inline(c)}</td>" for c in r) + "</tr>" for r in body)
        return f'<div class="table-wrap"><table><thead><tr>{h}</tr></thead><tbody>{b}</tbody></table></div>'

    def code_block(self, code, lang):
        label = {"alang": "alang", "sh": "shell", "text": ""}.get(lang, lang)
        copy = "Kopyala" if self.lang == "tr" else "Copy"
        head = f'<span class="lang">{esc(label)}</span>' if label else ""
        run = ""
        if lang == "alang" and runnable(code):
            title = "Playground'da çalıştır" if self.lang == "tr" else "Run in the playground"
            word = "Çalıştır" if self.lang == "tr" else "Run"
            run = f'<a class="run" href="{PG_LINK}#kod={share_code(code)}" title="{title}">▶ {word}</a>'
        return (
            f'<div class="code" data-lang="{esc_attr(lang)}">'
            f'<div class="code-head">{head}{run}<button class="copy" type="button">{copy}</button></div>'
            f"<pre><code>{highlight(code, lang)}</code></pre></div>"
        )


# Kod bloklarındaki "Çalıştır" bağlantıları: Site.write bu yer tutucuyu sayfanın
# dilindeki playground sayfasının göreli yoluyla değiştirir.
PG_LINK = "__ALANG_PLAYGROUND__"


def runnable(code):
    """Playground'da çalıştırılabilir mi? (main var, import yok)"""
    return re.search(r"^fn main\(", code, re.M) is not None and "import " not in code


def share_code(code):
    """Playground'daki "Paylaş" ile aynı biçim: ham deflate + base64url."""
    c = zlib.compressobj(9, zlib.DEFLATED, -15)
    raw = c.compress(code.encode("utf-8")) + c.flush()
    return base64.urlsafe_b64encode(raw).decode("ascii").rstrip("=")


def split_sections(src, level):
    """Markdown'u verilen seviyedeki başlıklara böler: [(başlık|None, gövde)]."""
    marker = "#" * level + " "
    parts = []
    cur_title, cur = None, []
    in_code = False
    for line in src.split("\n"):
        if line.strip().startswith("```"):
            in_code = not in_code
        if not in_code and line.startswith(marker):
            parts.append((cur_title, "\n".join(cur)))
            cur_title, cur = line[len(marker) :].strip(), []
        else:
            cur.append(line)
    parts.append((cur_title, "\n".join(cur)))
    return parts


def headings_of(src, level):
    out = []
    in_code = False
    marker = "#" * level + " "
    for line in src.split("\n"):
        if line.strip().startswith("```"):
            in_code = not in_code
        if not in_code and line.startswith(marker):
            out.append(line[len(marker) :].strip())
    return out


def strip_trailing_hr(body):
    return re.sub(r"\n\s*---\s*$", "\n", body.rstrip() + "\n")


def plain(md_text):
    """Başlıktan düz metin (tarayıcı sekmesi için)."""
    t = re.sub(r"`([^`]*)`", r"\1", md_text)
    t = re.sub(r"\[([^\]]+)\]\([^)]*\)", r"\1", t)
    return html.unescape(t.replace("*", ""))


# ---------------------------------------------------------------------------
# Dil metinleri
# ---------------------------------------------------------------------------

T = {
    "tr": {
        "other": "en",
        "other_name": "English",
        "tagline": "Rust kadar güvenli, ama lifetime ve borrow checker olmadan.",
        "nav_home": "Ana sayfa",
        "nav_guide": "Rehber",
        "nav_ref": "Başvuru",
        "nav_examples": "Örnekler",
        "nav_playground": "Playground",
        "guide_dir": "rehber",
        "guide_md": "rehber.md",
        "ref_file": "referans.html",
        "ref_md": "referans.md",
        "examples_file": "ornekler.html",
        "chapter": "Bölüm",
        "chapters": "Bölümler",
        "prev": "Önceki",
        "next": "Sonraki",
        "on_page": "Bu sayfada",
        "start": "Rehbere başla",
        "theme": "Tema",
        "menu": "Menü",
        "output": "Çıktı",
        "source": "Kaynak",
        "lines": "satır",
        "edit": "Bu sayfayı düzenle",
        "foot": "alang 1.0 · MIT lisansı",
        "not_found": "Sayfa bulunamadı",
        "not_found_text": "Aradığınız sayfa burada değil.",
        "back_home": "Ana sayfaya dön",
        "ex_title": "Örnek programlar",
        "ex_intro": "Bu programların her biri depodaki <code>examples/</code> klasöründe bulunur ve testlerde çalıştırılır; gösterilen çıktılar gerçek çıktılardır. Çalıştırmak için: <code>alang run examples/&lt;dosya&gt;.al</code>",
        "guide_title": "Öğrenme Rehberi",
        "guide_intro_link": "Rehber",
        "all_examples": "Tüm örnekler",
    },
    "en": {
        "other": "tr",
        "other_name": "Türkçe",
        "tagline": "As safe as Rust, without lifetimes or a borrow checker.",
        "nav_home": "Home",
        "nav_guide": "Guide",
        "nav_ref": "Reference",
        "nav_examples": "Examples",
        "nav_playground": "Playground",
        "guide_dir": "guide",
        "guide_md": "guide.md",
        "ref_file": "reference.html",
        "ref_md": "reference.md",
        "examples_file": "examples.html",
        "chapter": "Chapter",
        "chapters": "Chapters",
        "prev": "Previous",
        "next": "Next",
        "on_page": "On this page",
        "start": "Start the guide",
        "theme": "Theme",
        "menu": "Menu",
        "output": "Output",
        "source": "Source",
        "lines": "lines",
        "edit": "Edit this page",
        "foot": "alang 1.0 · MIT license",
        "not_found": "Page not found",
        "not_found_text": "The page you're looking for isn't here.",
        "back_home": "Back to the home page",
        "ex_title": "Example programs",
        "ex_intro": "Each of these programs lives in the repository's <code>examples/</code> folder and is run by the test suite, so the output shown is the real output. The examples use Turkish identifiers. To run one: <code>alang run examples/&lt;file&gt;.al</code>",
        "guide_title": "The alang Guide",
        "guide_intro_link": "Guide",
        "all_examples": "All examples",
    },
}

EXAMPLES = [
    ("merhaba", "Merhaba, dünya", "Hello, world", "En küçük alang programı.", "The smallest alang program."),
    ("fibonacci", "Fibonacci", "Fibonacci", "Özyinelemeli ve döngülü iki çözüm.", "Recursive and iterative solutions."),
    ("asal", "Asal sayılar", "Prime numbers", "Fonksiyonlar, döngüler ve diziler.", "Functions, loops and arrays."),
    ("diziler", "Diziler ve metinler", "Arrays and strings", "Dizi ve metin metotlarının turu.", "A tour of array and string methods."),
    ("nokta", "Struct'lar ve inout", "Structs and inout", "Değer semantiği ve yerinde değiştirme.", "Value semantics and in-place mutation."),
    ("enumlar", "Enum ve match", "Enums and match", "Veri taşıyan varyantlar, Option ve Result.", "Data-carrying variants, Option and Result."),
    ("generic", "Generic'ler", "Generics", "Generic struct'lar, metotlar, trait sınırları ve Map.", "Generic structs, methods, trait bounds and Map."),
    ("traitler", "Trait'ler", "Traits", "Ortak davranış, varsayılan metotlar, Ord ile sıralama, Show ile gösterim, statik metotlar.", "Shared behaviour, default methods, ordering with Ord, printing with Show, static methods."),
    ("kapanislar", "Kapanışlar", "Closures", "Fonksiyon tipleri, fonksiyon döndüren fonksiyonlar, map/filter/fold ve Map ile gruplama.", "Function types, functions returning functions, map/filter/fold and grouping with Map."),
    ("moduller", "Modüller", "Modules", "import ile başka dosyaları kullanmak.", "Using other files with import."),
    ("kelime_sayaci", "Kelime sayacı", "Word counter", "Map, split, sort ve struct bir arada.", "Map, split, sort and structs together."),
    ("hayat_oyunu", "Hayat Oyunu", "Game of Life", "Conway'in Hayat Oyunu; iki boyutlu diziler.", "Conway's Game of Life with 2-D arrays."),
    ("hesap_makinesi", "Hesap makinesi", "Calculator", "Sözcük çözümleyici ve özyinelemeli ayrıştırıcı: enum, match, Result, ? ve inout.", "A tokenizer and recursive-descent parser: enums, match, Result, ? and inout."),
]

LANDING = {
    "tr": {
        "title": "alang: Rust kadar güvenli, çok daha sade",
        "lead": "alang, C'ye derlenen statik tipli bir sistem programlama dilidir. Bellek güvenliğini çöp toplayıcı kullanmadan, <strong>değer semantiği</strong> ile sağlar. Lifetime yazmazsınız, borrow checker ile boğuşmazsınız.",
        "cta2": "Başvuru kılavuzu",
        "cta_try": "Tarayıcıda dene",
        "features_title": "Neden alang?",
        "features": [
            ("Bellek güvenli", "Sarkan referans, use-after-free ve veri yarışı oluşamaz. Referanslar yalnızca <code>inout</code> ile ve yalnızca çağrı süresince vardır."),
            ("Lifetime yok", "Referans saklanamadığı için lifetime notasyonuna ve borrow checker'a gerek kalmaz."),
            ("Çöp toplayıcı yok", "Referans sayımı ve copy-on-write. Bellek, son sahibi kapsamdan çıktığı anda geri verilir."),
            ("C hızında", "Derleyici okunabilir C11 üretir. fib(35) ve 5 milyon elemanlık sıralama: alang 0,12 s, elle yazılmış C 0,10 s."),
            ("Tanımsız davranış yok", "Taşma, sıfıra bölme ve sınır dışı erişim kontrollü bir panik üretir."),
            ("Modern ve tanıdık", "Trait'ler ve generic'ler, kapanışlar, veri taşıyan enum'lar, iç içe desenler, <code>Option</code>, <code>Result</code> ve <code>?</code>, hash tabanlı <code>Map</code> ve <code>Set</code>."),
        ],
        "idea_title": "Ana fikir: değer semantiği",
        "idea_text": "Bellek hatalarının çoğu takma adlardan doğar: iki isim aynı belleği gösterir, biri değiştirir, diğeri habersiz kalır. Rust bunu referansları izleyerek çözer; alang ise referansların saklanmasına hiç izin vermez.",
        "idea_rows": [
            ("Atama ve parametre geçirme kopyalar", "Takma ad yok"),
            ("Referans yalnızca <code>inout</code> ile, çağrı süresince", "Sarkan referans yok, lifetime yok"),
            ("Dışlayıcılık: <code>f(&amp;x, &amp;x)</code> yasak", "Paylaşılan değiştirme yok"),
            ("Copy-on-write", "Kopyalamak ucuz"),
        ],
        "idea_head": ("Kural", "Sonuç"),
        "idea_more": "Ayrıntılı açıklama",
        "cmp_title": "Rust ile karşılaştırma",
        "cmp": [
            ("Bellek güvenliği", "evet", "evet"),
            ("Çöp toplayıcı", "yok", "yok"),
            ("Lifetime notasyonu", "gerekebilir", "hiç yok"),
            ("Referans saklama", "evet (borrow checker denetler)", "hayır (<code>inout</code> yalnızca çağrı süresince)"),
            ("Paylaşılan değiştirme", "<code>&amp;mut</code> kuralları", "dışlayıcılık kuralı"),
            ("Kopyalamanın maliyeti", "açıkça <code>.clone()</code>", "otomatik ve ucuz (copy-on-write)"),
            ("Öğrenme eğrisi", "dik", "yumuşak"),
        ],
        "quick_title": "Hızlı başlangıç",
        "quick_text": "Gerekenler: <a href=\"https://rustup.rs\" rel=\"noopener\">Rust</a> ve bir C derleyicisi (<code>cc</code>, <code>clang</code> ya da <code>gcc</code>).",
        "quick_code": "git clone https://github.com/ahmetozcan9211/alang.git\ncd alang\ncargo build --release\n./target/release/alang run examples/merhaba.al",
        "learn_title": "Öğrenmeye başlayın",
        "learn": [
            ("guide", "Öğrenme Rehberi", "19 bölümde sıfırdan ileri seviyeye. Her bölümde çalıştırılabilir örnekler ve alıştırmalar var."),
            ("ref", "Başvuru Kılavuzu", "Sözdizimi, tipler, öncelik tablosu ve standart kütüphanenin tamamı."),
            ("examples", "Örnek programlar", "Hayat Oyunu'ndan hesap makinesine, dilin özelliklerini birlikte kullanan programlar."),
        ],
        "hero_code": """enum Sekil {
    Daire(float),
    Dikdortgen(float, float),
}

fn alan(s: Sekil) -> float {
    match s {
        Daire(r) => return 3.14159 * r * r,
        Dikdortgen(g, y) => return g * y,
    }
}

fn main() {
    var a = [1, 2, 3];
    let b = a;          // değer kopyası (copy-on-write)
    a.push(4);
    print("{a} {b}");   // [1, 2, 3, 4] [1, 2, 3]

    for s in [Daire(1.0), Dikdortgen(2.0, 3.0)] {
        print("{s}: {alan(s)}");
    }
}""",
    },
    "en": {
        "title": "alang: as safe as Rust, far simpler",
        "lead": "alang is a statically typed systems programming language that compiles to C. It achieves memory safety without a garbage collector, through <strong>value semantics</strong>. No lifetimes to write, no borrow checker to fight.",
        "cta2": "Language reference",
        "cta_try": "Try it in the browser",
        "features_title": "Why alang?",
        "features": [
            ("Memory safe", "No dangling references, no use-after-free, no data races. References exist only through <code>inout</code>, and only for the duration of a call."),
            ("No lifetimes", "Since references can't be stored, there is no lifetime notation and no borrow checker."),
            ("No garbage collector", "Reference counting with copy-on-write. Memory is returned the moment its last owner goes out of scope."),
            ("C speed", "The compiler emits readable C11. fib(35) plus sorting 5 million elements: alang 0.12 s, hand-written C 0.10 s."),
            ("No undefined behaviour", "Overflow, division by zero and out-of-bounds access produce a controlled panic."),
            ("Modern and familiar", "Traits and generics, closures, data-carrying enums, nested patterns, <code>Option</code>, <code>Result</code> and <code>?</code>, hash-based <code>Map</code> and <code>Set</code>."),
        ],
        "idea_title": "The core idea: value semantics",
        "idea_text": "Most memory bugs come from aliasing: two names point at the same memory, one changes it, the other doesn't know. Rust solves this by tracking references; alang simply doesn't let references be stored.",
        "idea_rows": [
            ("Assignment and parameter passing copy", "No aliasing"),
            ("References exist only via <code>inout</code>, for one call", "No dangling references, no lifetimes"),
            ("Exclusivity: <code>f(&amp;x, &amp;x)</code> is rejected", "No shared mutation"),
            ("Copy-on-write", "Copies are cheap"),
        ],
        "idea_head": ("Rule", "Result"),
        "idea_more": "The full explanation",
        "cmp_title": "Compared with Rust",
        "cmp": [
            ("Memory safety", "yes", "yes"),
            ("Garbage collector", "no", "no"),
            ("Lifetime annotations", "sometimes needed", "none"),
            ("Storing references", "yes (checked by the borrow checker)", "no (<code>inout</code> lasts one call)"),
            ("Shared mutation", "<code>&amp;mut</code> rules", "exclusivity rule"),
            ("Cost of copying", "explicit <code>.clone()</code>", "automatic and cheap (copy-on-write)"),
            ("Learning curve", "steep", "gentle"),
        ],
        "quick_title": "Quick start",
        "quick_text": "You need <a href=\"https://rustup.rs\" rel=\"noopener\">Rust</a> and a C compiler (<code>cc</code>, <code>clang</code> or <code>gcc</code>).",
        "quick_code": "git clone https://github.com/ahmetozcan9211/alang.git\ncd alang\ncargo build --release\n./target/release/alang run examples/merhaba.al",
        "learn_title": "Start learning",
        "learn": [
            ("guide", "The Guide", "From zero to advanced in 19 chapters, each with runnable examples and exercises."),
            ("ref", "Language Reference", "Syntax, types, the precedence table and the complete standard library."),
            ("examples", "Example programs", "From the Game of Life to a calculator: programs that combine the language's features."),
        ],
        "hero_code": """enum Shape {
    Circle(float),
    Rect(float, float),
}

fn area(s: Shape) -> float {
    match s {
        Circle(r) => return 3.14159 * r * r,
        Rect(w, h) => return w * h,
    }
}

fn main() {
    var a = [1, 2, 3];
    let b = a;          // a value copy (copy-on-write)
    a.push(4);
    print("{a} {b}");   // [1, 2, 3, 4] [1, 2, 3]

    for s in [Circle(1.0), Rect(2.0, 3.0)] {
        print("{s}: {area(s)}");
    }
}""",
    },
}

PLAYGROUND = {
    "tr": {
        "intro": "alang kodunu tarayıcınızda yazın ve çalıştırın. Hiçbir şey kurmanıza gerek yok: derleyici WebAssembly olarak sayfada çalışır ve programı bir yorumlayıcıyla yürütür.",
        "run": "Çalıştır",
        "run_key": "Ctrl ↵",
        "stop": "Durdur",
        "examples": "Örnekler",
        "show_c": "C kodunu göster",
        "share": "Paylaş",
        "editor": "alang kaynak kodu",
        "input": "Girdi (stdin)",
        "input_ph": "read_line() bu metni satır satır okur",
        "welcome_title": "Hoş geldiniz",
        "welcome": """// alang playground'a hoş geldiniz!
// Kodu değiştirin ve Çalıştır'a basın (Ctrl/Cmd + Enter).

enum Sekil {
    Daire(float),
    Dikdortgen(float, float),
}

fn alan(s: Sekil) -> float {
    match s {
        Daire(r) => return 3.14159 * r * r,
        Dikdortgen(g, y) => return g * y,
    }
}

fn main() {
    let sekiller = [Daire(1.0), Dikdortgen(2.0, 3.0), Daire(0.5)];
    for s in sekiller {
        print("{s}: {alan(s)}");
    }

    // kapanışlar ve dizi metotları
    let buyukler = sekiller.filter(fn(s) => alan(s) > 1.0);
    print("alanı 1'den büyük olanlar: {buyukler}");

    // değer semantiği: kopya bağımsızdır
    var a = [1, 2, 3];
    let b = a;
    a.push(4);
    print("{a} {b}");
}
""",
        "notes": [
            "Programlar tarayıcınızda çalışır; kodunuz hiçbir sunucuya gönderilmez. Yazdığınız kod bu tarayıcıda saklanır.",
            "Çıktı yerel derleyicininkiyle birebir aynıdır. Yalnızca tek dosya vardır (<code>import</code> yok); <code>read_file</code>/<code>write_file</code> bellekteki dosyalarla çalışır.",
            "Tarayıcının yığını sınırlı olduğu için özyineleme yaklaşık 1000 seviyeyle sınırlıdır; yerel derleyicide bu sınır çok daha yüksektir.",
            "Bilgisayarınızda çalıştırmak için: <code>alang run main.al</code> ya da C derleyicisi olmadan <code>alang interp main.al</code>.",
        ],
        "strings": {
            "output": "Çıktı",
            "running": "Çalışıyor…",
            "running_long": "Hâlâ çalışıyor… (durdurmak için Durdur)",
            "done": "Bitti",
            "panicked": "Panik",
            "compile_failed": "Derleme hatası",
            "stopped": "Durduruldu.",
            "stopped_limit": "Durduruldu",
            "limit": "adım sınırı aşıldı (sonsuz döngü olabilir)",
            "overflow": "yığın taşması: özyineleme çok derin (tarayıcıda en fazla yaklaşık 1000 seviye)",
            "crashed": "yorumlayıcı beklenmedik biçimde durdu:",
            "truncated": "(çıktı çok uzun; kısaltıldı)",
            "no_output": "(çıktı yok)",
            "exit_code": "{n} çıkış koduyla bitti",
            "link_copied": "Bağlantı kopyalandı",
            "c_title": "Üretilen C kodu",
            "c_note": "Yerel derleyicinin üreteceği C kodu",
            "line": "satır",
            "ready_hint": "Hazır · Ctrl/Cmd + Enter ile çalıştırın",
            "load_error": "Derleyici yüklenemedi:",
        },
    },
    "en": {
        "intro": "Write and run alang code in your browser. Nothing to install: the compiler runs in the page as WebAssembly and executes your program with an interpreter.",
        "run": "Run",
        "run_key": "Ctrl ↵",
        "stop": "Stop",
        "examples": "Examples",
        "show_c": "Show C code",
        "share": "Share",
        "editor": "alang source code",
        "input": "Input (stdin)",
        "input_ph": "read_line() reads this text line by line",
        "welcome_title": "Welcome",
        "welcome": """// Welcome to the alang playground!
// Edit the code and press Run (Ctrl/Cmd + Enter).

enum Shape {
    Circle(float),
    Rect(float, float),
}

fn area(s: Shape) -> float {
    match s {
        Circle(r) => return 3.14159 * r * r,
        Rect(w, h) => return w * h,
    }
}

fn main() {
    let shapes = [Circle(1.0), Rect(2.0, 3.0), Circle(0.5)];
    for s in shapes {
        print("{s}: {area(s)}");
    }

    // closures and array methods
    let big = shapes.filter(fn(s) => area(s) > 1.0);
    print("area greater than 1: {big}");

    // value semantics: a copy is independent
    var a = [1, 2, 3];
    let b = a;
    a.push(4);
    print("{a} {b}");
}
""",
        "notes": [
            "Programs run in your browser; your code is never sent to a server. What you write is saved in this browser.",
            "The output is identical to the native compiler's. There is a single file (no <code>import</code>); <code>read_file</code>/<code>write_file</code> work with in-memory files.",
            "Because the browser's stack is limited, recursion is limited to about 1000 levels; the native compiler allows far deeper recursion.",
            "To run it on your machine: <code>alang run main.al</code>, or without a C compiler, <code>alang interp main.al</code>.",
        ],
        "strings": {
            "output": "Output",
            "running": "Running…",
            "running_long": "Still running… (press Stop to stop it)",
            "done": "Done",
            "panicked": "Panic",
            "compile_failed": "Compile error",
            "stopped": "Stopped.",
            "stopped_limit": "Stopped",
            "limit": "step limit exceeded (possibly an infinite loop)",
            "overflow": "stack overflow: recursion too deep (about 1000 levels at most in the browser)",
            "crashed": "the interpreter stopped unexpectedly:",
            "truncated": "(output too long; truncated)",
            "no_output": "(no output)",
            "exit_code": "exited with code {n}",
            "link_copied": "Link copied",
            "c_title": "Generated C code",
            "c_note": "The C code the native compiler would produce",
            "line": "line",
            "ready_hint": "Ready · press Ctrl/Cmd + Enter to run",
            "load_error": "Could not load the compiler:",
        },
    },
}

LOGO_SVG = (
    '<svg class="logo-mark" viewBox="0 0 32 32" aria-hidden="true">'
    '<rect width="32" height="32" rx="8" fill="var(--accent)"/>'
    '<path d="M20.5 11.5v10M20.5 16.5a4.5 4.5 0 1 1-9 0a4.5 4.5 0 1 1 9 0" '
    'fill="none" stroke="var(--on-accent)" stroke-width="2.6" stroke-linecap="round"/>'
    "</svg>"
)

ICON_SUN = '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4.5"/><path d="M12 2v2.5M12 19.5V22M2 12h2.5M19.5 12H22M4.9 4.9l1.8 1.8M17.3 17.3l1.8 1.8M4.9 19.1l1.8-1.8M17.3 6.7l1.8-1.8"/></svg>'
ICON_MENU = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16"/></svg>'
ICON_GH = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2a10 10 0 0 0-3.2 19.5c.5.1.7-.2.7-.5v-1.7c-2.8.6-3.4-1.3-3.4-1.3-.4-1.2-1.1-1.5-1.1-1.5-.9-.6.1-.6.1-.6 1 .1 1.5 1 1.5 1 .9 1.5 2.4 1.1 2.9.8.1-.6.4-1.1.6-1.3-2.2-.3-4.6-1.1-4.6-5a3.9 3.9 0 0 1 1-2.7c-.1-.3-.5-1.3.1-2.7 0 0 .8-.3 2.8 1a9.6 9.6 0 0 1 5 0c1.9-1.3 2.8-1 2.8-1 .5 1.4.2 2.4.1 2.7a3.9 3.9 0 0 1 1 2.7c0 3.9-2.3 4.7-4.6 5 .4.3.7.9.7 1.9V21c0 .3.2.6.7.5A10 10 0 0 0 12 2z"/></svg>'


# ---------------------------------------------------------------------------
# Site
# ---------------------------------------------------------------------------


class Site:
    def __init__(self, out, repo_url):
        self.out = out
        self.repo_url = repo_url
        self.pages = []  # sitemap için

    # -- yol yardımcıları ------------------------------------------------------
    @staticmethod
    def rel(from_path, to_path):
        """Site kökünden yollar arası göreli bağlantı."""
        if to_path.startswith(("http://", "https://", "#", "mailto:")):
            return to_path
        target, _, frag = to_path.partition("#")
        base = os.path.dirname(from_path)
        r = os.path.relpath(target or from_path, base or ".")
        r = r.replace(os.sep, "/")
        return r + ("#" + frag if frag else "")

    def write(self, path, content):
        if PG_LINK in content:
            lang = "en" if path.startswith("en/") else "tr"
            content = content.replace(PG_LINK, self.rel(path, f"{lang}/playground.html"))
        full = os.path.join(self.out, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8") as f:
            f.write(content)
        if path.endswith(".html") and path != "404.html":
            self.pages.append(path)

    # -- iskelet ---------------------------------------------------------------
    def layout(self, path, lang, title, body, active="", alt_path=None, desc=None, wide=False, sidebar=None, toc=None):
        t = T[lang]
        r = lambda p: self.rel(path, p)
        home = f"{lang}/index.html" if lang == "en" else "index.html"
        nav = [
            ("guide", f"{lang}/{t['guide_dir']}/index.html", t["nav_guide"]),
            ("ref", f"{lang}/{t['ref_file']}", t["nav_ref"]),
            ("examples", f"{lang}/{t['examples_file']}", t["nav_examples"]),
            ("playground", f"{lang}/playground.html", t["nav_playground"]),
        ]
        cur_attr = ' aria-current="page"'
        nav_html = "".join(
            f'<a href="{r(p)}"{cur_attr if k == active else ""}>{label}</a>' for k, p, label in nav
        )
        alt = alt_path or ("en/index.html" if lang == "tr" else "index.html")
        gh = (
            f'<a class="icon-btn" href="{esc_attr(self.repo_url)}" rel="noopener" aria-label="GitHub">{ICON_GH}</a>'
            if self.repo_url
            else ""
        )
        desc = desc or t["tagline"]
        menu_btn = (
            f'<button class="icon-btn menu-btn" type="button" aria-label="{t["menu"]}" aria-expanded="false">{ICON_MENU}</button>'
        )
        layout_cls = "layout"
        if sidebar:
            layout_cls += " has-sidebar"
        if toc:
            layout_cls += " has-toc"
        if wide:
            layout_cls += " wide"
        mobile_nav = (
            f'<div class="mobile-nav">{nav_html}'
            f'<a href="{r(alt)}" hreflang="{t["other"]}" lang="{t["other"]}">{t["other_name"]}</a></div>'
        )
        if sidebar:
            side = f'<nav class="sidebar" aria-label="{t["chapters"]}">{mobile_nav}{sidebar}</nav>'
        else:
            side = f'<nav class="sidebar nav-only" aria-label="{t["menu"]}">{mobile_nav}</nav>'
        toc_html = (
            f'<aside class="toc"><div class="toc-title">{t["on_page"]}</div>{toc}</aside>' if toc else ""
        )
        return f"""<!DOCTYPE html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{esc(title)}</title>
<meta name="description" content="{esc_attr(desc)}">
<meta property="og:title" content="{esc_attr(title)}">
<meta property="og:description" content="{esc_attr(desc)}">
<meta property="og:type" content="website">
<link rel="icon" href="{r('assets/favicon.svg')}" type="image/svg+xml">
<link rel="alternate" hreflang="{t['other']}" href="{r(alt)}">
<link rel="stylesheet" href="{r('assets/style.css')}">
<script>try{{var m=localStorage.getItem("alang-theme");if(m)document.documentElement.dataset.theme=m}}catch(e){{}}</script>
</head>
<body class="{"with-side" if sidebar else "no-side"}">
<a class="skip" href="#main">{'İçeriğe geç' if lang == 'tr' else 'Skip to content'}</a>
<header class="topbar">
  <div class="topbar-inner">
    {menu_btn}
    <a class="brand" href="{r(home)}">{LOGO_SVG}<span>alang</span></a>
    <nav class="mainnav">{nav_html}</nav>
    <div class="tools">
      <a class="lang-switch" href="{r(alt)}" hreflang="{t['other']}" lang="{t['other']}">{t['other_name']}</a>
      <button class="icon-btn theme-btn" type="button" aria-label="{t['theme']}">{ICON_SUN}</button>
      {gh}
    </div>
  </div>
</header>
<div class="{layout_cls}">
{side}
<main id="main">
{body}
</main>
{toc_html}
</div>
<footer class="footer">
  <div class="footer-inner">
    <span>{t['foot']}</span>
    <nav>{nav_html}</nav>
  </div>
</footer>
<script src="{r('assets/app.js')}"></script>
</body>
</html>
"""

    # -- sayfalar --------------------------------------------------------------
    def landing(self, lang):
        t, L = T[lang], LANDING[lang]
        path = "index.html" if lang == "tr" else "en/index.html"
        alt = "en/index.html" if lang == "tr" else "index.html"
        r = lambda p: self.rel(path, p)
        guide = f"{lang}/{t['guide_dir']}/index.html"
        ref = f"{lang}/{t['ref_file']}"
        ex = f"{lang}/{t['examples_file']}"
        links = {"guide": guide, "ref": ref, "examples": ex}
        mem = f"{lang}/{t['guide_dir']}/" + self.memory_chapter[lang]

        feats = "".join(f'<div class="feature"><h3>{a}</h3><p>{b}</p></div>' for a, b in L["features"])
        idea = "".join(f"<tr><td>{a}</td><td>{b}</td></tr>" for a, b in L["idea_rows"])
        cmp_rows = "".join(f"<tr><th scope=\"row\">{a}</th><td>{b}</td><td>{c}</td></tr>" for a, b, c in L["cmp"])
        learn = "".join(
            f'<a class="card" href="{r(links[k])}"><h3>{a}</h3><p>{b}</p><span class="card-go" aria-hidden="true">→</span></a>'
            for k, a, b in L["learn"]
        )
        md = Md(lambda h: h, lang)
        quick = L["quick_code"]
        if self.repo_url:
            quick = re.sub(r"https://github\.com/<[^>]+>/alang", self.repo_url, quick)
        body = f"""
<section class="hero">
  <div class="hero-text">
    <p class="eyebrow">alang 1.0</p>
    <h1>{esc(t['tagline'])}</h1>
    <p class="lead">{L['lead']}</p>
    <div class="cta">
      <a class="btn primary" href="{r(guide)}">{t['start']}</a>
      <a class="btn" href="{r(f"{lang}/playground.html")}">{L['cta_try']}</a>
      <a class="btn" href="{r(ref)}">{L['cta2']}</a>
    </div>
  </div>
  <div class="hero-code">{md.code_block(L['hero_code'], 'alang')}</div>
</section>

<section class="band">
  <h2>{L['features_title']}</h2>
  <div class="features">{feats}</div>
</section>

<section class="band split">
  <div>
    <h2>{L['idea_title']}</h2>
    <p>{L['idea_text']}</p>
    <p><a class="more" href="{r(mem)}">{L['idea_more']} →</a></p>
  </div>
  <div class="table-wrap"><table><thead><tr><th>{L['idea_head'][0]}</th><th>{L['idea_head'][1]}</th></tr></thead><tbody>{idea}</tbody></table></div>
</section>

<section class="band">
  <h2>{L['cmp_title']}</h2>
  <div class="table-wrap"><table class="cmp"><thead><tr><th></th><th>Rust</th><th>alang</th></tr></thead><tbody>{cmp_rows}</tbody></table></div>
</section>

<section class="band split">
  <div>
    <h2>{L['quick_title']}</h2>
    <p>{L['quick_text']}</p>
  </div>
  <div>{md.code_block(quick, 'sh')}</div>
</section>

<section class="band">
  <h2>{L['learn_title']}</h2>
  <div class="cards">{learn}</div>
</section>
"""
        self.write(path, self.layout(path, lang, L["title"], body, alt_path=alt, wide=True))

    def doc_link_fn(self, lang, page_path, anchor_map):
        """Belgelerdeki bağlantıları site yollarına çevirir."""
        t = T[lang]

        def fn(href):
            if href.startswith(("http://", "https://", "mailto:")):
                return href
            target, _, frag = href.partition("#")
            if target in ("", t["guide_md"]) and frag:
                dest = anchor_map.get(frag)
                if dest:
                    return self.rel(page_path, dest)
                return "#" + frag
            if target == t["guide_md"]:
                return self.rel(page_path, f"{lang}/{t['guide_dir']}/index.html")
            if target == t["ref_md"]:
                return self.rel(page_path, f"{lang}/{t['ref_file']}" + ("#" + frag if frag else ""))
            if target.startswith(("../", "examples/")) or target.endswith(".al"):
                return (self.repo_url + "/blob/main/" + target.lstrip("./")) if self.repo_url else href
            return href

        return fn

    def guide(self, lang):
        t = T[lang]
        src = read(os.path.join(ROOT, "docs", lang, t["guide_md"]))
        gdir = f"{lang}/{t['guide_dir']}"
        sections = split_sections(src, 2)
        intro_raw = sections[0][1]
        title_line = re.search(r"^# (.*)$", intro_raw, re.M).group(1)
        intro_body = re.sub(r"^# .*$", "", intro_raw, count=1, flags=re.M)

        chapters = []  # (no, title, file, body)
        for title, body in sections[1:]:
            m = re.match(r"^(\d+)\.\s+(.*)$", title)
            if not m:
                continue  # İçindekiler / Contents bölümü atlanır
            no, name = int(m.group(1)), m.group(2)
            fname = f"{no:02d}-{file_slug(name)}.html"
            chapters.append((no, title, name, fname, strip_trailing_hr(body)))

        # çapa → sayfa haritası
        anchor_map = {}
        for no, title, name, fname, body in chapters:
            page = f"{gdir}/{fname}"
            anchor_map[gh_slug(title)] = page
            for h in headings_of(body, 3):
                anchor_map[gh_slug(h)] = f"{page}#{gh_slug(h)}"
        self.anchor_maps[lang] = anchor_map
        for no, title, name, fname, body in chapters:
            if title.split(". ", 1)[-1].lower().startswith(("bellek modeli", "the memory model")):
                self.memory_chapter[lang] = fname

        alt_lang = t["other"]
        alt_t = T[alt_lang]

        def alt_chapter(no):
            # Öbür dildeki aynı numaralı bölümü bul.
            for pno, pfname in self.chapter_files.get(alt_lang, []):
                if pno == no:
                    return f"{alt_lang}/{alt_t['guide_dir']}/{pfname}"
            return f"{alt_lang}/{alt_t['guide_dir']}/index.html"

        def sidebar(cur_path, cur_no):
            items = []
            for no, title, name, fname, body in chapters:
                p = f"{gdir}/{fname}"
                cur = ' aria-current="page"' if no == cur_no else ""
                items.append(
                    f'<li><a href="{self.rel(cur_path, p)}"{cur}><span class="num">{no}</span>{Md(None, lang).inline(name)}</a></li>'
                )
            idx = f"{gdir}/index.html"
            cur = ' aria-current="page"' if cur_no == 0 else ""
            return (
                f'<a class="side-title" href="{self.rel(cur_path, idx)}"{cur}>{esc(title_line)}</a>'
                f'<ol class="chapters">{"".join(items)}</ol>'
            )

        # rehber ana sayfası
        idx_path = f"{gdir}/index.html"
        md = Md(self.doc_link_fn(lang, idx_path, anchor_map), lang)
        cards = "".join(
            f'<li><a href="{fname}"><span class="num">{no}</span><span class="ch-name">{md.inline(name)}</span>'
            f'<span class="ch-sub">{esc(", ".join(plain(h) for h in headings_of(body, 3)[:4]))}</span></a></li>'
            for no, title, name, fname, body in chapters
        )
        body_html = f"""<article class="doc">
<p class="eyebrow">{t['guide_intro_link']}</p>
<h1>{esc(title_line)}</h1>
{md.render(intro_body)}
<ol class="chapter-list">{cards}</ol>
</article>"""
        self.write(
            idx_path,
            self.layout(
                idx_path, lang, f"{title_line} · alang", body_html, active="guide",
                alt_path=f"{alt_lang}/{alt_t['guide_dir']}/index.html",
                sidebar=sidebar(idx_path, 0),
            ),
        )

        # bölümler
        for k, (no, title, name, fname, body) in enumerate(chapters):
            path = f"{gdir}/{fname}"
            md = Md(self.doc_link_fn(lang, path, anchor_map), lang)
            content = md.render(body)
            subs = headings_of(body, 3)
            toc = (
                "<ul>" + "".join(f'<li><a href="#{esc_attr(gh_slug(h))}">{md.inline(h)}</a></li>' for h in subs) + "</ul>"
                if subs
                else None
            )
            prev_html = next_html = ""
            if k > 0:
                p = chapters[k - 1]
                prev_html = f'<a class="pn prev" href="{p[3]}"><span>← {t["prev"]}</span>{md.inline(p[2])}</a>'
            else:
                prev_html = f'<a class="pn prev" href="index.html"><span>← {t["prev"]}</span>{esc(title_line)}</a>'
            if k + 1 < len(chapters):
                nx = chapters[k + 1]
                next_html = f'<a class="pn next" href="{nx[3]}"><span>{t["next"]} →</span>{md.inline(nx[2])}</a>'
            else:
                ex_href = self.rel(path, lang + "/" + t["examples_file"])
                next_html = f'<a class="pn next" href="{ex_href}"><span>{t["next"]} →</span>{t["nav_examples"]}</a>'
            body_html = f"""<article class="doc">
<p class="eyebrow">{t['chapter']} {no}</p>
<h1>{md.inline(name)}</h1>
{content}
<nav class="prevnext">{prev_html}{next_html}</nav>
</article>"""
            self.write(
                path,
                self.layout(
                    path, lang, f"{no}. {plain(name)} · {title_line}", body_html, active="guide",
                    alt_path=alt_chapter(no), sidebar=sidebar(path, no), toc=toc,
                ),
            )
        self.chapter_files[lang] = [(c[0], c[3]) for c in chapters]

    def reference(self, lang):
        t = T[lang]
        src = read(os.path.join(ROOT, "docs", lang, t["ref_md"]))
        path = f"{lang}/{t['ref_file']}"
        title_line = re.search(r"^# (.*)$", src, re.M).group(1)
        body_md = re.sub(r"^# .*$", "", src, count=1, flags=re.M)
        md = Md(self.doc_link_fn(lang, path, self.anchor_maps.get(lang, {})), lang)
        h2 = headings_of(body_md, 2)
        items = []
        for h in h2:
            m = re.match(r"(\d+)\.\s*(.*)$", h)
            num, name = (m.group(1), m.group(2)) if m else ("", h)
            items.append(
                f'<li><a href="#{esc_attr(gh_slug(h))}"><span class="num">{num}</span>{md.inline(name)}</a></li>'
            )
        side = (
            f'<a class="side-title" href="#">{esc(title_line)}</a>'
            f'<ol class="chapters">{"".join(items)}</ol>'
        )
        body_html = f"""<article class="doc">
<p class="eyebrow">{t['nav_ref']}</p>
<h1>{esc(title_line)}</h1>
{md.render(body_md)}
</article>"""
        alt = f"{t['other']}/{T[t['other']]['ref_file']}"
        self.write(
            path,
            self.layout(path, lang, f"{plain(title_line)} · alang", body_html, active="ref", alt_path=alt, sidebar=side),
        )

    def examples(self, lang):
        t = T[lang]
        path = f"{lang}/{t['examples_file']}"
        md = Md(lambda h: h, lang)
        blocks, side = [], []
        for name, tr_title, en_title, tr_desc, en_desc in EXAMPLES:
            title = tr_title if lang == "tr" else en_title
            desc = tr_desc if lang == "tr" else en_desc
            src = read(os.path.join(ROOT, "examples", name + ".al")).rstrip("\n")
            out = read(os.path.join(ROOT, "examples", name + ".out")).rstrip("\n")
            nlines = src.count("\n") + 1
            extra = ""
            if name == "moduller":
                mod = read(os.path.join(ROOT, "examples", "modul", "geometri.al")).rstrip("\n")
                extra = f'<p class="file-name">examples/modul/geometri.al</p>{md.code_block(mod, "alang")}'
            src_link = (
                f' · <a href="{esc_attr(self.repo_url)}/blob/main/examples/{name}.al" rel="noopener">{t["source"]}</a>'
                if self.repo_url
                else ""
            )
            blocks.append(
                f"""<section class="example" id="{name}">
<h2>{esc(title)}<a class="anchor" href="#{name}" aria-label="#">#</a></h2>
<p class="example-meta"><code>examples/{name}.al</code> · {nlines} {t['lines']}{src_link}</p>
<p>{desc}</p>
{md.code_block(src, 'alang')}
{extra}
<details class="output"{' open' if nlines < 60 else ''}><summary>{t['output']}</summary>
{md.code_block(out, 'text')}
</details>
</section>"""
            )
            side.append(f'<li><a href="#{name}">{esc(title)}</a></li>')
        body_html = f"""<article class="doc">
<p class="eyebrow">{t['nav_examples']}</p>
<h1>{t['ex_title']}</h1>
<p>{t['ex_intro']}</p>
{''.join(blocks)}
</article>"""
        sidebar = f'<a class="side-title" href="#">{t["all_examples"]}</a><ol class="chapters plain">{"".join(side)}</ol>'
        alt = f"{t['other']}/{T[t['other']]['examples_file']}"
        self.write(
            path,
            self.layout(path, lang, f"{t['ex_title']} · alang", body_html, active="examples", alt_path=alt, sidebar=sidebar),
        )

    def playground(self, lang):
        t, P = T[lang], PLAYGROUND[lang]
        path = f"{lang}/playground.html"
        r = lambda p: self.rel(path, p)
        examples = [{"title": P["welcome_title"], "src": P["welcome"]}]
        for name, tr_title, en_title, _, _ in EXAMPLES:
            src = read(os.path.join(ROOT, "examples", name + ".al"))
            if runnable(src):
                examples.append({"title": tr_title if lang == "tr" else en_title, "src": src})
        js = lambda v: json.dumps(v, ensure_ascii=False).replace("</", "<\\/")
        notes = "".join(f"<li>{n}</li>" for n in P["notes"])
        body = f"""<div class="pg" data-worker="{r('assets/playground-worker.js')}">
<div class="pg-head">
  <h1>Playground</h1>
  <p>{P['intro']}</p>
</div>
<div class="pg-bar">
  <button class="btn primary" type="button" data-act="run">▶ {P['run']} <kbd>{P['run_key']}</kbd></button>
  <button class="btn" type="button" data-act="stop" hidden>■ {P['stop']}</button>
  <select class="pg-examples" aria-label="{P['examples']}"><option value="">{P['examples']}…</option></select>
  <span class="pg-spacer"></span>
  <button class="btn ghost" type="button" data-act="c">{P['show_c']}</button>
  <button class="btn ghost" type="button" data-act="share">{P['share']}</button>
</div>
<div class="pg-grid">
  <div class="pg-editor">
    <div class="code">
      <div class="code-head"><span class="lang">main.al</span></div>
      <div class="ed"><div class="gutter" aria-hidden="true"></div><div class="area"><div class="marks" aria-hidden="true"></div><pre aria-hidden="true"><code></code></pre><textarea spellcheck="false" autocapitalize="off" autocomplete="off" autocorrect="off" aria-label="{P['editor']}"></textarea></div></div>
    </div>
    <div class="pg-diags" hidden></div>
  </div>
  <div class="pg-right">
    <div class="code pg-out" data-lang="text">
      <div class="code-head"><span class="lang pg-out-title">{P['strings']['output']}</span><span class="pg-status" aria-live="polite"></span></div>
      <pre></pre>
    </div>
    <details class="pg-input"><summary>{P['input']}</summary><textarea spellcheck="false" placeholder="{P['input_ph']}" aria-label="{P['input']}"></textarea></details>
  </div>
</div>
<ul class="pg-notes">{notes}</ul>
</div>
<script type="application/json" id="pg-strings">{js(P['strings'])}</script>
<script type="application/json" id="pg-examples">{js(examples)}</script>
<script src="{r('assets/playground.js')}"></script>"""
        alt = f"{t['other']}/playground.html"
        self.write(
            path,
            self.layout(path, lang, f"Playground · alang", body, active="playground", alt_path=alt, desc=P["intro"], wide=True),
        )

    def not_found(self):
        # 404 sayfası herhangi bir derinlikte sunulabildiği için kök göreli değil,
        # JS ile site kökünü bulur; burada basitçe iki dilli tutulur.
        body = f"""<article class="doc center">
<h1>404</h1>
<p>{T['tr']['not_found_text']}<br><span lang="en">{T['en']['not_found_text']}</span></p>
<p><a class="btn primary" href="index.html" data-root-link>{T['tr']['back_home']}</a></p>
</article>"""
        page = self.layout("404.html", "tr", "404 · alang", body, wide=True)
        # GitHub Pages 404'ü istenen yolda sunar; göreli yolların çalışması için
        # <base> site köküne (proje sitelerinde /<depo>/) ayarlanır.
        page = page.replace(
            "<head>",
            '<head>\n<script>(function(){var p=location.pathname.split("/");'
            'var r=(location.hostname.endsWith("github.io")&&p.length>2&&!location.hostname.startsWith(p[1]+"."))?"/"+p[1]+"/":"/";'
            'document.write(\'<base href="\'+r+\'">\')})();</script>',
            1,
        )
        self.write("404.html", page)

    def assets(self):
        dst = os.path.join(self.out, "assets")
        os.makedirs(dst, exist_ok=True)
        for f in os.listdir(os.path.join(SITE, "assets")):
            shutil.copy(os.path.join(SITE, "assets", f), dst)
        wasm = os.environ.get("ALANG_WASM") or os.path.join(ROOT, "target", "wasm32-unknown-unknown", "release", "alang.wasm")
        if os.path.exists(wasm):
            shutil.copy(wasm, os.path.join(dst, "alang.wasm"))
        else:
            print(f"uyarı: {wasm} yok; playground çalışmayacak (önce derleyin: cargo rustc --lib --release --target wasm32-unknown-unknown --crate-type cdylib)", file=sys.stderr)
        with open(os.path.join(self.out, ".nojekyll"), "w") as f:
            f.write("")

    def sitemap(self, base_url):
        if not base_url:
            return
        urls = "".join(f"<url><loc>{esc(base_url.rstrip('/') + '/' + p)}</loc></url>" for p in sorted(self.pages))
        self.write(
            "sitemap.xml",
            f'<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">{urls}</urlset>\n',
        )

    def build(self, base_url):
        if os.path.isdir(self.out):
            shutil.rmtree(self.out)
        os.makedirs(self.out)
        self.anchor_maps, self.memory_chapter, self.chapter_files = {}, {}, {}
        # Bölüm dosya adlarını önceden öğrenmek için rehberleri iki kez üret
        # (dil değiştirme bağlantıları öbür dilin dosya adlarına ihtiyaç duyar).
        for _ in range(2):
            for lang in ("tr", "en"):
                self.pages = []
                self.guide(lang)
        self.pages = []
        for lang in ("tr", "en"):
            self.guide(lang)
            self.reference(lang)
            self.examples(lang)
            self.playground(lang)
            self.landing(lang)
        self.not_found()
        self.assets()
        self.sitemap(base_url)


def main():
    out = os.path.join(SITE, "_site")
    args = sys.argv[1:]
    if "-o" in args:
        out = os.path.abspath(args[args.index("-o") + 1])
    # GitHub Actions bu değişkenleri sağlar; yerelde boş kalabilir.
    repo = os.environ.get("GITHUB_REPOSITORY", "")
    server = os.environ.get("GITHUB_SERVER_URL", "https://github.com")
    repo_url = os.environ.get("ALANG_REPO_URL") or (f"{server}/{repo}" if repo else "")
    base_url = os.environ.get("ALANG_SITE_URL", "")
    if not base_url and repo:
        owner, name = repo.split("/", 1)
        base_url = f"https://{owner.lower()}.github.io/{name}/"
    site = Site(out, repo_url)
    site.build(base_url)
    print(f"site üretildi: {out} ({len(site.pages)} sayfa)")


if __name__ == "__main__":
    main()
