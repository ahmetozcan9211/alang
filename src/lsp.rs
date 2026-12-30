//! Dil sunucusu (Language Server Protocol): `alang lsp`.
//!
//! Editörle stdin/stdout üzerinden JSON-RPC ile konuşur. Desteklenenler:
//! anlık hata gösterimi, üzerine gelince bilgi (tip ve imza), tanıma git,
//! belge sembolleri ve basit tamamlama. Dış bağımlılık yoktur; küçük bir
//! JSON okuyucu/yazıcı bu dosyadadır.

use crate::checker::{self, Sym};
use crate::error::{Error, SourceMap, Span};
use crate::{ast, lexer, load_source, parser, Loader, PRELUDE};
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- JSON

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> &Json {
        static NULL: Json = Json::Null;
        match self {
            Json::Obj(kv) => kv.iter().find(|(k, _)| k == key).map(|(_, v)| v).unwrap_or(&NULL),
            _ => &NULL,
        }
    }
    pub fn str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn num(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn arr(&self) -> &[Json] {
        match self {
            Json::Arr(a) => a,
            _ => &[],
        }
    }
}

fn obj(kv: Vec<(&str, Json)>) -> Json {
    Json::Obj(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn s(x: impl Into<String>) -> Json {
    Json::Str(x.into())
}

fn n(x: usize) -> Json {
    Json::Num(x as f64)
}

pub fn write_json(v: &Json, out: &mut String) {
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Num(x) => {
            if x.fract() == 0.0 && x.abs() < 1e15 {
                out.push_str(&(*x as i64).to_string());
            } else {
                out.push_str(&x.to_string());
            }
        }
        Json::Str(t) => {
            out.push('"');
            for c in t.chars() {
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                    c => out.push(c),
                }
            }
            out.push('"');
        }
        Json::Arr(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(x, out);
            }
            out.push(']');
        }
        Json::Obj(kv) => {
            out.push('{');
            for (i, (k, x)) in kv.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(&Json::Str(k.clone()), out);
                out.push(':');
                write_json(x, out);
            }
            out.push('}');
        }
    }
}

pub fn parse_json(src: &str) -> Option<Json> {
    let mut p = JsonParser { c: src.chars().collect(), i: 0 };
    let v = p.value()?;
    p.ws();
    (p.i == p.c.len()).then_some(v)
}

struct JsonParser {
    c: Vec<char>,
    i: usize,
}

impl JsonParser {
    fn ws(&mut self) {
        while self.i < self.c.len() && self.c[self.i].is_whitespace() {
            self.i += 1;
        }
    }
    fn lit(&mut self, w: &str, v: Json) -> Option<Json> {
        let end = self.i + w.chars().count();
        if end <= self.c.len() && self.c[self.i..end].iter().copied().eq(w.chars()) {
            self.i = end;
            Some(v)
        } else {
            None
        }
    }
    fn value(&mut self) -> Option<Json> {
        self.ws();
        match *self.c.get(self.i)? {
            'n' => self.lit("null", Json::Null),
            't' => self.lit("true", Json::Bool(true)),
            'f' => self.lit("false", Json::Bool(false)),
            '"' => self.string().map(Json::Str),
            '[' => {
                self.i += 1;
                let mut a = vec![];
                self.ws();
                if self.c.get(self.i) == Some(&']') {
                    self.i += 1;
                    return Some(Json::Arr(a));
                }
                loop {
                    a.push(self.value()?);
                    self.ws();
                    match self.c.get(self.i)? {
                        ',' => self.i += 1,
                        ']' => {
                            self.i += 1;
                            return Some(Json::Arr(a));
                        }
                        _ => return None,
                    }
                }
            }
            '{' => {
                self.i += 1;
                let mut kv = vec![];
                self.ws();
                if self.c.get(self.i) == Some(&'}') {
                    self.i += 1;
                    return Some(Json::Obj(kv));
                }
                loop {
                    self.ws();
                    let k = self.string()?;
                    self.ws();
                    if self.c.get(self.i)? != &':' {
                        return None;
                    }
                    self.i += 1;
                    kv.push((k, self.value()?));
                    self.ws();
                    match self.c.get(self.i)? {
                        ',' => self.i += 1,
                        '}' => {
                            self.i += 1;
                            return Some(Json::Obj(kv));
                        }
                        _ => return None,
                    }
                }
            }
            _ => {
                let st = self.i;
                while self.i < self.c.len() && matches!(self.c[self.i], '-' | '+' | '.' | 'e' | 'E' | '0'..='9') {
                    self.i += 1;
                }
                self.c[st..self.i].iter().collect::<String>().parse().ok().map(Json::Num)
            }
        }
    }
    fn string(&mut self) -> Option<String> {
        if self.c.get(self.i)? != &'"' {
            return None;
        }
        self.i += 1;
        let mut out = String::new();
        loop {
            let ch = *self.c.get(self.i)?;
            self.i += 1;
            match ch {
                '"' => return Some(out),
                '\\' => {
                    let e = *self.c.get(self.i)?;
                    self.i += 1;
                    match e {
                        'n' => out.push('\n'),
                        't' => out.push('\t'),
                        'r' => out.push('\r'),
                        'b' => out.push('\u{8}'),
                        'f' => out.push('\u{c}'),
                        'u' => {
                            let mut code = self.hex4()?;
                            if (0xD800..0xDC00).contains(&code) && self.c.get(self.i) == Some(&'\\') {
                                self.i += 2;
                                let lo = self.hex4()?;
                                code = 0x10000 + ((code - 0xD800) << 10) + (lo - 0xDC00);
                            }
                            out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                        }
                        c => out.push(c),
                    }
                }
                c => out.push(c),
            }
        }
    }
    fn hex4(&mut self) -> Option<u32> {
        let h: String = self.c.get(self.i..self.i + 4)?.iter().collect();
        self.i += 4;
        u32::from_str_radix(&h, 16).ok()
    }
}

// ---------------------------------------------------------------- URI ve konum

pub fn uri_to_path(uri: &str) -> PathBuf {
    let raw = uri.strip_prefix("file://").unwrap_or(uri);
    let b = raw.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&raw[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    PathBuf::from(String::from_utf8_lossy(&out).into_owned())
}

pub fn path_to_uri(p: &Path) -> String {
    let mut out = String::from("file://");
    for &c in p.to_string_lossy().as_bytes() {
        if c.is_ascii_alphanumeric() || b"/-_.~".contains(&c) {
            out.push(c as char);
        } else {
            out.push_str(&format!("%{:02X}", c));
        }
    }
    out
}

/// Satırdaki karakter sütunu (1'den başlar) -> LSP'nin UTF-16 sütunu (0'dan başlar).
fn to_utf16(line: &str, col: usize) -> usize {
    line.chars().take(col.saturating_sub(1)).map(char::len_utf16).sum()
}

/// LSP'nin UTF-16 sütunu -> karakter indeksi (0'dan başlar).
fn from_utf16(line: &str, u: usize) -> usize {
    let mut acc = 0;
    for (i, c) in line.chars().enumerate() {
        if acc >= u {
            return i;
        }
        acc += c.len_utf16();
    }
    line.chars().count()
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Bir konumdaki sözcüğün karakter aralığı (0'dan başlar, sonu hariç).
fn word_at(line: &str, idx: usize) -> Option<(usize, usize)> {
    let cs: Vec<char> = line.chars().collect();
    let mut i = idx.min(cs.len());
    if (i == cs.len() || !is_ident(cs[i])) && i > 0 && is_ident(cs[i - 1]) {
        i -= 1;
    }
    if i >= cs.len() || !is_ident(cs[i]) {
        return None;
    }
    let mut a = i;
    while a > 0 && is_ident(cs[a - 1]) {
        a -= 1;
    }
    let mut b = i;
    while b < cs.len() && is_ident(cs[b]) {
        b += 1;
    }
    Some((a, b))
}

fn line_of(src: &str, line: usize) -> &str {
    src.lines().nth(line.saturating_sub(1)).unwrap_or("")
}

/// Hata konumundan LSP aralığı: konumdaki sözcüğün tamamı (yoksa tek karakter).
fn range_for(src: &str, sp: Span) -> Json {
    let text = line_of(src, sp.line);
    let start = sp.col.saturating_sub(1);
    let len = text.chars().count();
    let end = match word_at(text, start) {
        Some((a, b)) if a == start => b,
        _ => (start + 1).min(len.max(start + 1)),
    };
    range_json(text, sp.line, start + 1, end + 1)
}

fn range_json(text: &str, line: usize, c1: usize, c2: usize) -> Json {
    let l = line.saturating_sub(1);
    obj(vec![
        ("start", obj(vec![("line", n(l)), ("character", n(to_utf16(text, c1)))])),
        ("end", obj(vec![("line", n(l)), ("character", n(to_utf16(text, c2)))])),
    ])
}

// ---------------------------------------------------------------- analiz

/// Bir belgenin son analiz sonucu.
#[derive(Default)]
struct Analysis {
    /// Kaynak dosyalar (0: prelude, 1: belgenin kendisi, sonrakiler içe aktarılanlar).
    files: Vec<(String, String)>,
    /// (dosya, satır, sütun) -> sembol
    syms: HashMap<(usize, usize, usize), Sym>,
    /// Belgedeki üst düzey tanımlar: (ad, tür, konum)
    items: Vec<(String, u32, Span)>,
}

struct Server {
    docs: HashMap<String, String>,
    /// Son başarılı (sembolleri olan) analiz; yazarken geçici sözdizimi hatalarında da bilgi gösterebilmek için.
    analyses: HashMap<String, Analysis>,
    /// Hangi belgenin analizi hangi dosyalara tanı yayımladı (sonradan temizlemek için).
    published: HashMap<String, HashSet<String>>,
    prelude_path: Option<PathBuf>,
    out: io::Stdout,
}

const KEYWORDS: &[&str] = &[
    "fn", "let", "var", "const", "struct", "enum", "impl", "trait", "import", "return", "if", "else", "while", "loop", "pub",
    "for", "in", "break", "continue", "match", "true", "false", "inout", "self", "Self",
];

pub(crate) const BUILTINS: &[(&str, &str)] = &[
    ("print", "print(x)"),
    ("write", "write(x)"),
    ("to_str", "to_str(x) -> str"),
    ("repr", "repr(x) -> str"),
    ("hash", "hash(x) -> int"),
    ("to_int", "to_int(x) -> int"),
    ("i8", "i8(x: tamsayı) -> i8 (aralık dışıysa panik)"),
    ("i16", "i16(x: tamsayı) -> i16 (aralık dışıysa panik)"),
    ("i32", "i32(x: tamsayı) -> i32 (aralık dışıysa panik)"),
    ("u8", "u8(x: tamsayı) -> u8 (aralık dışıysa panik)"),
    ("u16", "u16(x: tamsayı) -> u16 (aralık dışıysa panik)"),
    ("u32", "u32(x: tamsayı) -> u32 (aralık dışıysa panik)"),
    ("u64", "u64(x: tamsayı) -> u64 (aralık dışıysa panik)"),
    ("to_float", "to_float(x) -> float"),
    ("parse_int", "parse_int(s: str) -> Option<int>"),
    ("parse_float", "parse_float(s: str) -> Option<float>"),
    ("read_line", "read_line() -> Option<str>"),
    ("args", "args() -> [str]"),
    ("read_file", "read_file(yol: str) -> Result<str, str>"),
    ("write_file", "write_file(yol: str, içerik: str) -> Result<int, str>"),
    ("panic", "panic(mesaj: str)"),
    ("assert", "assert(koşul: bool)"),
    ("exit", "exit(kod: int)"),
    ("abs", "abs(x)"),
    ("sqrt", "sqrt(x: float) -> float"),
    ("floor", "floor(x: float) -> float"),
    ("ceil", "ceil(x: float) -> float"),
    ("round", "round(x: float) -> float"),
    ("pow", "pow(taban: float, üs: float) -> float"),
    ("rand", "rand(a: int, b: int) -> int"),
    ("clock_ms", "clock_ms() -> int"),
    ("sin", "sin(x: float) -> float"),
    ("cos", "cos(x: float) -> float"),
    ("tan", "tan(x: float) -> float"),
    ("asin", "asin(x: float) -> float"),
    ("acos", "acos(x: float) -> float"),
    ("atan", "atan(x: float) -> float"),
    ("sinh", "sinh(x: float) -> float"),
    ("cosh", "cosh(x: float) -> float"),
    ("tanh", "tanh(x: float) -> float"),
    ("exp", "exp(x: float) -> float"),
    ("ln", "ln(x: float) -> float"),
    ("log10", "log10(x: float) -> float"),
    ("log2", "log2(x: float) -> float"),
    ("cbrt", "cbrt(x: float) -> float"),
    ("trunc", "trunc(x: float) -> float"),
    ("atan2", "atan2(y: float, x: float) -> float"),
    ("hypot", "hypot(x: float, y: float) -> float"),
    ("chr", "chr(kod_noktası: int) -> str"),
    ("spawn", "spawn(f: fn() -> T) -> Task<T>"),
    ("cpu_count", "cpu_count() -> int"),
];

impl Server {
    fn send(&mut self, msg: Json) {
        let mut body = String::new();
        write_json(&msg, &mut body);
        let mut lock = self.out.lock();
        let _ = write!(lock, "Content-Length: {}\r\n\r\n{}", body.len(), body);
        let _ = lock.flush();
    }

    fn reply(&mut self, id: &Json, result: Json) {
        self.send(obj(vec![("jsonrpc", s("2.0")), ("id", id.clone()), ("result", result)]));
    }

    fn notify(&mut self, method: &str, params: Json) {
        self.send(obj(vec![("jsonrpc", s("2.0")), ("method", s(method)), ("params", params)]));
    }

    fn prelude_uri(&mut self) -> Option<String> {
        if self.prelude_path.is_none() {
            let p = std::env::temp_dir().join(format!("alang-prelude-{}.al", env!("CARGO_PKG_VERSION")));
            std::fs::write(&p, PRELUDE).ok()?;
            self.prelude_path = Some(p);
        }
        self.prelude_path.as_deref().map(path_to_uri)
    }

    fn analyze(&mut self, uri: &str) {
        let Some(text) = self.docs.get(uri).cloned() else { return };
        let path = uri_to_path(uri);
        let open: HashMap<PathBuf, String> = self
            .docs
            .iter()
            .map(|(u, t)| {
                let p = uri_to_path(u);
                (crate::canonical(&p).unwrap_or(p), t.clone())
            })
            .collect();
        let read = move |p: &Path| -> io::Result<String> {
            let c = crate::canonical(&p)?;
            match open.get(&c) {
                Some(t) => Ok(t.clone()),
                None => std::fs::read_to_string(p),
            }
        };

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut sm = SourceMap::default();
            let mut prog = ast::Program::default();
            let mut seen = crate::Seen::default();
            let mut ld = Loader::new(&read);
            ld.deps = crate::pkg::deps_for(&path);
            if let Err(e) = load_source("<prelude>".into(), PRELUDE.into(), &mut sm, &mut prog, &mut seen, &ld) {
                return (sm, vec![(e, false)], None);
            }
            if let Ok(c) = crate::canonical(&path) {
                seen.insert(c);
            }
            if let Err(e) = load_source(path.to_string_lossy().into_owned(), text.clone(), &mut sm, &mut prog, &mut seen, &ld) {
                return (sm, vec![(e, false)], None);
            }
            let (res, syms) = checker::analyze(prog, true);
            // (tanı, uyarı mı)
            let diags: Vec<(Error, bool)> = match res {
                Ok(c) => c.warnings.into_iter().filter(|w| !sm.is_builtin(w.span.file)).map(|w| (w, true)).collect(),
                Err(es) => es.into_iter().map(|e| (e, false)).collect(),
            };
            (sm, diags, Some(syms))
        }));
        let (sm, errors, syms) = match result {
            Ok(r) => r,
            Err(_) => {
                let e = Error::new("iç hata: derleyici bu dosyada çöktü (lütfen bildirin)", Span { file: 1, line: 1, col: 1 });
                let mut sm = SourceMap::default();
                sm.add("<prelude>".into(), PRELUDE.into());
                sm.add(path.to_string_lossy().into_owned(), text.clone());
                (sm, vec![(e, false)], None)
            }
        };

        // tanıları dosyalara göre grupla
        let mut by_file: HashMap<String, Vec<Json>> = HashMap::new();
        by_file.insert(uri.to_string(), vec![]);
        for (e, warning) in &errors {
            let (fpath, fsrc) = match sm.files.get(e.span.file) {
                Some(f) => f.clone(),
                None => continue,
            };
            let furi = if e.span.file == 0 {
                match self.prelude_uri() {
                    Some(u) => u,
                    None => continue,
                }
            } else if e.span.file == 1 {
                uri.to_string()
            } else {
                path_to_uri(&crate::canonical(&Path::new(&fpath)).unwrap_or_else(|_| PathBuf::from(&fpath)))
            };
            by_file.entry(furi).or_default().push(obj(vec![
                ("range", range_for(&fsrc, e.span)),
                ("severity", n(if *warning { 2 } else { 1 })),
                ("source", s("alang")),
                ("message", s(crate::i18n::t(&e.msg))),
            ]));
        }
        let now: HashSet<String> = by_file.keys().cloned().collect();
        let before = self.published.insert(uri.to_string(), now.clone()).unwrap_or_default();
        for old in before.difference(&now) {
            by_file.insert(old.clone(), vec![]);
        }
        for (furi, diags) in by_file {
            self.notify("textDocument/publishDiagnostics", obj(vec![("uri", s(furi)), ("diagnostics", Json::Arr(diags))]));
        }

        // semboller (yalnızca ayrıştırma başarılıysa; değilse önceki analiz korunur)
        if let Some(syms) = syms {
            let mut map = HashMap::new();
            for sy in syms {
                map.entry((sy.span.file, sy.span.line, sy.span.col)).or_insert(sy);
            }
            let items = lexer::lex(&text, 1)
                .ok()
                .and_then(|t| parser::parse(t).ok())
                .map(|p| doc_items(&p.prog))
                .unwrap_or_default();
            self.analyses.insert(uri.to_string(), Analysis { files: sm.files, syms: map, items });
        }
    }

    /// İmlecin altındaki adın sembolü.
    fn sym_at(&self, uri: &str, params: &Json) -> Option<(&Sym, &Analysis)> {
        let a = self.analyses.get(uri)?;
        let text = self.docs.get(uri)?;
        let pos = params.get("position");
        let line = pos.get("line").num()? as usize + 1;
        let lt = line_of(text, line);
        let idx = from_utf16(lt, pos.get("character").num()? as usize);
        let (st, _) = word_at(lt, idx)?;
        let cs: Vec<char> = lt.chars().collect();
        let mut starts = vec![st];
        // `Tip::metot` çağrılarının konumu tip adındadır
        if st >= 2 && cs[st - 1] == ':' && cs[st - 2] == ':' {
            if let Some((a0, _)) = word_at(lt, st - 2) {
                starts.push(a0);
            }
        }
        if let Some(sy) = starts.iter().find_map(|c| a.syms.get(&(1, line, c + 1))) {
            return Some((sy, a));
        }
        // tip notlarındaki adlar (örn. `x: Nokta`) kayıtta yok: adı üst düzey tanımlarda ara
        let w: String = cs[st..].iter().take_while(|c| is_ident(**c)).collect();
        let pats = [format!("struct {}", w), format!("enum {}", w), format!("trait {}", w)];
        a.syms
            .values()
            .filter(|sy| sy.def == Some(sy.span))
            .filter(|sy| {
                pats.iter().any(|p| {
                    sy.hover.strip_prefix(p.as_str()).is_some_and(|r| r.starts_with([' ', '<']))
                })
            })
            .min_by_key(|sy| sy.span)
            .map(|sy| (sy, a))
    }

    fn location(&mut self, a_files: &[(String, String)], uri: &str, sp: Span) -> Option<Json> {
        let (fpath, fsrc) = a_files.get(sp.file)?.clone();
        let furi = match sp.file {
            0 => self.prelude_uri()?,
            1 => uri.to_string(),
            _ => path_to_uri(&crate::canonical(&Path::new(&fpath)).unwrap_or_else(|_| PathBuf::from(&fpath))),
        };
        Some(obj(vec![("uri", s(furi)), ("range", range_for(&fsrc, sp))]))
    }

    fn handle(&mut self, msg: Json) -> bool {
        let method = msg.get("method").str().unwrap_or("").to_string();
        let id = msg.get("id").clone();
        let params = msg.get("params").clone();
        let uri = params.get("textDocument").get("uri").str().unwrap_or("").to_string();
        match method.as_str() {
            "initialize" => {
                let caps = obj(vec![
                    ("textDocumentSync", obj(vec![("openClose", Json::Bool(true)), ("change", n(1)), ("save", Json::Bool(true))])),
                    ("hoverProvider", Json::Bool(true)),
                    ("definitionProvider", Json::Bool(true)),
                    ("documentSymbolProvider", Json::Bool(true)),
                    ("documentFormattingProvider", Json::Bool(true)),
                    ("completionProvider", obj(vec![("triggerCharacters", Json::Arr(vec![]))])),
                ]);
                let info = obj(vec![("name", s("alang")), ("version", s(env!("CARGO_PKG_VERSION")))]);
                self.reply(&id, obj(vec![("capabilities", caps), ("serverInfo", info)]));
            }
            "shutdown" => self.reply(&id, Json::Null),
            "exit" => return false,
            "textDocument/didOpen" => {
                let text = params.get("textDocument").get("text").str().unwrap_or("").to_string();
                self.docs.insert(uri.clone(), text);
                self.analyze(&uri);
                self.reanalyze_others(&uri);
            }
            "textDocument/didChange" => {
                if let Some(last) = params.get("contentChanges").arr().last() {
                    if let Some(t) = last.get("text").str() {
                        self.docs.insert(uri.clone(), t.to_string());
                    }
                }
                self.analyze(&uri);
                self.reanalyze_others(&uri);
            }
            "textDocument/didSave" => self.analyze(&uri),
            "textDocument/didClose" => {
                self.docs.remove(&uri);
                self.analyses.remove(&uri);
                if let Some(files) = self.published.remove(&uri) {
                    for f in files {
                        self.notify("textDocument/publishDiagnostics", obj(vec![("uri", s(f)), ("diagnostics", Json::Arr(vec![]))]));
                    }
                }
            }
            "textDocument/formatting" => {
                let text = self.docs.get(&uri).cloned().unwrap_or_default();
                let out = crate::fmt::format(&text);
                let same_tokens = |a: &str, b: &str| match (crate::lexer::lex(a, 0), crate::lexer::lex(b, 0)) {
                    (Ok(x), Ok(y)) => x.into_iter().map(|t| t.tok).eq(y.into_iter().map(|t| t.tok)),
                    _ => false,
                };
                // sözcük hatası olan ya da zaten biçimli belgeye dokunma
                if out == text || !same_tokens(&text, &out) {
                    self.reply(&id, Json::Arr(vec![]));
                } else {
                    let end = obj(vec![("line", n(text.lines().count() + 1)), ("character", n(0))]);
                    let start = obj(vec![("line", n(0)), ("character", n(0))]);
                    let edit = obj(vec![("range", obj(vec![("start", start), ("end", end)])), ("newText", s(out))]);
                    self.reply(&id, Json::Arr(vec![edit]));
                }
            }
            "textDocument/hover" => {
                let r = self.sym_at(&uri, &params).map(|(sy, _)| {
                    obj(vec![(
                        "contents",
                        obj(vec![("kind", s("markdown")), ("value", s(format!("```alang\n{}\n```", sy.hover)))]),
                    )])
                });
                let r = r.or_else(|| self.builtin_hover(&uri, &params));
                self.reply(&id, r.unwrap_or(Json::Null));
            }
            "textDocument/definition" => {
                let found = self.sym_at(&uri, &params).and_then(|(sy, a)| sy.def.map(|d| (d, a.files.clone())));
                let r = match found {
                    Some((d, files)) => self.location(&files, &uri, d),
                    None => None,
                };
                self.reply(&id, r.unwrap_or(Json::Null));
            }
            "textDocument/documentSymbol" => {
                let text = self.docs.get(&uri).cloned().unwrap_or_default();
                let items = self.analyses.get(&uri).map(|a| a.items.clone()).unwrap_or_default();
                let list = items
                    .into_iter()
                    .map(|(name, kind, sp)| {
                        obj(vec![
                            ("name", s(name)),
                            ("kind", Json::Num(kind as f64)),
                            ("location", obj(vec![("uri", s(uri.clone())), ("range", range_for(&text, sp))])),
                        ])
                    })
                    .collect();
                self.reply(&id, Json::Arr(list));
            }
            "textDocument/completion" => {
                let r = self.completion(&uri);
                self.reply(&id, r);
            }
            _ => {
                // bilinmeyen istek: yanıt bekleniyorsa "yöntem yok" hatası
                if id != Json::Null {
                    self.send(obj(vec![
                        ("jsonrpc", s("2.0")),
                        ("id", id),
                        ("error", obj(vec![("code", Json::Num(-32601.0)), ("message", s(format!("desteklenmiyor: {}", method)))])),
                    ]));
                }
            }
        }
        true
    }

    /// Bir dosya değişince, onu içe aktaran diğer açık belgeleri de yeniden denetle.
    fn reanalyze_others(&mut self, changed: &str) {
        let others: Vec<String> = self.docs.keys().filter(|u| u.as_str() != changed).cloned().collect();
        let changed_path = uri_to_path(changed);
        let changed_path = crate::canonical(&changed_path).unwrap_or(changed_path);
        for o in others {
            let imports = self.analyses.get(&o).is_some_and(|a| {
                a.files.iter().skip(2).any(|(p, _)| crate::canonical(&Path::new(p)).ok().as_ref() == Some(&changed_path))
            });
            if imports {
                self.analyze(&o);
            }
        }
    }

    fn builtin_hover(&self, uri: &str, params: &Json) -> Option<Json> {
        let text = self.docs.get(uri)?;
        let pos = params.get("position");
        let lt = line_of(text, pos.get("line").num()? as usize + 1);
        let idx = from_utf16(lt, pos.get("character").num()? as usize);
        let (a, b) = word_at(lt, idx)?;
        let w: String = lt.chars().skip(a).take(b - a).collect();
        let next = lt.chars().nth(b);
        let (_, sig) = BUILTINS.iter().find(|(nm, _)| *nm == w)?;
        if next != Some('(') {
            return None;
        }
        Some(obj(vec![(
            "contents",
            obj(vec![("kind", s("markdown")), ("value", s(format!("```alang\n{}\n```\nyerleşik fonksiyon", sig)))]),
        )]))
    }

    fn completion(&self, uri: &str) -> Json {
        let mut items = vec![];
        let mut seen = HashSet::new();
        let mut add = |label: String, kind: usize, detail: String| {
            if seen.insert(label.clone()) {
                items.push(obj(vec![("label", s(label)), ("kind", n(kind)), ("detail", s(detail))]));
            }
        };
        for k in KEYWORDS {
            add(k.to_string(), 14, "anahtar kelime".into());
        }
        for (b, sig) in BUILTINS {
            add(b.to_string(), 3, sig.to_string());
        }
        if let Some(a) = self.analyses.get(uri) {
            let mut syms: Vec<&Sym> = a.syms.values().collect();
            syms.sort_by_key(|s| s.span);
            for sy in syms {
                let h = &sy.hover;
                if let Some(rest) = h.strip_prefix("fn ") {
                    let name: String = rest.chars().take_while(|c| is_ident(*c) || *c == ':').collect();
                    if !name.contains("::") && !name.starts_with("__") {
                        add(name, 3, h.clone());
                    }
                } else if let Some(rest) = h.strip_prefix("struct ").or_else(|| h.strip_prefix("enum ")).or_else(|| h.strip_prefix("trait ")) {
                    let name: String = rest.chars().take_while(|c| is_ident(*c)).collect();
                    add(name, 7, h.lines().next().unwrap_or("").trim_end_matches(" {").to_string());
                } else if let Some(rest) = h.strip_prefix("const ") {
                    let name: String = rest.chars().take_while(|c| is_ident(*c)).collect();
                    add(name, 21, h.clone());
                } else if sy.span.file == 1 && !h.contains('.') && !h.contains("::") {
                    // yerel değişken ya da parametre: "ad: tip"
                    if let Some((name, _)) = h.split_once(": ") {
                        if name.chars().all(is_ident) {
                            add(name.to_string(), 6, h.clone());
                        }
                    }
                }
            }
            for (name, _, _) in &a.items {
                add(name.clone(), 3, String::new());
            }
            // varyantlar
            for sy in a.syms.values() {
                if let Some((en, v)) = sy.hover.split_once("::") {
                    if en.chars().all(is_ident) && !sy.hover.starts_with("fn ") {
                        let vn: String = v.chars().take_while(|c| is_ident(*c)).collect();
                        add(vn, 20, sy.hover.clone());
                    }
                }
            }
        }
        Json::Arr(items)
    }
}

/// Belgenin üst düzey tanımları (belge sembolleri için). LSP SymbolKind değerleri kullanılır.
fn doc_items(p: &ast::Program) -> Vec<(String, u32, Span)> {
    let mut v = vec![];
    for s in &p.structs {
        v.push((s.name.clone(), 23, s.span));
    }
    for e in &p.enums {
        v.push((e.name.clone(), 10, e.span));
    }
    for t in &p.traits {
        v.push((t.name.clone(), 11, t.span));
    }
    for c in &p.consts {
        v.push((c.name.clone(), 14, c.span));
    }
    for f in &p.fns {
        v.push((f.name.clone(), if f.name.contains("::") { 6 } else { 12 }, f.span));
    }
    for i in &p.impls {
        for f in &i.fns {
            v.push((f.name.clone(), 6, f.span));
        }
    }
    v.sort_by_key(|x| x.2);
    v
}

// ---------------------------------------------------------------- ana döngü

fn read_message(inp: &mut impl BufRead) -> Option<Json> {
    let mut len = None;
    loop {
        let mut line = String::new();
        if inp.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some(v) = line.strip_prefix("Content-Length:") {
            len = v.trim().parse::<usize>().ok();
        }
    }
    let mut buf = vec![0u8; len?];
    inp.read_exact(&mut buf).ok()?;
    parse_json(&String::from_utf8_lossy(&buf))
}

pub fn run() {
    // çöken bir analiz sunucuyu durdurmasın; ayrıntı stderr'e (editörün çıktı paneline) gider
    std::panic::set_hook(Box::new(|info| eprintln!("alang lsp: iç hata: {}", info)));
    let mut srv = Server {
        docs: HashMap::new(),
        analyses: HashMap::new(),
        published: HashMap::new(),
        prelude_path: None,
        out: io::stdout(),
    };
    let stdin = io::stdin();
    let mut inp = stdin.lock();
    while let Some(msg) = read_message(&mut inp) {
        if !srv.handle(msg) {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_gidis_donus() {
        let src = r#"{"a":[1,2.5,true,null],"b":"ç\"\n\u00e7","c":{}}"#;
        let v = parse_json(src).unwrap();
        let mut out = String::new();
        write_json(&v, &mut out);
        assert_eq!(parse_json(&out).unwrap(), v);
        assert_eq!(v.get("b").str(), Some("ç\"\nç"));
    }

    #[test]
    fn uri_cevirme() {
        let p = Path::new("/Users/a b/çalışma/x.al");
        assert_eq!(uri_to_path(&path_to_uri(p)), p);
    }

    #[test]
    fn utf16_sutunlar() {
        let l = "let ğ = \"😀\"; x";
        assert_eq!(to_utf16(l, 1), 0);
        let idx = l.chars().position(|c| c == 'x').unwrap();
        assert_eq!(from_utf16(l, to_utf16(l, idx + 1)), idx);
    }
}
