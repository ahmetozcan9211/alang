//! Denetlenmiş programdan C11 kodu üretir.
//!
//! Bellek modeli: metinler ve diziler yığında (heap) tutulur ve referans sayılır.
//! Değer semantiği copy-on-write ile sağlanır: bir dizi değiştirilmeden önce başka
//! sahibi varsa kopyalanır. Her değer kapsamının sonunda bırakılır (drop); çöp
//! toplayıcı yoktur, bellek belirlenimci (deterministik) olarak geri verilir.
//!
//! İfade değerleri üç türlüdür:
//!  * `Bor`: ödünç (bir yere ait; saklanacaksa kopyalanmalı)
//!  * `Own`: sahipli geçici ifade (tüketilmeli)
//!  * `Tmp`: sahipli, kayıtlı geçici değişken (deyim sonunda bırakılır; taşınırsa kaydı silinir)

use crate::ast::*;
use crate::checker::Checked;
use crate::types::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

const RUNTIME_CORE: &str = include_str!("runtime/core.c");
const RUNTIME_STRARR: &str = include_str!("runtime/strarr.c");
const RUNTIME_THREAD: &str = include_str!("runtime/thread.c");

/// alang adlarını (Türkçe harfler dahil) geçerli C adlarına çevirir.
pub fn mangle_ident(name: &str) -> String {
    let mut s = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            s.push(c);
        } else {
            write!(s, "_u{:x}_", c as u32).unwrap();
        }
    }
    s
}

/// Tipin C adlarında kullanılan kısa, benzersiz kodu.
fn m(t: &Type) -> String {
    match t {
        Type::Int => "i".into(),
        Type::IntN(w) => w.name().into(),
        Type::Float => "f".into(),
        Type::Bool => "b".into(),
        Type::Str => "s".into(),
        Type::Void => "v".into(),
        Type::Array(e) => format!("A{}", m(e)),
        Type::Named(n, args) => {
            let mn = mangle_ident(n);
            let mut s = format!("N{}{}", mn.len(), mn);
            if !args.is_empty() {
                write!(s, "G{}", args.len()).unwrap();
                for a in args {
                    s.push_str(&m(a));
                }
            }
            s
        }
        Type::Dyn(n) => {
            let mn = mangle_ident(n);
            format!("D{}{}", mn.len(), mn)
        }
        Type::Fn(ps, r) => {
            let mut s = format!("F{}", ps.len());
            for p in ps {
                s.push_str(&m(p));
            }
            s.push_str(&m(r));
            s
        }
        Type::Param(_) | Type::Unknown => unreachable!("somut olmayan tip: {}", t),
    }
}

fn sname(t: &Type) -> String {
    format!("T_{}", m(t))
}

fn c_string(s: &str) -> String {
    let mut o = String::from("\"");
    for b in s.bytes() {
        match b {
            b'"' => o.push_str("\\\""),
            b'\\' => o.push_str("\\\\"),
            b'\n' => o.push_str("\\n"),
            b'\t' => o.push_str("\\t"),
            b'\r' => o.push_str("\\r"),
            b'?' => o.push_str("\\?"),
            0x20..=0x7e => o.push(b as char),
            _ => write!(o, "\\{:03o}", b).unwrap(),
        }
    }
    o.push('"');
    o
}

fn fmt_float(f: f64) -> String {
    format!("{:?}", f)
}

fn has_call(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Call { callee: Callee::Variant(_), args, .. } => args.iter().any(|a| has_call(&a.expr)),
        ExprKind::Call { .. } | ExprKind::Try(_) | ExprKind::If(..) | ExprKind::Match(..) => true,
        ExprKind::Lambda(_) | ExprKind::FnRef(_) => false,
        ExprKind::Interp(ps) => ps.iter().any(|p| matches!(p, Part::Expr(x) if has_call(x))),
        ExprKind::Unary(_, x) | ExprKind::Field(x, _) => has_call(x),
        ExprKind::Binary(_, a, b) | ExprKind::Index(a, b) => has_call(a) || has_call(b),
        ExprKind::StructLit(_, fs) => fs.iter().any(|(_, x, _)| has_call(x)),
        ExprKind::ArrayLit(xs) => xs.iter().any(has_call),
        _ => false,
    }
}

enum Val {
    Own(String),
    Tmp(String),
    Bor(String),
}

enum ArgV {
    Val(Val),
    Ref(String),
}

#[derive(Default)]
struct Scope {
    vars: Vec<(String, Type)>,
    temps: Vec<(String, Type)>,
    is_loop: bool,
}

struct Gen<'a> {
    env: &'a TypeEnv,
    show: &'a HashMap<Type, String>,
    /// örnek anahtarı -> (parametre tipleri, dönüş tipi); fonksiyon değeri sarmalayıcıları için
    sigs: HashMap<String, (Vec<Type>, Type)>,
    lam_defs: String,
    lam_protos: String,
    lam_fns: String,
    lam_count: usize,
    wrappers: HashSet<String>,
    decls: String,
    /// Tip tanımları: (C adı, tanım, değer olarak içerdiği tiplerin C adları).
    /// Sonda bağımlılık sırasına dizilir (karşılıklı özyinelemeli tipler için).
    defs: Vec<(String, String, Vec<String>)>,
    protos: String,
    helpers: String,
    lits: String,
    consts: String,
    fn_protos: String,
    fns: String,
    emitted: HashSet<Type>,
    lit_map: HashMap<String, String>,
    drop_memo: RefCell<HashMap<Type, bool>>,
    /// döngüsel (kendini değer olarak içeren) enum'lar: yığında, sayaçlı düğüm olarak tutulur
    boxed_memo: RefCell<HashMap<Type, bool>>,
    // fonksiyon başına
    out: String,
    indent: usize,
    scopes: Vec<Scope>,
    /// etiketli döngüler: (etiket, C etiketi, döngünün gövde kapsamının sırası (1'den))
    labels: Vec<(String, String, usize)>,
    /// sıradaki döngünün C etiketi (etiketli döngü üretilirken)
    next_label: Option<String>,
    tmp: usize,
    inout: HashSet<String>,
    cur_ret: Type,
    externs: &'a [crate::sys::ExternSig],
    /// Program görev (thread) kullanıyor mu?
    threads: bool,
    /// Yakalama yapan kapanışlar: (numara, yakalananlar); ortam kopyalama fonksiyonları için.
    lam_caps: Vec<(usize, Vec<(String, Type)>)>,
    deep_emitted: HashSet<Type>,
    task_emitted: HashSet<Type>,
    slot_emitted: HashSet<Type>,
    vtables: &'a [crate::checker::VTable],
    dyn_slots: &'a HashMap<String, Vec<crate::checker::DynSlot>>,
    vt_emitted: HashSet<usize>,
    dyn_code: String,
    /// upper/lower kullanıldı mı (harf tabloları yalnızca o zaman eklenir)
    case_used: bool,
}

/// Üretilen C kodu, ayrıca derlenecek C dosyaları ve bağlanacak kütüphaneler.
pub struct Output {
    pub c: String,
    /// (dosya yolu, içerik, ek bayraklar)
    pub objects: Vec<(String, String, String)>,
    /// Kütüphane adları; platform öneki olabilir ("windows:ws2_32").
    pub libs: Vec<String>,
}

pub fn generate(ch: &Checked) -> String {
    generate_full(ch).c
}

pub fn generate_full(ch: &Checked) -> Output {
    let mut g = Gen {
        env: &ch.env,
        show: &ch.show,
        sigs: ch.fns.iter().map(|f| (f.name.clone(), (f.params.iter().map(|p| p.ty.clone()).collect(), f.ret.clone()))).collect(),
        lam_defs: String::new(),
        lam_protos: String::new(),
        lam_fns: String::new(),
        lam_count: 0,
        wrappers: HashSet::new(),
        decls: String::new(),
        defs: vec![],
        protos: String::new(),
        helpers: String::new(),
        lits: String::new(),
        consts: String::new(),
        fn_protos: String::new(),
        fns: String::new(),
        emitted: HashSet::new(),
        lit_map: HashMap::new(),
        drop_memo: RefCell::new(HashMap::new()),
        boxed_memo: RefCell::new(HashMap::new()),
        out: String::new(),
        indent: 1,
        scopes: vec![],
        labels: vec![],
        next_label: None,
        tmp: 0,
        inout: HashSet::new(),
        cur_ret: Type::Void,
        externs: &ch.externs,
        threads: false,
        lam_caps: vec![],
        deep_emitted: HashSet::new(),
        task_emitted: HashSet::new(),
        slot_emitted: HashSet::new(),
        vtables: &ch.vtables,
        dyn_slots: &ch.dyn_slots,
        vt_emitted: HashSet::new(),
        dyn_code: String::new(),
        case_used: false,
    };
    g.ensure(&Type::Array(Box::new(Type::Str)));
    for k in &ch.consts {
        let ct = g.ctype(&k.ty);
        let v = g.const_val(&k.value);
        writeln!(g.consts, "static {} c_{} = {};", ct, mangle_ident(&k.name), v).unwrap();
    }
    for f in &ch.fns {
        let sig = g.signature(f);
        writeln!(g.fn_protos, "{};", sig).unwrap();
    }
    for f in &ch.fns {
        g.gen_fn(f);
    }
    g.gen_env_clones();
    let main = ch.fns.iter().find(|f| f.name == "main").expect("main yok");
    let main_c = if main.ret == Type::Int {
        "int main(int argc, char **argv) {\n    al_argc = argc;\n    al_argv = argv;\n    int64_t r = f_main();\n    fflush(stdout);\n    return (int)r;\n}\n"
    } else {
        "int main(int argc, char **argv) {\n    al_argc = argc;\n    al_argv = argv;\n    f_main();\n    fflush(stdout);\n    return 0;\n}\n"
    };
    let mut o = String::new();
    o.push_str("/* alang derleyicisi tarafından üretildi */\n");
    let mut seen = HashSet::new();
    let natives: Vec<&Native> = ch.natives.iter().filter(|n| seen.insert((n.kind, n.name.clone()))).collect();
    if !natives.is_empty() || g.threads {
        // Sistem çağrıları POSIX/Windows başlıklarını gerektirir; -std=c11 altında
        // glibc'nin POSIX bildirimlerini açmak için tanım en başta yapılmalıdır.
        o.push_str("#if defined(__linux__) && !defined(_GNU_SOURCE)\n#define _GNU_SOURCE\n#endif\n");
        o.push_str("#ifdef _WIN32\n#ifndef _WIN32_WINNT\n#define _WIN32_WINNT 0x0601\n#endif\n#define WIN32_LEAN_AND_MEAN\n#define NOMINMAX\n#endif\n");
    }
    o.push_str(&crate::i18n::runtime_c(RUNTIME_CORE));
    if g.threads {
        o.push_str(&crate::i18n::runtime_c(RUNTIME_THREAD));
    }
    o.push_str("\n/* ===== tipler ===== */\n");
    o.push_str(&g.decls);
    o.push_str(&order_defs(&g.defs));
    o.push_str("\n/* ===== yardımcı fonksiyon bildirimleri ===== */\n");
    o.push_str(&g.protos);
    o.push('\n');
    o.push_str(&crate::i18n::runtime_c(RUNTIME_STRARR));
    if g.case_used {
        o.push_str(&case_runtime());
    }
    for n in natives.iter().filter(|n| n.kind == NativeKind::Include) {
        writeln!(o, "\n/* ===== {} ===== */", n.name).unwrap();
        o.push_str(&n.content);
        o.push('\n');
    }
    if !ch.externs.is_empty() {
        o.push_str("\n/* ===== C fonksiyonları (extern) ===== */\n");
        for e in &ch.externs {
            o.push_str(&crate::sys::prototype(e));
            o.push('\n');
        }
    }
    o.push_str("\n/* ===== metin sabitleri ===== */\n");
    o.push_str(&g.lits);
    o.push_str(&g.consts);
    o.push_str("\n/* ===== fonksiyon bildirimleri ===== */\n");
    o.push_str(&g.fn_protos);
    o.push_str("\n/* ===== kapanış ortamları ===== */\n");
    o.push_str(&g.lam_defs);
    o.push_str(&g.lam_protos);
    o.push_str("\n/* ===== tip yardımcıları ===== */\n");
    o.push_str(&g.helpers);
    o.push_str("\n/* ===== dyn tabloları ===== */\n");
    o.push_str(&g.dyn_code);
    o.push_str("\n/* ===== program ===== */\n");
    o.push_str(&g.fns);
    o.push_str(&g.lam_fns);
    o.push_str(main_c);
    let objects = natives.iter().filter(|n| n.kind == NativeKind::Object).map(|n| (n.name.clone(), n.content.clone(), n.flags.clone())).collect();
    let mut libs: Vec<String> = natives.iter().filter(|n| n.kind == NativeKind::Lib).map(|n| n.name.clone()).collect();
    if g.threads {
        libs.push("unix:pthread".into());
    }
    Output { c: o, objects, libs }
}

/// Unicode büyük/küçük harf tabloları ve dönüşüm fonksiyonları (derleyicinin Unicode verisinden).
fn case_runtime() -> String {
    let mut o = String::from("\n/* ===== büyük/küçük harf (Unicode) ===== */\n");
    for (name, upper) in [("al_up_tab", true), ("al_lo_tab", false)] {
        let t = crate::case_table(upper);
        writeln!(o, "static const uint32_t {}[{}][2] = {{", name, t.len()).unwrap();
        for ch in t.chunks(8) {
            let row: Vec<String> = ch.iter().map(|(a, b)| format!("{{0x{:X},0x{:X}}}", a, b)).collect();
            writeln!(o, "{},", row.join(",")).unwrap();
        }
        o.push_str("};\n");
    }
    o.push_str(CASE_FNS);
    o
}

const CASE_FNS: &str = r#"static uint32_t al_case_find(const uint32_t (*t)[2], size_t n, uint32_t c) {
    size_t lo = 0, hi = n;
    while (lo < hi) { size_t m = (lo + hi) / 2; if (t[m][0] < c) lo = m + 1; else hi = m; }
    return (lo < n && t[lo][0] == c) ? t[lo][1] : c;
}
/* geçerli bir UTF-8 karakterinin uzunluğu (geçersizse 0) */
static int al_utf8_dec(const unsigned char *p, int64_t n, uint32_t *cp) {
    unsigned char c = p[0];
    if (c < 0x80) { *cp = c; return 1; }
    int len; uint32_t v, min;
    if (c >= 0xC2 && c <= 0xDF) { len = 2; v = c & 0x1F; min = 0x80; }
    else if (c >= 0xE0 && c <= 0xEF) { len = 3; v = c & 0x0F; min = 0x800; }
    else if (c >= 0xF0 && c <= 0xF4) { len = 4; v = c & 0x07; min = 0x10000; }
    else return 0;
    if (n < len) return 0;
    for (int k = 1; k < len; k++) { if ((p[k] & 0xC0) != 0x80) return 0; v = (v << 6) | (p[k] & 0x3F); }
    if (v < min || v > 0x10FFFF || (v >= 0xD800 && v <= 0xDFFF)) return 0;
    *cp = v;
    return len;
}
static AlStr *al_s_case(AlStr *s, const uint32_t (*t)[2], size_t n) {
    AlBuf b = {0};
    const unsigned char *p = (const unsigned char *)s->data;
    int64_t i = 0;
    while (i < s->len) {
        uint32_t cp;
        int l = al_utf8_dec(p + i, s->len - i, &cp);
        if (!l) { al_buf_raw(&b, s->data + i, 1); i++; continue; }
        uint32_t m = al_case_find(t, n, cp);
        char u[4]; int k;
        if (m < 0x80) { u[0] = (char)m; k = 1; }
        else if (m < 0x800) { u[0] = (char)(0xC0 | (m >> 6)); u[1] = (char)(0x80 | (m & 0x3F)); k = 2; }
        else if (m < 0x10000) { u[0] = (char)(0xE0 | (m >> 12)); u[1] = (char)(0x80 | ((m >> 6) & 0x3F)); u[2] = (char)(0x80 | (m & 0x3F)); k = 3; }
        else { u[0] = (char)(0xF0 | (m >> 18)); u[1] = (char)(0x80 | ((m >> 12) & 0x3F)); u[2] = (char)(0x80 | ((m >> 6) & 0x3F)); u[3] = (char)(0x80 | (m & 0x3F)); k = 4; }
        al_buf_raw(&b, u, k);
        i += l;
    }
    return al_buf_finish(&b);
}
static AlStr *al_s_upper(AlStr *s) { return al_s_case(s, al_up_tab, sizeof al_up_tab / sizeof al_up_tab[0]); }
static AlStr *al_s_lower(AlStr *s) { return al_s_case(s, al_lo_tab, sizeof al_lo_tab / sizeof al_lo_tab[0]); }
"#;

/// Tip tanımlarını, değer olarak içerilen tipler önce gelecek şekilde sıralar.
fn order_defs(defs: &[(String, String, Vec<String>)]) -> String {
    let idx: HashMap<&str, usize> = defs.iter().enumerate().map(|(i, d)| (d.0.as_str(), i)).collect();
    let mut state = vec![0u8; defs.len()];
    let mut out = String::new();
    fn visit(i: usize, defs: &[(String, String, Vec<String>)], idx: &HashMap<&str, usize>, state: &mut [u8], out: &mut String) {
        if state[i] != 0 {
            return;
        }
        state[i] = 1;
        for d in &defs[i].2 {
            if let Some(&j) = idx.get(d.as_str()) {
                visit(j, defs, idx, state, out);
            }
        }
        state[i] = 2;
        out.push_str(&defs[i].1);
    }
    for i in 0..defs.len() {
        visit(i, defs, &idx, &mut state, &mut out);
    }
    out
}

const ARRAY_PROTOS: &str = "static $T *al_copy_$M($T *a);
static void al_drop_$M($T *a);
static bool al_eq_$M($T *a, $T *b);
static AlStr *al_str_$M($T *a);
static uint64_t al_hash_$M($T *a);
static int64_t al_$M_len($T *a);
static $E *al_$M_at($T *a, int64_t i);
static $E *al_$M_at_mut($T **pa, int64_t i);
static void al_$M_push($T **pa, $E v);
static $E al_$M_pop($T **pa);
static void al_$M_insert($T **pa, int64_t i, $E v);
static $E al_$M_remove($T **pa, int64_t i);
static $T *al_$M_lit(int64_t n, $E *items);
static $T *al_$M_slice($T *a, int64_t i, int64_t j);
static $T *al_$M_concat($T *a, $T *b);
static int64_t al_$M_index_of($T *a, $E x);
static bool al_$M_contains($T *a, $E x);
static void al_$M_reverse($T **pa);
static void al_$M_clear($T **pa);
";

const ARRAY_BODY: &str = "static $T *al_$M_alloc(int64_t cap) {
    $T *a = malloc(sizeof($T));
    if (!a) al_oom();
    a->rc = 1; a->len = 0; a->cap = cap;
    a->data = cap ? malloc(sizeof($E) * (size_t)cap) : NULL;
    if (cap && !a->data) al_oom();
    return a;
}
static $T *al_copy_$M($T *a) { if (a) a->rc++; return a; }
static void al_drop_$M($T *a) {
    if (a && --a->rc == 0) {
        for (int64_t i = 0; i < a->len; i++) al_$M_edrop(a->data[i]);
        free(a->data);
        free(a);
    }
}
static $T *al_$M_unique($T **pa) {
    $T *a = *pa;
    if (!a) { a = al_$M_alloc(0); *pa = a; return a; }
    if (a->rc == 1) return a;
    $T *n = al_$M_alloc(a->len);
    for (int64_t i = 0; i < a->len; i++) n->data[i] = al_$M_ecopy(a->data[i]);
    n->len = a->len;
    a->rc--;
    *pa = n;
    return n;
}
static void al_$M_grow($T *a, int64_t need) {
    if (need <= a->cap) return;
    int64_t c = a->cap ? a->cap * 2 : 4;
    while (c < need) c *= 2;
    a->data = realloc(a->data, sizeof($E) * (size_t)c);
    if (!a->data) al_oom();
    a->cap = c;
}
static int64_t al_$M_len($T *a) { return a ? a->len : 0; }
static $E *al_$M_at($T *a, int64_t i) {
    int64_t n = al_$M_len(a);
    if (i < 0 || i >= n) al_index_panic(i, n);
    return &a->data[i];
}
static $E *al_$M_at_mut($T **pa, int64_t i) {
    int64_t n = al_$M_len(*pa);
    if (i < 0 || i >= n) al_index_panic(i, n);
    return &al_$M_unique(pa)->data[i];
}
static void al_$M_push($T **pa, $E v) {
    $T *a = al_$M_unique(pa);
    al_$M_grow(a, a->len + 1);
    a->data[a->len++] = v;
}
static $E al_$M_pop($T **pa) {
    if (al_$M_len(*pa) == 0) al_panic(\"boş diziden pop() yapılamaz\");
    $T *a = al_$M_unique(pa);
    return a->data[--a->len];
}
static void al_$M_insert($T **pa, int64_t i, $E v) {
    int64_t n = al_$M_len(*pa);
    if (i < 0 || i > n) al_index_panic(i, n);
    $T *a = al_$M_unique(pa);
    al_$M_grow(a, n + 1);
    memmove(&a->data[i + 1], &a->data[i], sizeof($E) * (size_t)(n - i));
    a->data[i] = v;
    a->len++;
}
static $E al_$M_remove($T **pa, int64_t i) {
    int64_t n = al_$M_len(*pa);
    if (i < 0 || i >= n) al_index_panic(i, n);
    $T *a = al_$M_unique(pa);
    $E v = a->data[i];
    memmove(&a->data[i], &a->data[i + 1], sizeof($E) * (size_t)(n - i - 1));
    a->len--;
    return v;
}
static $T *al_$M_lit(int64_t n, $E *items) {
    if (n == 0) return NULL;
    $T *a = al_$M_alloc(n);
    memcpy(a->data, items, sizeof($E) * (size_t)n);
    a->len = n;
    return a;
}
static $T *al_$M_slice($T *a, int64_t i, int64_t j) {
    int64_t n = al_$M_len(a);
    if (i < 0 || j < i || j > n) al_slice_panic(i, j, n);
    if (i == j) return NULL;
    $T *r = al_$M_alloc(j - i);
    for (int64_t k = i; k < j; k++) r->data[k - i] = al_$M_ecopy(a->data[k]);
    r->len = j - i;
    return r;
}
static $T *al_$M_concat($T *a, $T *b) {
    int64_t n = al_$M_len(a), k = al_$M_len(b);
    if (n + k == 0) return NULL;
    $T *r = al_$M_alloc(n + k);
    for (int64_t i = 0; i < n; i++) r->data[i] = al_$M_ecopy(a->data[i]);
    for (int64_t i = 0; i < k; i++) r->data[n + i] = al_$M_ecopy(b->data[i]);
    r->len = n + k;
    return r;
}
static int64_t al_$M_index_of($T *a, $E x) {
    int64_t n = al_$M_len(a);
    for (int64_t i = 0; i < n; i++) if (al_$M_eeq(a->data[i], x)) return i;
    return -1;
}
static bool al_$M_contains($T *a, $E x) { return al_$M_index_of(a, x) >= 0; }
static void al_$M_reverse($T **pa) {
    if (al_$M_len(*pa) < 2) return;
    $T *a = al_$M_unique(pa);
    for (int64_t i = 0, j = a->len - 1; i < j; i++, j--) { $E t = a->data[i]; a->data[i] = a->data[j]; a->data[j] = t; }
}
static void al_$M_clear($T **pa) { $T *a = *pa; *pa = NULL; al_drop_$M(a); }
static bool al_eq_$M($T *a, $T *b) {
    int64_t n = al_$M_len(a);
    if (n != al_$M_len(b)) return false;
    for (int64_t i = 0; i < n; i++) if (!al_$M_eeq(a->data[i], b->data[i])) return false;
    return true;
}
static uint64_t al_hash_$M($T *a) {
    uint64_t h = 7;
    for (int64_t i = 0; i < al_$M_len(a); i++) h = al_hash_comb(h, al_$M_ehash(a->data[i]));
    return h;
}
static AlStr *al_str_$M($T *a) {
    AlBuf b = {0};
    al_buf_cstr(&b, \"[\");
    for (int64_t i = 0; i < al_$M_len(a); i++) {
        if (i) al_buf_cstr(&b, \", \");
        al_buf_own(&b, al_$M_erepr(a->data[i]));
    }
    al_buf_cstr(&b, \"]\");
    return al_buf_finish(&b);
}
";

impl<'a> Gen<'a> {
    // ---- tipler ----

    /// Değer bileşenleri (struct alanları, varyant yükleri; dizi ve fonksiyon içleri hariç).
    fn components(&self, t: &Type) -> Vec<Type> {
        if let Some(fs) = self.env.struct_fields(t) {
            fs.into_iter().map(|(_, ft)| ft).collect()
        } else if let Some(vs) = self.env.enum_variants(t) {
            vs.into_iter().flat_map(|(_, ts)| ts).collect()
        } else {
            vec![]
        }
    }

    /// Enum bir değer döngüsünün üzerinde mi (kendine değer olarak ulaşıyor mu)? Öyleyse C'de
    /// sayaçlı bir yığın düğümüne işaretçi olarak tutulur (enum yükleri değişmez, paylaşım güvenli).
    fn is_boxed(&self, t: &Type) -> bool {
        if !matches!(t, Type::Named(..)) {
            return false;
        }
        if let Some(&b) = self.boxed_memo.borrow().get(t) {
            return b;
        }
        let r = self.env.enum_variants(t).is_some() && {
            let mut seen: HashSet<Type> = HashSet::new();
            let mut stack = self.components(t);
            let mut found = false;
            while let Some(c) = stack.pop() {
                if !matches!(c, Type::Named(..)) {
                    continue;
                }
                if c == *t {
                    found = true;
                    break;
                }
                if seen.insert(c.clone()) {
                    stack.extend(self.components(&c));
                }
            }
            found
        };
        self.boxed_memo.borrow_mut().insert(t.clone(), r);
        r
    }

    /// Enum alanlarına erişim işleci: kutulu enum'larda `->`.
    fn acc(&self, t: &Type) -> &'static str {
        if self.is_boxed(t) {
            "->"
        } else {
            "."
        }
    }

    fn needs_drop(&self, t: &Type) -> bool {
        match t {
            Type::Str | Type::Array(_) | Type::Fn(..) | Type::Dyn(_) => true,
            Type::Named(..) if self.is_boxed(t) => true,
            Type::Named(..) => {
                if let Some(&b) = self.drop_memo.borrow().get(t) {
                    return b;
                }
                let r = if let Some(fs) = self.env.struct_fields(t) {
                    fs.iter().any(|(_, ft)| self.needs_drop(ft))
                } else if let Some(vs) = self.env.enum_variants(t) {
                    vs.iter().any(|(_, ts)| ts.iter().any(|x| self.needs_drop(x)))
                } else {
                    false
                };
                self.drop_memo.borrow_mut().insert(t.clone(), r);
                r
            }
            _ => false,
        }
    }

    fn ctype(&mut self, t: &Type) -> String {
        self.ensure(t);
        match t {
            Type::Int => "int64_t".into(),
            Type::IntN(w) => w.ctype().into(),
            Type::Float => "double".into(),
            Type::Bool => "bool".into(),
            Type::Str => "AlStr*".into(),
            Type::Void => "void".into(),
            Type::Array(_) => format!("{}*", sname(t)),
            Type::Named(..) if self.is_boxed(t) => format!("{}*", sname(t)),
            Type::Named(..) | Type::Fn(..) | Type::Dyn(_) => sname(t),
            Type::Param(_) | Type::Unknown => unreachable!("somut olmayan tip: {}", t),
        }
    }

    fn copy_expr(&mut self, t: &Type, x: &str) -> String {
        if self.needs_drop(t) {
            self.ensure(t);
            format!("al_copy_{}({})", m(t), x)
        } else {
            x.to_string()
        }
    }

    fn drop_stmt(&mut self, t: &Type, x: &str) -> Option<String> {
        if self.needs_drop(t) {
            self.ensure(t);
            Some(format!("al_drop_{}({});", m(t), x))
        } else {
            None
        }
    }

    fn eq_expr(&mut self, t: &Type, a: &str, b: &str) -> String {
        match t {
            Type::Int | Type::IntN(_) | Type::Float | Type::Bool => format!("({} == {})", a, b),
            _ => {
                self.ensure(t);
                format!("al_eq_{}({}, {})", m(t), a, b)
            }
        }
    }

    /// Değerin hash'i (uint64_t C ifadesi).
    fn hash_expr(&mut self, t: &Type, x: &str) -> String {
        match t {
            Type::Int => format!("al_hash_i({})", x),
            Type::IntN(_) => format!("al_hash_i((int64_t)({}))", x),
            Type::Float => format!("al_hash_f({})", x),
            Type::Bool => format!("al_hash_b({})", x),
            Type::Str => format!("al_hash_s({})", x),
            _ => {
                self.ensure(t);
                format!("al_hash_{}({})", m(t), x)
            }
        }
    }

    /// İç içe gösterim (metinler tırnaklı). `Show` uygulayan tipler kendi `show` metotlarını kullanır.
    fn repr_fn(&mut self, t: &Type) -> String {
        if let Some(k) = self.show.get(t) {
            self.ensure(t);
            return format!("f_{}", mangle_ident(k));
        }
        match t {
            Type::Int => "al_str_i".into(),
            Type::IntN(w) => format!("al_str_{}", w.name()),
            Type::Float => "al_str_f".into(),
            Type::Bool => "al_str_b".into(),
            Type::Str => "al_repr_s".into(),
            _ => {
                self.ensure(t);
                format!("al_str_{}", m(t))
            }
        }
    }

    /// Bir tip için C tanımını ve yardımcı fonksiyonlarını (bir kez) üretir.
    fn ensure(&mut self, t: &Type) {
        if !matches!(t, Type::Array(_) | Type::Named(..) | Type::Fn(..) | Type::Dyn(_)) || !self.emitted.insert(t.clone()) {
            return;
        }
        let sn = sname(t);
        writeln!(self.decls, "typedef struct {0} {0};", sn).unwrap();
        match t {
            Type::Array(e) => self.gen_array(t, e),
            Type::Fn(ps, r) => self.gen_fnty(t, ps, r),
            Type::Dyn(tr) => self.gen_dyn(t, tr),
            _ => {
                if let Some(fields) = self.env.struct_fields(t) {
                    self.gen_struct(t, fields)
                } else if let Some(vs) = self.env.enum_variants(t) {
                    self.gen_enum(t, vs)
                }
            }
        }
    }

    fn gen_array(&mut self, t: &Type, e: &Type) {
        let sn = sname(t);
        let mm = m(t);
        let ce = self.ctype(e);
        self.defs.push((sn.clone(), format!("struct {} {{ int64_t rc, len, cap; {} *data; }};\n", sn, ce), vec![]));
        let sub = |s: &str| crate::i18n::runtime_c(&s.replace("$M", &mm).replace("$T", &sn).replace("$E", &ce));
        let mut protos = sub(ARRAY_PROTOS);
        // eleman yardımcıları
        let ecopy = self.copy_expr(e, "x");
        let edrop = self.drop_stmt(e, "x").unwrap_or_default();
        let eeq = self.eq_expr(e, "a", "b");
        let erepr = self.repr_fn(e);
        let ehash = self.hash_expr(e, "x");
        let mut body = sub(&format!(
            "static inline $E al_$M_ecopy($E x) {{ return {ecopy}; }}\n\
             static inline void al_$M_edrop($E x) {{ (void)x; {edrop} }}\n\
             static inline bool al_$M_eeq($E a, $E b) {{ return {eeq}; }}\n\
             static inline AlStr *al_$M_erepr($E x) {{ return {erepr}(x); }}\n\
             static inline uint64_t al_$M_ehash($E x) {{ return {ehash}; }}\n"
        ));
        body.push_str(&sub(ARRAY_BODY));
        if matches!(e, Type::Int | Type::IntN(_) | Type::Float | Type::Str) {
            let cmp = if *e == Type::Str { "al_cmp_s(a, b)" } else { "(a > b) - (a < b)" };
            protos.push_str(&sub("static void al_$M_sort($T **pa);\n"));
            body.push_str(&sub(&format!(
                "static int al_$M_cmp(const void *x, const void *y) {{ $E a = *($E *)x; $E b = *($E *)y; return {cmp}; }}\n\
                 static void al_$M_sort($T **pa) {{ if (al_$M_len(*pa) < 2) return; $T *a = al_$M_unique(pa); qsort(a->data, (size_t)a->len, sizeof($E), al_$M_cmp); }}\n"
            )));
        }
        if *e == Type::Str {
            protos.push_str(&sub("static AlStr *al_$M_join($T *a, AlStr *sep);\n"));
            body.push_str(&sub(
                "static AlStr *al_$M_join($T *a, AlStr *sep) {\n    AlBuf b = {0};\n    for (int64_t i = 0; i < al_$M_len(a); i++) { if (i) al_buf_str(&b, sep); al_buf_str(&b, a->data[i]); }\n    return al_buf_finish(&b);\n}\n",
            ));
        }
        self.protos.push_str(&protos);
        self.helpers.push_str(&body);
    }

    /// `dyn Trait` tipi: { kutu, tablo } ve trait'e özgü tablo yapısı.
    fn gen_dyn(&mut self, t: &Type, tr: &str) {
        let sn = sname(t);
        let mm = m(t);
        self.defs.push((sn.clone(), format!("struct {} {{ AlFnHdr *b; const AlVtBase *vt; }};\n", sn), vec![]));
        let slots = self.dyn_slots.get(tr).cloned().unwrap_or_default();
        let mut vs = format!("struct AlVt_{} {{ AlVtBase base;", mm);
        for (i, s) in slots.iter().enumerate() {
            let rc = self.ctype(&s.ret);
            let mut ps = vec!["AlFnHdr *".to_string()];
            for p in &s.params {
                ps.push(self.ctype(p));
            }
            write!(vs, " {} (*s{})({});", rc, i, ps.join(", ")).unwrap();
        }
        vs.push_str(" };\n");
        self.defs.push((format!("AlVt_{}", mm), vs, vec![]));
        writeln!(
            self.protos,
            "static {sn} al_copy_{mm}({sn} v);\nstatic void al_drop_{mm}({sn} v);\nstatic bool al_eq_{mm}({sn} a, {sn} b);\nstatic AlStr *al_str_{mm}({sn} v);\nstatic uint64_t al_hash_{mm}({sn} v);"
        )
        .unwrap();
        writeln!(
            self.helpers,
            "static {sn} al_copy_{mm}({sn} v) {{ al_env_retain(v.b); return v; }}\n\
             static void al_drop_{mm}({sn} v) {{ al_env_release(v.b); }}\n\
             static bool al_eq_{mm}({sn} a, {sn} b) {{ return a.vt == b.vt && a.vt->eq(a.b, b.b); }}\n\
             static AlStr *al_str_{mm}({sn} v) {{ return v.vt->repr(v.b); }}\n\
             static uint64_t al_hash_{mm}({sn} v) {{ return v.vt->hash(v.b); }}"
        )
        .unwrap();
    }

    /// Bir somut tipin trait tablosu: kutu yapısı, sarmalayıcılar ve tablo (bir kez).
    fn ensure_vtable(&mut self, i: usize) {
        if !self.vt_emitted.insert(i) {
            return;
        }
        let vt = self.vtables[i].clone();
        let dty = Type::Dyn(vt.tr.clone());
        self.ensure(&dty);
        let dm = m(&dty);
        let tc = self.ctype(&vt.ty);
        let bx = format!("struct AlBox{}", i);
        let mut o = format!("{bx} {{ AlFnHdr h; {tc} v; }};\n");
        let vdrop = self.drop_stmt(&vt.ty, "b->v").unwrap_or_default();
        let vdeep = self.deep_expr(&vt.ty, "s->v");
        let eq = self.eq_expr(&vt.ty, &format!("(({bx} *)a)->v"), &format!("(({bx} *)b)->v"));
        let hash = self.hash_expr(&vt.ty, &format!("(({bx} *)h)->v"));
        let repr = self.repr_fn(&vt.ty);
        write!(
            o,
            "static void al_boxdrop{i}(AlFnHdr *h) {{ {bx} *b = ({bx} *)h; {vdrop} free(b); }}\n\
             static AlFnHdr *al_boxclone{i}(AlFnHdr *h) {{ {bx} *s = ({bx} *)h; {bx} *d = ({bx} *)al_env_alloc(sizeof({bx}), al_boxdrop{i}, al_boxclone{i}); d->v = {vdeep}; return &d->h; }}\n\
             static bool al_vteq{i}(AlFnHdr *a, AlFnHdr *b) {{ return {eq}; }}\n\
             static uint64_t al_vthash{i}(AlFnHdr *h) {{ return {hash}; }}\n\
             static AlStr *al_vtrepr{i}(AlFnHdr *h) {{ return {repr}((({bx} *)h)->v); }}\n"
        )
        .unwrap();
        let slots = self.dyn_slots.get(&vt.tr).cloned().unwrap_or_default();
        let mut names = vec![];
        for (k, (s, key)) in slots.iter().zip(&vt.methods).enumerate() {
            let rc = self.ctype(&s.ret);
            let mut decl = vec!["AlFnHdr *h".to_string()];
            let mut call = vec![format!("(({bx} *)h)->v")];
            for (j, p) in s.params.iter().enumerate() {
                decl.push(format!("{} a{}", self.ctype(p), j));
                call.push(format!("a{}", j));
            }
            let body = format!("f_{}({})", mangle_ident(key), call.join(", "));
            let body = if s.ret == Type::Void { format!("{};", body) } else { format!("return {};", body) };
            writeln!(o, "static {} al_vtm{}_{}({}) {{ {} }}", rc, i, k, decl.join(", "), body).unwrap();
            names.push(format!("al_vtm{}_{}", i, k));
        }
        let mut init = vec![format!("{{ al_vteq{i}, al_vthash{i}, al_vtrepr{i} }}")];
        init.extend(names);
        writeln!(o, "static const struct AlVt_{} al_vt{} = {{ {} }};", dm, i, init.join(", ")).unwrap();
        self.dyn_code.push_str(&o);
    }

    fn gen_fnty(&mut self, t: &Type, ps: &[Type], r: &Type) {
        let sn = sname(t);
        let mm = m(t);
        let rc = self.ctype(r);
        let mut pcs = vec!["AlFnHdr *".to_string()];
        for p in ps {
            pcs.push(self.ctype(p));
        }
        self.defs.push((sn.clone(), format!("struct {} {{ {} (*call)({}); AlFnHdr *env; }};\n", sn, rc, pcs.join(", ")), vec![]));
        writeln!(
            self.protos,
            "static {sn} al_copy_{mm}({sn} v);\nstatic void al_drop_{mm}({sn} v);\nstatic bool al_eq_{mm}({sn} a, {sn} b);\nstatic AlStr *al_str_{mm}({sn} v);\nstatic uint64_t al_hash_{mm}({sn} v);"
        )
        .unwrap();
        writeln!(
            self.helpers,
            "static {sn} al_copy_{mm}({sn} v) {{ al_env_retain(v.env); return v; }}\n\
             static void al_drop_{mm}({sn} v) {{ al_env_release(v.env); }}\n\
             static bool al_eq_{mm}({sn} a, {sn} b) {{ return a.call == b.call && a.env == b.env; }}\n\
             static AlStr *al_str_{mm}({sn} v) {{ (void)v; return al_str_c(\"<fn>\"); }}\n\
             static uint64_t al_hash_{mm}({sn} v) {{ return al_hash_comb((uint64_t)(uintptr_t)v.call, (uint64_t)(uintptr_t)v.env); }}"
        )
        .unwrap();
    }

    fn gen_struct(&mut self, t: &Type, fields: Vec<(String, Type)>) {
        let sn = sname(t);
        let mm = m(t);
        let Type::Named(dn, _) = t else { unreachable!() };
        let dn = print_name(dn);
        let cfields: Vec<(String, String, Type)> = fields
            .iter()
            .map(|(n, ft)| (format!("f_{}", mangle_ident(n)), self.ctype(ft), ft.clone()))
            .collect();
        let mut d = format!("struct {} {{\n", sn);
        if cfields.is_empty() {
            d.push_str("    char _empty;\n");
        }
        for (n, ct, _) in &cfields {
            writeln!(d, "    {} {};", ct, n).unwrap();
        }
        d.push_str("};\n");
        let deps = cfields
            .iter()
            .filter(|(_, _, ft)| matches!(ft, Type::Named(..) | Type::Fn(..)) && !self.is_boxed(ft))
            .map(|(_, _, ft)| sname(ft))
            .collect();
        self.defs.push((sn.clone(), d, deps));

        let nd = self.needs_drop(t);
        let mut body = String::new();
        if nd {
            writeln!(self.protos, "static {sn} al_copy_{mm}({sn} v);\nstatic void al_drop_{mm}({sn} v);").unwrap();
            let mut c = format!("static {sn} al_copy_{mm}({sn} v) {{\n    {sn} r = v;\n");
            let mut dr = format!("static void al_drop_{mm}({sn} v) {{\n");
            for (n, _, ft) in &cfields {
                if self.needs_drop(ft) {
                    let ce = self.copy_expr(ft, &format!("v.{}", n));
                    writeln!(c, "    r.{} = {};", n, ce).unwrap();
                    let ds = self.drop_stmt(ft, &format!("v.{}", n)).unwrap();
                    writeln!(dr, "    {}", ds).unwrap();
                }
            }
            c.push_str("    return r;\n}\n");
            dr.push_str("}\n");
            body.push_str(&c);
            body.push_str(&dr);
        }
        writeln!(
            self.protos,
            "static bool al_eq_{mm}({sn} a, {sn} b);\nstatic AlStr *al_str_{mm}({sn} v);\nstatic uint64_t al_hash_{mm}({sn} v);"
        )
        .unwrap();
        let mut conj = vec![];
        let mut hs = format!("static uint64_t al_hash_{mm}({sn} v) {{\n    (void)v;\n    uint64_t h = 11;\n");
        for (n, _, ft) in &cfields {
            conj.push(self.eq_expr(ft, &format!("a.{}", n), &format!("b.{}", n)));
            let he = self.hash_expr(ft, &format!("v.{}", n));
            writeln!(hs, "    h = al_hash_comb(h, {});", he).unwrap();
        }
        hs.push_str("    return h;\n}\n");
        let map_args = match t {
            Type::Named(raw, ta) if raw == "Map" && ta.len() == 2 => Some(ta.clone()),
            _ => None,
        };
        if let Some(ta) = map_args {
            // Map: eşitlik ve hash sıradan bağımsız (ekleme sırası ve yuva düzeni sayılmaz)
            let (kt, vt) = (&ta[0], &ta[1]);
            let (ka, sa) = (m(&Type::Array(Box::new(kt.clone()))), m(&Type::Array(Box::new(Type::Int))));
            let hk = self.hash_expr(kt, "a.f_keys->data[i]");
            let ek = self.eq_expr(kt, "b.f_keys->data[s - 1]", "a.f_keys->data[i]");
            let ev = self.eq_expr(vt, "a.f_values->data[i]", "b.f_values->data[s - 1]");
            let hk2 = self.hash_expr(kt, "v.f_keys->data[i]");
            let hv2 = self.hash_expr(vt, "v.f_values->data[i]");
            writeln!(
                body,
                "static uint64_t al_hash_{mm}({sn} v) {{\n    int64_t n = al_{ka}_len(v.f_keys);\n    uint64_t h = 17;\n    for (int64_t i = 0; i < n; i++) h += al_hash_comb({hk2}, {hv2});\n    return al_hash_comb(h, (uint64_t)n);\n}}"
            )
            .unwrap();
            writeln!(
                body,
                "static bool al_eq_{mm}({sn} a, {sn} b) {{\n    int64_t n = al_{ka}_len(a.f_keys);\n    if (n != al_{ka}_len(b.f_keys)) return false;\n    int64_t ns = al_{sa}_len(b.f_slots);\n    for (int64_t i = 0; i < n; i++) {{\n        int64_t p = al_hash_out({hk}) % ns;\n        for (;;) {{\n            int64_t s = b.f_slots->data[p];\n            if (s == 0) return false;\n            if (s > 0 && {ek}) {{\n                if (!({ev})) return false;\n                break;\n            }}\n            p = (p + 1) % ns;\n        }}\n    }}\n    return true;\n}}"
            )
            .unwrap();
        } else {
            body.push_str(&hs);
            let conj = if conj.is_empty() { "true".to_string() } else { conj.join(" && ") };
            writeln!(body, "static bool al_eq_{mm}({sn} a, {sn} b) {{ (void)a; (void)b; return {conj}; }}").unwrap();
        }
        let mut s = format!("static AlStr *al_str_{mm}({sn} v) {{\n    (void)v;\n    AlBuf b = {{0}};\n");
        let Type::Named(raw, _) = t else { unreachable!() };
        if tuple_arity(raw).is_some() {
            // tuple: (1, "a")
            s.push_str("    al_buf_cstr(&b, \"(\");\n");
            for (i, (n, _, ft)) in cfields.iter().enumerate() {
                if i > 0 {
                    s.push_str("    al_buf_cstr(&b, \", \");\n");
                }
                let r = self.repr_fn(ft);
                writeln!(s, "    al_buf_own(&b, {}(v.{}));", r, n).unwrap();
            }
            s.push_str("    al_buf_cstr(&b, \")\");\n");
        } else if cfields.is_empty() {
            writeln!(s, "    al_buf_cstr(&b, {});", c_string(&format!("{} {{}}", dn))).unwrap();
        } else {
            writeln!(s, "    al_buf_cstr(&b, {});", c_string(&format!("{} {{ ", dn))).unwrap();
            for (i, ((fname, _), (n, _, ft))) in fields.iter().zip(&cfields).enumerate() {
                let sep = if i == 0 { String::new() } else { ", ".to_string() };
                writeln!(s, "    al_buf_cstr(&b, {});", c_string(&format!("{}{}: ", sep, fname))).unwrap();
                let r = self.repr_fn(ft);
                writeln!(s, "    al_buf_own(&b, {}(v.{}));", r, n).unwrap();
            }
            s.push_str("    al_buf_cstr(&b, \" }\");\n");
        }
        s.push_str("    return al_buf_finish(&b);\n}\n");
        body.push_str(&s);
        self.helpers.push_str(&body);
    }

    fn gen_enum(&mut self, t: &Type, variants: Vec<(String, Vec<Type>)>) {
        let sn = sname(t);
        let mm = m(t);
        let boxed = self.is_boxed(t);
        let ct = if boxed { format!("{}*", sn) } else { sn.clone() };
        let a = self.acc(t);
        let cvars: Vec<(String, String, Vec<(String, Type)>)> = variants
            .iter()
            .map(|(vn, ts)| {
                let fields = ts.iter().map(|ft| (self.ctype(ft), ft.clone())).collect();
                (vn.clone(), format!("v_{}", mangle_ident(vn)), fields)
            })
            .collect();
        let mut d = format!("struct {} {{\n", sn);
        if boxed {
            d.push_str("    int64_t rc;\n");
        }
        d.push_str("    int32_t tag;\n    union {\n");
        for (_, mem, fs) in &cvars {
            if !fs.is_empty() {
                d.push_str("        struct { ");
                for (k, (fct, _)) in fs.iter().enumerate() {
                    write!(d, "{} _{}; ", fct, k).unwrap();
                }
                writeln!(d, "}} {};", mem).unwrap();
            }
        }
        d.push_str("        char _empty;\n    } u;\n};\n");
        let deps = cvars
            .iter()
            .flat_map(|(_, _, fs)| fs.iter())
            .filter(|(_, ft)| matches!(ft, Type::Named(..) | Type::Fn(..)) && !self.is_boxed(ft))
            .map(|(_, ft)| sname(ft))
            .collect();
        self.defs.push((sn.clone(), d, deps));

        let nd = self.needs_drop(t);
        let mut body = String::new();
        if boxed {
            writeln!(
                self.protos,
                "static {ct} al_copy_{mm}({ct} v);\nstatic void al_drop_{mm}({ct} v);\nstatic {ct} al_box_{mm}(struct {sn} v);"
            )
            .unwrap();
            writeln!(body, "static {ct} al_box_{mm}(struct {sn} v) {{ {ct} p = malloc(sizeof *p); if (!p) al_oom(); *p = v; return p; }}").unwrap();
            writeln!(body, "static {ct} al_copy_{mm}({ct} v) {{ v->rc++; return v; }}").unwrap();
            writeln!(body, "static void al_free_{mm}(void *p);").unwrap();
            writeln!(body, "static void al_drop_{mm}({ct} v) {{ if (--v->rc == 0) al_defer_free(v, al_free_{mm}); }}").unwrap();
            let mut dr = format!("static void al_free_{mm}(void *p) {{\n    {ct} v = p;\n    switch (v->tag) {{\n");
            for (i, (_, mem, fs)) in cvars.iter().enumerate() {
                let mut dl = String::new();
                for (k, (_, ft)) in fs.iter().enumerate() {
                    if let Some(ds) = self.drop_stmt(ft, &format!("v->u.{}._{}", mem, k)) {
                        write!(dl, " {}", ds).unwrap();
                    }
                }
                if !dl.is_empty() {
                    writeln!(dr, "    case {}:{} break;", i, dl).unwrap();
                }
            }
            dr.push_str("    default: break;\n    }\n    free(v);\n}\n");
            body.push_str(&dr);
        } else if nd {
            writeln!(self.protos, "static {sn} al_copy_{mm}({sn} v);\nstatic void al_drop_{mm}({sn} v);").unwrap();
            let mut c = format!("static {sn} al_copy_{mm}({sn} v) {{\n    {sn} r = v;\n    switch (v.tag) {{\n");
            let mut dr = format!("static void al_drop_{mm}({sn} v) {{\n    switch (v.tag) {{\n");
            for (i, (_, mem, fs)) in cvars.iter().enumerate() {
                let mut cl = String::new();
                let mut dl = String::new();
                for (k, (_, ft)) in fs.iter().enumerate() {
                    if self.needs_drop(ft) {
                        let x = format!("v.u.{}._{}", mem, k);
                        let ce = self.copy_expr(ft, &x);
                        write!(cl, " r.u.{}._{} = {};", mem, k, ce).unwrap();
                        let ds = self.drop_stmt(ft, &x).unwrap();
                        write!(dl, " {}", ds).unwrap();
                    }
                }
                if !cl.is_empty() {
                    writeln!(c, "    case {}:{} break;", i, cl).unwrap();
                    writeln!(dr, "    case {}:{} break;", i, dl).unwrap();
                }
            }
            c.push_str("    default: break;\n    }\n    return r;\n}\n");
            dr.push_str("    default: break;\n    }\n}\n");
            body.push_str(&c);
            body.push_str(&dr);
        }
        writeln!(
            self.protos,
            "static bool al_eq_{mm}({ct} a, {ct} b);\nstatic AlStr *al_str_{mm}({ct} v);\nstatic uint64_t al_hash_{mm}({ct} v);"
        )
        .unwrap();
        let mut hs = format!("static uint64_t al_hash_{mm}({ct} v) {{\n    uint64_t h = al_hash_i(v{a}tag);\n    switch (v{a}tag) {{\n");
        for (i, (_, mem, fs)) in cvars.iter().enumerate() {
            if fs.is_empty() {
                continue;
            }
            write!(hs, "    case {}:", i).unwrap();
            for (k, (_, ft)) in fs.iter().enumerate() {
                let he = self.hash_expr(ft, &format!("v{a}u.{}._{}", mem, k));
                write!(hs, " h = al_hash_comb(h, {});", he).unwrap();
            }
            hs.push_str(" break;\n");
        }
        hs.push_str("    default: break;\n    }\n    return h;\n}\n");
        body.push_str(&hs);
        let same = if boxed { "    if (a == b) return true;\n" } else { "" };
        let mut e = format!("static bool al_eq_{mm}({ct} a, {ct} b) {{\n{same}    if (a{a}tag != b{a}tag) return false;\n    switch (a{a}tag) {{\n");
        let mut s = format!("static AlStr *al_str_{mm}({ct} v) {{\n    AlBuf b = {{0}};\n    switch (v{a}tag) {{\n");
        for (i, (vn, mem, fs)) in cvars.iter().enumerate() {
            if fs.is_empty() {
                writeln!(s, "    case {}: return al_str_c({});", i, c_string(print_name(vn))).unwrap();
                continue;
            }
            let mut conj = vec![];
            for (k, (_, ft)) in fs.iter().enumerate() {
                conj.push(self.eq_expr(ft, &format!("a{a}u.{}._{}", mem, k), &format!("b{a}u.{}._{}", mem, k)));
            }
            writeln!(e, "    case {}: return {};", i, conj.join(" && ")).unwrap();
            writeln!(s, "    case {}:\n        al_buf_cstr(&b, {});", i, c_string(&format!("{}(", print_name(vn)))).unwrap();
            for (k, (_, ft)) in fs.iter().enumerate() {
                if k > 0 {
                    s.push_str("        al_buf_cstr(&b, \", \");\n");
                }
                let r = self.repr_fn(ft);
                writeln!(s, "        al_buf_own(&b, {}(v{a}u.{}._{}));", r, mem, k).unwrap();
            }
            s.push_str("        al_buf_cstr(&b, \")\");\n        return al_buf_finish(&b);\n");
        }
        e.push_str("    default: return true;\n    }\n}\n");
        s.push_str("    default: return al_str_c(\"?\");\n    }\n}\n");
        body.push_str(&e);
        body.push_str(&s);
        self.helpers.push_str(&body);
    }

    fn lit(&mut self, s: &str) -> String {
        if let Some(n) = self.lit_map.get(s) {
            return n.clone();
        }
        let k = self.lit_map.len();
        let len = s.len();
        writeln!(
            self.lits,
            "static struct {{ int64_t rc; int64_t len; char data[{}]; }} al_lit{} = {{ -1, {}, {} }};",
            len + 1,
            k,
            len,
            c_string(s)
        )
        .unwrap();
        let name = format!("((AlStr*)&al_lit{})", k);
        self.lit_map.insert(s.to_string(), name.clone());
        name
    }

    fn const_val(&mut self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::Int(n) => int_lit(*n),
            ExprKind::Float(f) => fmt_float(*f),
            ExprKind::Bool(b) => b.to_string(),
            ExprKind::Str(s) => self.lit(s),
            ExprKind::Unary(UnOp::Neg, x) => format!("(-{})", self.const_val(x)),
            _ => unreachable!("geçersiz sabit"),
        }
    }

    fn variant_lit(&mut self, ty: &Type, vname: &str, payload: &[String]) -> String {
        let Type::Named(en, _) = ty else { unreachable!() };
        let idx = self.env.variant_index(en, vname);
        let ct = self.ctype(ty);
        if self.is_boxed(ty) {
            let mm = m(ty);
            let sn = sname(ty);
            return if payload.is_empty() {
                format!("al_box_{}((struct {}){{ .rc = 1, .tag = {} }})", mm, sn, idx)
            } else {
                let inits: Vec<String> = payload.iter().enumerate().map(|(k, p)| format!("._{} = {}", k, p)).collect();
                format!("al_box_{}((struct {}){{ .rc = 1, .tag = {}, .u.v_{} = {{ {} }} }})", mm, sn, idx, mangle_ident(vname), inits.join(", "))
            };
        }
        if payload.is_empty() {
            format!("(({}){{ .tag = {} }})", ct, idx)
        } else {
            let inits: Vec<String> = payload.iter().enumerate().map(|(k, p)| format!("._{} = {}", k, p)).collect();
            format!("(({}){{ .tag = {}, .u.v_{} = {{ {} }} }})", ct, idx, mangle_ident(vname), inits.join(", "))
        }
    }

    // ---- fonksiyonlar ----

    fn signature(&mut self, f: &FnDef) -> String {
        let rt = self.ctype(&f.ret);
        let mut ps = vec![];
        for p in &f.params {
            let ct = self.ctype(&p.ty);
            ps.push(if p.inout {
                format!("{} *v_{}", ct, mangle_ident(&p.name))
            } else {
                format!("{} v_{}", ct, mangle_ident(&p.name))
            });
        }
        let ps = if ps.is_empty() { "void".to_string() } else { ps.join(", ") };
        format!("static {} f_{}({})", rt, mangle_ident(&f.name), ps)
    }

    fn gen_fn(&mut self, f: &FnDef) {
        self.out.clear();
        self.indent = 1;
        self.tmp = 0;
        self.cur_ret = f.ret.clone();
        self.inout = f.params.iter().filter(|p| p.inout).map(|p| p.name.clone()).collect();
        self.scopes = vec![Scope::default()];
        for p in &f.params {
            if !p.inout {
                self.line(&format!("(void)v_{};", mangle_ident(&p.name)));
            }
        }
        self.stmts(&f.body);
        if f.ret == Type::Void {
            self.pop_scope();
        } else {
            self.scopes.pop();
            self.line(crate::i18n::pick("al_panic(\"ulaşılamaz kod\");", "al_panic(\"unreachable code\");"));
        }
        let sig = self.signature(f);
        let body = std::mem::take(&mut self.out);
        writeln!(self.fns, "{} {{\n{}}}\n", sig, body).unwrap();
    }

    fn line(&mut self, s: &str) {
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    // ---- kapsamlar ve geçici değerler ----

    fn push_scope(&mut self, is_loop: bool) {
        self.scopes.push(Scope { is_loop, ..Default::default() });
    }

    fn emit_drops(&mut self, list: &[(String, Type)]) {
        for (n, t) in list.iter().rev() {
            if let Some(d) = self.drop_stmt(t, n) {
                self.line(&d);
            }
        }
    }

    fn pop_scope(&mut self) {
        let s = self.scopes.pop().unwrap();
        self.emit_drops(&s.temps);
        self.emit_drops(&s.vars);
    }

    fn flush_temps(&mut self) {
        let temps = std::mem::take(&mut self.scopes.last_mut().unwrap().temps);
        self.emit_drops(&temps);
    }

    /// Kapsamlardan çıkarken (return / break / continue) gereken bırakmalar.
    /// `break 'l` / `continue 'l`: `n`. döngü kapsamına kadar (o dahil) bırakmalar.
    fn emit_drops_to_loop(&mut self, n: usize) {
        let total = self.scopes.iter().filter(|s| s.is_loop).count();
        let mut pass = total + 1 - n;
        let mut all = vec![];
        for s in self.scopes.iter().rev() {
            all.extend(s.temps.iter().rev().cloned());
            all.extend(s.vars.iter().rev().cloned());
            if s.is_loop {
                pass -= 1;
                if pass == 0 {
                    break;
                }
            }
        }
        all.reverse();
        self.emit_drops(&all);
    }

    fn emit_exit_drops(&mut self, to_loop: bool) {
        let mut all = vec![];
        for s in self.scopes.iter().rev() {
            all.extend(s.temps.iter().rev().cloned());
            all.extend(s.vars.iter().rev().cloned());
            if to_loop && s.is_loop {
                break;
            }
        }
        all.reverse();
        self.emit_drops(&all);
    }

    fn unregister(&mut self, name: &str) {
        for s in self.scopes.iter_mut().rev() {
            if let Some(i) = s.temps.iter().position(|(n, _)| n == name) {
                s.temps.remove(i);
                return;
            }
        }
    }

    fn new_tmp(&mut self) -> String {
        self.tmp += 1;
        format!("t{}", self.tmp)
    }

    /// Kayıtlı geçici değişken (bırakılması gerekiyorsa deyim sonunda bırakılır).
    fn temp(&mut self, t: &Type, expr: &str) -> String {
        let n = self.new_tmp();
        let ct = self.ctype(t);
        self.line(&format!("{} {} = {};", ct, n, expr));
        if self.needs_drop(t) {
            self.scopes.last_mut().unwrap().temps.push((n.clone(), t.clone()));
        }
        n
    }

    fn temp_nodrop(&mut self, t: &Type, expr: &str) -> String {
        let n = self.new_tmp();
        let ct = self.ctype(t);
        self.line(&format!("{} {} = {};", ct, n, expr));
        n
    }

    fn owned(&mut self, v: Val, t: &Type) -> String {
        match v {
            Val::Tmp(n) => {
                self.unregister(&n);
                n
            }
            Val::Own(x) => x,
            Val::Bor(x) => self.copy_expr(t, &x),
        }
    }

    fn borrowed(&mut self, v: Val, t: &Type) -> String {
        match v {
            Val::Tmp(n) => n,
            Val::Own(x) => {
                if self.needs_drop(t) {
                    self.temp(t, &x)
                } else {
                    x
                }
            }
            Val::Bor(x) => x,
        }
    }

    /// Değeri şimdi hesaplatıp bir değişkene sabitler (sonraki çağrıların yan etkilerinden korur).
    fn materialize(&mut self, v: Val, t: &Type) -> Val {
        if self.needs_drop(t) {
            match v {
                Val::Tmp(n) => Val::Tmp(n),
                Val::Own(x) => Val::Tmp(self.temp(t, &x)),
                Val::Bor(x) => {
                    let c = self.copy_expr(t, &x);
                    Val::Tmp(self.temp(t, &c))
                }
            }
        } else {
            match v {
                Val::Bor(x) | Val::Own(x) | Val::Tmp(x) => Val::Bor(self.temp_nodrop(t, &x)),
            }
        }
    }

    /// İfadeleri soldan sağa değerlendirir.
    fn gen_seq(&mut self, es: &[&Expr]) -> Vec<Val> {
        let mut out = vec![];
        for (i, e) in es.iter().enumerate() {
            let v = self.gen(e);
            let later = es[i + 1..].iter().any(|x| has_call(x));
            out.push(if later { self.materialize(v, &e.ty) } else { v });
        }
        out
    }

    fn eval_args(&mut self, args: &[Arg]) -> Vec<ArgV> {
        let any_inout = args.iter().any(|a| a.inout);
        let mut vals: Vec<Option<Val>> = vec![];
        for (i, a) in args.iter().enumerate() {
            if a.inout {
                vals.push(None);
                continue;
            }
            let v = self.gen(&a.expr);
            let later = args[i + 1..].iter().any(|b| has_call(&b.expr));
            vals.push(Some(if any_inout || later { self.materialize(v, &a.expr.ty) } else { v }));
        }
        let mut out = vec![];
        for (a, v) in args.iter().zip(vals) {
            out.push(match v {
                Some(v) => ArgV::Val(v),
                None => ArgV::Ref(self.lvalue(&a.expr)),
            });
        }
        out
    }

    fn call_result(&mut self, t: &Type, call: String) -> Val {
        if *t == Type::Void {
            self.line(&format!("{};", call));
            Val::Bor(String::new())
        } else if self.needs_drop(t) {
            Val::Tmp(self.temp(t, &call))
        } else {
            Val::Bor(self.temp_nodrop(t, &call))
        }
    }

    // ---- deyimler ----

    fn stmts(&mut self, b: &[Stmt]) {
        for s in b {
            self.stmt(s);
        }
    }

    fn block(&mut self, b: &[Stmt]) {
        self.indent += 1;
        self.push_scope(false);
        self.stmts(b);
        self.pop_scope();
        self.indent -= 1;
    }

    fn var_name(&mut self, name: &str) -> String {
        if name == "_" {
            self.new_tmp()
        } else {
            format!("v_{}", mangle_ident(name))
        }
    }

    fn stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::Let { name, value, .. } => {
                let v = self.gen(value);
                let o = self.owned(v, &value.ty);
                let ct = self.ctype(&value.ty);
                let vn = self.var_name(name);
                self.line(&format!("{} {} = {};", ct, vn, o));
                self.flush_temps();
                if self.needs_drop(&value.ty) {
                    self.scopes.last_mut().unwrap().vars.push((vn, value.ty.clone()));
                }
            }
            Stmt::Assign { target, op, value, .. } => {
                let tt = target.ty.clone();
                let ct = self.ctype(&tt);
                let v = self.gen(value);
                match op {
                    None => {
                        let nv = self.owned(v, &value.ty);
                        if self.needs_drop(&tt) {
                            let n = self.new_tmp();
                            self.line(&format!("{} {} = {};", ct, n, nv));
                            let lv = self.lvalue(target);
                            let p = self.new_tmp();
                            self.line(&format!("{} *{} = &({});", ct, p, lv));
                            let d = self.drop_stmt(&tt, &format!("*{}", p)).unwrap();
                            self.line(&d);
                            self.line(&format!("*{} = {};", p, n));
                        } else {
                            let n = self.temp_nodrop(&tt, &nv);
                            let lv = self.lvalue(target);
                            self.line(&format!("{} = {};", lv, n));
                        }
                    }
                    Some(op) => {
                        let rv = self.materialize(v, &value.ty);
                        let rv = self.borrowed(rv, &value.ty);
                        let lv = self.lvalue(target);
                        let p = self.new_tmp();
                        self.line(&format!("{} *{} = &({});", ct, p, lv));
                        let res = self.binop_c(*op, &tt, &format!("(*{})", p), &rv);
                        let nv = self.owned(res, &tt);
                        let n = self.new_tmp();
                        self.line(&format!("{} {} = {};", ct, n, nv));
                        if let Some(d) = self.drop_stmt(&tt, &format!("*{}", p)) {
                            self.line(&d);
                        }
                        self.line(&format!("*{} = {};", p, n));
                    }
                }
                self.flush_temps();
            }
            Stmt::Expr(e) => {
                let v = self.gen(e);
                match v {
                    Val::Own(x) => {
                        if let Some(d) = self.drop_stmt(&e.ty, &x) {
                            self.line(&d);
                        } else {
                            self.line(&format!("(void)({});", x));
                        }
                    }
                    Val::Bor(x) if !x.is_empty() => self.line(&format!("(void)({});", x)),
                    _ => {}
                }
                self.flush_temps();
            }
            Stmt::Return { value, .. } => match value {
                Some(e) => {
                    let v = self.gen(e);
                    let o = self.owned(v, &e.ty);
                    let ct = self.ctype(&e.ty);
                    let r = self.new_tmp();
                    self.line(&format!("{} {} = {};", ct, r, o));
                    self.emit_exit_drops(false);
                    self.line(&format!("return {};", r));
                }
                None => {
                    self.emit_exit_drops(false);
                    self.line("return;");
                }
            },
            Stmt::If { cond, then, els } => {
                let c = self.gen(cond);
                let c = self.borrowed(c, &Type::Bool);
                let cn = self.temp_nodrop(&Type::Bool, &c);
                self.flush_temps();
                self.line(&format!("if ({}) {{", cn));
                self.block(then);
                if let Some(e) = els {
                    self.line("} else {");
                    self.block(e);
                }
                self.line("}");
            }
            Stmt::While { cond, body } => {
                let lbl = self.next_label.take();
                self.line("while (1) {");
                self.indent += 1;
                self.push_scope(true);
                let c = self.gen(cond);
                let c = self.borrowed(c, &Type::Bool);
                let cn = self.temp_nodrop(&Type::Bool, &c);
                self.flush_temps();
                self.line(&format!("if (!{}) break;", cn));
                self.stmts(body);
                self.pop_scope();
                if let Some(l) = &lbl {
                    self.line(&format!("{l}_c:;"));
                }
                self.indent -= 1;
                self.line("}");
                if let Some(l) = &lbl {
                    self.line(&format!("{l}_b:;"));
                }
            }
            Stmt::ForRange { var, start, end, body, .. } => {
                let lbl = self.next_label.take();
                let vs = self.gen_seq(&[start, end]);
                let mut it = vs.into_iter();
                let a = it.next().unwrap();
                let a = self.borrowed(a, &Type::Int);
                let b = it.next().unwrap();
                let b = self.borrowed(b, &Type::Int);
                let s = self.temp_nodrop(&Type::Int, &a);
                let e = self.temp_nodrop(&Type::Int, &b);
                self.flush_temps();
                let vn = self.var_name(var);
                self.line(&format!("for (int64_t {vn} = {s}; {vn} < {e}; {vn}++) {{"));
                self.indent += 1;
                self.push_scope(true);
                self.stmts(body);
                self.pop_scope();
                if let Some(l) = &lbl {
                    self.line(&format!("{l}_c:;"));
                }
                self.indent -= 1;
                self.line("}");
                if let Some(l) = &lbl {
                    self.line(&format!("{l}_b:;"));
                }
            }
            Stmt::ForEach { var, iter, body, .. } => {
                let lbl = self.next_label.take();
                let it_ty = iter.ty.clone();
                let Type::Array(elem) = &it_ty else { unreachable!() };
                let v = self.gen(iter);
                let o = self.owned(v, &it_ty);
                let itn = self.temp(&it_ty, &o);
                let n = self.temp_nodrop(&Type::Int, &format!("al_{}_len({})", m(&it_ty), itn));
                let idx = self.new_tmp();
                self.line(&format!("for (int64_t {idx} = 0; {idx} < {n}; {idx}++) {{"));
                self.indent += 1;
                self.push_scope(true);
                let ce = self.ctype(elem);
                let vn = self.var_name(var);
                let cp = self.copy_expr(elem, &format!("{}->data[{}]", itn, idx));
                self.line(&format!("{} {} = {};", ce, vn, cp));
                if self.needs_drop(elem) {
                    self.scopes.last_mut().unwrap().vars.push((vn, (**elem).clone()));
                }
                self.stmts(body);
                self.pop_scope();
                if let Some(l) = &lbl {
                    self.line(&format!("{l}_c:;"));
                }
                self.indent -= 1;
                self.line("}");
                if let Some(l) = &lbl {
                    self.line(&format!("{l}_b:;"));
                }
                self.flush_temps();
            }
            Stmt::Break(_) => {
                self.emit_exit_drops(true);
                self.line("break;");
            }
            Stmt::Continue(_) => {
                self.emit_exit_drops(true);
                self.line("continue;");
            }
            Stmt::Labeled { label, body, .. } => {
                let c = format!("L{}", self.new_tmp());
                let depth = self.scopes.iter().filter(|s| s.is_loop).count() + 1;
                self.labels.push((label.clone(), c.clone(), depth));
                self.next_label = Some(c);
                self.stmt(body);
                self.next_label = None;
                self.labels.pop();
            }
            Stmt::BreakTo(label, _) | Stmt::ContinueTo(label, _) => {
                let (_, c, depth) = self.labels.iter().rev().find(|(l, _, _)| l == label).cloned().expect("denetlenmiş etiket");
                self.emit_drops_to_loop(depth);
                let suffix = if matches!(s, Stmt::BreakTo(..)) { "b" } else { "c" };
                self.line(&format!("goto {c}_{suffix};"));
            }
            Stmt::Match { scrutinee, arms, .. } => self.gen_match(scrutinee, arms, None),
        }
    }

    /// İfade olarak if/match dalı: son ifadenin değeri `r` değişkenine yazılır (kapsamı çağıran açar).
    fn branch_into(&mut self, body: &[Stmt], sink: Option<(&str, &Type)>) {
        let Some((r, ty)) = sink else {
            self.stmts(body);
            return;
        };
        let Some((last, init)) = body.split_last() else { return };
        self.stmts(init);
        match last {
            Stmt::Expr(e) if e.ty == *ty => {
                let v = self.gen(e);
                let o = self.owned(v, ty);
                self.line(&format!("{} = {};", r, o));
                self.flush_temps();
            }
            s => self.stmt(s),
        }
    }

    /// İfade sonucu için değişken; değer dallarda atanır.
    fn result_var(&mut self, ty: &Type) -> Option<String> {
        if *ty == Type::Void {
            return None;
        }
        let r = self.new_tmp();
        let ct = self.ctype(ty);
        self.line(&format!("{} {} = {{0}};", ct, r));
        Some(r)
    }

    fn result_val(&mut self, r: Option<String>, ty: &Type) -> Val {
        match r {
            None => Val::Bor(String::new()),
            Some(r) if self.needs_drop(ty) => {
                self.scopes.last_mut().unwrap().temps.push((r.clone(), ty.clone()));
                Val::Tmp(r)
            }
            Some(r) => Val::Bor(r),
        }
    }

    fn gen_if_expr(&mut self, ty: &Type, cond: &Expr, then: &[Stmt], els: Option<&[Stmt]>) -> Val {
        let r = self.result_var(ty);
        let sink = r.as_deref().map(|r| (r, ty));
        self.push_scope(false);
        let c = self.gen(cond);
        let c = self.borrowed(c, &Type::Bool);
        let cn = self.temp_nodrop(&Type::Bool, &c);
        self.pop_scope();
        self.line(&format!("if ({}) {{", cn));
        self.indent += 1;
        self.push_scope(false);
        self.branch_into(then, sink);
        self.pop_scope();
        self.indent -= 1;
        if let Some(e) = els {
            self.line("} else {");
            self.indent += 1;
            self.push_scope(false);
            self.branch_into(e, sink);
            self.pop_scope();
            self.indent -= 1;
        }
        self.line("}");
        self.result_val(r, ty)
    }

    fn gen_match_expr(&mut self, ty: &Type, scr: &Expr, arms: &[Arm]) -> Val {
        let r = self.result_var(ty);
        let sink = r.as_deref().map(|r| (r, ty));
        self.push_scope(false);
        self.gen_match(scr, arms, sink);
        self.pop_scope();
        self.result_val(r, ty)
    }

    fn gen_match(&mut self, scr: &Expr, arms: &[Arm], sink: Option<(&str, &Type)>) {
        let st = scr.ty.clone();
        let ct = self.ctype(&st);
        let v = self.gen(scr);
        let mexpr = match v {
            Val::Bor(x) if self.needs_drop(&st) => {
                let p = self.new_tmp();
                self.line(&format!("{} *{} = &({});", ct, p, x));
                format!("(*{})", p)
            }
            Val::Bor(x) => self.temp_nodrop(&st, &x),
            Val::Tmp(n) => n,
            Val::Own(x) => self.temp(&st, &x),
        };
        if arms.iter().any(|a| a.guard.is_some()) {
            // korumalı kollar: bağlama koşuldan önce yapılır; koşul tutmazsa sonraki kola geçilir
            let done = self.new_tmp();
            self.line(&format!("bool {} = 0;", done));
            for arm in arms {
                let mut conds = vec![];
                for p in &arm.pats {
                    conds.push(self.pat_cond(p, &mexpr, &st));
                }
                let cond = if conds.iter().any(|c| c == "1") { "1".to_string() } else { conds.join(" || ") };
                self.line(&format!("if (!{} && ({})) {{", done, cond));
                self.indent += 1;
                self.push_scope(false);
                if arm.pats.len() == 1 {
                    self.pat_bind(&arm.pats[0], &mexpr, &st);
                }
                let guarded = if let Some(g) = &arm.guard {
                    let c = self.gen(g);
                    let c = self.borrowed(c, &Type::Bool);
                    let cn = self.temp_nodrop(&Type::Bool, &c);
                    self.flush_temps();
                    self.line(&format!("if ({}) {{", cn));
                    self.indent += 1;
                    true
                } else {
                    false
                };
                self.line(&format!("{} = 1;", done));
                self.branch_into(&arm.body, sink);
                if guarded {
                    self.indent -= 1;
                    self.line("}");
                }
                self.pop_scope();
                self.indent -= 1;
                self.line("}");
            }
            self.flush_temps();
            return;
        }
        for (i, arm) in arms.iter().enumerate() {
            let mut conds = vec![];
            for p in &arm.pats {
                conds.push(self.pat_cond(p, &mexpr, &st));
            }
            let cond = if conds.iter().any(|c| c == "1") { "1".to_string() } else { conds.join(" || ") };
            self.line(&format!("{}if ({}) {{", if i == 0 { "" } else { "} else " }, cond));
            self.indent += 1;
            self.push_scope(false);
            if arm.pats.len() == 1 {
                self.pat_bind(&arm.pats[0], &mexpr, &st);
            }
            self.branch_into(&arm.body, sink);
            self.pop_scope();
            self.indent -= 1;
        }
        if !arms.is_empty() {
            self.line("}");
        }
        self.flush_temps();
    }

    /// Desenin eşleşme koşulu (C ifadesi).
    fn pat_cond(&mut self, p: &Pattern, x: &str, ty: &Type) -> String {
        match &p.kind {
            PatKind::Wildcard | PatKind::Bind(_) => "1".to_string(),
            PatKind::Int(n) => format!("({} == INT64_C({}))", x, n),
            PatKind::Range(a, b) => match ty {
                Type::IntN(w) if !w.signed() => format!("((uint64_t){x} >= UINT64_C({}) && (uint64_t){x} <= UINT64_C({}))", (*a).max(0), (*b).max(0)),
                _ => format!("((int64_t){x} >= {} && (int64_t){x} <= {})", int_lit(*a), int_lit(*b)),
            },
            PatKind::Bool(b) => format!("({} == {})", x, b),
            PatKind::Str(s) => {
                let l = self.lit(s);
                format!("al_eq_s({}, {})", x, l)
            }
            PatKind::Variant { name, subs, idx, .. } => {
                let payload = self.env.enum_variants(ty).unwrap()[*idx].1.clone();
                let a = self.acc(ty);
                let mut cs = vec![format!("({}{a}tag == {})", x, idx)];
                for (k, (sp, t)) in subs.iter().zip(&payload).enumerate() {
                    let c = self.pat_cond(sp, &format!("{}{a}u.v_{}._{}", x, mangle_ident(name), k), t);
                    if c != "1" {
                        cs.push(c);
                    }
                }
                format!("({})", cs.join(" && "))
            }
            PatKind::Tuple(subs) => {
                let fs = self.env.struct_fields(ty).unwrap();
                let mut cs = vec![];
                for (k, (sp, (_, t))) in subs.iter().zip(&fs).enumerate() {
                    let c = self.pat_cond(sp, &format!("{}.f__{}", x, k), t);
                    if c != "1" {
                        cs.push(c);
                    }
                }
                if cs.is_empty() {
                    "1".to_string()
                } else {
                    format!("({})", cs.join(" && "))
                }
            }
            PatKind::Slice { pre, rest, post } => {
                let Type::Array(et) = ty else { unreachable!() };
                let len = format!("al_{}_len({})", m(ty), x);
                let n = pre.len() + post.len();
                let mut cs = vec![if rest.is_some() { format!("({} >= {})", len, n) } else { format!("({} == {})", len, n) }];
                for (i, sp) in pre.iter().enumerate() {
                    let c = self.pat_cond(sp, &format!("{}->data[{}]", x, i), et);
                    if c != "1" {
                        cs.push(c);
                    }
                }
                for (j, sp) in post.iter().enumerate() {
                    let c = self.pat_cond(sp, &format!("{}->data[{} - {}]", x, len, post.len() - j), et);
                    if c != "1" {
                        cs.push(c);
                    }
                }
                if rest.is_some() && n == 0 {
                    "1".to_string()
                } else {
                    format!("({})", cs.join(" && "))
                }
            }
            PatKind::Ident(_) => unreachable!(),
        }
    }

    /// Desendeki değişkenleri (kopyalayarak) tanımlar.
    fn pat_bind(&mut self, p: &Pattern, x: &str, ty: &Type) {
        match &p.kind {
            PatKind::Bind(n) => {
                let ct = self.ctype(ty);
                let vn = self.var_name(n);
                let cp = self.copy_expr(ty, x);
                self.line(&format!("{} {} = {};", ct, vn, cp));
                if self.needs_drop(ty) {
                    self.scopes.last_mut().unwrap().vars.push((vn, ty.clone()));
                }
            }
            PatKind::Variant { name, subs, idx, .. } => {
                let payload = self.env.enum_variants(ty).unwrap()[*idx].1.clone();
                let a = self.acc(ty);
                for (k, (sp, t)) in subs.iter().zip(&payload).enumerate() {
                    self.pat_bind(sp, &format!("{}{a}u.v_{}._{}", x, mangle_ident(name), k), t);
                }
            }
            PatKind::Tuple(subs) => {
                let fs = self.env.struct_fields(ty).unwrap();
                for (k, (sp, (_, t))) in subs.iter().zip(&fs).enumerate() {
                    self.pat_bind(sp, &format!("{}.f__{}", x, k), t);
                }
            }
            PatKind::Slice { pre, rest, post } => {
                let Type::Array(et) = ty else { unreachable!() };
                let len = format!("al_{}_len({})", m(ty), x);
                for (i, sp) in pre.iter().enumerate() {
                    self.pat_bind(sp, &format!("{}->data[{}]", x, i), et);
                }
                for (j, sp) in post.iter().enumerate() {
                    self.pat_bind(sp, &format!("{}->data[{} - {}]", x, len, post.len() - j), et);
                }
                if let Some(Some(n)) = rest {
                    let ct = self.ctype(ty);
                    let vn = self.var_name(n);
                    self.line(&format!("{} {} = al_{}_slice({}, {}, {} - {});", ct, vn, m(ty), x, pre.len(), len, post.len()));
                    self.scopes.last_mut().unwrap().vars.push((vn, ty.clone()));
                }
            }
            _ => {}
        }
    }

    // ---- ifadeler ----

    fn lvalue(&mut self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::Var(n) => {
                if self.inout.contains(n) {
                    format!("(*v_{})", mangle_ident(n))
                } else {
                    format!("v_{}", mangle_ident(n))
                }
            }
            ExprKind::Field(b, f) => format!("{}.f_{}", self.lvalue(b), mangle_ident(f)),
            ExprKind::Index(b, i) => {
                let iv = self.gen(i);
                let iv = self.borrowed(iv, &Type::Int);
                let iv = self.temp_nodrop(&Type::Int, &iv);
                let base = self.lvalue(b);
                format!("(*al_{}_at_mut(&({}), {}))", m(&b.ty), base, iv)
            }
            _ => unreachable!("atanabilir olmayan ifade"),
        }
    }

    fn binop_c(&mut self, op: BinOp, t: &Type, a: &str, b: &str) -> Val {
        use BinOp::*;
        match (t, op) {
            (_, Eq) => Val::Bor(self.eq_expr(t, a, b)),
            (_, Ne) => Val::Bor(format!("(!{})", self.eq_expr(t, a, b))),
            (Type::Int, Add) => Val::Bor(format!("al_add({a}, {b})")),
            (Type::Int, Sub) => Val::Bor(format!("al_sub({a}, {b})")),
            (Type::Int, Mul) => Val::Bor(format!("al_mul({a}, {b})")),
            (Type::Int, Div) => Val::Bor(format!("al_div({a}, {b})")),
            (Type::Int, Mod) => Val::Bor(format!("al_mod({a}, {b})")),
            (Type::Float, Mod) => Val::Bor(format!("fmod({a}, {b})")),
            (Type::IntN(w), Add | Sub | Mul | Div | Mod | Shl | Shr) => {
                let f = match op {
                    Add => "add",
                    Sub => "sub",
                    Mul => "mul",
                    Div => "div",
                    Mod => "mod",
                    Shl => "shl",
                    _ => "shr",
                };
                Val::Bor(format!("al_{f}_{}({a}, {b})", w.name()))
            }
            (Type::IntN(w), BitAnd | BitOr | BitXor) => Val::Bor(format!("(({})({a} {} {b}))", w.ctype(), op.symbol())),
            (Type::IntN(_), _) => Val::Bor(format!("({a} {} {b})", op.symbol())),
            (Type::Int, Shl) => Val::Bor(format!("al_shl({a}, {b})")),
            (Type::Int, Shr) => Val::Bor(format!("al_shr({a}, {b})")),
            (Type::Bool, BitAnd | BitOr | BitXor) => Val::Bor(format!("(bool)({a} {} {b})", op.symbol())),
            (Type::Float, _) | (Type::Int, _) => Val::Bor(format!("({a} {} {b})", op.symbol())),
            (Type::Str, Add) => Val::Own(format!("al_str_concat({a}, {b})")),
            (Type::Str, _) => Val::Bor(format!("(al_cmp_s({a}, {b}) {} 0)", op.symbol())),
            (Type::Array(_), Add) => Val::Own(format!("al_{}_concat({a}, {b})", m(t))),
            (Type::Bool, And) => Val::Bor(format!("({a} && {b})")),
            (Type::Bool, Or) => Val::Bor(format!("({a} || {b})")),
            _ => unreachable!("geçersiz işlem"),
        }
    }

    fn gen(&mut self, e: &Expr) -> Val {
        match &e.kind {
            ExprKind::Int(n) => Val::Bor(int_lit(*n)),
            ExprKind::UInt(n) => Val::Bor(format!("UINT64_C({})", n)),
            ExprKind::Float(f) => Val::Bor(fmt_float(*f)),
            ExprKind::Bool(b) => Val::Bor(b.to_string()),
            ExprKind::Str(s) => Val::Bor(self.lit(s)),
            ExprKind::Interp(parts) => {
                let exprs: Vec<&Expr> = parts
                    .iter()
                    .filter_map(|p| if let Part::Expr(x) = p { Some(x) } else { None })
                    .collect();
                let vals = self.gen_seq(&exprs);
                let mut vi = vals.into_iter();
                let mut pieces = vec![];
                for p in parts {
                    match p {
                        Part::Lit(s) => pieces.push(self.lit(s)),
                        Part::Fmt(..) => unreachable!("biçim belirteci denetleyicide indirgenir"),
                        Part::Expr(x) => {
                            let v = vi.next().unwrap();
                            let b = self.borrowed(v, &x.ty);
                            if x.ty == Type::Str {
                                pieces.push(b);
                            } else {
                                let f = self.repr_fn(&x.ty);
                                let s = self.temp(&Type::Str, &format!("{}({})", f, b));
                                pieces.push(s);
                            }
                        }
                    }
                }
                Val::Own(format!("al_str_join_n({}, (AlStr*[]){{{}}})", pieces.len(), pieces.join(", ")))
            }
            ExprKind::Var(n) => {
                if self.inout.contains(n) {
                    Val::Bor(format!("(*v_{})", mangle_ident(n)))
                } else {
                    Val::Bor(format!("v_{}", mangle_ident(n)))
                }
            }
            ExprKind::Const(n) => Val::Bor(format!("c_{}", mangle_ident(n))),
            ExprKind::Unary(op, x) => {
                let v = self.gen(x);
                let v = self.borrowed(v, &x.ty);
                match (op, &x.ty) {
                    (UnOp::Neg, Type::Int) => Val::Bor(format!("al_neg({})", v)),
                    (UnOp::Neg, Type::IntN(w)) => Val::Bor(format!("al_neg_{}({})", w.name(), v)),
                    (UnOp::Not, Type::IntN(w)) => Val::Bor(format!("(({})~{})", w.ctype(), v)),
                    (UnOp::Neg, _) => Val::Bor(format!("(-{})", v)),
                    (UnOp::Not, Type::Int) => Val::Bor(format!("(~{})", v)),
                    (UnOp::Not, _) => Val::Bor(format!("(!{})", v)),
                }
            }
            ExprKind::Binary(op @ (BinOp::And | BinOp::Or), l, r) => {
                let lv = self.gen(l);
                let lv = self.borrowed(lv, &Type::Bool);
                let t = self.temp_nodrop(&Type::Bool, &lv);
                self.line(&format!("if ({}{}) {{", if *op == BinOp::And { "" } else { "!" }, t));
                self.indent += 1;
                self.push_scope(false);
                let rv = self.gen(r);
                let rv = self.borrowed(rv, &Type::Bool);
                self.line(&format!("{} = {};", t, rv));
                self.pop_scope();
                self.indent -= 1;
                self.line("}");
                Val::Bor(t)
            }
            ExprKind::Binary(op, l, r) => {
                let vs = self.gen_seq(&[l, r]);
                let mut it = vs.into_iter();
                let a = it.next().unwrap();
                let a = self.borrowed(a, &l.ty);
                let b = it.next().unwrap();
                let b = self.borrowed(b, &r.ty);
                self.binop_c(*op, &l.ty, &a, &b)
            }
            ExprKind::Field(base, f) => {
                let bv = self.gen(base);
                let fm = mangle_ident(f);
                match bv {
                    Val::Bor(x) => Val::Bor(format!("({}).f_{}", x, fm)),
                    Val::Tmp(n) => Val::Bor(format!("{}.f_{}", n, fm)),
                    Val::Own(x) => {
                        if self.needs_drop(&base.ty) {
                            let n = self.temp(&base.ty, &x);
                            Val::Bor(format!("{}.f_{}", n, fm))
                        } else {
                            Val::Bor(format!("({}).f_{}", x, fm))
                        }
                    }
                }
            }
            ExprKind::Index(base, idx) => {
                let vs = self.gen_seq(&[base, idx]);
                let mut it = vs.into_iter();
                let a = it.next().unwrap();
                let a = self.borrowed(a, &base.ty);
                let i = it.next().unwrap();
                let i = self.borrowed(i, &Type::Int);
                Val::Bor(format!("(*al_{}_at({}, {}))", m(&base.ty), a, i))
            }
            ExprKind::StructLit(_, fields) => {
                let es: Vec<&Expr> = fields.iter().map(|(_, x, _)| x).collect();
                let vals = self.gen_seq(&es);
                let mut inits = vec![];
                for ((n, x, _), v) in fields.iter().zip(vals) {
                    let o = self.owned(v, &x.ty);
                    inits.push(format!(".f_{} = {}", mangle_ident(n), o));
                }
                let ct = self.ctype(&e.ty);
                Val::Own(if inits.is_empty() {
                    format!("(({}){{0}})", ct)
                } else {
                    format!("(({}){{ {} }})", ct, inits.join(", "))
                })
            }
            ExprKind::ArrayLit(items) => {
                let Type::Array(elem) = &e.ty else { unreachable!() };
                let ce = self.ctype(elem);
                let ct = self.ctype(&e.ty);
                if items.is_empty() {
                    return Val::Own(format!("(({})NULL)", ct));
                }
                let es: Vec<&Expr> = items.iter().collect();
                let vals = self.gen_seq(&es);
                let mut os = vec![];
                for (x, v) in items.iter().zip(vals) {
                    os.push(self.owned(v, &x.ty));
                }
                Val::Own(format!("al_{}_lit({}, ({}[]){{{}}})", m(&e.ty), os.len(), ce, os.join(", ")))
            }
            ExprKind::Try(inner) => self.gen_try(inner),
            ExprKind::ToDyn(x, vt) => {
                let vt = *vt;
                self.ensure_vtable(vt);
                let v = self.gen(x);
                let o = self.owned(v, &x.ty);
                let bx = self.new_tmp();
                self.line(&format!(
                    "struct AlBox{vt} *{bx} = (struct AlBox{vt} *)al_env_alloc(sizeof(struct AlBox{vt}), al_boxdrop{vt}, al_boxclone{vt});"
                ));
                self.line(&format!("{bx}->v = {o};"));
                let dc = self.ctype(&e.ty);
                Val::Own(format!("(({dc}){{ .b = &{bx}->h, .vt = &al_vt{vt}.base }})"))
            }
            ExprKind::If(c, then, els) => self.gen_if_expr(&e.ty, c, then, els.as_deref()),
            ExprKind::Match(x, arms) => self.gen_match_expr(&e.ty, x, arms),
            ExprKind::Lambda(l) => self.gen_lambda(l, &e.ty),
            ExprKind::FnRef(key) => {
                let w = self.fn_wrapper(key);
                let ct = self.ctype(&e.ty);
                Val::Own(format!("(({}){{ .call = {}, .env = NULL }})", ct, w))
            }
            ExprKind::Call { callee, args, .. } => match callee {
                Callee::Value(fe) => {
                    let fv = self.gen(fe);
                    let fv = self.materialize(fv, &fe.ty);
                    let fv = self.borrowed(fv, &fe.ty);
                    let avs = self.eval_args(args);
                    let mut cs = vec![format!("{}.env", fv)];
                    for (a, v) in args.iter().zip(avs) {
                        cs.push(match v {
                            ArgV::Val(v) => self.borrowed(v, &a.expr.ty),
                            ArgV::Ref(lv) => format!("&({})", lv),
                        });
                    }
                    let call = format!("{}.call({})", fv, cs.join(", "));
                    self.call_result(&e.ty, call)
                }
                Callee::Fn(key) => {
                    let avs = self.eval_args(args);
                    let mut cs = vec![];
                    for (a, v) in args.iter().zip(avs) {
                        cs.push(match v {
                            ArgV::Val(v) => self.borrowed(v, &a.expr.ty),
                            ArgV::Ref(lv) => format!("&({})", lv),
                        });
                    }
                    let call = format!("f_{}({})", mangle_ident(key), cs.join(", "));
                    self.call_result(&e.ty, call)
                }
                Callee::Variant(idx) => {
                    let variants = self.env.enum_variants(&e.ty).unwrap();
                    let vname = variants[*idx].0.clone();
                    let es: Vec<&Expr> = args.iter().map(|a| &a.expr).collect();
                    let vals = self.gen_seq(&es);
                    let mut os = vec![];
                    for (x, v) in es.iter().zip(vals) {
                        os.push(self.owned(v, &x.ty));
                    }
                    Val::Own(self.variant_lit(&e.ty, &vname, &os))
                }
                Callee::Builtin(b) => self.gen_builtin(*b, args, &e.ty, e.span.line),
                Callee::DynMethod(slot) => {
                    let dty = args[0].expr.ty.clone();
                    let dm = m(&dty);
                    let avs = self.eval_args(args);
                    let mut cs = vec![];
                    for (a, v) in args.iter().zip(avs) {
                        cs.push(match v {
                            ArgV::Val(v) => self.borrowed(v, &a.expr.ty),
                            ArgV::Ref(lv) => format!("&({})", lv),
                        });
                    }
                    let dc = self.ctype(&dty);
                    let d = self.temp_nodrop(&dty, &cs[0]);
                    let _ = dc;
                    let mut call = vec![format!("{}.b", d)];
                    call.extend(cs[1..].iter().cloned());
                    let c = format!("((const struct AlVt_{} *){}.vt)->s{}({})", dm, d, slot, call.join(", "));
                    self.call_result(&e.ty, c)
                }
                _ => unreachable!("çözümlenmemiş çağrı"),
            },
        }
    }

    fn gen_try(&mut self, inner: &Expr) -> Val {
        let it = inner.ty.clone();
        let Type::Named(fam, args) = &it else { unreachable!() };
        let v = self.gen(inner);
        let tn = match v {
            Val::Tmp(n) => {
                self.unregister(&n);
                n
            }
            Val::Own(x) => self.temp_nodrop(&it, &x),
            Val::Bor(x) => {
                let c = self.copy_expr(&it, &x);
                self.temp_nodrop(&it, &c)
            }
        };
        let ret_ty = self.current_ret();
        let rct = self.ctype(&ret_ty);
        if self.is_boxed(&it) {
            // kutulu Option/Result: yükü kopyala, düğümü bırak
            let (bad, good) = if fam == "Option" { ("None", "Some") } else { ("Err", "Ok") };
            let bad_i = self.env.variant_index(fam, bad);
            self.line(&format!("if ({}->tag == {}) {{", tn, bad_i));
            self.indent += 1;
            let r = self.new_tmp();
            let lit = if fam == "Option" {
                self.variant_lit(&ret_ty, "None", &[])
            } else {
                let c = self.copy_expr(&args[1], &format!("{}->u.v_Err._0", tn));
                self.variant_lit(&ret_ty, "Err", &[c])
            };
            self.line(&format!("{} {} = {};", rct, r, lit));
            let d = self.drop_stmt(&it, &tn).unwrap();
            self.line(&d);
            self.emit_exit_drops(false);
            self.line(&format!("return {};", r));
            self.indent -= 1;
            self.line("}");
            let c = self.copy_expr(&args[0], &format!("{}->u.v_{}._0", tn, good));
            let pv = self.temp_nodrop(&args[0], &c);
            let d = self.drop_stmt(&it, &tn).unwrap();
            self.line(&d);
            return Val::Own(pv);
        }
        if fam == "Option" {
            let none = self.env.variant_index("Option", "None");
            self.line(&format!("if ({}.tag == {}) {{", tn, none));
            self.indent += 1;
            let r = self.new_tmp();
            let lit = self.variant_lit(&ret_ty, "None", &[]);
            self.line(&format!("{} {} = {};", rct, r, lit));
            self.emit_exit_drops(false);
            self.line(&format!("return {};", r));
            self.indent -= 1;
            self.line("}");
            let _ = args;
            Val::Own(format!("{}.u.v_Some._0", tn))
        } else {
            let errv = self.env.variant_index("Result", "Err");
            self.line(&format!("if ({}.tag == {}) {{", tn, errv));
            self.indent += 1;
            let r = self.new_tmp();
            let lit = self.variant_lit(&ret_ty, "Err", &[format!("{}.u.v_Err._0", tn)]);
            self.line(&format!("{} {} = {};", rct, r, lit));
            self.emit_exit_drops(false);
            self.line(&format!("return {};", r));
            self.indent -= 1;
            self.line("}");
            Val::Own(format!("{}.u.v_Ok._0", tn))
        }
    }

    /// Adlı bir fonksiyonu fonksiyon değeri olarak kullanmak için sarmalayıcı.
    fn fn_wrapper(&mut self, key: &str) -> String {
        let w = format!("al_fnw_{}", mangle_ident(key));
        if self.wrappers.insert(key.to_string()) {
            let (ps, r) = self.sigs[key].clone();
            let rc = self.ctype(&r);
            let mut decl = vec!["AlFnHdr *al_h".to_string()];
            let mut names = vec![];
            for (i, p) in ps.iter().enumerate() {
                let ct = self.ctype(p);
                decl.push(format!("{} a{}", ct, i));
                names.push(format!("a{}", i));
            }
            let sig = format!("static {} {}({})", rc, w, decl.join(", "));
            writeln!(self.lam_protos, "{};", sig).unwrap();
            let ret = if r == Type::Void { "" } else { "return " };
            writeln!(self.lam_fns, "{} {{ (void)al_h; {}f_{}({}); }}\n", sig, ret, mangle_ident(key), names.join(", ")).unwrap();
        }
        w
    }

    /// Kapanış: ortam (yakalanan değerlerin kopyaları) + gövde fonksiyonu.
    fn gen_lambda(&mut self, l: &Lambda, fty: &Type) -> Val {
        let id = self.lam_count;
        self.lam_count += 1;
        let ct = self.ctype(fty);
        let env = format!("struct AlEnv{}", id);
        let caps: Vec<(String, Type, String)> =
            l.captures.iter().map(|(n, t)| (n.clone(), t.clone(), self.ctype(t))).collect();
        if !caps.is_empty() {
            let mut d = format!("{} {{ AlFnHdr h;", env);
            for (n, _, c) in &caps {
                write!(d, " {} c_{};", c, mangle_ident(n)).unwrap();
            }
            d.push_str(" };\n");
            writeln!(d, "static void al_envdrop{}(AlFnHdr *al_h);", id).unwrap();
            writeln!(d, "static AlFnHdr *al_envclone{}(AlFnHdr *al_h);", id).unwrap();
            self.lam_caps.push((id, l.captures.clone()));
            self.lam_defs.push_str(&d);
            let mut dr = format!("static void al_envdrop{}(AlFnHdr *al_h) {{\n    {} *al_e = ({} *)al_h;\n", id, env, env);
            for (n, t, _) in &caps {
                if let Some(ds) = self.drop_stmt(t, &format!("al_e->c_{}", mangle_ident(n))) {
                    writeln!(dr, "    {}", ds).unwrap();
                }
            }
            dr.push_str("    free(al_e);\n}\n");
            self.lam_fns.push_str(&dr);
        }
        // gövde fonksiyonu (ayrı bir C fonksiyonu olarak, durum saklanıp geri yüklenerek)
        let rc = self.ctype(&l.ret_ty);
        let mut decl = vec!["AlFnHdr *al_h".to_string()];
        for ((n, _, _), t) in l.params.iter().zip(&l.param_tys) {
            let c = self.ctype(t);
            decl.push(format!("{} v_{}", c, mangle_ident(n)));
        }
        let name = format!("al_lam{}", id);
        let sig = format!("static {} {}({})", rc, name, decl.join(", "));
        writeln!(self.lam_protos, "{};", sig).unwrap();
        let saved_out = std::mem::take(&mut self.out);
        let saved_indent = std::mem::replace(&mut self.indent, 1);
        let saved_scopes = std::mem::replace(&mut self.scopes, vec![Scope::default()]);
        let saved_labels = std::mem::take(&mut self.labels);
        let saved_inout = std::mem::take(&mut self.inout);
        let saved_ret = std::mem::replace(&mut self.cur_ret, l.ret_ty.clone());
        if caps.is_empty() {
            self.line("(void)al_h;");
        } else {
            self.line(&format!("{} *al_e = ({} *)al_h;", env, env));
            for (n, _, c) in &caps {
                let mn = mangle_ident(n);
                self.line(&format!("{} v_{} = al_e->c_{};", c, mn, mn));
                self.line(&format!("(void)v_{};", mn));
            }
        }
        for (n, _, _) in &l.params {
            self.line(&format!("(void)v_{};", mangle_ident(n)));
        }
        self.stmts(&l.body);
        if l.ret_ty == Type::Void {
            self.pop_scope();
        } else {
            self.scopes.pop();
            self.line(crate::i18n::pick("al_panic(\"ulaşılamaz kod\");", "al_panic(\"unreachable code\");"));
        }
        let body = std::mem::replace(&mut self.out, saved_out);
        self.indent = saved_indent;
        self.scopes = saved_scopes;
        self.labels = saved_labels;
        self.inout = saved_inout;
        self.cur_ret = saved_ret;
        writeln!(self.lam_fns, "{} {{\n{}}}\n", sig, body).unwrap();
        // değerin oluşturulması
        if caps.is_empty() {
            return Val::Own(format!("(({}){{ .call = {}, .env = NULL }})", ct, name));
        }
        let t = self.new_tmp();
        self.line(&format!(
            "{} *{} = ({} *)al_env_alloc(sizeof({}), al_envdrop{}, al_envclone{});",
            env, t, env, env, id, id
        ));
        for (n, ty, _) in &caps {
            let src = if self.inout.contains(n) { format!("(*v_{})", mangle_ident(n)) } else { format!("v_{}", mangle_ident(n)) };
            let cp = self.copy_expr(ty, &src);
            self.line(&format!("{}->c_{} = {};", t, mangle_ident(n), cp));
        }
        Val::Tmp(self.temp(fty, &format!("(({}){{ .call = {}, .env = (AlFnHdr *){} }})", ct, name, t)))
    }

    // ---- görevler: derin kopya ----

    /// Hiçbir şeyi paylaşmayan kopya (C ifadesi). Görevlere geçen değerler için.
    fn deep_expr(&mut self, t: &Type, x: &str) -> String {
        if !self.needs_drop(t) {
            return x.to_string();
        }
        if *t == Type::Str {
            return format!("al_deep_s({})", x);
        }
        self.ensure(t);
        self.ensure_deep(t);
        format!("al_deep_{}({})", m(t), x)
    }

    fn ensure_deep(&mut self, t: &Type) {
        if !self.deep_emitted.insert(t.clone()) {
            return;
        }
        let sn = sname(t);
        let mm = m(t);
        let ct = self.ctype(t);
        writeln!(self.protos, "static {ct} al_deep_{mm}({ct} v);").unwrap();
        let mut b = format!("static {ct} al_deep_{mm}({ct} v) {{
");
        match t {
            Type::Array(e) => {
                let d = self.deep_expr(e, "v->data[i]");
                write!(
                    b,
                    "    if (!v) return v;
    {sn} *r = al_{mm}_alloc(v->len);
    for (int64_t i = 0; i < v->len; i++) r->data[i] = {d};
    r->len = v->len;
    return r;
"
                )
                .unwrap();
            }
            Type::Fn(..) => b.push_str("    if (v.env) v.env = v.env->clone(v.env);
    return v;
"),
            Type::Dyn(_) => b.push_str("    v.b = v.b->clone(v.b);\n    return v;\n"),
            _ if self.is_boxed(t) => {
                // kutulu enum: yeni düğüm, yük derin kopyalanır
                write!(b, "    {ct} r = al_box_{mm}(*v);\n    r->rc = 1;\n    switch (v->tag) {{\n").unwrap();
                let vs = self.env.enum_variants(t).unwrap();
                for (i, (vn, ts)) in vs.iter().enumerate() {
                    let mem = format!("v_{}", mangle_ident(vn));
                    let mut body = String::new();
                    for (k, ft) in ts.iter().enumerate() {
                        if self.needs_drop(ft) {
                            let d = self.deep_expr(ft, &format!("v->u.{}._{}", mem, k));
                            write!(body, " r->u.{}._{} = {};", mem, k, d).unwrap();
                        }
                    }
                    if !body.is_empty() {
                        writeln!(b, "    case {}:{} break;", i, body).unwrap();
                    }
                }
                b.push_str("    default: break;\n    }\n    return r;\n");
            }
            _ => {
                b.push_str(&format!("    {ct} r = v;
"));
                if let Some(fs) = self.env.struct_fields(t) {
                    for (n, ft) in fs {
                        if self.needs_drop(&ft) {
                            let f = format!("f_{}", mangle_ident(&n));
                            let d = self.deep_expr(&ft, &format!("v.{}", f));
                            writeln!(b, "    r.{} = {};", f, d).unwrap();
                        }
                    }
                } else if let Some(vs) = self.env.enum_variants(t) {
                    b.push_str("    switch (v.tag) {
");
                    for (i, (vn, ts)) in vs.iter().enumerate() {
                        let mem = format!("v_{}", mangle_ident(vn));
                        let mut body = String::new();
                        for (k, ft) in ts.iter().enumerate() {
                            if self.needs_drop(ft) {
                                let d = self.deep_expr(ft, &format!("v.u.{}._{}", mem, k));
                                write!(body, " r.u.{}._{} = {};", mem, k, d).unwrap();
                            }
                        }
                        if !body.is_empty() {
                            writeln!(b, "    case {}:{} break;", i, body).unwrap();
                        }
                    }
                    b.push_str("    default: break;
    }
");
                }
                b.push_str("    return r;
");
            }
        }
        b.push_str("}
");
        self.helpers.push_str(&b);
    }

    /// Kapanış ortamlarının derin kopyalama fonksiyonları (görevler yoksa hiç çağrılmaz).
    fn gen_env_clones(&mut self) {
        for (id, caps) in std::mem::take(&mut self.lam_caps) {
            let env = format!("struct AlEnv{}", id);
            let mut b = format!("static AlFnHdr *al_envclone{id}(AlFnHdr *al_h) {{
");
            if self.threads {
                write!(b, "    {env} *s = ({env} *)al_h;
    {env} *d = ({env} *)al_env_alloc(sizeof({env}), al_envdrop{id}, al_envclone{id});
").unwrap();
                for (n, t) in &caps {
                    let f = format!("c_{}", mangle_ident(n));
                    let dx = self.deep_expr(t, &format!("s->{}", f));
                    writeln!(b, "    d->{} = {};", f, dx).unwrap();
                }
                b.push_str("    return &d->h;
}
");
            } else {
                b.push_str("    return al_h;
}
");
            }
            self.lam_fns.push_str(&b);
        }
    }

    /// `fn() -> T` görevini çalıştıran thread fonksiyonu ve sonuç bırakıcısı.
    fn ensure_task(&mut self, fty: &Type, r: &Type) -> String {
        let fm = m(fty);
        if self.task_emitted.insert(fty.clone()) {
            let fc = self.ctype(fty);
            let fdrop = self.drop_stmt(fty, "f").unwrap_or_default();
            let mut b = format!("static void *al_task_run_{fm}(void *p) {{
    {fc} f = *({fc} *)p;
    free(p);
");
            if *r == Type::Void {
                write!(b, "    f.call(f.env);
    {fdrop}
    return NULL;
}}
").unwrap();
                writeln!(b, "static void al_task_free_{fm}(void *s) {{ free(s); }}").unwrap();
            } else {
                let rc = self.ctype(r);
                let rdrop = self.drop_stmt(r, &format!("*({} *)s", rc)).unwrap_or_default();
                write!(
                    b,
                    "    {rc} *slot = malloc(sizeof({rc}));
    if (!slot) al_oom();
    *slot = f.call(f.env);
    {fdrop}
    return slot;
}}
"
                )
                .unwrap();
                writeln!(b, "static void al_task_free_{fm}(void *s) {{ {rdrop} free(s); }}").unwrap();
            }
            self.helpers.push_str(&b);
        }
        fm
    }

    /// Kanal yuvası için bırakıcı: `al_slotfree_{m}(p)` yuvadaki değeri ve yuvayı bırakır.
    fn ensure_slot_free(&mut self, t: &Type) -> String {
        let tm = m(t);
        if self.slot_emitted.insert(t.clone()) {
            let tc = self.ctype(t);
            let d = self.drop_stmt(t, &format!("*({} *)s", tc)).unwrap_or_default();
            writeln!(self.helpers, "static void al_slotfree_{tm}(void *s) {{ {d} free(s); }}").unwrap();
        }
        tm
    }

    fn current_ret(&self) -> Type {
        self.cur_ret.clone()
    }

    fn gen_builtin(&mut self, b: Builtin, args: &[Arg], ty: &Type, line: usize) -> Val {
        use Builtin::*;
        let avs = self.eval_args(args);
        let mut a: Vec<String> = vec![];
        for (i, (arg, v)) in args.iter().zip(avs).enumerate() {
            let owned = matches!((b, i), (APush, 1) | (AInsert, 2));
            a.push(match v {
                ArgV::Ref(lv) => format!("&({})", lv),
                ArgV::Val(v) => {
                    if owned {
                        self.owned(v, &arg.expr.ty)
                    } else {
                        self.borrowed(v, &arg.expr.ty)
                    }
                }
            });
        }
        let t0 = args.first().map(|x| x.expr.ty.clone()).unwrap_or(Type::Void);
        let am = if matches!(t0, Type::Array(_)) { m(&t0) } else { String::new() };
        let none = |g: &mut Self| g.variant_lit(ty, "None", &[]);
        match b {
            Print | Write => {
                let nl = b == Print;
                if t0 == Type::Str {
                    self.line(&format!("al_print({}, {});", a[0], nl));
                } else {
                    let f = self.repr_fn(&t0);
                    self.line(&format!("al_print_own({}({}), {});", f, a[0], nl));
                }
                Val::Bor(String::new())
            }
            Repr => {
                let f = self.repr_fn(&t0);
                Val::Own(format!("{}({})", f, a[0]))
            }
            ToStr => {
                if t0 == Type::Str {
                    Val::Own(format!("al_copy_s({})", a[0]))
                } else {
                    let f = self.repr_fn(&t0);
                    Val::Own(format!("{}({})", f, a[0]))
                }
            }
            ToInt => match t0 {
                Type::Int => Val::Bor(a[0].clone()),
                Type::IntN(IntW::U64) => Val::Bor(format!("al_u64_to_i({})", a[0])),
                Type::IntN(_) => Val::Bor(format!("((int64_t)({}))", a[0])),
                _ => Val::Bor(format!("al_to_int({})", a[0])),
            },
            ToW(w) => match t0 {
                Type::IntN(IntW::U64) => Val::Bor(format!("al_u64to_{}({})", w.name(), a[0])),
                _ => Val::Bor(format!("al_to_{}((int64_t)({}))", w.name(), a[0])),
            },
            ToFloat => Val::Bor(format!("((double)({}))", a[0])),
            ParseInt | ParseFloat => {
                let (ct, f) = if b == ParseInt { ("int64_t", "al_parse_int") } else { ("double", "al_parse_float") };
                let n = self.new_tmp();
                self.line(&format!("{} {} = 0;", ct, n));
                let ok = self.temp_nodrop(&Type::Bool, &format!("{}({}, &{})", f, a[0], n));
                let some = self.variant_lit(ty, "Some", &[n]);
                let nn = none(self);
                Val::Own(format!("({} ? {} : {})", ok, some, nn))
            }
            ReadLine => {
                let r = self.temp_nodrop(&Type::Str, "al_read_line()");
                let some = self.variant_lit(ty, "Some", &[r.clone()]);
                let nn = none(self);
                Val::Own(format!("({} ? {} : {})", r, some, nn))
            }
            Args => Val::Own("al_args()".into()),
            ReadFile | WriteFile => {
                let o = self.new_tmp();
                self.line(&format!("AlStr *{} = NULL;", o));
                let (call, okv) = if b == ReadFile {
                    (format!("al_read_file({}, &{})", a[0], o), o.clone())
                } else {
                    (format!("al_write_file({}, {}, &{})", a[0], a[1], o), format!("({})->len", a[1]))
                };
                let ok = self.temp_nodrop(&Type::Bool, &call);
                let okl = self.variant_lit(ty, "Ok", &[okv]);
                let errl = self.variant_lit(ty, "Err", &[o]);
                Val::Own(format!("({} ? {} : {})", ok, okl, errl))
            }
            Panic => {
                self.line(&format!("al_panic_s({});", a[0]));
                Val::Bor(String::new())
            }
            Assert => {
                let msg = if a.len() > 1 { a[1].clone() } else { self.lit(&crate::i18n::t(&format!("assert başarısız (satır {})", line))) };
                self.line(&format!("if (!({})) al_panic_s({});", a[0], msg));
                Val::Bor(String::new())
            }
            Exit => {
                self.line(&format!("fflush(stdout); exit((int)({}));", a[0]));
                Val::Bor(String::new())
            }
            Abs => {
                if t0 == Type::Int {
                    Val::Bor(format!("al_abs_i({})", a[0]))
                } else {
                    Val::Bor(format!("fabs({})", a[0]))
                }
            }
            Sqrt => Val::Bor(format!("sqrt({})", a[0])),
            Floor => Val::Bor(format!("floor({})", a[0])),
            Ceil => Val::Bor(format!("ceil({})", a[0])),
            Round => Val::Bor(format!("round({})", a[0])),
            Math1(i) => Val::Bor(format!("{}({})", MATH1[i as usize].1, a[0])),
            Math2(i) => Val::Bor(format!("{}({}, {})", MATH2[i as usize].1, a[0], a[1])),
            Pow => Val::Bor(format!("pow({}, {})", a[0], a[1])),
            Rand => Val::Bor(self.temp_nodrop(&Type::Int, &format!("al_rand({}, {})", a[0], a[1]))),
            ClockMs => Val::Bor(self.temp_nodrop(&Type::Int, "al_clock_ms()")),
            Hash => {
                let h = self.hash_expr(&t0, &a[0]);
                Val::Bor(format!("al_hash_out({})", h))
            }
            Spawn => {
                self.threads = true;
                let Type::Fn(_, r) = &t0 else { unreachable!() };
                let r = (**r).clone();
                let fm = self.ensure_task(&t0, &r);
                let fc = self.ctype(&t0);
                let d = self.deep_expr(&t0, &a[0]);
                let p = self.new_tmp();
                self.line(&format!("{fc} *{p} = malloc(sizeof({fc})); if (!{p}) al_oom(); *{p} = {d};"));
                let id = self.temp_nodrop(&Type::Int, &format!("al_task_spawn(al_task_run_{fm}, {p}, al_task_free_{fm})"));
                let tc = self.ctype(ty);
                Val::Own(format!("(({tc}){{ .f_id = {id} }})"))
            }
            TaskJoin => {
                self.threads = true;
                let sl = self.new_tmp();
                self.line(&format!("void *{} = al_task_join(({}).f_id);", sl, a[0]));
                if *ty == Type::Void {
                    Val::Bor(String::new())
                } else {
                    let rc = self.ctype(ty);
                    let rv = self.temp(ty, &format!("*({} *){}", rc, sl));
                    self.line(&format!("free({});", sl));
                    if self.needs_drop(ty) {
                        Val::Tmp(rv)
                    } else {
                        Val::Bor(rv)
                    }
                }
            }
            TaskDetach => {
                self.threads = true;
                self.line(&format!("al_task_detach(({}).f_id);", a[0]));
                Val::Bor(String::new())
            }
            CpuCount => {
                self.threads = true;
                Val::Bor(self.temp_nodrop(&Type::Int, "al_cpu_count()"))
            }
            ChanNew => {
                self.threads = true;
                Val::Bor(self.temp_nodrop(&Type::Int, "al_chan_new()"))
            }
            ChanSend => {
                self.threads = true;
                let Type::Named(_, ta) = &t0 else { unreachable!() };
                let et = ta[0].clone();
                let ec = self.ctype(&et);
                let fm = self.ensure_slot_free(&et);
                let d = self.deep_expr(&et, &a[1]);
                let p = self.new_tmp();
                self.line(&format!("{ec} *{p} = malloc(sizeof({ec})); if (!{p}) al_oom(); *{p} = {d};"));
                self.line(&format!("al_chan_send(({}).f_id, {p}, al_slotfree_{fm});", a[0]));
                Val::Bor(String::new())
            }
            IntArith(k) => {
                let ct = self.ctype(&t0);
                let op = ["add", "sub", "mul"][(k % 3) as usize];
                if k < 3 {
                    let sym = ["+", "-", "*"][k as usize];
                    Val::Bor(format!("(({ct})((uint64_t)({}) {sym} (uint64_t)({})))", a[0], a[1]))
                } else {
                    let r = self.new_tmp();
                    let o = self.new_tmp();
                    self.line(&format!("{ct} {r}; bool {o} = __builtin_{op}_overflow({}, {}, &{r});", a[0], a[1]));
                    let some = self.variant_lit(ty, "Some", &[r.clone()]);
                    let none = self.variant_lit(ty, "None", &[]);
                    self.call_result(ty, format!("{o} ? {none} : {some}"))
                }
            }
            ChanRecv | ChanTryRecv => {
                self.threads = true;
                let Type::Named(_, ta) = &t0 else { unreachable!() };
                let et = ta[0].clone();
                let ec = self.ctype(&et);
                let sl = self.new_tmp();
                let wait = if b == ChanRecv { "true" } else { "false" };
                self.line(&format!("void *{sl} = al_chan_recv(({}).f_id, {wait});", a[0]));
                let some = self.variant_lit(ty, "Some", &[format!("*({ec} *){sl}")]);
                let none = self.variant_lit(ty, "None", &[]);
                let v = self.call_result(ty, format!("{sl} ? {some} : {none}"));
                self.line(&format!("free({sl});"));
                v
            }
            ChanClose => {
                self.threads = true;
                self.line(&format!("al_chan_close(({}).f_id);", a[0]));
                Val::Bor(String::new())
            }
            Extern(i) => {
                let sig = &self.externs[i as usize];
                let name = sig.name.clone();
                let ret = sig.ret.clone();
                let call = |extra: &[String]| format!("{}({})", name, a.iter().chain(extra).cloned().collect::<Vec<_>>().join(", "));
                match crate::sys::result_ok_type(&ret).cloned() {
                    Some(okt) => {
                        let (ct, init) = match okt {
                            Type::Int => ("int64_t", "0"),
                            Type::Float => ("double", "0"),
                            Type::Bool => ("bool", "false"),
                            _ => ("AlStr *", "NULL"),
                        };
                        let o = self.new_tmp();
                        let e = self.new_tmp();
                        self.line(&format!("{} {} = {}; AlStr *{} = NULL;", ct, o, init, e));
                        let ok = self.temp_nodrop(&Type::Bool, &call(&[format!("&{}", o), format!("&{}", e)]));
                        let okl = self.variant_lit(ty, "Ok", &[o]);
                        let errl = self.variant_lit(ty, "Err", &[e]);
                        Val::Own(format!("({} ? {} : {})", ok, okl, errl))
                    }
                    None => match ret {
                        Type::Void => {
                            self.line(&format!("{};", call(&[])));
                            Val::Bor(String::new())
                        }
                        Type::Str => Val::Own(call(&[])),
                        t => Val::Bor(self.temp_nodrop(&t, &call(&[]))),
                    },
                }
            }
            SLen => Val::Bor(format!("({})->len", a[0])),
            SSubstr => Val::Own(format!("al_s_substr({}, {}, {})", a[0], a[1], a[2])),
            SContains => Val::Bor(format!("al_s_contains({}, {})", a[0], a[1])),
            SStartsWith => Val::Bor(format!("al_s_starts_with({}, {})", a[0], a[1])),
            SEndsWith => Val::Bor(format!("al_s_ends_with({}, {})", a[0], a[1])),
            SFind | AIndexOf => {
                let call = if b == SFind {
                    format!("al_s_find({}, {})", a[0], a[1])
                } else {
                    format!("al_{}_index_of({}, {})", am, a[0], a[1])
                };
                let n = self.temp_nodrop(&Type::Int, &call);
                let some = self.variant_lit(ty, "Some", &[n.clone()]);
                let nn = none(self);
                Val::Own(format!("({} >= 0 ? {} : {})", n, some, nn))
            }
            SSplit => Val::Own(format!("al_s_split({}, {})", a[0], a[1])),
            STrim => Val::Own(format!("al_s_trim({})", a[0])),
            SUpper => {
                self.case_used = true;
                Val::Own(format!("al_s_upper({})", a[0]))
            }
            SLower => {
                self.case_used = true;
                Val::Own(format!("al_s_lower({})", a[0]))
            }
            SReplace => Val::Own(format!("al_s_replace({}, {}, {})", a[0], a[1], a[2])),
            SRepeat => Val::Own(format!("al_s_repeat({}, {})", a[0], a[1])),
            SChars => Val::Own(format!("al_s_chars({})", a[0])),
            SByte => Val::Bor(self.temp_nodrop(&Type::Int, &format!("al_s_byte({}, {})", a[0], a[1]))),
            Chr => Val::Own(format!("al_chr({})", a[0])),
            FromByte => Val::Own(format!("al_from_byte({})", a[0])),
            ALen => Val::Bor(format!("al_{}_len({})", am, a[0])),
            APush => {
                self.line(&format!("al_{}_push({}, {});", am, a[0], a[1]));
                Val::Bor(String::new())
            }
            APop => self.call_result(ty, format!("al_{}_pop({})", am, a[0])),
            AInsert => {
                self.line(&format!("al_{}_insert({}, {}, {});", am, a[0], a[1], a[2]));
                Val::Bor(String::new())
            }
            ARemove => self.call_result(ty, format!("al_{}_remove({}, {})", am, a[0], a[1])),
            ASlice => Val::Own(format!("al_{}_slice({}, {}, {})", am, a[0], a[1], a[2])),
            AContains => Val::Bor(format!("al_{}_contains({}, {})", am, a[0], a[1])),
            AReverse | ASort | AClear => {
                let f = match b {
                    AReverse => "reverse",
                    ASort => "sort",
                    _ => "clear",
                };
                self.line(&format!("al_{}_{}({});", am, f, a[0]));
                Val::Bor(String::new())
            }
            AJoin => Val::Own(format!("al_{}_join({}, {})", am, a[0], a[1])),
        }
    }
}

/// Tamsayı sabiti (`INT64_MIN` C'de sabit olarak yazılamaz).
fn int_lit(n: i64) -> String {
    if n == i64::MIN {
        "INT64_MIN".into()
    } else {
        format!("INT64_C({})", n)
    }
}
