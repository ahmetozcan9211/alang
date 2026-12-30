//! `alang doc`: kaynak dosyalardan API belgesi üretir (Markdown ya da HTML).
//!
//! Belgelenen öğeler `pub` olanlardır (`all` ile hepsi). Bir öğenin açıklaması, hemen
//! üstündeki `//` yorum satırlarıdır; dosyanın başındaki yorum bloğu modülün açıklamasıdır.

use crate::ast::{FnDef, Program, Type};
use crate::checker::fn_summary;
use crate::i18n::pick;

/// Belgelenmiş bir öğe.
pub struct Item {
    pub name: String,
    pub sig: String,
    pub doc: Vec<String>,
    /// tipin metotları
    pub methods: Vec<Item>,
    /// tipin uyguladığı trait'ler
    pub impls: Vec<String>,
    line: usize,
}

/// Bir dosyanın belgesi.
pub struct Module {
    pub path: String,
    pub header: Vec<String>,
    pub consts: Vec<Item>,
    pub types: Vec<Item>,
    pub traits: Vec<Item>,
    pub fns: Vec<Item>,
}

/// `line` (1'den başlar) satırının hemen üstündeki yorum bloğu.
fn doc_above(lines: &[&str], line: usize) -> Vec<String> {
    let mut out = vec![];
    let mut i = line.saturating_sub(1);
    while i > 0 {
        let l = lines[i - 1].trim_start();
        if !l.starts_with("//") {
            break;
        }
        out.push(strip_comment(l));
        i -= 1;
    }
    out.reverse();
    out
}

fn strip_comment(l: &str) -> String {
    let s = l.trim_start_matches('/');
    s.strip_prefix(' ').unwrap_or(s).trim_end().to_string()
}

/// Dosyanın başındaki, ardından boş satır gelen yorum bloğu.
fn header(lines: &[&str]) -> Vec<String> {
    let mut out = vec![];
    let mut i = 0;
    while i < lines.len() && lines[i].trim_start().starts_with("//") {
        out.push(strip_comment(lines[i].trim_start()));
        i += 1;
    }
    if i < lines.len() && !lines[i].trim().is_empty() && !lines[i].trim_start().starts_with("import ") {
        // blok doğrudan bir öğeye yapışık: modül açıklaması değil
        return vec![];
    }
    out
}

fn method_name(f: &FnDef) -> FnDef {
    let mut g = f.clone();
    if let Some((_, m)) = f.name.rsplit_once("::") {
        g.name = m.to_string();
    }
    g
}

fn head_of(t: &Type) -> String {
    match t {
        Type::Named(n, _) => n.clone(),
        t => t.to_string(),
    }
}

fn tps(t: &[String]) -> String {
    if t.is_empty() { String::new() } else { format!("<{}>", t.join(", ")) }
}

/// Ayrıştırılmış bir dosyanın belgesi.
pub fn module(path: &str, src: &str, prog: &Program, all: bool) -> Module {
    let lines: Vec<&str> = src.lines().collect();
    let hdr = header(&lines);
    let doc = |line: usize| doc_above(&lines, line);
    let mut m = Module { path: path.to_string(), header: hdr, consts: vec![], types: vec![], traits: vec![], fns: vec![] };
    for c in prog.consts.iter().filter(|c| all || c.public) {
        m.consts.push(Item { name: c.name.clone(), sig: format!("const {}: {}", c.name, c.ty), doc: doc(c.span.line), methods: vec![], impls: vec![], line: c.span.line });
    }
    for s in prog.structs.iter().filter(|s| all || s.public) {
        let shown: Vec<String> = s.fields.iter().filter(|f| all || f.public).map(|f| format!("    {}{}: {},", if f.public { "pub " } else { "" }, f.name, f.ty)).collect();
        let hidden = s.fields.iter().any(|f| !all && !f.public);
        let mut body = shown.join("\n");
        if hidden {
            if !body.is_empty() {
                body.push('\n');
            }
            body.push_str(&format!("    // {}", pick("gizli alanlar", "private fields")));
        }
        let sig = if body.is_empty() { format!("struct {}{} {{}}", s.name, tps(&s.tparams)) } else { format!("struct {}{} {{\n{}\n}}", s.name, tps(&s.tparams), body) };
        m.types.push(Item { name: s.name.clone(), sig, doc: doc(s.span.line), methods: vec![], impls: vec![], line: s.span.line });
    }
    for e in prog.enums.iter().filter(|e| all || e.public) {
        let vs: Vec<String> = e
            .variants
            .iter()
            .map(|v| {
                if v.fields.is_empty() {
                    format!("    {},", v.name)
                } else {
                    let fs: Vec<String> = v.fields.iter().map(|t| t.to_string()).collect();
                    format!("    {}({}),", v.name, fs.join(", "))
                }
            })
            .collect();
        m.types.push(Item {
            name: e.name.clone(),
            sig: format!("enum {}{} {{\n{}\n}}", e.name, tps(&e.tparams), vs.join("\n")),
            doc: doc(e.span.line),
            methods: vec![],
            impls: vec![],
            line: e.span.line,
        });
    }
    for t in prog.traits.iter().filter(|t| all || t.public) {
        let sup = if t.supers.is_empty() { String::new() } else { format!(": {}", t.supers.join(" + ")) };
        let methods = t
            .methods
            .iter()
            .map(|(f, has_body)| Item {
                name: f.name.clone(),
                sig: format!("{}{}", fn_summary(f), if *has_body { " { ... }" } else { ";" }),
                doc: doc(f.span.line),
                methods: vec![],
                impls: vec![],
                line: f.span.line,
            })
            .collect();
        m.traits.push(Item { name: t.name.clone(), sig: format!("trait {}{}{}", t.name, tps(&t.tparams), sup), doc: doc(t.span.line), methods, impls: vec![], line: t.span.line });
    }
    for f in prog.fns.iter().filter(|f| all || f.public) {
        if f.name == "main" && !all {
            continue;
        }
        let item = |g: &FnDef| Item { name: g.name.clone(), sig: fn_summary(g), doc: doc(f.span.line), methods: vec![], impls: vec![], line: f.span.line };
        if let Some((ty, _)) = f.name.rsplit_once("::") {
            if let Some(t) = m.types.iter_mut().find(|t| t.name == ty) {
                t.methods.push(item(&method_name(f)));
                continue;
            }
        }
        m.fns.push(item(f));
    }
    for i in &prog.impls {
        let h = head_of(&i.self_ty);
        if let Some(t) = m.types.iter_mut().find(|t| t.name == h) {
            let s = format!("impl{} {} for {}", tps(&i.tparams), i.trait_name, i.self_ty);
            if !t.impls.contains(&s) {
                t.impls.push(s);
            }
        }
    }
    for v in [&mut m.consts, &mut m.types, &mut m.traits, &mut m.fns] {
        v.sort_by_key(|i| i.line);
    }
    for t in m.types.iter_mut() {
        t.methods.sort_by_key(|i| i.line);
    }
    m
}

/// Yorum satırlarını paragraflara ve kod bloklarına ayırır: (kod mu, satırlar).
fn blocks(doc: &[String]) -> Vec<(bool, Vec<String>)> {
    let mut out: Vec<(bool, Vec<String>)> = vec![];
    let mut fence = false;
    for l in doc {
        if l.trim_start().starts_with("```") {
            fence = !fence;
            if fence {
                out.push((true, vec![]));
            }
            continue;
        }
        let code = fence || l.starts_with("    ");
        let text = if fence { l.clone() } else if code { l[4..].to_string() } else { l.trim().to_string() };
        if !code && text.is_empty() {
            match out.last_mut() {
                // kod örneğinin içindeki boş satır
                Some((true, ls)) => ls.push(String::new()),
                _ => out.push((false, vec![])),
            }
            continue;
        }
        match out.last_mut() {
            Some((c, ls)) if *c == code && (code || !ls.is_empty()) => ls.push(text),
            _ => out.push((code, vec![text])),
        }
    }
    for (_, ls) in out.iter_mut() {
        while ls.last().is_some_and(|l| l.is_empty()) {
            ls.pop();
        }
    }
    out.retain(|(_, ls)| !ls.is_empty());
    out
}

fn md_doc(o: &mut String, doc: &[String]) {
    for (code, ls) in blocks(doc) {
        if code {
            o.push_str("```alang\n");
            o.push_str(&ls.join("\n"));
            o.push_str("\n```\n\n");
        } else {
            o.push_str(&ls.join(" "));
            o.push_str("\n\n");
        }
    }
}

fn sections(m: &Module) -> [(&'static str, &[Item]); 4] {
    [
        (pick("Sabitler", "Constants"), &m.consts),
        (pick("Tipler", "Types"), &m.types),
        (pick("Trait'ler", "Traits"), &m.traits),
        (pick("Fonksiyonlar", "Functions"), &m.fns),
    ]
}

/// Markdown çıktısı.
pub fn markdown(mods: &[Module]) -> String {
    let mut o = String::new();
    for m in mods {
        o.push_str(&format!("# {}\n\n", m.path));
        md_doc(&mut o, &m.header);
        for (title, items) in sections(m) {
            if items.is_empty() {
                continue;
            }
            o.push_str(&format!("## {}\n\n", title));
            for it in items {
                o.push_str(&format!("### {}\n\n```alang\n{}\n```\n\n", it.name, it.sig));
                md_doc(&mut o, &it.doc);
                if !it.impls.is_empty() {
                    o.push_str(&format!("{}: {}\n\n", pick("Uygular", "Implements"), it.impls.iter().map(|s| format!("`{}`", s)).collect::<Vec<_>>().join(", ")));
                }
                for me in &it.methods {
                    o.push_str(&format!("#### {}::{}\n\n```alang\n{}\n```\n\n", it.name, me.name, me.sig));
                    md_doc(&mut o, &me.doc);
                }
            }
        }
    }
    o
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Satır içi `kod` parçalarını <code> yapar.
fn inline(s: &str) -> String {
    let parts: Vec<&str> = s.split('`').collect();
    let mut o = String::new();
    for (i, p) in parts.iter().enumerate() {
        if i % 2 == 1 && i + 1 < parts.len() {
            o.push_str(&format!("<code>{}</code>", esc(p)));
        } else {
            if i % 2 == 1 {
                o.push('`');
            }
            o.push_str(&esc(p));
        }
    }
    o
}

fn html_doc(o: &mut String, doc: &[String]) {
    for (code, ls) in blocks(doc) {
        if code {
            o.push_str(&format!("<pre><code>{}</code></pre>\n", esc(&ls.join("\n"))));
        } else {
            o.push_str(&format!("<p>{}</p>\n", inline(&ls.join(" "))));
        }
    }
}

fn anchor(s: &str) -> String {
    s.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect()
}

/// Tek sayfalık HTML çıktısı (dış bağımlılık yok).
pub fn html(mods: &[Module], title: &str) -> String {
    let mut nav = String::new();
    let mut body = String::new();
    for m in mods {
        let ma = anchor(&m.path);
        nav.push_str(&format!("<li><a href=\"#{ma}\"><b>{}</b></a><ul>\n", esc(&m.path)));
        body.push_str(&format!("<section id=\"{ma}\"><h1>{}</h1>\n", esc(&m.path)));
        html_doc(&mut body, &m.header);
        for (title, items) in sections(m) {
            if items.is_empty() {
                continue;
            }
            body.push_str(&format!("<h2>{}</h2>\n", title));
            for it in items {
                let a = format!("{ma}--{}", anchor(&it.name));
                nav.push_str(&format!("<li><a href=\"#{a}\">{}</a></li>\n", esc(&it.name)));
                body.push_str(&format!("<div class=\"item\" id=\"{a}\"><h3>{}</h3><pre class=\"sig\"><code>{}</code></pre>\n", esc(&it.name), esc(&it.sig)));
                html_doc(&mut body, &it.doc);
                if !it.impls.is_empty() {
                    let l: Vec<String> = it.impls.iter().map(|s| format!("<code>{}</code>", esc(s))).collect();
                    body.push_str(&format!("<p class=\"impls\">{}: {}</p>\n", pick("Uygular", "Implements"), l.join(", ")));
                }
                for me in &it.methods {
                    body.push_str(&format!("<div class=\"method\"><pre class=\"sig\"><code>{}</code></pre>\n", esc(&me.sig)));
                    html_doc(&mut body, &me.doc);
                    body.push_str("</div>\n");
                }
                body.push_str("</div>\n");
            }
        }
        body.push_str("</section>\n");
        nav.push_str("</ul></li>\n");
    }
    format!(
        r#"<!DOCTYPE html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
:root {{ --bg: #fff; --fg: #1d1d1f; --muted: #6e6e73; --line: #e5e5ea; --code: #f5f5f7; --accent: #c2410c; }}
@media (prefers-color-scheme: dark) {{ :root {{ --bg: #151517; --fg: #f2f2f2; --muted: #a1a1a6; --line: #2c2c30; --code: #1f1f23; --accent: #fb923c; }} }}
* {{ box-sizing: border-box; }}
body {{ margin: 0; font: 16px/1.6 system-ui, -apple-system, "Segoe UI", sans-serif; background: var(--bg); color: var(--fg); display: flex; }}
nav {{ width: 260px; flex: none; height: 100vh; position: sticky; top: 0; overflow: auto; border-right: 1px solid var(--line); padding: 20px 16px; font-size: 14px; }}
nav ul {{ list-style: none; margin: 0; padding-left: 12px; }}
nav > ul {{ padding: 0; }}
nav a {{ color: var(--fg); text-decoration: none; display: block; padding: 2px 0; }}
nav a:hover {{ color: var(--accent); }}
main {{ flex: 1; min-width: 0; max-width: 860px; padding: 24px 40px 80px; }}
h1 {{ font-size: 28px; margin: 32px 0 8px; }}
h2 {{ font-size: 20px; margin: 32px 0 8px; padding-bottom: 4px; border-bottom: 1px solid var(--line); }}
h3 {{ font-size: 17px; margin: 0 0 6px; }}
.item {{ margin: 20px 0 28px; }}
.method {{ margin: 12px 0 0 20px; }}
pre {{ background: var(--code); border-radius: 8px; padding: 10px 14px; overflow: auto; font-size: 14px; }}
code {{ font-family: ui-monospace, "SF Mono", Menlo, Consolas, monospace; }}
p code {{ background: var(--code); padding: 1px 5px; border-radius: 4px; font-size: 14px; }}
pre.sig {{ border-left: 3px solid var(--accent); }}
.impls {{ color: var(--muted); font-size: 14px; }}
@media (max-width: 760px) {{ body {{ display: block; }} nav {{ width: auto; height: auto; position: static; border-right: 0; border-bottom: 1px solid var(--line); }} main {{ padding: 16px; }} }}
</style>
</head>
<body>
<nav><ul>
{nav}</ul></nav>
<main>
{body}</main>
</body>
</html>
"#,
        lang = pick("tr", "en"),
        title = esc(title),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yorumlar_ve_imzalar() {
        let src = "// Geometri modülü.\n//\n//     let p = nokta(1, 2);\n\n// İki boyutlu nokta.\npub struct Nokta {\n    pub x: int,\n    gizli: int,\n}\n\nimpl Nokta {\n    // Uzunluğun karesi.\n    pub fn kare(self) -> int {\n        return self.x * self.x;\n    }\n    fn ic(self) {}\n}\n\n// Yeni nokta.\npub fn nokta(x: int, y: int) -> Nokta {\n    return Nokta { x, gizli: y };\n}\n\nfn yardim() {}\n";
        let toks = crate::lexer::lex(src, 0).unwrap();
        let p = crate::parser::parse(toks).unwrap();
        let m = module("geo.al", src, &p.prog, false);
        assert_eq!(m.header, vec!["Geometri modülü.", "", "    let p = nokta(1, 2);"]);
        assert_eq!(m.types.len(), 1);
        assert_eq!(m.types[0].doc, vec!["İki boyutlu nokta."]);
        assert!(m.types[0].sig.contains("pub x: int") && !m.types[0].sig.contains("gizli: int"));
        assert_eq!(m.types[0].methods.len(), 1);
        assert_eq!(m.types[0].methods[0].sig, "fn kare(self) -> int");
        assert_eq!(m.types[0].methods[0].doc, vec!["Uzunluğun karesi."]);
        assert_eq!(m.fns.len(), 1);
        assert_eq!(m.fns[0].doc, vec!["Yeni nokta."]);
        let md = markdown(&[m]);
        assert!(md.contains("```alang\nlet p = nokta(1, 2);\n```"));
    }
}
