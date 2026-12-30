//! Anlamsal denetim: tipler, generic örnekleme, değiştirilebilirlik, match kapsayıcılığı
//! ve dışlayıcılık kuralı.
//!
//! alang'ın güvenlik modeli:
//!  * Her değer bağımsızdır (değer semantiği): atama ve parametre geçirme mantıksal olarak kopyalar.
//!    Diziler ve metinler referans sayımı + copy-on-write ile ucuza kopyalanır.
//!  * Referanslar saklanamaz; yalnızca `inout` parametreleri çağrı süresince
//!    çağıranın değişkenine erişir. Bu yüzden lifetime gerekmez.
//!  * Dışlayıcılık kuralı: aynı değişken bir çağrıya birden fazla kez inout
//!    geçirilemez, böylece takma ad (aliasing) oluşmaz.
//!
//! Generic fonksiyonlar şablon gibi davranır: her somut tip kombinasyonu için ayrı
//! bir örnek (instance) oluşturulur ve gövde o tiplerle denetlenir.

use crate::ast::*;
use crate::error::{Error, Span};
use crate::types::*;
use std::collections::{HashMap, HashSet};

pub struct Checked {
    pub env: TypeEnv,
    /// Denetlenmiş, somutlaştırılmış fonksiyonlar. `name` örnek anahtarıdır (örn. `max<int>`).
    pub fns: Vec<FnDef>,
    pub consts: Vec<ConstDef>,
    /// `Show` trait'ini uygulayan tipler ve `show` metotlarının örnek anahtarları.
    pub show: HashMap<Type, String>,
    /// `extern fn` bildirimleri (`Builtin::Extern` indeksleri).
    pub externs: Vec<crate::sys::ExternSig>,
    /// Programla birlikte derlenecek C dosyaları ve kütüphaneler.
    pub natives: Vec<Native>,
    /// `dyn Trait` değerlerinin metot tabloları.
    pub vtables: Vec<VTable>,
    /// Her trait için `dyn` üzerinden çağrılabilen metotlar (vtable sırası).
    pub dyn_slots: HashMap<String, Vec<DynSlot>>,
    /// Uyarılar (kullanılmayan değişkenler); derlemeyi durdurmaz.
    pub warnings: Vec<Error>,
}

/// Bir somut tipin bir trait için metot tablosu.
#[derive(Debug, Clone)]
pub struct VTable {
    pub tr: String,
    pub ty: Type,
    /// `dyn_slots[tr]` sırasıyla metot örnek anahtarları
    pub methods: Vec<String>,
}

/// `dyn` üzerinden çağrılabilen bir metot: `self` dışındaki parametreler ve dönüş tipi.
#[derive(Debug, Clone)]
pub struct DynSlot {
    pub name: String,
    /// Metodun geldiği trait
    pub tr: String,
    pub params: Vec<Type>,
    pub ret: Type,
}

/// Bir trait'in bilgileri.
struct TraitInfo {
    /// Ayrıştırıcıdan geldiği gibi (varsayılan gövdeler kopyalanırken kullanılır).
    raw: Vec<(FnDef, bool)>,
    supers: Vec<String>,
    span: Span,
}

/// `impl Trait for Tip` kaydı.
struct ImplRec {
    tparams: Vec<String>,
    bounds: Vec<(String, Vec<String>)>,
    self_ty: Type,
    head: String,
}

/// Denetlenmekte olan kapanış.
struct LamFrame {
    base: usize,
    captures: Vec<(String, Type)>,
}

/// Bir desenin kapsadığı durum (match kapsayıcılık denetimi için).
enum Cov {
    All,
    Variant(usize),
    Bool(bool),
    Partial,
}

struct VarInfo {
    ty: Type,
    mutable: bool,
    /// Tanımlandığı yer (dil sunucusunun "tanıma git" özelliği için).
    def: Span,
}

/// Kaynakta bir adın geçtiği yer: üzerine gelindiğinde gösterilecek bilgi ve tanımın yeri.
/// Dil sunucusu (`alang lsp`) kullanır.
#[derive(Debug, Clone)]
pub struct Sym {
    pub span: Span,
    pub hover: String,
    pub def: Option<Span>,
}

type R<T> = Result<T, Error>;

fn err<T>(msg: impl Into<String>, span: Span) -> R<T> {
    Err(Error::new(msg, span))
}

fn mismatch(expected: &Type, found: &Type, span: Span) -> Error {
    let mut msg = format!("tip uyuşmazlığı: '{}' bekleniyordu, '{}' bulundu", expected, found);
    if matches!((expected, found), (Type::Int, Type::Float) | (Type::Float, Type::Int)) {
        msg.push_str(" (dönüştürmek için to_int / to_float kullanın)");
    }
    msg.push_str(&int_hint(expected, found));
    Error::new(msg, span)
}

/// Farklı tamsayı tipleri karıştırıldığında dönüşüm önerisi.
fn int_hint(a: &Type, b: &Type) -> String {
    let conv = |t: &Type| match t {
        Type::IntN(w) => Some(format!("{}(x)", w.name())),
        Type::Int => Some("to_int(x)".to_string()),
        _ => None,
    };
    match (a, b) {
        (Type::Int | Type::IntN(_), Type::Int | Type::IntN(_)) if a != b => {
            format!(" (dönüştürmek için {} kullanın)", conv(a).unwrap())
        }
        _ => String::new(),
    }
}

fn opt(t: Type) -> Type {
    Type::Named("Option".into(), vec![t])
}

fn result(t: Type, e: Type) -> Type {
    Type::Named("Result".into(), vec![t, e])
}

pub fn builtin_fn(name: &str) -> Option<Builtin> {
    use Builtin::*;
    Some(match name {
        "print" => Print,
        "write" => Write,
        "to_str" => ToStr,
        "repr" => Repr,
        "to_int" => ToInt,
        w if IntW::from_name(w).is_some() => ToW(IntW::from_name(w).unwrap()),
        "to_float" => ToFloat,
        "parse_int" => ParseInt,
        "parse_float" => ParseFloat,
        "read_line" => ReadLine,
        "args" => Args,
        "read_file" => ReadFile,
        "write_file" => WriteFile,
        "panic" => Panic,
        "assert" => Assert,
        "exit" => Exit,
        "abs" => Abs,
        "sqrt" => Sqrt,
        "pow" => Pow,
        "floor" => Floor,
        "ceil" => Ceil,
        "round" => Round,
        m if MATH1.iter().any(|(n, _)| *n == m) => Math1(MATH1.iter().position(|(n, _)| *n == m).unwrap() as u8),
        m if MATH2.iter().any(|(n, _)| *n == m) => Math2(MATH2.iter().position(|(n, _)| *n == m).unwrap() as u8),
        "rand" => Rand,
        "clock_ms" => ClockMs,
        "hash" => Hash,
        "chr" => Chr,
        "from_byte" => FromByte,
        "spawn" => Spawn,
        "cpu_count" => CpuCount,
        "__chan_new" => ChanNew,
        _ => return None,
    })
}

fn builtin_method(recv: &Type, name: &str) -> Option<Builtin> {
    use Builtin::*;
    Some(match (recv, name) {
        (Type::Int | Type::IntN(_), "wrapping_add") => IntArith(0),
        (Type::Int | Type::IntN(_), "wrapping_sub") => IntArith(1),
        (Type::Int | Type::IntN(_), "wrapping_mul") => IntArith(2),
        (Type::Int | Type::IntN(_), "checked_add") => IntArith(3),
        (Type::Int | Type::IntN(_), "checked_sub") => IntArith(4),
        (Type::Int | Type::IntN(_), "checked_mul") => IntArith(5),
        (Type::Str, "len") => SLen,
        (Type::Str, "substr") => SSubstr,
        (Type::Str, "contains") => SContains,
        (Type::Str, "starts_with") => SStartsWith,
        (Type::Str, "ends_with") => SEndsWith,
        (Type::Str, "find") => SFind,
        (Type::Str, "split") => SSplit,
        (Type::Str, "trim") => STrim,
        (Type::Str, "upper") => SUpper,
        (Type::Str, "lower") => SLower,
        (Type::Str, "replace") => SReplace,
        (Type::Str, "repeat") => SRepeat,
        (Type::Str, "chars") => SChars,
        (Type::Str, "byte") => SByte,
        (Type::Named(n, _), "join") if n == "Task" => TaskJoin,
        (Type::Named(n, _), "detach") if n == "Task" => TaskDetach,
        (Type::Named(n, _), "send") if n == "Chan" => ChanSend,
        (Type::Named(n, _), "recv") if n == "Chan" => ChanRecv,
        (Type::Named(n, _), "try_recv") if n == "Chan" => ChanTryRecv,
        (Type::Named(n, _), "close") if n == "Chan" => ChanClose,
        (Type::Array(_), "len") => ALen,
        (Type::Array(_), "push") => APush,
        (Type::Array(_), "pop") => APop,
        (Type::Array(_), "insert") => AInsert,
        (Type::Array(_), "remove") => ARemove,
        (Type::Array(_), "slice") => ASlice,
        (Type::Array(_), "contains") => AContains,
        (Type::Array(_), "index_of") => AIndexOf,
        (Type::Array(_), "reverse") => AReverse,
        (Type::Array(_), "sort") => ASort,
        (Type::Array(_), "join") => AJoin,
        (Type::Array(_), "clear") => AClear,
        _ => return None,
    })
}

/// Alıcıyı yerinde değiştiren yerleşik metotlar.
fn mutates(b: Builtin) -> bool {
    use Builtin::*;
    matches!(b, APush | APop | AInsert | ARemove | AReverse | ASort | AClear)
}

struct Checker {
    env: TypeEnv,
    arity: HashMap<String, usize>,
    fns: HashMap<String, FnDef>,
    consts: HashMap<String, Type>,
    instances: HashSet<String>,
    queue: Vec<(String, String, Vec<Type>)>,
    done: Vec<FnDef>,
    errors: Vec<Error>,
    finite_ok: HashSet<Type>,
    traits: HashMap<String, TraitInfo>,
    /// Trait metot imzaları (`Show::show`); tip parametresi `Self`'tir.
    trait_sigs: HashMap<String, FnDef>,
    impls: HashMap<String, Vec<ImplRec>>,
    /// generic trait örneklerinin adları (metot adlarındaki `@n` buna göredir)
    inst_names: Vec<String>,
    /// `Tip::metot` → generic trait örneklerinden gelen `Tip::metot@n` adayları
    overloads: HashMap<String, Vec<String>>,
    failed_templates: HashSet<String>,
    // fonksiyon başına durum
    scopes: Vec<HashMap<String, VarInfo>>,
    ret: Type,
    loops: usize,
    /// açık etiketli döngüler (iç içe)
    labels: Vec<String>,
    /// Generic gövdeyi tip parametreleri soyut haldeyken denetliyor muyuz?
    abstract_mode: bool,
    /// Katı parametre adı (`T'`) -> sınırları.
    cur_bounds: HashMap<String, Vec<String>>,
    /// Kaynak tip parametresi adı -> o anki tipi (`T::m()` çağrıları için).
    cur_map: HashMap<String, Type>,
    lambdas: Vec<LamFrame>,
    /// kullanılmayan değişken uyarıları için: tanımlanan yerel değişkenler ve kullanılanların tanım yerleri
    locals: Vec<(String, Span)>,
    used: HashSet<Span>,
    /// Sembol kaydı açık mı (yalnızca dil sunucusu açar)?
    index: bool,
    syms: Vec<Sym>,
    /// Tanım yerleri: `type:Ad`, `field:Ad.alan`, `variant:Ad.V`, `const:AD`, `trait:Ad`.
    item_spans: HashMap<String, Span>,
    externs: Vec<crate::sys::ExternSig>,
    extern_idx: HashMap<String, u16>,
    trait_names: HashSet<String>,
    /// şablondan üretilmiş impl'lerin metotları (doğrudan çağrılarda şablonun kendi metodu kullanılır)
    derived: HashSet<String>,
    trait_templates: Vec<String>,
    /// generic trait örneği → (trait, argümanlar); açık örneklerin argümanlarında `T'` tip parametreleri vardır
    inst_info: HashMap<String, (String, Vec<Type>)>,
    /// şablon impl'ler: (trait, argümanlar, tip)
    tmpl_info: Vec<(String, Vec<Type>, Type)>,
    vtables: Vec<VTable>,
    vt_index: HashMap<(String, Type), usize>,
    /// `pub` olmayan tanımlar → tanımlandıkları dosya
    private: HashMap<String, usize>,
    /// `pub` olmayan alanlar: (struct, alan) → struct'ın dosyası
    private_fields: HashMap<(String, String), usize>,
    /// Trait'in varsayılan gövdesinden kopyalanan metotlar (gövdeleri trait'in dosyasından gelir;
    /// `Self` başka dosyanın özel tipi olabilir, bu yüzden görünürlük denetlenmez)
    defaults: HashSet<String>,
    vis_off: bool,
    /// trait uygulamalarının metotları → trait (özel bir trait'in metotları da dışarıdan çağrılamaz)
    trait_of: HashMap<String, String>,
}

/// Mesajdaki iç modül adlarını (`geo.Nokta`) kullanıcının yazdığı biçime (`geo::Nokta`) çevirir.
fn user_names(msg: &str, modules: &[String]) -> String {
    if modules.is_empty() {
        return msg.to_string();
    }
    let b: Vec<char> = msg.chars().collect();
    let mut out = String::with_capacity(msg.len());
    let mut i = 0;
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    while i < b.len() {
        if (i == 0 || !ident(b[i - 1])) && ident(b[i]) {
            let mut j = i;
            while j < b.len() && ident(b[j]) {
                j += 1;
            }
            let w: String = b[i..j].iter().collect();
            out.push_str(&w);
            if j + 1 < b.len() && b[j] == '.' && ident(b[j + 1]) && modules.contains(&w) {
                out.push_str("::");
                j += 1;
            }
            i = j;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

pub fn check(prog: Program) -> Result<Checked, Vec<Error>> {
    analyze(prog, false).0
}

/// Denetler; `index` açıksa kaynaktaki adların sembol kaydını da döndürür (hata olsa bile).
pub fn analyze(mut prog: Program, index: bool) -> (Result<Checked, Vec<Error>>, Vec<Sym>) {
    crate::modules::isolate_prelude(&mut prog);
    let modules = prog.modules.clone();
    let mut c = Checker {
        env: TypeEnv::default(),
        arity: HashMap::new(),
        fns: HashMap::new(),
        consts: HashMap::new(),
        instances: HashSet::new(),
        queue: vec![],
        done: vec![],
        errors: vec![],
        finite_ok: HashSet::new(),
        traits: HashMap::new(),
        trait_sigs: HashMap::new(),
        impls: HashMap::new(),
        inst_names: vec![],
        overloads: HashMap::new(),
        failed_templates: HashSet::new(),
        scopes: vec![],
        ret: Type::Void,
        loops: 0,
        labels: vec![],
        abstract_mode: false,
        cur_bounds: HashMap::new(),
        cur_map: HashMap::new(),
        lambdas: vec![],
        locals: vec![],
        used: HashSet::new(),
        index,
        syms: vec![],
        item_spans: HashMap::new(),
        externs: vec![],
        extern_idx: HashMap::new(),
        trait_names: HashSet::new(),
        derived: HashSet::new(),
        trait_templates: vec![],
        inst_info: HashMap::new(),
        tmpl_info: vec![],
        vtables: vec![],
        vt_index: HashMap::new(),
        private: HashMap::new(),
        private_fields: HashMap::new(),
        defaults: HashSet::new(),
        vis_off: false,
        trait_of: HashMap::new(),
    };
    let mut prog = prog;
    c.errors.extend(crate::traitgen::expand(&mut prog));
    let Program { structs, enums, mut fns, consts, traits, impls, externs, natives, modules: _, trait_args: _, trait_templates, default_copies, trait_insts, trait_tmpl } = prog;
    c.trait_templates = trait_templates;
    c.defaults.extend(default_copies);
    {
        let s = structs.iter().map(|x| (&x.name, x.public, x.span));
        let e = enums.iter().map(|x| (&x.name, x.public, x.span));
        let f = fns.iter().map(|x| (&x.name, x.public, x.span));
        let k = consts.iter().map(|x| (&x.name, x.public, x.span));
        let t = traits.iter().map(|x| (&x.name, x.public, x.span));
        for st in &structs {
            for fd in st.fields.iter().filter(|fd| !fd.public) {
                c.private_fields.insert((st.name.clone(), fd.name.clone()), st.span.file);
            }
        }
        for (n, public, span) in s.chain(e).chain(f).chain(k).chain(t) {
            if !public {
                c.private.insert(base_name(n), span.file);
            }
        }
    }
    if index {
        c.index_items(&structs, &enums, &consts, &traits);
    }

    // 1. tip adları
    let names = structs
        .iter()
        .map(|s| (&s.name, s.tparams.len(), s.span))
        .chain(enums.iter().map(|e| (&e.name, e.tparams.len(), e.span)));
    let mut reserved = HashSet::new();
    let mut first_file: HashMap<String, usize> = HashMap::new();
    for (name, n, span) in names {
        if matches!(name.as_str(), "int" | "float" | "bool" | "str" | "void") {
            c.errors.push(Error::new(format!("'{}' yerleşik bir tip adıdır", name), span));
            reserved.insert(name.clone());
        } else if let Some(&f) = first_file.get(name) {
            // ilk tanım geçerli kalır (sonrakiler onun kullanımlarını bozmasın)
            if f == 0 && span.file != 0 {
                // prelude tipiyle çakışma: devam etmek yalnızca prelude içinde anlaşılmaz hatalar üretir
                let e = Error::new(format!("'{}' prelude'da tanımlı bir tiptir; başka bir ad seçin", name), span);
                return (Err(vec![e]), c.syms);
            } else {
                c.errors.push(Error::new(format!("'{}' tipi zaten tanımlı", name), span));
            }
        } else {
            first_file.insert(name.clone(), span.file);
            c.arity.insert(name.clone(), n);
        }
    }

    // prelude trait'iyle aynı adlı kullanıcı trait'i
    if let Some(t) = traits.iter().find(|t| t.span.file != 0 && traits.iter().any(|o| o.span.file == 0 && o.name == t.name)) {
        let e = Error::new(format!("'{}' prelude'da tanımlı bir trait'tir; başka bir ad seçin", t.name), t.span);
        return (Err(vec![e]), c.syms);
    }
    c.trait_names = traits.iter().map(|t| t.name.clone()).collect();
    for (name, base, mut args) in trait_insts {
        if args.iter_mut().all(|t| c.resolve_type(t, &[], Span::default()).is_ok()) {
            c.inst_info.insert(name, (base, args));
        }
    }
    for (base, mut args, tps, mut st) in trait_tmpl {
        if args.iter_mut().all(|t| c.resolve_type(t, &tps, Span::default()).is_ok()) && c.resolve_type(&mut st, &tps, Span::default()).is_ok() {
            c.tmpl_info.push((base, args, st));
        }
    }

    // 2. struct ve enum gövdeleri
    for mut s in structs {
        if reserved.contains(&s.name) || c.env.structs.contains_key(&s.name) {
            continue;
        }
        c.check_tparams(&s.tparams, s.span);
        let mut seen = HashSet::new();
        for f in &mut s.fields {
            if !seen.insert(f.name.clone()) {
                c.errors.push(Error::new(format!("'{}' alanı birden fazla tanımlanmış", f.name), f.span));
            }
            if let Err(e) = c.resolve_type(&mut f.ty, &s.tparams, f.span) {
                c.errors.push(e);
            }
        }
        c.env.structs.insert(s.name.clone(), s);
    }
    for mut e in enums {
        if reserved.contains(&e.name) || c.env.structs.contains_key(&e.name) || c.env.enums.contains_key(&e.name) {
            continue;
        }
        c.check_tparams(&e.tparams, e.span);
        let mut seen = HashSet::new();
        for v in &mut e.variants {
            if !seen.insert(v.name.clone()) {
                c.errors.push(Error::new(format!("'{}' varyantı birden fazla tanımlanmış", v.name), v.span));
            }
            for t in &mut v.fields {
                if let Err(err) = c.resolve_type(t, &e.tparams, v.span) {
                    c.errors.push(err);
                }
            }
        }
        c.env.enums.insert(e.name.clone(), e);
    }
    // sonsuz boyutlu tipler
    let mut templates: Vec<(Type, Span)> = c
        .env
        .structs
        .values()
        .map(|s| (Type::Named(s.name.clone(), s.tparams.iter().map(|p| Type::Param(p.clone())).collect()), s.span))
        .chain(
            c.env
                .enums
                .values()
                .map(|e| (Type::Named(e.name.clone(), e.tparams.iter().map(|p| Type::Param(p.clone())).collect()), e.span)),
        )
        .collect();
    templates.sort_by_key(|(_, s)| *s);
    for (t, span) in templates {
        if let Err(e) = c.check_finite(&t, span) {
            c.errors.push(e);
        }
    }

    // 2b. trait'ler
    for t in traits {
        if c.arity.contains_key(&t.name) || builtin_head(&t.name) {
            c.errors.push(Error::new(format!("'{}' bir tip adı; trait için başka bir ad seçin", t.name), t.span));
            continue;
        }
        if c.traits.contains_key(&t.name) {
            c.errors.push(Error::new(format!("'{}' trait'i zaten tanımlı", t.name), t.span));
            continue;
        }
        let mut seen = HashSet::new();
        for (m, _) in &t.methods {
            if !seen.insert(m.name.clone()) {
                c.errors.push(Error::new(format!("'{}' metodu trait'te birden fazla tanımlanmış", m.name), m.span));
                continue;
            }
            let mut sig = m.clone();
            sig.body.clear();
            // Self ve metodun kendi tip parametreleri: `fn map<U>(self, f: fn(T) -> U) -> ...`
            sig.tparams = std::iter::once("Self".to_string()).chain(m.tparams.iter().cloned()).collect();
            let tps = sig.tparams.clone();
            for p in &mut sig.params {
                if let Err(e) = c.resolve_type(&mut p.ty, &tps, p.span) {
                    c.errors.push(e);
                }
            }
            if let Err(e) = c.resolve_type(&mut sig.ret, &tps, sig.span) {
                c.errors.push(e);
            }
            c.trait_sigs.insert(format!("{}::{}", t.name, m.name), sig);
        }
        c.traits.insert(t.name.clone(), TraitInfo { raw: t.methods, supers: t.supers, span: t.span });
    }

    // 2c. impl Trait for Tip
    for mut imp in impls {
        let Some(info) = c.traits.get(&imp.trait_name) else {
            if !imp.trait_name.ends_with("<?>") {
                c.errors.push(Error::new(format!("bilinmeyen trait '{}'", imp.trait_name), imp.span));
            }
            continue;
        };
        let raw = info.raw.clone();
        if let Err(e) = c.visible(&imp.trait_name, "trait", imp.span) {
            c.errors.push(e);
            continue;
        }
        if let Err(e) = c.resolve_type(&mut imp.self_ty, &imp.tparams, imp.span) {
            c.errors.push(e);
            continue;
        }
        let head = imp.self_ty.head().unwrap_or_default();
        if !c.arity.contains_key(&head) && !builtin_head(&head) {
            c.errors.push(Error::new(format!("bilinmeyen tip '{}' için impl", head), imp.span));
            continue;
        }
        if imp.trait_name == "Show" && matches!(imp.self_ty, Type::Int | Type::Float | Type::Bool | Type::Str) {
            c.errors.push(Error::new("yerleşik tiplerin gösterimi değiştirilemez", imp.span));
            continue;
        }
        if c.impls.get(&imp.trait_name).is_some_and(|v| v.iter().any(|r| r.head == head)) {
            c.errors.push(Error::new(
                format!("'{}' trait'i '{}' için zaten uygulanmış", imp.trait_name, head),
                imp.span,
            ));
            continue;
        }
        let smap: HashMap<String, Type> = [("Self".to_string(), imp.self_ty.clone())].into();
        let mut ok = true;
        // fazladan metotlar
        for f in &imp.fns {
            let m = f.name.split_once("::").map(|(_, m)| m).unwrap_or(&f.name);
            if !raw.iter().any(|(r, _)| r.name == m) {
                c.errors.push(Error::new(format!("'{}' metodu '{}' trait'inde yok", m, imp.trait_name), f.span));
                ok = false;
            }
        }
        let mut out = vec![];
        // generic trait örneklerinin metotları ayrı adlar alır (bir tip aynı trait'i farklı
        // argümanlarla birden çok kez uygulayabilir): `Tip::metot@n`
        let inst = if imp.trait_name.contains('<') {
            let n = c.inst_names.len();
            c.inst_names.push(imp.trait_name.clone());
            Some(n)
        } else {
            None
        };
        for (rm, has_default) in &raw {
            let parsed_name = format!("{}::{}", head, rm.name);
            let full = match inst {
                Some(n) => format!("{}@{}", parsed_name, n),
                None => parsed_name.clone(),
            };
            let Some(sig) = c.trait_sigs.get(&format!("{}::{}", imp.trait_name, rm.name)).cloned() else { continue };
            if imp.from_template {
                c.derived.insert(full.clone());
            }
            c.trait_of.insert(base_name(&full), base_name(&imp.trait_name));
            match imp.fns.iter().position(|f| f.name == parsed_name) {
                Some(i) => {
                    let mut f = imp.fns.remove(i);
                    f.name = full.clone();
                    // imza karşılaştırması
                    let mut pf = f.clone();
                    let tps = pf.tparams.clone();
                    // metodun kendi tip parametreleri sırayla eşlenir (adları farklı olabilir)
                    let own = rm.tparams.len();
                    let mut smap = smap.clone();
                    let mut bad = pf.params.len() != sig.params.len() || tps.len() < own;
                    if !bad {
                        for (a, b) in rm.tparams.iter().zip(&tps[tps.len() - own..]) {
                            smap.insert(a.clone(), Type::Param(b.clone()));
                        }
                    }
                    for (pp, sp) in pf.params.iter_mut().zip(&sig.params) {
                        if c.resolve_type(&mut pp.ty, &tps, pp.span).is_err() {
                            bad = true;
                            continue;
                        }
                        if pp.inout != sp.inout || (pp.name == "self") != (sp.name == "self") || pp.ty != subst(&sp.ty, &smap) {
                            bad = true;
                        }
                    }
                    if c.resolve_type(&mut pf.ret, &tps, pf.span).is_err() || pf.ret != subst(&sig.ret, &smap) {
                        bad = true;
                    }
                    if bad {
                        c.errors.push(Error::new(
                            format!(
                                "'{}' metodunun imzası '{}' trait'indekiyle uyuşmuyor; beklenen: {}",
                                rm.name,
                                imp.trait_name,
                                sig_string(&sig, &smap)
                            ),
                            f.span,
                        ));
                        ok = false;
                    }
                    out.push(f);
                }
                None if *has_default => {
                    let mut f = rm.clone();
                    rename_clashing_tparams(&mut f, &imp.tparams);
                    c.defaults.insert(full.clone());
                    f.name = full;
                    f.tparams = imp.tparams.iter().chain(&f.tparams).cloned().collect();
                    f.bounds = imp.bounds.iter().chain(&f.bounds).cloned().collect();
                    replace_self_in_fn(&mut f, &imp.self_ty);
                    out.push(f);
                }
                None => {
                    c.errors.push(Error::new(
                        format!("'{}' için '{}' trait'inin '{}' metodu uygulanmamış", head, imp.trait_name, rm.name),
                        imp.span,
                    ));
                    ok = false;
                }
            }
        }
        if ok {
            fns.extend(out);
            c.impls.entry(imp.trait_name.clone()).or_default().push(ImplRec {
                tparams: imp.tparams.clone(),
                bounds: imp.bounds.clone(),
                self_ty: imp.self_ty.clone(),
                head,
            });
        }
    }

    // 2d. üst trait'ler: var olmalı, döngü olmamalı ve her uygulama üst trait'leri de uygulamalı
    let mut tnames: Vec<String> = c.traits.keys().cloned().collect();
    tnames.sort();
    for t in &tnames {
        let info = &c.traits[t];
        for s in &info.supers {
            if !c.traits.contains_key(s) && !s.ends_with("<?>") {
                c.errors.push(Error::new(format!("bilinmeyen üst trait '{}'", s), info.span));
            } else if let Err(e) = c.visible(s, "trait", info.span) {
                c.errors.push(e);
            }
        }
        if c.super_closure(t).contains(t) {
            c.errors.push(Error::new(format!("'{}' trait'i kendi üst trait'i olamaz (döngü)", t), info.span));
        }
    }
    for t in &tnames {
        let sups = c.super_closure(t);
        for r in c.impls.get(t).map(|v| v.as_slice()).unwrap_or(&[]) {
            for s in &sups {
                if s != t && !c.impls.get(s).is_some_and(|v| v.iter().any(|x| x.head == r.head)) {
                    c.errors.push(Error::new(
                        format!("'{}' için '{}' uygulanmış ama üst trait'i '{}' uygulanmamış; 'impl {} for {}' ekleyin", r.head, t, s, s, r.self_ty),
                        c.traits[t].span,
                    ));
                }
            }
        }
    }

    // 3. sabitler
    let mut kept_consts = vec![];
    for mut k in consts {
        if let (ExprKind::UInt(n), Type::IntN(IntW::U64)) = (&k.value.kind, &k.ty) {
            k.value.kind = ExprKind::Int(*n as i64);
            c.consts.insert(k.name.clone(), k.ty.clone());
            kept_consts.push(k);
            continue;
        }
        if c.consts.contains_key(&k.name) {
            // kullanıcı sabitleri prelude'dakileri (dosya 0) geçersiz kılabilir
            match kept_consts.iter().position(|o: &ConstDef| o.name == k.name && o.span.file == 0) {
                Some(i) if k.span.file != 0 => {
                    kept_consts.remove(i);
                }
                _ => {
                    c.errors.push(Error::new(format!("'{}' sabiti zaten tanımlı", k.name), k.span));
                    continue;
                }
            }
        }
        if !matches!(k.ty, Type::Int | Type::IntN(_) | Type::Float | Type::Bool | Type::Str) {
            c.errors.push(Error::new("sabitler yalnızca tamsayı, float, bool ya da str olabilir", k.span));
            continue;
        }
        let vt = match &k.value.kind {
            ExprKind::Int(_) => Type::Int,
            ExprKind::Float(_) => Type::Float,
            ExprKind::Bool(_) => Type::Bool,
            ExprKind::Str(_) => Type::Str,
            ExprKind::Unary(UnOp::Neg, x) if matches!(x.kind, ExprKind::Int(_)) => Type::Int,
            ExprKind::Unary(UnOp::Neg, x) if matches!(x.kind, ExprKind::Float(_)) => Type::Float,
            _ => {
                c.errors.push(Error::new("sabitin değeri doğrudan yazılmış bir değer olmalı (örn. 42, 3.14, \"metin\")", k.value.span));
                continue;
            }
        };
        if let (Type::IntN(w), Type::Int) = (&k.ty, &vt) {
            let v = match &k.value.kind {
                ExprKind::Int(n) => *n as i128,
                ExprKind::Unary(_, x) => match x.kind {
                    ExprKind::Int(n) => -(n as i128),
                    _ => 0,
                },
                _ => 0,
            };
            if v < w.lo() || v > w.hi() {
                c.errors.push(Error::new(format!("{} değeri '{}' tipine sığmıyor ({}..{})", v, w.name(), w.lo(), w.hi()), k.value.span));
                continue;
            }
        } else if vt != k.ty {
            c.errors.push(mismatch(&k.ty, &vt, k.value.span));
            continue;
        }
        c.consts.insert(k.name.clone(), k.ty.clone());
        kept_consts.push(k);
    }

    // 3b. C fonksiyonları
    for mut f in externs {
        if builtin_fn(&f.name).is_some() || fns.iter().any(|g| g.name == f.name) || c.extern_idx.contains_key(&f.name) {
            c.errors.push(Error::new(format!("'{}' adı zaten kullanılıyor", f.name), f.span));
            continue;
        }
        let mut ok = true;
        for p in &mut f.params {
            if let Err(e) = c.resolve_type(&mut p.ty, &[], p.span) {
                c.errors.push(e);
                ok = false;
            } else if p.inout {
                c.errors.push(Error::new("extern fonksiyon parametreleri 'inout' olamaz", p.span));
                ok = false;
            } else if !crate::sys::param_ok(&p.ty) {
                c.errors.push(Error::new(
                    format!("extern fonksiyon parametresi '{}' tipinde olamaz (izin verilenler: int, i8...u64, float, bool, str, [str])", p.ty),
                    p.span,
                ));
                ok = false;
            }
        }
        if let Err(e) = c.resolve_type(&mut f.ret, &[], f.span) {
            c.errors.push(e);
            ok = false;
        } else if !crate::sys::ret_ok(&f.ret) {
            c.errors.push(Error::new(
                format!(
                    "extern fonksiyon '{}' tipini döndüremez (izin verilenler: void, int, i8...u64, float, bool, str, Result<..., str>)",
                    f.ret
                ),
                f.span,
            ));
            ok = false;
        }
        if ok {
            c.extern_idx.insert(f.name.clone(), c.externs.len() as u16);
            c.externs.push(crate::sys::ExternSig { name: f.name, params: f.params.into_iter().map(|p| p.ty).collect(), ret: f.ret });
        }
    }

    // 4. fonksiyon şablonları
    for mut f in fns {
        c.vis_off = c.defaults.contains(&f.name);
        if builtin_fn(&f.name).is_some() {
            c.errors.push(Error::new(format!("'{}' yerleşik bir fonksiyon adıdır", f.name), f.span));
            continue;
        }
        if let Some(old) = c.fns.get(&f.name) {
            // kullanıcı tanımları prelude'dakileri (dosya 0) geçersiz kılabilir
            if !(old.span.file == 0 && f.span.file != 0) {
                c.errors.push(Error::new(format!("'{}' fonksiyonu zaten tanımlı", f.name), f.span));
                continue;
            }
        }
        if let Some((tn, m)) = f.name.split_once("::") {
            if !c.arity.contains_key(tn) && !builtin_head(tn) {
                c.errors.push(Error::new(format!("bilinmeyen tip '{}' için impl", tn), f.span));
                continue;
            }
            let recv = match tn {
                "str" => Some(Type::Str),
                "[]" => Some(Type::Array(Box::new(Type::Int))),
                _ => None,
            };
            if recv.is_some_and(|r| builtin_method(&r, m).is_some()) {
                c.errors.push(Error::new(format!("'{}' yerleşik bir metot; başka bir ad seçin", m), f.span));
                continue;
            }
        }
        c.check_tparams(&f.tparams, f.span);
        let mut bounds_ok = true;
        for (tp, bs) in &f.bounds {
            if !f.tparams.contains(tp) {
                c.errors.push(Error::new(format!("bilinmeyen tip parametresi '{}'", tp), f.span));
                bounds_ok = false;
            }
            for b in bs {
                if !c.traits.contains_key(b) {
                    if !b.ends_with("<?>") {
                        c.errors.push(Error::new(format!("bilinmeyen trait '{}'", b), f.span));
                    }
                    bounds_ok = false;
                } else if let Err(e) = c.visible(b, "trait", f.span) {
                    c.errors.push(e);
                    bounds_ok = false;
                }
            }
        }
        if !bounds_ok {
            continue;
        }
        let mut seen = HashSet::new();
        for p in &mut f.params {
            if !seen.insert(p.name.clone()) {
                c.errors.push(Error::new(format!("'{}' parametresi birden fazla tanımlanmış", p.name), p.span));
            }
            if let Err(e) = c.resolve_type(&mut p.ty, &f.tparams, p.span) {
                c.errors.push(e);
            }
        }
        if let Err(e) = c.resolve_type(&mut f.ret, &f.tparams, f.span) {
            c.errors.push(e);
        }
        let tps = f.tparams.clone();
        c.resolve_body(&mut f.body, &tps);
        if let Some((base, _)) = f.name.split_once('@') {
            c.overloads.entry(base.to_string()).or_default().push(f.name.clone());
        }
        c.fns.insert(f.name.clone(), f);
    }
    c.vis_off = false;

    if index {
        let defs: Vec<Sym> = c.fns.values().map(|f| Sym { span: f.span, hover: fn_summary(f), def: Some(f.span) }).collect();
        c.syms.extend(defs);
    }

    // 5. main
    match c.fns.get("main") {
        None => c.errors.push(Error::new("'main' fonksiyonu bulunamadı", Span { file: 1, line: 1, col: 1 })),
        Some(m) => {
            if !m.tparams.is_empty() || !m.params.is_empty() || !matches!(m.ret, Type::Void | Type::Int) {
                c.errors.push(Error::new("'main' parametre almamalı; dönüş tipi yok ya da int olmalı", m.span));
            }
        }
    }

    // 6a. generic gövdeler: tip parametreleri soyutken, yalnızca sınırlarına güvenerek denetlenir
    let mut templates: Vec<String> = c.fns.iter().filter(|(_, f)| !f.tparams.is_empty()).map(|(n, _)| n.clone()).collect();
    templates.sort();
    for n in templates {
        if let Err(e) = c.check_template(&n) {
            c.errors.push(e);
            c.failed_templates.insert(n);
        }
    }

    // 6b. gövdeler: generic olmayan her fonksiyon ve kullanılan her generic örnek
    let mut roots: Vec<String> = c.fns.iter().filter(|(_, f)| f.tparams.is_empty()).map(|(n, _)| n.clone()).collect();
    roots.sort();
    roots.reverse();
    for n in roots {
        c.instances.insert(n.clone());
        c.queue.push((n.clone(), n, vec![]));
    }
    c.drain_queue();

    // 6c. Show uygulayan tiplerin `show` örnekleri (print ve metin yerleştirme bunları kullanır)
    let mut show = HashMap::new();
    if c.errors.is_empty() && c.traits.contains_key("Show") {
        let mut scanned = 0;
        let mut seen_types: HashSet<Type> = HashSet::new();
        loop {
            let mut found = vec![];
            for f in &c.done[scanned..] {
                collect_fn_types(f, &mut found);
            }
            scanned = c.done.len();
            let mut stack = found;
            let mut new_types = vec![];
            while let Some(t) = stack.pop() {
                if !is_concrete(&t) || !seen_types.insert(t.clone()) {
                    continue;
                }
                match &t {
                    Type::Array(e) => stack.push((**e).clone()),
                    Type::Fn(ps, r) => {
                        stack.extend(ps.iter().cloned());
                        stack.push((**r).clone());
                    }
                    Type::Named(..) => {
                        if let Some(fs) = c.env.struct_fields(&t) {
                            stack.extend(fs.into_iter().map(|(_, t)| t));
                        } else if let Some(vs) = c.env.enum_variants(&t) {
                            stack.extend(vs.into_iter().flat_map(|(_, ts)| ts));
                        }
                    }
                    _ => {}
                }
                if matches!(t, Type::Named(..) | Type::Array(_)) {
                    new_types.push(t);
                }
            }
            for t in new_types {
                if c.implements(&t, "Show", 0) {
                    let full = format!("{}::show", t.head().unwrap());
                    let f = &c.fns[&full];
                    let mut map = HashMap::new();
                    unify(&f.params[0].ty, &t, &mut map);
                    let targs: Vec<Type> = f.tparams.iter().map(|p| map.get(p).cloned().unwrap_or(Type::Void)).collect();
                    let span = f.span;
                    match c.instantiate(&full, targs, span) {
                        Ok(k) => {
                            show.insert(t, k);
                        }
                        Err(e) => c.errors.push(e),
                    }
                }
            }
            if c.queue.is_empty() {
                break;
            }
            c.drain_queue();
        }
    }

    if !c.errors.is_empty() {
        let mut seen = HashSet::new();
        // boş mesajlı hatalar başka bir hatanın sonucudur (örn. hatalı bir trait başvurusu)
        let mut errors: Vec<Error> = c.errors.into_iter().filter(|e| !e.msg.is_empty() && seen.insert((e.span, e.msg.clone()))).collect();
        for e in &mut errors {
            e.msg = user_names(&e.msg, &modules);
        }
        for s in &mut c.syms {
            s.hover = user_names(&s.hover, &modules);
        }
        errors.sort_by_key(|e| e.span);
        return (Err(errors), c.syms);
    }
    c.done.sort_by(|a, b| a.name.cmp(&b.name));
    let mut syms = std::mem::take(&mut c.syms);
    for s in &mut syms {
        s.hover = user_names(&s.hover, &modules);
    }
    let dyn_slots = c.trait_names.iter().map(|t| (t.clone(), c.dyn_slots(t))).collect();
    let mut warned = HashSet::new();
    let mut warnings: Vec<Error> = c
        .locals
        .iter()
        .filter(|(_, sp)| !c.used.contains(sp) && warned.insert(*sp))
        .map(|(n, sp)| Error::new(format!("'{}' değişkeni kullanılmıyor (bilerek kullanılmıyorsa adını '_{}' yapın)", n, n), *sp))
        .collect();
    warnings.sort_by_key(|w| (w.span.file, w.span.line, w.span.col));
    (Ok(Checked { env: c.env, fns: c.done, consts: kept_consts, show, externs: c.externs, natives, vtables: c.vtables, dyn_slots, warnings }), syms)
}

fn builtin_head(n: &str) -> bool {
    matches!(n, "int" | "float" | "bool" | "str" | "[]") || IntW::from_name(n).is_some()
}

/// Trait metot imzasının okunur hali (hata mesajları için).
/// Dil sunucusunun gösterdiği fonksiyon imzası: `fn ad<T: Ord>(x: T) -> T`.
pub fn fn_summary(f: &FnDef) -> String {
    let tps: Vec<String> = f
        .tparams
        .iter()
        .filter(|t| *t != "Self" && !t.starts_with("impl "))
        .map(|t| match f.bounds.iter().find(|(n, _)| n == t) {
            Some((_, bs)) if !bs.is_empty() => format!("{}: {}", t, bs.join(" + ")),
            _ => t.clone(),
        })
        .collect();
    let tps = if tps.is_empty() { String::new() } else { format!("<{}>", tps.join(", ")) };
    let ps: Vec<String> = f
        .params
        .iter()
        .map(|p| {
            let io = if p.inout { "inout " } else { "" };
            let ty = match &p.ty {
                // `impl Trait` parametreleri: gizli tip parametresinin adı yerine yazıldığı gibi
                Type::Named(n, _) | Type::Param(n) if n.starts_with("impl ") => n.split(" #").next().unwrap_or(n).to_string(),
                t => t.to_string(),
            };
            if p.name == "self" { format!("{}self", io) } else { format!("{}{}: {}", io, p.name, ty) }
        })
        .collect();
    let ret = if f.ret == Type::Void { String::new() } else { format!(" -> {}", f.ret) };
    format!("fn {}{}({}){}", f.name, tps, ps.join(", "), ret)
}

fn tparams_str(tps: &[String]) -> String {
    if tps.is_empty() { String::new() } else { format!("<{}>", tps.join(", ")) }
}

fn struct_summary(s: &StructDef) -> String {
    let fs: Vec<String> = s.fields.iter().map(|f| format!("    {}: {},", f.name, f.ty)).collect();
    format!("struct {}{} {{\n{}\n}}", s.name, tparams_str(&s.tparams), fs.join("\n"))
}

fn enum_summary(e: &EnumDef) -> String {
    let vs: Vec<String> = e.variants.iter().map(|v| format!("    {},", variant_text(v))).collect();
    format!("enum {}{} {{\n{}\n}}", e.name, tparams_str(&e.tparams), vs.join("\n"))
}

fn variant_text(v: &Variant) -> String {
    if v.fields.is_empty() {
        v.name.clone()
    } else {
        let fs: Vec<String> = v.fields.iter().map(|t| t.to_string()).collect();
        format!("{}({})", v.name, fs.join(", "))
    }
}

fn variant_summary(en: &str, v: &Variant) -> String {
    format!("{}::{}", en, variant_text(v))
}

fn sig_string(sig: &FnDef, smap: &HashMap<String, Type>) -> String {
    let ps: Vec<String> = sig
        .params
        .iter()
        .map(|p| {
            let io = if p.inout { "inout " } else { "" };
            if p.name == "self" {
                format!("{}self", io)
            } else {
                format!("{}{}: {}", io, p.name, subst(&p.ty, smap))
            }
        })
        .collect();
    let r = subst(&sig.ret, smap);
    if r == Type::Void {
        format!("fn {}({})", sig.name, ps.join(", "))
    } else {
        format!("fn {}({}) -> {}", sig.name, ps.join(", "), r)
    }
}

/// Fonksiyonda geçen tüm tipler.
fn collect_fn_types(f: &FnDef, out: &mut Vec<Type>) {
    for p in &f.params {
        out.push(p.ty.clone());
    }
    out.push(f.ret.clone());
    let mut body = f.body.clone();
    walk_stmts(&mut body, &mut |e| out.push(e.ty.clone()), &mut |_| {});
}

/// Blok her yolda geri dönüyor (ya da programı sonlandırıyor) mu?
fn returns(b: &[Stmt]) -> bool {
    b.iter().any(stmt_returns)
}

fn stmt_returns(s: &Stmt) -> bool {
    match s {
        Stmt::Return { .. } => true,
        Stmt::If { then, els: Some(e), .. } => returns(then) && returns(e),
        Stmt::Match { arms, .. } => !arms.is_empty() && arms.iter().all(|a| returns(&a.body)),
        Stmt::Expr(e) => {
            matches!(e.kind, ExprKind::Call { callee: Callee::Builtin(Builtin::Panic | Builtin::Exit), .. })
        }
        Stmt::While { cond, body } => matches!(cond.kind, ExprKind::Bool(true)) && !has_break(body),
        Stmt::Labeled { label, body, .. } => stmt_returns(body) && !breaks_to(std::slice::from_ref(&**body), label),
        _ => false,
    }
}

/// Blok her yolda çıkıyor mu (return, panic, exit, break ya da continue)?
fn diverges(b: &[Stmt]) -> bool {
    b.iter().any(|s| match s {
        Stmt::Break(_) | Stmt::Continue(_) | Stmt::BreakTo(..) | Stmt::ContinueTo(..) => true,
        Stmt::If { then, els: Some(e), .. } => diverges(then) && diverges(e),
        Stmt::Match { arms, .. } => !arms.is_empty() && arms.iter().all(|a| diverges(&a.body)),
        s => stmt_returns(s),
    })
}

/// İki ad arasındaki düzenleme uzaklığı (harf ekleme, silme, değiştirme, yer değiştirme).
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev2: Vec<usize> = vec![0; b.len() + 1];
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = usize::from(!a[i - 1].to_lowercase().eq(b[j - 1].to_lowercase()));
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                cur[j] = cur[j].min(prev2[j - 2] + 1);
            }
        }
        prev2 = std::mem::replace(&mut prev, cur);
    }
    prev[b.len()]
}

/// Yazım hatası için en yakın aday: "; bunu mu demek istediniz: 'x'?" (yoksa boş).
fn did_you_mean<'a>(name: &str, cands: impl IntoIterator<Item = &'a str>) -> String {
    let n = name.chars().count();
    let limit = if n <= 2 { 1 } else if n <= 5 { 2 } else { 3 };
    let mut best: Option<(usize, &str)> = None;
    for c in cands {
        if c == name || c.starts_with("__") || c.contains('.') || c.contains("::") || c.contains('<') {
            continue;
        }
        let d = edit_distance(name, c);
        if d <= limit && best.is_none_or(|(bd, bc)| d < bd || (d == bd && c < bc)) {
            best = Some((d, c));
        }
    }
    match best {
        Some((_, c)) => format!("; bunu mu demek istediniz: '{}'?", c),
        None => String::new(),
    }
}

/// Tip bir `dyn` içeriyor mu?
fn mentions_dyn(t: &Type) -> bool {
    match t {
        Type::Dyn(_) => true,
        Type::Named(_, a) => a.iter().any(mentions_dyn),
        Type::Array(e) => mentions_dyn(e),
        Type::Fn(ps, r) => ps.iter().any(mentions_dyn) || mentions_dyn(r),
        _ => false,
    }
}

/// Tip `Self` içeriyor mu?
fn mentions_self(t: &Type) -> bool {
    match t {
        Type::Named(n, a) => n == "Self" || a.iter().any(mentions_self),
        Type::Param(p) => p == "Self",
        Type::Array(e) => mentions_self(e),
        Type::Fn(ps, r) => ps.iter().any(mentions_self) || mentions_self(r),
        _ => false,
    }
}

/// İki dalın tiplerini birleştirir (`None`: dal çıkıyor, değer üretmiyor).
fn unify_branches(a: Option<Type>, b: Option<Type>, span: Span) -> R<Option<Type>> {
    match (a, b) {
        (Some(x), Some(y)) if x != y => Err(mismatch(&x, &y, span)),
        (Some(x), _) | (None, Some(x)) => Ok(Some(x)),
        (None, None) => Ok(None),
    }
}

/// Dalın değerinin konumu (hata mesajları için).
fn els_span(b: &[Stmt], def: Span) -> Span {
    match b.last() {
        Some(Stmt::Expr(e)) => e.span,
        _ => def,
    }
}

/// İç içe herhangi bir yerde `break 'label` var mı?
fn breaks_to(b: &[Stmt], label: &str) -> bool {
    let mut found = false;
    walk_stmts(&mut b.to_vec(), &mut |_| {}, &mut |s| found |= matches!(s, Stmt::BreakTo(l, _) if l == label));
    found
}

/// Bu döngüye ait (iç döngülerde olmayan) bir `break` var mı?
fn has_break(b: &[Stmt]) -> bool {
    b.iter().any(|s| match s {
        Stmt::Break(_) => true,
        Stmt::If { then, els, .. } => has_break(then) || els.as_deref().is_some_and(has_break),
        Stmt::Match { arms, .. } => arms.iter().any(|a| has_break(&a.body)),
        Stmt::While { .. } | Stmt::ForRange { .. } | Stmt::ForEach { .. } => false,
        // ifade olarak if/match dallarında break olabilir
        s => {
            let mut found = false;
            walk_stmts(&mut [s.clone()], &mut |_| {}, &mut |s| found |= matches!(s, Stmt::Break(_)));
            found
        }
    })
}

fn subst_body(stmts: &mut [Stmt], map: &HashMap<String, Type>) {
    walk_stmts(
        stmts,
        &mut |e| {
            if let ExprKind::Lambda(l) = &mut e.kind {
                for (_, t, _) in &mut l.params {
                    if let Some(t) = t {
                        *t = subst(t, map);
                    }
                }
                if let Some(r) = &mut l.ret {
                    *r = subst(r, map);
                }
            }
        },
        &mut |s| {
            if let Stmt::Let { ty: Some(t), .. } = s {
                *t = subst(t, map);
            }
        },
    );
}

impl Checker {
    // ---- tip çözümleme ----

    fn check_tparams(&mut self, tps: &[String], span: Span) {
        let mut seen = HashSet::new();
        for p in tps {
            if !seen.insert(p) {
                self.errors.push(Error::new(format!("'{}' tip parametresi birden fazla kez yazılmış", p), span));
            }
        }
    }

    /// `pub` olmayan bir tanım, başka bir dosyadan kullanılamaz.
    fn visible(&self, name: &str, what: &str, span: Span) -> R<()> {
        let n = base_name(name);
        match self.private.get(&n) {
            Some(&file) if file != span.file && span != Span::default() && !self.vis_off => err(
                format!("'{}' özel bir {}; yalnızca tanımlandığı dosyada kullanılabilir (dışarıya açmak için başına 'pub' yazın)", n, what),
                span,
            ),
            _ => Ok(()),
        }
    }

    /// `pub` olmayan bir alan, struct'ın tanımlandığı dosyanın dışında kullanılamaz.
    fn visible_field(&self, st: &str, field: &str, span: Span) -> R<()> {
        let st = base_name(st);
        match self.private_fields.get(&(st.clone(), field.to_string())) {
            // prelude (dosya 0) tiplerinin iç alanları
            Some(&0) if span.file != 0 && span != Span::default() => {
                err(format!("'{}' tipinin '{}' alanı iç bir alandır; tipin metotlarını kullanın", st, field), span)
            }
            Some(&file) if file != span.file && span != Span::default() && !self.vis_off => err(
                format!(
                    "'{}' tipinin '{}' alanı özel; yalnızca tanımlandığı dosyada kullanılabilir (dışarıya açmak için alanın başına 'pub' yazın)",
                    st, field
                ),
                span,
            ),
            _ => Ok(()),
        }
    }

    /// Denetlenmiş bir ifadenin başvurduğu tanımın görünürlüğü.
    fn visible_expr(&self, e: &Expr) -> R<()> {
        match &e.kind {
            ExprKind::Const(n) => self.visible(n, "sabit", e.span),
            ExprKind::FnRef(key) | ExprKind::Call { callee: Callee::Fn(key), .. } => {
                let what = if key.contains("::") { "metot" } else { "fonksiyon" };
                self.visible(key, what, e.span)?;
                match self.trait_of.get(&base_name(key)) {
                    Some(tr) => self.visible(tr, "trait", e.span),
                    None => Ok(()),
                }
            }
            ExprKind::Call { callee: Callee::Variant(_), .. } => match &e.ty {
                Type::Named(en, _) => self.visible(en, "enum", e.span),
                _ => Ok(()),
            },
            ExprKind::StructLit(name, fields) => {
                self.visible(name, "struct", e.span)?;
                for (f, _, fspan) in fields {
                    self.visible_field(name, f, *fspan)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn resolve_type(&self, ty: &mut Type, tps: &[String], span: Span) -> R<()> {
        match ty {
            Type::Array(inner) => self.resolve_type(inner, tps, span),
            Type::Fn(ps, r) => {
                for p in ps.iter_mut() {
                    self.resolve_type(p, tps, span)?;
                }
                self.resolve_type(r, tps, span)
            }
            Type::Named(n, args) => {
                // açık trait örneklerinde soyut tip parametresi (`T'`)
                if args.is_empty() && (tps.contains(n) || n.ends_with('\'')) {
                    let p = n.clone();
                    *ty = Type::Param(p);
                    return Ok(());
                }
                match self.arity.get(n.as_str()) {
                    None if n == "Self" => return err("'Self' yalnızca trait ve impl blokları içinde kullanılabilir", span),
                    None if self.traits.contains_key(n.as_str()) => {
                        return err(
                            format!("'{}' bir trait, tip değil; generic bir parametre kullanın: fn f<T: {}>(x: T)", n, n),
                            span,
                        )
                    }
                    None => return err(format!("bilinmeyen tip '{}'{}", n, self.suggest_type(n)), span),
                    Some(&k) if k != args.len() => {
                        return err(format!("'{}' tipi {} tip argümanı alır, {} verildi", n, k, args.len()), span)
                    }
                    _ => {}
                }
                self.visible(n, "tip", span)?;
                for a in args.iter_mut() {
                    // değer döndürmeyen görevler: Task<void>
                    if n == "Task" && matches!(a, Type::Named(v, va) if v == "void" && va.is_empty()) {
                        *a = Type::Void;
                        continue;
                    }
                    self.resolve_type(a, tps, span)?;
                }
                Ok(())
            }
            Type::Dyn(t) if t.ends_with("<?>") => err("", span),
            Type::Dyn(t) if !self.trait_names.contains(t.as_str()) => {
                err(format!("'dyn {}': '{}' adında bir trait yok", t, t), span)
            }
            Type::Dyn(t) => self.visible(t, "trait", span),
            _ => Ok(()),
        }
    }

    fn resolve_body(&mut self, stmts: &mut [Stmt], tps: &[String]) {
        let errs = std::cell::RefCell::new(vec![]);
        let me = &*self;
        walk_stmts(
            stmts,
            &mut |e| {
                if let ExprKind::Lambda(l) = &mut e.kind {
                    let span = e.span;
                    for (_, t, ps) in &mut l.params {
                        if let Some(t) = t {
                            if let Err(er) = me.resolve_type(t, tps, *ps) {
                                errs.borrow_mut().push(er);
                            }
                        }
                    }
                    if let Some(r) = &mut l.ret {
                        if let Err(er) = me.resolve_type(r, tps, span) {
                            errs.borrow_mut().push(er);
                        }
                    }
                }
            },
            &mut |s| {
                if let Stmt::Let { ty: Some(t), span, .. } = s {
                    if let Err(er) = me.resolve_type(t, tps, *span) {
                        errs.borrow_mut().push(er);
                    }
                }
            },
        );
        self.errors.extend(errs.into_inner());
    }

    fn check_finite(&mut self, t: &Type, span: Span) -> R<()> {
        if self.finite_ok.contains(t) {
            return Ok(());
        }
        let mut stack = vec![];
        if self.finite(t, &mut stack) {
            self.finite_ok.insert(t.clone());
            Ok(())
        } else {
            err(
                format!(
                    "'{}' tipi kendini (doğrudan ya da dolaylı) değer olarak içeriyor; boyutu sonsuz olurdu. Döngü bir enum'dan geçmeli (örn. 'next: Option<Dugum>') ya da dizi ([T]) kullanılmalı",
                    t
                ),
                span,
            )
        }
    }

    fn finite(&self, t: &Type, stack: &mut Vec<Type>) -> bool {
        if !matches!(t, Type::Named(..)) {
            return true;
        }
        if let Some(pos) = stack.iter().position(|s| s == t) {
            // döngü bir enum'dan geçiyorsa o enum yığında tutulur (sonlu); yalnızca struct'lardan oluşan döngü sonsuzdur
            return stack[pos..].iter().any(|s| self.env.enum_variants(s).is_some());
        }
        if stack.len() > 64 {
            return false;
        }
        stack.push(t.clone());
        let comps: Vec<Type> = if let Some(fs) = self.env.struct_fields(t) {
            fs.into_iter().map(|(_, t)| t).collect()
        } else if let Some(vs) = self.env.enum_variants(t) {
            vs.into_iter().flat_map(|(_, ts)| ts).collect()
        } else {
            vec![]
        };
        let ok = comps.iter().all(|c| self.finite(c, stack));
        stack.pop();
        ok
    }

    // ---- örnekleme ----

    fn drain_queue(&mut self) {
        while let Some((key, name, targs)) = self.queue.pop() {
            match self.check_instance(&key, &name, &targs) {
                Ok(f) => self.done.push(f),
                Err(e) => self.errors.push(e),
            }
        }
    }

    fn instantiate(&mut self, name: &str, targs: Vec<Type>, span: Span) -> R<String> {
        if self.abstract_mode {
            return Ok(name.to_string());
        }
        let key = if targs.is_empty() {
            name.to_string()
        } else {
            let a: Vec<String> = targs.iter().map(|t| t.to_string()).collect();
            format!("{}<{}>", name, a.join(", "))
        };
        if self.instances.insert(key.clone()) {
            if self.instances.len() > 10_000 {
                return err("çok fazla generic örnek oluştu (sonsuz generic özyineleme olabilir)", span);
            }
            self.queue.push((key.clone(), name.to_string(), targs));
        }
        Ok(key)
    }

    fn check_instance(&mut self, key: &str, name: &str, targs: &[Type]) -> R<FnDef> {
        let mut f = self.fns[name].clone();
        let map = param_map(&f.tparams, targs);
        f.name = key.to_string();
        f.tparams.clear();
        f.bounds.clear();
        if self.failed_templates.contains(name) {
            // şablonun kendisi hatalı; hata zaten raporlandı
            return Ok(f);
        }
        self.abstract_mode = false;
        self.cur_bounds.clear();
        self.cur_map = map.clone();
        self.check_body(&mut f, &map, name)?;
        Ok(f)
    }

    /// Generic bir şablonu, tip parametreleri katı (rigid) tipler olarak denetler.
    fn check_template(&mut self, name: &str) -> R<()> {
        let mut f = self.fns[name].clone();
        let map: HashMap<String, Type> =
            f.tparams.iter().map(|p| (p.clone(), Type::Param(format!("{}'", p)))).collect();
        self.abstract_mode = true;
        self.cur_bounds = f.bounds.iter().map(|(p, b)| (format!("{}'", p), self.expand_bounds(b))).collect();
        self.cur_map = map.clone();
        let r = self.check_body(&mut f, &map, name);
        self.abstract_mode = false;
        self.cur_bounds.clear();
        r
    }

    fn check_body(&mut self, f: &mut FnDef, map: &HashMap<String, Type>, name: &str) -> R<()> {
        let saved = std::mem::replace(&mut self.vis_off, self.defaults.contains(name));
        let r = self.check_body_inner(f, map, name);
        self.vis_off = saved;
        r
    }

    fn check_body_inner(&mut self, f: &mut FnDef, map: &HashMap<String, Type>, name: &str) -> R<()> {
        for p in &mut f.params {
            p.ty = subst(&p.ty, map);
        }
        f.ret = subst(&f.ret, map);
        subst_body(&mut f.body, map);
        self.ret = f.ret.clone();
        self.loops = 0;
        self.labels.clear();
        self.lambdas.clear();
        self.scopes = vec![HashMap::new()];
        for p in &f.params {
            self.declare(&p.name, VarInfo { ty: p.ty.clone(), mutable: p.inout, def: Span::default() }, p.span)?;
        }
        self.block(&mut f.body)?;
        if f.ret != Type::Void && !returns(&f.body) {
            let n = name.split('<').next().unwrap_or(name);
            return err(format!("'{}' fonksiyonu her yolda değer döndürmüyor", n), f.span);
        }
        Ok(())
    }

    /// `ty` tipi `tr` trait'ini uyguluyor mu?
    /// `{x:spec}` ifadesini prelude yardımcılarıyla metin üreten bir ifadeye çevirir.
    fn lower_fmt(&self, x: Expr, sp: &FmtSpec) -> R<Expr> {
        let span = x.span;
        let t = x.ty.clone();
        let call = |name: &str, args: Vec<Expr>| {
            let args = args.into_iter().map(|e| Arg { inout: false, span: e.span, expr: e }).collect();
            Expr::new(ExprKind::Call { callee: Callee::Name(name.into()), args, parens: true }, span)
        };
        let int = |n: i64| Expr::new(ExprKind::Int(n), span);
        let s = |v: String| Expr::new(ExprKind::Str(v), span);
        let numeric = matches!(t, Type::Int | Type::IntN(_) | Type::Float);
        let bad = |what: &str| err(format!("':{}' biçimi '{}' tipine uygulanamaz ({})", sp.text, t, what), span);
        if sp.prec.is_some() && t != Type::Float {
            return bad("'.n' hassasiyeti yalnızca float içindir");
        }
        if sp.prec.is_some_and(|p| p > 17) {
            return err("hassasiyet en fazla 17 basamak olabilir", span);
        }
        if sp.kind.is_some() && !matches!(t, Type::Int | Type::IntN(_)) {
            return bad("x, X, b ve o yalnızca tamsayılar içindir");
        }
        if (sp.plus || sp.zero) && !numeric {
            return bad("'+' ve '0' yalnızca sayılar içindir");
        }
        let mut e = match (sp.prec, sp.kind) {
            (Some(p), _) => call("__bicim_ondalik", vec![x, int(p as i64)]),
            (None, Some(k)) => {
                let base = match k {
                    'b' => 2,
                    'o' => 8,
                    _ => 16,
                };
                let up = Expr::new(ExprKind::Bool(k == 'X'), span);
                if t == Type::IntN(IntW::U64) {
                    call("__bicim_taban_u", vec![x, int(base), up])
                } else {
                    let n = if t == Type::Int { x } else { call("to_int", vec![x]) };
                    call("__bicim_taban", vec![n, int(base), up])
                }
            }
            (None, None) => Expr::new(ExprKind::Interp(vec![Part::Expr(x)]), span),
        };
        if sp.plus {
            e = call("__bicim_arti", vec![e]);
        }
        if sp.width > 0 {
            e = if sp.zero {
                call("__bicim_sifir", vec![e, int(sp.width as i64)])
            } else {
                let align = sp.align.unwrap_or(if numeric { '>' } else { '<' });
                call("__bicim_hizala", vec![e, int(sp.width as i64), s(align.to_string()), s(sp.fill.unwrap_or(' ').to_string())])
            };
        }
        Ok(e)
    }

    /// İşleç, kullanıcı tipi için bir operatör trait'ine mi gidiyor? (yerleşik tipler doğrudan)
    fn user_op(&self, ty: &Type, tr: &str) -> bool {
        !matches!(ty, Type::Int | Type::IntN(_) | Type::Float | Type::Str | Type::Bool | Type::Array(_) | Type::Void | Type::Unknown)
            && self.implements(ty, tr, 0)
    }

    fn implements(&self, ty: &Type, tr: &str, depth: usize) -> bool {
        if depth > 32 {
            return false;
        }
        if let Type::Param(p) = ty {
            return self.cur_bounds.get(p).is_some_and(|b| b.iter().any(|x| x == tr));
        }
        if let Type::Dyn(d) = ty {
            return d == tr || self.super_closure(d).iter().any(|x| x == tr);
        }
        let Some(head) = ty.head() else { return false };
        let Some(recs) = self.impls.get(tr) else { return false };
        for r in recs.iter().filter(|r| r.head == head) {
            let mut map = HashMap::new();
            if !unify(&r.self_ty, ty, &mut map) {
                continue;
            }
            let ok = r.bounds.iter().all(|(tp, bs)| {
                let t = map.get(tp).cloned().unwrap_or(Type::Void);
                bs.iter().all(|b| match self.inst_info.get(b).filter(|(_, a)| a.iter().any(has_rigid)) {
                    // açık sınır (`I: Iterator<T'>`): argümanlar eşleşmeden çıkan tiplerle somutlaşır
                    Some((base, oargs)) => {
                        let want: Vec<Type> = oargs.iter().map(|x| subst(&unprime(x), &map)).collect();
                        want.iter().all(is_concrete) && self.bound_cands(&t, base).contains(&want)
                    }
                    None => self.implements(&t, b, depth + 1),
                })
            });
            if ok && r.tparams.iter().all(|p| map.contains_key(p)) {
                return true;
            }
        }
        false
    }

    /// Generic çağrının tip argümanları sınırları karşılıyor mu?
    /// Trait'in tüm üst trait'leri (dolaylılar dahil; kendisi yalnızca döngü varsa).
    fn super_closure(&self, t: &str) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        let mut stack: Vec<String> = self.traits.get(t).map(|i| i.supers.clone()).unwrap_or_default();
        while let Some(s) = stack.pop() {
            if out.contains(&s) {
                continue;
            }
            if let Some(i) = self.traits.get(&s) {
                stack.extend(i.supers.iter().cloned());
            }
            out.push(s);
        }
        out
    }

    /// Sınır listesine üst trait'leri ekler (`T: A` ve `trait A: B` ise `T: B` de geçerlidir).
    fn expand_bounds(&self, bs: &[String]) -> Vec<String> {
        let mut out: Vec<String> = bs.to_vec();
        for b in bs {
            for s in self.super_closure(b) {
                if !out.contains(&s) {
                    out.push(s);
                }
            }
        }
        out
    }

    /// `ty` tipinin uyguladığı `base` generic trait'inin argüman listeleri (somut örnekler, şablonlar,
    /// soyut gövdede sınırlar, `dyn`).
    fn bound_cands(&self, ty: &Type, base: &str) -> Vec<Vec<Type>> {
        let mut out: Vec<Vec<Type>> = vec![];
        let mut names: Vec<String> = match ty {
            Type::Param(p) => self.cur_bounds.get(p).cloned().unwrap_or_default(),
            Type::Dyn(d) => std::iter::once(d.clone()).chain(self.super_closure(d)).collect(),
            _ => self.inst_info.keys().filter(|n| self.implements(ty, n, 0)).cloned().collect(),
        };
        names.sort();
        for n in names {
            if let Some((b, a)) = self.inst_info.get(&n) {
                if b == base && !out.contains(a) {
                    out.push(a.clone());
                }
            }
        }
        if !matches!(ty, Type::Param(_) | Type::Dyn(_)) {
            for (b, a, st) in &self.tmpl_info {
                let mut map = HashMap::new();
                if b == base && unify(st, ty, &mut map) {
                    let a: Vec<Type> = a.iter().map(|x| subst(x, &map)).collect();
                    if a.iter().all(is_concrete) && !out.contains(&a) {
                        out.push(a);
                    }
                }
            }
        }
        out
    }

    /// Açık bir sınırın (`K: Kaynak<T>`) argümanlarından çağrının tip parametrelerini çıkarır.
    fn infer_from_bounds(&self, bounds: &[(String, Vec<String>)], map: &mut HashMap<String, Type>, span: Span) -> R<()> {
        for (tp, bs) in bounds {
            for b in bs {
                let Some(t) = map.get(tp).cloned() else { continue };
                let Some((base, oargs)) = self.inst_info.get(b) else { continue };
                let pat: Vec<Type> = oargs.iter().map(unprime).collect();
                let mut vars = vec![];
                for p in &pat {
                    params_in(p, &mut vars);
                }
                if vars.iter().all(|v| map.contains_key(v)) {
                    continue;
                }
                let mut sols: Vec<HashMap<String, Type>> = vec![];
                for c in self.bound_cands(&t, base) {
                    let mut m2 = map.clone();
                    if pat.iter().zip(&c).all(|(p, a)| unify(p, a, &mut m2)) && !sols.contains(&m2) {
                        sols.push(m2);
                    }
                }
                match sols.len() {
                    0 => {
                        let shown = format!("{}<{}>", user_name(base), pat.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "));
                        return err(format!("'{}' tipi '{}' trait'ini uygulamıyor ({}: {} gerekli)", t, user_name(base), tp, shown), span);
                    }
                    1 => *map = sols.pop().unwrap(),
                    _ => {
                        let shown: Vec<String> = vars.iter().filter(|v| !map.contains_key(*v)).cloned().collect();
                        return err(
                            format!(
                                "'{}' tipi '{}' trait'ini birden fazla argümanla uyguluyor; '{}' çıkarılamıyor, tip notuyla belirtin",
                                t,
                                user_name(base),
                                shown.join(", ")
                            ),
                            span,
                        );
                    }
                }
            }
        }
        Ok(())
    }

    fn check_bounds(&self, name: &str, bounds: &[(String, Vec<String>)], map: &HashMap<String, Type>, span: Span) -> R<()> {
        for (tp, bs) in bounds {
            let Some(t) = map.get(tp) else { continue };
            for b in bs {
                if let Some((base, oargs)) = self.inst_info.get(b).filter(|(_, a)| a.iter().any(has_rigid)) {
                    // açık sınır: argümanlar çağrının tip argümanlarıyla somutlaşır
                    let want: Vec<Type> = oargs.iter().map(|x| subst(&unprime(x), map)).collect();
                    if !self.bound_cands(t, base).contains(&want) {
                        let n = name.split('<').next().unwrap_or(name);
                        let shown = format!("{}<{}>", user_name(base), want.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "));
                        return err(
                            format!("'{}' tipi '{}' trait'ini uygulamıyor ('{}' için {}: {} gerekli)", t, shown, n, tp, shown),
                            span,
                        );
                    }
                    continue;
                }
                if !self.implements(t, b, 0) {
                    let n = name.split('<').next().unwrap_or(name);
                    let hint = if b == "Show" && matches!(t, Type::Int | Type::Float | Type::Bool | Type::Str) {
                        format!(
                            "yerleşik tipler için 'impl Show' yazılamaz; '{}' tanımındaki '{}: Show' sınırını kaldırıp x.show() yerine to_str(x) kullanın (to_str her tipte çalışır)",
                            n, tp
                        )
                    } else if let Type::Param(p) = t {
                        format!("trait sınırı ekleyin: {}: {}", p, b)
                    } else {
                        format!("'impl {} for {}' ekleyin", b, t)
                    };
                    return err(
                        format!("'{}' tipi '{}' trait'ini uygulamıyor ('{}' için {}: {} gerekli; {})", t, b, n, tp, b, hint),
                        span,
                    );
                }
            }
        }
        Ok(())
    }

    // ---- dil sunucusu için sembol kaydı ----

    fn index_items(&mut self, structs: &[StructDef], enums: &[EnumDef], consts: &[ConstDef], traits: &[TraitDef]) {
        for s in structs {
            self.item_spans.insert(format!("type:{}", s.name), s.span);
            self.syms.push(Sym { span: s.span, hover: struct_summary(s), def: Some(s.span) });
            for f in &s.fields {
                self.item_spans.insert(format!("field:{}.{}", s.name, f.name), f.span);
                self.syms.push(Sym { span: f.span, hover: format!("{}.{}: {}", s.name, f.name, f.ty), def: Some(f.span) });
            }
        }
        for e in enums {
            self.item_spans.insert(format!("type:{}", e.name), e.span);
            self.syms.push(Sym { span: e.span, hover: enum_summary(e), def: Some(e.span) });
            for v in &e.variants {
                self.item_spans.insert(format!("variant:{}.{}", e.name, v.name), v.span);
                self.syms.push(Sym { span: v.span, hover: variant_summary(&e.name, v), def: Some(v.span) });
            }
        }
        for k in consts {
            self.item_spans.insert(format!("const:{}", k.name), k.span);
            self.syms.push(Sym { span: k.span, hover: format!("const {}: {}", k.name, k.ty), def: Some(k.span) });
        }
        for t in traits {
            self.item_spans.insert(format!("trait:{}", t.name), t.span);
            let ms: Vec<String> = t.methods.iter().map(|(m, has_body)| {
                format!("    {}{}", fn_summary(m), if *has_body { " { ... }" } else { ";" })
            }).collect();
            self.syms.push(Sym { span: t.span, hover: format!("trait {} {{\n{}\n}}", t.name, ms.join("\n")), def: Some(t.span) });
            for (m, _) in &t.methods {
                self.syms.push(Sym { span: m.span, hover: format!("{} // trait {}", fn_summary(m), t.name), def: Some(m.span) });
            }
        }
    }

    /// Generic gövdede trait sınırı üzerinden yapılan çağrı (`T::m()`, `x.m()`).
    fn record_trait_call(&mut self, sig: &str, span: Span) {
        if self.index {
            if let Some(f) = self.trait_sigs.get(sig) {
                let tr = sig.split("::").next().unwrap_or("");
                self.syms.push(Sym { span, hover: format!("{} // trait {}", fn_summary(f), tr), def: Some(f.span) });
            }
        }
    }

    /// Denetlenmiş bir ifadenin sembol kaydını ekler.
    fn record(&mut self, e: &Expr) {
        let span = e.span;
        let sym = match &e.kind {
            ExprKind::Var(n) => self.lookup(n).map(|v| Sym {
                span,
                hover: format!("{}: {}{}", n, v.ty, if v.mutable { " (değiştirilebilir)" } else { "" }),
                def: Some(v.def),
            }),
            ExprKind::Const(n) => Some(Sym {
                span,
                hover: format!("const {}: {}", n, e.ty),
                def: self.item_spans.get(&format!("const:{}", n)).copied(),
            }),
            ExprKind::FnRef(key) | ExprKind::Call { callee: Callee::Fn(key), .. } => {
                let base = key.split('<').next().unwrap_or(key);
                self.fns.get(base).filter(|_| !base.starts_with("__")).map(|f| Sym { span, hover: fn_summary(f), def: Some(f.span) })
            }
            ExprKind::Call { callee: Callee::Variant(i), .. } => match &e.ty {
                Type::Named(en, _) => self.env.enums.get(en).and_then(|ed| ed.variants.get(*i)).map(|v| Sym {
                    span,
                    hover: variant_summary(en, v),
                    def: self.item_spans.get(&format!("variant:{}.{}", en, v.name)).copied(),
                }),
                _ => None,
            },
            ExprKind::Field(obj, f) => match &obj.ty {
                Type::Named(sn, _) => Some(Sym {
                    span,
                    hover: format!("{}.{}: {}", sn, f, e.ty),
                    def: self.item_spans.get(&format!("field:{}.{}", sn, f)).copied(),
                }),
                _ => None,
            },
            ExprKind::StructLit(name, fields) => {
                for (fname, fe, fspan) in fields {
                    self.syms.push(Sym {
                        span: *fspan,
                        hover: format!("{}.{}: {}", name, fname, fe.ty),
                        def: self.item_spans.get(&format!("field:{}.{}", name, fname)).copied(),
                    });
                }
                self.env.structs.get(name).map(|s| Sym {
                    span,
                    hover: struct_summary(s),
                    def: self.item_spans.get(&format!("type:{}", name)).copied(),
                })
            }
            _ => None,
        };
        if let Some(s) = sym {
            self.syms.push(s);
        }
    }

    // ---- kapsamlar ----

    fn declare(&mut self, name: &str, info: VarInfo, span: Span) -> R<()> {
        if name == "_" {
            return Ok(());
        }
        if self.consts.contains_key(name) {
            return err(format!("'{}' bir sabitin adı; başka bir ad seçin", name), span);
        }
        if self.scopes.iter().any(|s| s.contains_key(name)) {
            return err(format!("'{}' zaten tanımlı (alang gölgelemeye izin vermez)", name), span);
        }
        let mut info = info;
        info.def = span;
        if self.index {
            let m = if info.mutable { " (değiştirilebilir)" } else { "" };
            self.syms.push(Sym { span, hover: format!("{}: {}{}", name, info.ty, m), def: Some(span) });
        }
        self.scopes.last_mut().unwrap().insert(name.to_string(), info);
        Ok(())
    }

    /// Kullanılmayan değişken uyarısı için yerel değişkeni kaydeder.
    fn note_local(&mut self, name: &str, span: Span) {
        if !name.starts_with('_') && span != Span::default() {
            self.locals.push((name.to_string(), span));
        }
    }

    fn lookup(&self, name: &str) -> Option<&VarInfo> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }

    /// Değişkeni bulur; bir kapanışın dışında tanımlıysa kapanışın yakaladıklarına ekler.
    /// (tip, değiştirilebilir mi). Yakalanan değişkenler kapanış içinde değiştirilemez.
    fn lookup_var(&mut self, name: &str) -> Option<(Type, bool)> {
        let idx = self.scopes.iter().rposition(|s| s.contains_key(name))?;
        let info = &self.scopes[idx][name];
        self.used.insert(info.def);
        let (ty, mutable) = (info.ty.clone(), info.mutable);
        let mut captured = false;
        for fr in self.lambdas.iter_mut() {
            if idx < fr.base {
                captured = true;
                if !fr.captures.iter().any(|(n, _)| n == name) {
                    fr.captures.push((name.to_string(), ty.clone()));
                }
            }
        }
        Some((ty, mutable && !captured))
    }

    /// Tanımsız bir değişken adı için öneri: görünen değişkenler, sabitler ve fonksiyonlar.
    fn suggest_var(&self, n: &str) -> String {
        let vars = self.scopes.iter().flat_map(|s| s.keys().map(String::as_str));
        let consts = self.consts.keys().map(String::as_str);
        let fns = self.fns.keys().map(String::as_str);
        did_you_mean(n, vars.chain(consts).chain(fns))
    }

    /// Tanımsız bir fonksiyon adı için öneri.
    fn suggest_fn(&self, n: &str) -> String {
        let fns = self.fns.keys().map(String::as_str);
        let builtins = crate::lsp::BUILTINS.iter().map(|(b, _)| *b);
        let vars = self.scopes.iter().flat_map(|s| s.keys().map(String::as_str));
        did_you_mean(n, fns.chain(builtins).chain(vars))
    }

    /// Bilinmeyen bir tip adı için öneri.
    fn suggest_type(&self, n: &str) -> String {
        let builtin = ["int", "float", "bool", "str", "i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64"];
        did_you_mean(n, self.arity.keys().map(String::as_str).chain(builtin))
    }

    /// Tipin metotları arasında öneri.
    fn suggest_method(&self, ty: &Type, m: &str) -> String {
        let Some(h) = ty.head() else { return String::new() };
        let pre = format!("{}::", h);
        did_you_mean(m, self.fns.keys().filter_map(|k| k.strip_prefix(pre.as_str())))
    }

    /// Değişken içinde bulunduğumuz kapanışın dışında mı tanımlı?
    fn is_captured(&self, name: &str) -> bool {
        match (self.scopes.iter().rposition(|s| s.contains_key(name)), self.lambdas.last()) {
            (Some(i), Some(fr)) => i < fr.base,
            _ => false,
        }
    }

    fn immutable_msg(&self, root: &str, what: &str) -> String {
        if self.is_captured(root) {
            format!(
                "'{}' kapanış tarafından yakalandı; kapanışlar değerleri kopyalayarak yakalar ve bu kopyalar değiştirilemez (paylaşılan, değiştirilebilir bir değer için Shared::new(...) kullanın)",
                root
            )
        } else {
            format!("'{}' değiştirilemez; {}", root, what)
        }
    }

    /// Adı verilen varyantı içeren tek enum.
    fn find_variant(&self, name: &str, expected: Option<&Type>, span: Span) -> R<Option<String>> {
        // beklenen tip bu varyantı içeren bir enum'sa belirsizlik yoktur
        if let Some(Type::Named(en, _)) = expected {
            if self.env.enums.get(en).is_some_and(|e| e.variants.iter().any(|v| v.name == name)) {
                return Ok(Some(en.clone()));
            }
        }
        let mut owners: Vec<&str> = self
            .env
            .enums
            .iter()
            .filter(|(_, e)| e.variants.iter().any(|v| v.name == name))
            .map(|(n, _)| n.as_str())
            .collect();
        owners.sort();
        match owners.len() {
            0 => Ok(None),
            1 => Ok(Some(owners[0].to_string())),
            _ => err(
                format!("'{}' birden fazla enum'da var ({}); 'Enum::{}' biçiminde yazın", name, owners.join(", "), name),
                span,
            ),
        }
    }

    // ---- deyimler ----

    fn block(&mut self, stmts: &mut [Stmt]) -> R<()> {
        self.scopes.push(HashMap::new());
        for s in stmts.iter_mut() {
            self.stmt(s)?;
        }
        self.scopes.pop();
        Ok(())
    }

    fn expect_ty(&mut self, e: &mut Expr, ty: &Type) -> R<()> {
        let t = self.expr(e, Some(ty))?;
        if t != *ty {
            return Err(mismatch(ty, &t, e.span));
        }
        Ok(())
    }

    fn stmt(&mut self, s: &mut Stmt) -> R<()> {
        let mut replace: Option<Stmt> = None;
        match s {
            Stmt::Let { name, mutable, ty, value, span } => {
                if let Some(t) = ty {
                    self.check_finite(t, *span)?;
                }
                let vt = self.expr(value, ty.as_ref())?;
                if vt == Type::Void {
                    return err("bu ifadenin değeri yok (void)", value.span);
                }
                if let Some(t) = ty {
                    if *t != vt {
                        return Err(mismatch(t, &vt, value.span));
                    }
                }
                self.declare(name, VarInfo { ty: vt, mutable: *mutable, def: Span::default() }, *span)?;
                self.note_local(name, *span);
            }
            Stmt::Assign { target, op, value, span } => {
                let orig = op.map(|_| target.clone());
                let (tt, root, m) = self.place(target)?;
                if let (Some(o), Some(orig)) = (*op, orig) {
                    if op_trait(o).is_some_and(|(tr, _)| self.user_op(&tt, tr)) {
                        // a += b  =>  a = a + b  (a.add(b))
                        let v = std::mem::replace(value, Expr::new(ExprKind::Int(0), *span));
                        *value = Expr::new(ExprKind::Binary(o, Box::new(orig), Box::new(v)), *span);
                        *op = None;
                    }
                }
                if !m {
                    return err(
                        self.immutable_msg(&root, "değiştirmek için 'var' ile tanımlayın (parametreler için 'inout')"),
                        target.span,
                    );
                }
                let vt = self.expr(value, Some(&tt))?;
                match op {
                    None => {
                        if vt != tt {
                            return Err(mismatch(&tt, &vt, value.span));
                        }
                    }
                    Some(op) => {
                        let rt = self.binop_type(*op, &tt, &vt, *span)?;
                        if rt != tt {
                            return err(format!("'{}=' sonucu '{}' tipinde, hedef '{}' tipinde", op.symbol(), rt, tt), *span);
                        }
                    }
                }
            }
            Stmt::Expr(e) => {
                self.expr(e, None)?;
            }
            Stmt::Return { value, span } if self.ret == Type::Unknown => {
                // dönüş tipi yazılmamış bir kapanış: ilk return tipi belirler
                self.ret = match value {
                    None => Type::Void,
                    Some(e) => self.expr(e, None)?,
                };
                let _ = span;
            }
            Stmt::Return { value, span } => match value {
                None if self.ret != Type::Void => {
                    return err(format!("'{}' tipinde bir değer döndürülmeli", self.ret), *span);
                }
                None => {}
                Some(e) => {
                    if self.ret == Type::Void {
                        return err("bu fonksiyon değer döndürmez", e.span);
                    }
                    let want = self.ret.clone();
                    let t = self.expr(e, Some(&want))?;
                    if t != want {
                        return Err(mismatch(&want, &t, e.span));
                    }
                }
            },
            Stmt::If { cond, then, els } => {
                self.expect_ty(cond, &Type::Bool)?;
                self.block(then)?;
                if let Some(b) = els {
                    self.block(b)?;
                }
            }
            Stmt::While { cond, body } => {
                self.expect_ty(cond, &Type::Bool)?;
                self.loop_body(body)?;
            }
            Stmt::ForRange { var, start, end, body, span } => {
                self.expect_ty(start, &Type::Int)?;
                self.expect_ty(end, &Type::Int)?;
                self.scopes.push(HashMap::new());
                self.declare(var, VarInfo { ty: Type::Int, mutable: false, def: Span::default() }, *span)?;
                self.note_local(var, *span);
                self.loop_body(body)?;
                self.scopes.pop();
            }
            Stmt::ForEach { var, iter, body, span } => {
                let mut it = self.expr(iter, None)?;
                if matches!(&it, Type::Named(n, _) if n == "Map" || n == "Set") {
                    // for (k, v) in m  =>  for (k, v) in m.items()
                    let old = std::mem::replace(iter, Expr::new(ExprKind::Int(0), *span));
                    let ispan = old.span;
                    *iter = Expr::new(ExprKind::Call { callee: Callee::Method(Box::new(old), "items".into()), args: vec![], parens: true }, ispan);
                    it = self.expr(iter, None)?;
                }
                let elem = match it {
                    Type::Array(t) => *t,
                    Type::Str => return err("metin üzerinde döngü için .chars() kullanın: for c in s.chars() { ... }", iter.span),
                    other
                        if matches!(other, Type::Param(_))
                            || other.head().is_some_and(|h| {
                                let k = format!("{}::next", h);
                                self.fns.contains_key(&k) || self.overloads.contains_key(&k)
                            }) =>
                    {
                        let it_expr = std::mem::replace(iter, Expr::new(ExprKind::Int(0), *span));
                        replace = Some(self.for_iter(var.clone(), it_expr, std::mem::take(body), other, *span)?);
                        Type::Void
                    }
                    other => {
                        return err(
                            format!("'for ... in' bir dizi, aralık (a..b) ya da next(inout self) -> Option<T> metodu olan bir tip ister, '{}' verildi", other),
                            iter.span,
                        )
                    }
                };
                if replace.is_none() {
                    self.scopes.push(HashMap::new());
                    self.declare(var, VarInfo { ty: elem, mutable: false, def: Span::default() }, *span)?;
                    self.note_local(var, *span);
                    self.loop_body(body)?;
                    self.scopes.pop();
                }
            }
            Stmt::Break(span) | Stmt::Continue(span) => {
                if self.loops == 0 {
                    return err("'break' ve 'continue' yalnızca döngü içinde kullanılabilir", *span);
                }
            }
            Stmt::Match { scrutinee, arms, span } => {
                self.check_match(scrutinee, arms, *span, None)?;
            }
            Stmt::Labeled { label, body, span } => {
                if self.labels.contains(label) {
                    return err(format!("döngü etiketi '{} zaten kullanımda (iç içe döngüler farklı etiketler almalı)", label), *span);
                }
                self.labels.push(label.clone());
                let r = self.stmt(body);
                self.labels.pop();
                r?;
                // yineleyici döngüsü `if true { var it = ...; while ... }` biçimine açıldıysa etiket while'a geçer
                if let Stmt::If { then, .. } = &mut **body {
                    if let Some(w) = then.last_mut().filter(|w| matches!(w, Stmt::While { .. })) {
                        let inner = std::mem::replace(w, Stmt::Break(*span));
                        *w = Stmt::Labeled { label: label.clone(), body: Box::new(inner), span: *span };
                        let b = std::mem::replace(&mut **body, Stmt::Break(*span));
                        replace = Some(b);
                    }
                }
            }
            Stmt::BreakTo(label, span) | Stmt::ContinueTo(label, span) => {
                if !self.labels.contains(label) {
                    return err(format!("döngü etiketi '{} bulunamadı (etiket döngünün başına yazılır: '{}: for ...)", label, label), *span);
                }
            }
        }
        if let Some(n) = replace {
            *s = n;
        }
        Ok(())
    }

    /// `for x in it` (it: next(inout self) -> Option<T> metodu olan bir tip) =>
    /// `{ var __itN = it; while true { match __itN.next() { Some(x) => gövde, _ => break } } }`
    fn for_iter(&mut self, var: String, iter: Expr, body: Vec<Stmt>, it: Type, span: Span) -> R<Stmt> {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let tmp = format!("__it{}", N.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
        self.scopes.push(HashMap::new());
        let r = (|| -> R<Stmt> {
            self.declare(&tmp, VarInfo { ty: it.clone(), mutable: true, def: Span::default() }, span)?;
            let call = || {
                let recv = Expr::new(ExprKind::Var(tmp.clone()), span);
                Expr::new(ExprKind::Call { callee: Callee::Method(Box::new(recv), "next".into()), args: vec![], parens: true }, span)
            };
            let mut probe = call();
            let rt = match self.expr(&mut probe, None) {
                Err(_) if matches!(it, Type::Param(_)) => {
                    return err(format!("'for ... in' '{}' tipinde gezinemez; tip parametresine sınır ekleyin: {}: Iterator<Eleman>", it, it), span)
                }
                r => r?,
            };
            if !matches!(&rt, Type::Named(n, a) if n == "Option" && a.len() == 1) {
                return err(format!("'for ... in' için '{}' tipinin next() metodu Option<T> döndürmeli ('{}' döndürüyor)", it, rt), span);
            }
            let pat = |kind| Pattern { kind, span };
            let some = pat(PatKind::Variant { enum_name: None, name: "Some".into(), subs: vec![pat(PatKind::Bind(var.clone()))], idx: 0 });
            let arms = vec![
                Arm { pats: vec![some], guard: None, body },
                Arm { pats: vec![pat(PatKind::Wildcard)], guard: None, body: vec![Stmt::Break(span)] },
            ];
            let mut cond = Expr::new(ExprKind::Bool(true), span);
            cond.ty = Type::Bool;
            let mut w = Stmt::While { cond: cond.clone(), body: vec![Stmt::Match { scrutinee: call(), arms, span }] };
            self.stmt(&mut w)?;
            let decl = Stmt::Let { name: tmp.clone(), mutable: true, ty: None, value: iter, span };
            Ok(Stmt::If { cond, then: vec![decl, w], els: None })
        })();
        self.scopes.pop();
        r
    }

    /// Bir `if`/`match` ifadesinin dalı: son `Expr` deyimi dalın değeridir.
    /// Dal her yolda çıkıyorsa (return, break, continue, panic, exit) `None` döner.
    fn value_block(&mut self, stmts: &mut [Stmt], expected: Option<&Type>, span: Span) -> R<Option<Type>> {
        self.scopes.push(HashMap::new());
        let r = (|| -> R<Option<Type>> {
            let Some((last, init)) = stmts.split_last_mut() else {
                return err("bu dal bir değer üretmeli", span);
            };
            for s in init.iter_mut() {
                self.stmt(s)?;
            }
            let t = match &mut *last {
                Stmt::Expr(e) => {
                    let t = self.expr(e, expected)?;
                    (t != Type::Void).then_some(t)
                }
                s => {
                    self.stmt(s)?;
                    None
                }
            };
            if t.is_none() && !diverges(&[last.clone()]) && !diverges(init) {
                let sp = match last {
                    Stmt::Expr(e) => e.span,
                    _ => span,
                };
                return err("bu dal bir değer üretmiyor; dalın son satırı noktalı virgülsüz bir ifade olmalı", sp);
            }
            Ok(t)
        })();
        self.scopes.pop();
        r
    }

    /// İfade olarak `if`.
    fn if_expr(&mut self, cond: &mut Expr, then: &mut [Stmt], els: Option<&mut Vec<Stmt>>, expected: Option<&Type>, span: Span) -> R<Type> {
        self.expect_ty(cond, &Type::Bool)?;
        let Some(els) = els else {
            self.block(then)?;
            if let Some(Stmt::Expr(e)) = then.last() {
                if e.ty != Type::Void && expected != Some(&Type::Void) {
                    return err("'else' dalı olmayan bir 'if' değer üretemez; bir 'else' dalı ekleyin", span);
                }
            }
            return Ok(Type::Void);
        };
        if expected == Some(&Type::Void) {
            self.block(then)?;
            self.block(els)?;
            return Ok(Type::Void);
        }
        let a = self.value_block(then, expected, span)?;
        let want = a.clone().or_else(|| expected.cloned());
        let b = self.value_block(els, want.as_ref(), span)?;
        let unified = unify_branches(a, b, els_span(els, span))?;
        Ok(unified.or_else(|| expected.cloned()).unwrap_or(Type::Void))
    }

    fn loop_body(&mut self, body: &mut [Stmt]) -> R<()> {
        self.loops += 1;
        let r = self.block(body);
        self.loops -= 1;
        r
    }

/// `value`: ifade olarak match için (beklenen tip); dönüş, kolların ortak tipidir.
    fn check_match(&mut self, scrutinee: &mut Expr, arms: &mut [Arm], span: Span, value: Option<Option<&Type>>) -> R<Type> {
        let st = self.expr(scrutinee, None)?;
        if st == Type::Void {
            return err("değeri olmayan bir ifade eşleştirilemez", scrutinee.span);
        }
        let variants = self.env.enum_variants(&st);
        let mut covered: HashSet<usize> = HashSet::new();
        let mut catch_all = false;
        let (mut t_cov, mut f_cov) = (false, false);
        let mut result: Option<Type> = None;
        for arm in arms.iter_mut() {
            self.scopes.push(HashMap::new());
            let multi = arm.pats.len() > 1;
            for pat in arm.pats.iter_mut() {
                let cov = self.check_pattern(pat, &st, multi)?;
                if arm.guard.is_some() {
                    continue;
                }
                match cov {
                    Cov::All => catch_all = true,
                    Cov::Variant(i) => {
                        covered.insert(i);
                    }
                    Cov::Bool(true) => t_cov = true,
                    Cov::Bool(false) => f_cov = true,
                    Cov::Partial => {}
                }
            }
            if let Some(g) = &mut arm.guard {
                if let Err(e) = self.expect_ty(g, &Type::Bool) {
                    self.scopes.pop();
                    return Err(e);
                }
            }
            let r = match value {
                None => self.block(&mut arm.body),
                Some(exp) => {
                    let want = result.clone().or_else(|| exp.cloned());
                    let aspan = arm.pats[0].span;
                    match self.value_block(&mut arm.body, want.as_ref(), aspan) {
                        Ok(t) => {
                            let sp = els_span(&arm.body, aspan);
                            unify_branches(result.clone(), t, sp).map(|u| result = u)
                        }
                        Err(e) => Err(e),
                    }
                }
            };
            self.scopes.pop();
            r?;
        }
        // her değeri yakalayan bir koldan sonraki kollar hiçbir zaman seçilmez
        let mut catch_all_arm: Option<String> = None;
        for arm in arms.iter() {
            if let Some(prev) = &catch_all_arm {
                return err(format!("bu kol hiçbir zaman seçilmez: önceki '{}' kolu her değeri yakalar", prev), arm.pats[0].span);
            }
            if arm.guard.is_none() {
                for p in &arm.pats {
                    match &p.kind {
                        PatKind::Wildcard => catch_all_arm = Some("_".into()),
                        PatKind::Bind(n) => catch_all_arm = Some(n.clone()),
                        _ => {}
                    }
                }
            }
        }
        let _ = (&variants, &covered, catch_all, t_cov, f_cov);
        // kapsayıcılık: eşleşmeyen bir değer örneği aranır (Maranget'in "usefulness" algoritması)
        // korumalı (`if`) kollar kapsayıcılığa sayılmaz
        let rows: Vec<Vec<Pat>> = arms.iter().filter(|a| a.guard.is_none()).flat_map(|a| a.pats.iter().map(|p| vec![Pat::of(p)])).collect();
        if let Some(w) = self.witness(&rows, std::slice::from_ref(&st), 0) {
            let shown = self.show_pat(&w[0], &st);
            return err(format!("match tüm durumları kapsamıyor (eksik: {}); eksikleri ekleyin ya da '_' kolu kullanın", shown), span);
        }
        Ok(match value {
            None => Type::Void,
            Some(exp) => result.or_else(|| exp.cloned()).unwrap_or(Type::Void),
        })
    }

    /// Bir tipin kurucuları: (ad, alt tipler). `None`: sonsuz ya da açık küme (int, str, ...).
    fn ctors(&self, t: &Type) -> Option<Vec<(Ctor, Vec<Type>)>> {
        if *t == Type::Bool {
            return Some(vec![(Ctor::Bool(false), vec![]), (Ctor::Bool(true), vec![])]);
        }
        if let Type::Named(n, _) = t {
            if tuple_arity(n).is_some() {
                let fs = self.env.struct_fields(t)?;
                return Some(vec![(Ctor::Tuple, fs.into_iter().map(|(_, t)| t).collect())]);
            }
        }
        let vs = self.env.enum_variants(t)?;
        Some(vs.into_iter().enumerate().map(|(i, (_, ts))| (Ctor::Variant(i), ts)).collect())
    }

    /// `rows` matrisinin kapsamadığı bir değer örneği (tipler `tys`); kapsıyorsa `None`.
    fn witness(&self, rows: &[Vec<Pat>], tys: &[Type], depth: usize) -> Option<Vec<Pat>> {
        if tys.is_empty() {
            return rows.is_empty().then(Vec::new);
        }
        if depth > 64 {
            return None;
        }
        let t = &tys[0];
        if let Type::Array(et) = t {
            // dizi desenleri: 0..=L uzunlukları ve "L+1 ya da daha fazla" elemanlı diziler ayrı kurucular sayılır
            let lens: Vec<usize> = rows.iter().filter_map(|r| match &r[0] {
                Pat::Ctor(Ctor::Arr { pre, post, .. }, _) => Some(pre + post),
                _ => None,
            }).collect();
            if let Some(&l) = lens.iter().max() {
                for (k, var) in (0..=l).map(|k| (k, false)).chain([(l + 1, true)]) {
                    let spec: Vec<Vec<Pat>> = rows
                        .iter()
                        .filter_map(|r| {
                            let subs: Vec<Pat> = match &r[0] {
                                Pat::Wild => vec![Pat::Wild; k],
                                Pat::Ctor(Ctor::Arr { pre, post, var: false }, s) => {
                                    if var || pre + post != k {
                                        return None;
                                    }
                                    s.clone()
                                }
                                Pat::Ctor(Ctor::Arr { pre, post, var: true }, s) => {
                                    if pre + post > k {
                                        return None;
                                    }
                                    let mut v = s[..*pre].to_vec();
                                    v.extend(std::iter::repeat_n(Pat::Wild, k - pre - post));
                                    v.extend(s[*pre..].iter().cloned());
                                    v
                                }
                                Pat::Ctor(..) => return None,
                            };
                            Some(subs.into_iter().chain(r[1..].iter().cloned()).collect())
                        })
                        .collect();
                    let tys2: Vec<Type> = std::iter::repeat_n((**et).clone(), k).chain(tys[1..].iter().cloned()).collect();
                    if let Some(mut w) = self.witness(&spec, &tys2, depth + 1) {
                        let rest = w.split_off(k);
                        let mut out = vec![Pat::Ctor(Ctor::Arr { pre: k, post: 0, var }, w)];
                        out.extend(rest);
                        return Some(out);
                    }
                }
                return None;
            }
        }
        let heads: Vec<&Ctor> = rows.iter().filter_map(|r| match &r[0] {
            Pat::Ctor(c, _) => Some(c),
            Pat::Wild => None,
        }).collect();
        let all = self.ctors(t);
        let complete = all.as_ref().is_some_and(|cs| !cs.is_empty() && cs.iter().all(|(c, _)| heads.contains(&c)));
        if complete {
            for (c, sub) in all.unwrap() {
                let spec: Vec<Vec<Pat>> = rows
                    .iter()
                    .filter_map(|r| match &r[0] {
                        Pat::Ctor(c2, subs) if *c2 == c => Some(subs.iter().cloned().chain(r[1..].iter().cloned()).collect()),
                        Pat::Ctor(..) => None,
                        Pat::Wild => Some(std::iter::repeat_n(Pat::Wild, sub.len()).chain(r[1..].iter().cloned()).collect()),
                    })
                    .collect();
                let tys2: Vec<Type> = sub.iter().cloned().chain(tys[1..].iter().cloned()).collect();
                if let Some(mut w) = self.witness(&spec, &tys2, depth + 1) {
                    let rest = w.split_off(sub.len());
                    let mut out = vec![Pat::Ctor(c, w)];
                    out.extend(rest);
                    return Some(out);
                }
            }
            return None;
        }
        let def: Vec<Vec<Pat>> = rows.iter().filter(|r| matches!(r[0], Pat::Wild)).map(|r| r[1..].to_vec()).collect();
        let w = self.witness(&def, &tys[1..], depth + 1)?;
        // eksik bir kurucu (varsa), yoksa `_`
        let first = match all {
            Some(cs) if !heads.is_empty() => match cs.into_iter().find(|(c, _)| !heads.contains(&c)) {
                Some((c, sub)) => Pat::Ctor(c, vec![Pat::Wild; sub.len()]),
                None => Pat::Wild,
            },
            _ => Pat::Wild,
        };
        let mut out = vec![first];
        out.extend(w);
        Some(out)
    }

    /// Eksik desen örneğinin yazımı.
    fn show_pat(&self, p: &Pat, t: &Type) -> String {
        match p {
            Pat::Wild => "_".into(),
            Pat::Ctor(Ctor::Bool(b), _) => b.to_string(),
            Pat::Ctor(Ctor::Lit(s), _) => s.clone(),
            Pat::Ctor(Ctor::Arr { var, .. }, subs) => {
                let et = match t {
                    Type::Array(e) => (**e).clone(),
                    _ => Type::Void,
                };
                let mut parts: Vec<String> = subs.iter().map(|s| self.show_pat(s, &et)).collect();
                if *var {
                    parts.push("..".into());
                }
                format!("[{}]", parts.join(", "))
            }
            Pat::Ctor(Ctor::Tuple, subs) => {
                let fs = self.env.struct_fields(t).unwrap_or_default();
                let parts: Vec<String> = subs.iter().zip(fs).map(|(s, (_, ft))| self.show_pat(s, &ft)).collect();
                format!("({})", parts.join(", "))
            }
            Pat::Ctor(Ctor::Variant(i), subs) => {
                let vs = self.env.enum_variants(t).unwrap_or_default();
                let Some((name, ts)) = vs.get(*i) else { return "_".into() };
                let name = print_name(name).to_string();
                if subs.is_empty() {
                    name
                } else {
                    let parts: Vec<String> = subs.iter().zip(ts).map(|(s, ft)| self.show_pat(s, ft)).collect();
                    format!("{}({})", name, parts.join(", "))
                }
            }
        }
    }

    /// Deseni `st` tipine karşı denetler, bağlanan değişkenleri tanımlar ve neyi kapsadığını döndürür.
    fn check_pattern(&mut self, pat: &mut Pattern, st: &Type, multi: bool) -> R<Cov> {
        let variants = self.env.enum_variants(st);
        if let PatKind::Ident(n) = &pat.kind {
            let n = n.clone();
            let is_variant = variants.as_ref().is_some_and(|vs| vs.iter().any(|(vn, _)| *vn == n));
            if !is_variant && n.starts_with(|c: char| c.is_uppercase()) {
                // büyük harfli ad: büyük olasılıkla yanlış yazılmış bir varyant (yoksa her şeyi yakalardı)
                if let Some(vs) = &variants {
                    let s = did_you_mean(&n, vs.iter().map(|(vn, _)| vn.as_str()));
                    if !s.is_empty() {
                        return err(format!("'{}', '{}' tipinin bir varyantı değil{}", n, st, s), pat.span);
                    }
                }
            }
            pat.kind = if is_variant {
                PatKind::Variant { enum_name: None, name: n, subs: vec![], idx: 0 }
            } else {
                PatKind::Bind(n)
            };
        }
        let pspan = pat.span;
        match &mut pat.kind {
            PatKind::Wildcard => Ok(Cov::All),
            PatKind::Bind(n) => {
                if multi {
                    return err("'|' ile birleştirilen desenler değişken bağlayamaz", pspan);
                }
                self.declare(n, VarInfo { ty: st.clone(), mutable: false, def: Span::default() }, pspan)?;
                let n = n.clone();
                self.note_local(&n, pspan);
                Ok(Cov::All)
            }
            PatKind::Int(_) if !matches!(st, Type::Int | Type::IntN(_)) => Err(mismatch(st, &Type::Int, pspan)),
            PatKind::Str(_) if *st != Type::Str => Err(mismatch(st, &Type::Str, pspan)),
            PatKind::Bool(_) if *st != Type::Bool => Err(mismatch(st, &Type::Bool, pspan)),
            PatKind::Bool(b) => Ok(Cov::Bool(*b)),
            PatKind::Int(_) | PatKind::Str(_) => Ok(Cov::Partial),
            PatKind::Range(..) if !matches!(st, Type::Int | Type::IntN(_)) => Err(mismatch(st, &Type::Int, pspan)),
            PatKind::Range(..) => Ok(Cov::Partial),
            PatKind::Variant { enum_name, name, subs, idx } => {
                let Some(vs) = &variants else {
                    return err(format!("'{}' tipi bir enum değil; varyant deseni kullanılamaz", st), pspan);
                };
                if let (Some(en), Type::Named(sn, _)) = (enum_name.as_ref(), st) {
                    if en != sn {
                        return err(format!("desen '{}' enum'una ait, ama eşleşen değer '{}' tipinde", en, st), pspan);
                    }
                }
                let Some(i) = vs.iter().position(|(vn, _)| vn == name) else {
                    let s = did_you_mean(name, vs.iter().map(|(vn, _)| vn.as_str()));
                    return err(format!("'{}' enum'unda '{}' varyantı yok{}", st, name, s), pspan);
                };
                let payload = vs[i].1.clone();
                if subs.len() != payload.len() {
                    return err(
                        format!("'{}' varyantı {} değer taşır, desende {} verildi", name, payload.len(), subs.len()),
                        pspan,
                    );
                }
                *idx = i;
                let mut full = true;
                for (sp, t) in subs.iter_mut().zip(&payload) {
                    if !matches!(self.check_pattern(sp, t, multi)?, Cov::All) {
                        full = false;
                    }
                }
                Ok(if full { Cov::Variant(i) } else { Cov::Partial })
            }
            PatKind::Tuple(subs) => {
                let Some(fs) = self.env.struct_fields(st).filter(|_| matches!(st, Type::Named(n, _) if tuple_arity(n).is_some())) else {
                    return err(format!("'{}' tipi bir tuple değil; tuple deseni kullanılamaz", st), pspan);
                };
                if fs.len() != subs.len() {
                    return err(format!("'{}' tuple'ı {} eleman taşır, desende {} verildi", st, fs.len(), subs.len()), pspan);
                }
                let mut full = true;
                for (sp, (_, t)) in subs.iter_mut().zip(&fs) {
                    if !matches!(self.check_pattern(sp, t, multi)?, Cov::All) {
                        full = false;
                    }
                }
                Ok(if full { Cov::All } else { Cov::Partial })
            }
            PatKind::Slice { pre, rest, post } => {
                let Type::Array(et) = st else {
                    return err(format!("'{}' tipi bir dizi değil; dizi deseni kullanılamaz", st), pspan);
                };
                let et = (**et).clone();
                let mut full = rest.is_some();
                for sp in pre.iter_mut().chain(post.iter_mut()) {
                    if !matches!(self.check_pattern(sp, &et, multi)?, Cov::All) {
                        full = false;
                    }
                }
                if let Some(Some(n)) = rest {
                    if multi {
                        return err("'|' ile birleştirilen desenler değişken bağlayamaz", pspan);
                    }
                    let n = n.clone();
                    self.declare(&n, VarInfo { ty: st.clone(), mutable: false, def: Span::default() }, pspan)?;
                    self.note_local(&n, pspan);
                }
                Ok(if full && pre.is_empty() && post.is_empty() { Cov::All } else { Cov::Partial })
            }
            PatKind::Ident(_) => unreachable!(),
        }
    }

    /// Atanabilir bir yer: değişken, alan ya da dizi elemanı zinciri. (tip, kök değişken, değiştirilebilir mi)
    fn place(&mut self, e: &mut Expr) -> R<(Type, String, bool)> {
        let span = e.span;
        let r = match &mut e.kind {
            ExprKind::Var(n) => match self.lookup_var(n) {
                Some((t, m)) => (t, n.clone(), m),
                None if self.consts.contains_key(n.as_str()) => return err(format!("'{}' bir sabit; değiştirilemez", n), span),
                None => return err(format!("tanımsız değişken '{}'{}", n, self.suggest_var(n)), span),
            },
            ExprKind::Field(base, fname) => {
                let (bt, root, m) = self.place(base)?;
                (self.field_ty(&bt, fname, span)?, root, m)
            }
            ExprKind::Index(base, idx) => {
                let (bt, root, m) = self.place(base)?;
                self.expect_ty(idx, &Type::Int)?;
                match bt {
                    Type::Array(t) => (*t, root, m),
                    Type::Str => return err("metinler değiştirilemez ve indekslenemez; s.substr(i, j) ya da s.chars() kullanın", span),
                    other => return err(format!("'{}' tipi indekslenemez", other), span),
                }
            }
            _ => return err("atanabilir bir yer (değişken, alan ya da dizi elemanı) bekleniyordu", span),
        };
        e.ty = r.0.clone();
        if self.index {
            self.record(e);
        }
        Ok(r)
    }

    fn place_root_is_local(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Var(n) => self.lookup(n).is_some(),
            ExprKind::Field(b, _) | ExprKind::Index(b, _) => self.place_root_is_local(b),
            _ => false,
        }
    }

    fn field_ty(&self, bt: &Type, field: &str, span: Span) -> R<Type> {
        let tuple_field = field.strip_prefix('_').filter(|k| !k.is_empty() && k.chars().all(|c| c.is_ascii_digit()));
        if let Some(k) = tuple_field {
            match bt {
                Type::Named(n, _) if tuple_arity(n).is_some() => {
                    let fs = self.env.struct_fields(bt).unwrap_or_default();
                    if let Some((_, t)) = fs.iter().find(|(f, _)| f == field) {
                        return Ok(t.clone());
                    }
                    return err(format!("'{}' tuple'ında {}. eleman yok (elemanlar: 0..{})", bt, k, fs.len() - 1), span);
                }
                Type::Named(n, _) if self.env.structs.contains_key(n) => {}
                _ => return err(format!("'{}' tipi bir tuple değil; '.{}' yalnızca tuple'larda kullanılır", bt, k), span),
            }
        }
        if let Some(fs) = self.env.struct_fields(bt) {
            if let Type::Named(sn, _) = bt {
                self.visible_field(sn, field, span)?;
            }
            if let Some((_, t)) = fs.iter().find(|(n, _)| n == field) {
                return Ok(t.clone());
            }
            let s = did_you_mean(field, fs.iter().map(|(n, _)| n.as_str()));
            return err(format!("'{}' tipinde '{}' alanı yok{}", bt, field, s), span);
        }
        if self.env.enum_variants(bt).is_some() {
            return err(format!("'{}' bir enum; içindeki değerlere 'match' ile erişin", bt), span);
        }
        err(format!("'{}' tipinin alanı yok", bt), span)
    }

    fn binop_type(&self, op: BinOp, lt: &Type, rt: &Type, span: Span) -> R<Type> {
        use BinOp::*;
        let bad = || {
            let mut msg = format!("'{}' işlemi '{}' ve '{}' tiplerine uygulanamaz", op.symbol(), lt, rt);
            if matches!((lt, rt), (Type::Int, Type::Float) | (Type::Float, Type::Int)) {
                msg.push_str(" (dönüştürmek için to_int / to_float kullanın)");
            }
            msg.push_str(&int_hint(lt, rt));
            if let Some((tr, m)) = op_trait(op) {
                if lt == rt && matches!(lt, Type::Param(_)) {
                    msg.push_str(&format!(" (tip parametresine sınır ekleyin: {}: {})", lt, tr));
                } else if lt == rt && matches!(lt, Type::Named(..)) {
                    msg.push_str(&format!(" ('{}' için {} trait'ini uygulayın: impl {} for {} {{ fn {}(self, other: {}) -> {} {{ ... }} }})", lt, tr, tr, lt, m, lt, lt));
                }
            }
            Err(Error::new(msg, span))
        };
        let same_w = matches!((lt, rt), (Type::IntN(a), Type::IntN(b)) if a == b);
        match op {
            Add | Sub | Mul | Div | Mod | BitAnd | BitOr | BitXor if same_w => return Ok(lt.clone()),
            Shl | Shr if matches!(lt, Type::IntN(_)) && matches!(rt, Type::Int | Type::IntN(_)) => return Ok(lt.clone()),
            Lt | Le | Gt | Ge if same_w => return Ok(Type::Bool),
            _ => {}
        }
        match op {
            Add => match (lt, rt) {
                (Type::Int, Type::Int) => Ok(Type::Int),
                (Type::Float, Type::Float) => Ok(Type::Float),
                (Type::Str, Type::Str) => Ok(Type::Str),
                (Type::Array(a), Type::Array(b)) if a == b => Ok(lt.clone()),
                _ => bad(),
            },
            BitAnd | BitOr | BitXor => match (lt, rt) {
                (Type::Int, Type::Int) => Ok(Type::Int),
                (Type::Bool, Type::Bool) => Ok(Type::Bool),
                _ => bad(),
            },
            Shl | Shr => match (lt, rt) {
                (Type::Int, Type::Int) => Ok(Type::Int),
                _ => bad(),
            },
            Sub | Mul | Div | Mod => match (lt, rt) {
                (Type::Int, Type::Int) => Ok(Type::Int),
                (Type::Float, Type::Float) => Ok(Type::Float),
                _ => bad(),
            },
            Lt | Le | Gt | Ge => {
                if lt == rt && matches!(lt, Type::Int | Type::Float | Type::Str) {
                    Ok(Type::Bool)
                } else if lt == rt && matches!(lt, Type::Param(_) | Type::Named(..) | Type::Array(_)) {
                    err(
                        format!("'{}' işlemi için '{}' tipi Ord trait'ini uygulamalı (generic kodda: T: Ord)", op.symbol(), lt),
                        span,
                    )
                } else {
                    bad()
                }
            }
            Eq | Ne => {
                if matches!(lt, Type::Fn(..)) {
                    err("fonksiyonlar karşılaştırılamaz", span)
                } else if lt == rt && *lt != Type::Void {
                    Ok(Type::Bool)
                } else {
                    bad()
                }
            }
            And | Or => {
                if *lt == Type::Bool && *rt == Type::Bool {
                    Ok(Type::Bool)
                } else {
                    bad()
                }
            }
        }
    }

    // ---- ifadeler ----

    fn expr(&mut self, e: &mut Expr, expected: Option<&Type>) -> R<Type> {
        let fresh = e.ty == Type::Unknown;
        let r = self.expr_body(e, expected);
        if fresh && self.index && r.is_ok() {
            self.record(e);
        }
        if fresh && r.is_ok() {
            self.visible_expr(e)?;
        }
        // beklenen tip `dyn Trait` ise trait'i uygulayan değer kendiliğinden çevrilir
        if let (Ok(t), Some(Type::Dyn(tr))) = (&r, expected) {
            if !matches!(t, Type::Dyn(_) | Type::Unknown | Type::Void) && self.implements(t, tr, 0) {
                let tr = tr.clone();
                let t = t.clone();
                let vt = self.vtable(&tr, &t, e.span)?;
                let span = e.span;
                let inner = std::mem::replace(e, Expr::new(ExprKind::Int(0), span));
                *e = Expr::new(ExprKind::ToDyn(Box::new(inner), vt), span);
                e.ty = Type::Dyn(tr);
                return Ok(e.ty.clone());
            }
            if !matches!(t, Type::Dyn(_) | Type::Unknown | Type::Void | Type::Param(_))
                && self.trait_names.contains(tr)
            {
                return err(
                    &format!(
                        "'{}' tipi '{}' trait'ini uygulamıyor; 'dyn {}' olarak kullanılamaz (bir 'impl {} for {}' bloğu ekleyin)",
                        t, tr, tr, tr, t
                    ),
                    e.span,
                );
            }
        }
        r
    }

    /// Trait'in `dyn` üzerinden çağrılabilen metotları: alıcısı `self` (inout olmayan) olan ve
    /// imzasında başka yerde `Self` geçmeyen metotlar; trait'in kendisi, sonra üst trait'leri.
    fn dyn_slots(&self, tr: &str) -> Vec<DynSlot> {
        let mut order = vec![tr.to_string()];
        let mut sups = self.super_closure(tr);
        sups.sort();
        order.extend(sups.into_iter().filter(|s| s != tr));
        let mut out: Vec<DynSlot> = vec![];
        for t in order {
            let Some(info) = self.traits.get(&t) else { continue };
            for (m, _) in &info.raw {
                let Some(sig) = self.trait_sigs.get(&format!("{}::{}", t, m.name)) else { continue };
                let Some(first) = sig.params.first() else { continue };
                // kendi tip parametresi olan (generic) metotlar vtable'a giremez
                if first.name != "self" || first.inout || !m.tparams.is_empty() || out.iter().any(|s| s.name == m.name) {
                    continue;
                }
                let rest: Vec<Type> = sig.params[1..].iter().map(|p| p.ty.clone()).collect();
                if rest.iter().chain([&sig.ret]).any(mentions_self) || sig.params[1..].iter().any(|p| p.inout) {
                    continue;
                }
                out.push(DynSlot { name: m.name.clone(), tr: t.clone(), params: rest, ret: sig.ret.clone() });
            }
        }
        out
    }

    /// `ty` tipinin `tr` için metot tablosu (gerekirse oluşturur).
    fn vtable(&mut self, tr: &str, ty: &Type, span: Span) -> R<usize> {
        if self.abstract_mode || !is_concrete(ty) || matches!(ty, Type::Param(_)) {
            // generic şablon: tablo somut örneklerde kurulur
            return Ok(usize::MAX);
        }
        if let Some(&i) = self.vt_index.get(&(tr.to_string(), ty.clone())) {
            return Ok(i);
        }
        let head = ty.head().unwrap_or_default();
        let mut methods = vec![];
        for slot in self.dyn_slots(tr) {
            let mut full = format!("{}::{}", head, slot.name);
            if slot.tr.contains('<') {
                let found = self.overloads.get(&full).and_then(|cs| {
                    cs.iter().find(|c| {
                        let n: usize = c.rsplit('@').next().and_then(|x| x.parse().ok()).unwrap_or(usize::MAX);
                        self.inst_names.get(n) == Some(&slot.tr)
                    })
                });
                if let Some(f) = found {
                    full = f.clone();
                }
            }
            let mut recv = Expr::new(ExprKind::Var("self".into()), span);
            recv.ty = ty.clone();
            let mut args = vec![Arg { inout: false, expr: recv, span }];
            for p in &slot.params {
                let mut x = Expr::new(ExprKind::Var("_".into()), span);
                x.ty = p.clone();
                args.push(Arg { inout: false, expr: x, span });
            }
            let (key, _) = self.call_fn(&full, &mut args, Some((ty.clone(), None)), &[], None, span)?;
            methods.push(key);
        }
        let i = self.vtables.len();
        self.vtables.push(VTable { tr: tr.to_string(), ty: ty.clone(), methods });
        self.vt_index.insert((tr.to_string(), ty.clone()), i);
        Ok(i)
    }

    fn expr_body(&mut self, e: &mut Expr, expected: Option<&Type>) -> R<Type> {
        // zaten denetlenmiş (örn. bir dönüşüm sırasında yeniden kullanılan) ifade
        if e.ty != Type::Unknown {
            return Ok(e.ty.clone());
        }
        // `Tip::metot` değer olarak (parantezsiz)
        if let ExprKind::Call { callee: Callee::Path(tn, m), parens: false, .. } = &e.kind {
            let tn = match self.cur_map.get(tn) {
                Some(t) if !matches!(t, Type::Param(_)) => t.head().unwrap_or_default(),
                _ => tn.clone(),
            };
            let is_variant = self.env.enums.get(&tn).is_some_and(|ed| ed.variants.iter().any(|v| v.name == *m));
            let full = format!("{}::{}", tn, m);
            if !is_variant && self.fns.contains_key(&full) {
                let (key, t) = self.fn_value(&full, expected, e.span)?;
                e.kind = ExprKind::FnRef(key);
                e.ty = t.clone();
                return Ok(t);
            }
        }
        // tek başına ad: değişken, sabit, fonksiyon değeri ya da değer taşımayan varyant (örn. None)
        if let ExprKind::Var(n) = &e.kind {
            let n = n.clone();
            if self.lookup(&n).is_none() {
                if self.consts.contains_key(&n) {
                    e.kind = ExprKind::Const(n);
                } else if let Some(en) = self.find_variant(&n, expected, e.span)? {
                    e.kind = ExprKind::Call { callee: Callee::Path(en, n), args: vec![], parens: false };
                } else if self.fns.contains_key(&n) {
                    let (key, t) = self.fn_value(&n, expected, e.span)?;
                    e.kind = ExprKind::FnRef(key);
                    e.ty = t.clone();
                    return Ok(t);
                } else if builtin_fn(&n).is_some() {
                    return err(
                        format!("yerleşik '{}' fonksiyonu değer olarak kullanılamaz; bir kapanış yazın: fn(x) => {}(x)", n, n),
                        e.span,
                    );
                } else {
                    return err(format!("tanımsız değişken '{}'{}", n, self.suggest_var(&n)), e.span);
                }
            }
        }
        let t = self.expr_inner(e, expected)?;
        if matches!(t, Type::Named(..)) {
            self.check_finite(&t, e.span)?;
        }
        e.ty = t.clone();
        Ok(t)
    }

    fn expr_inner(&mut self, e: &mut Expr, expected: Option<&Type>) -> R<Type> {
        let span = e.span;
        Ok(match &mut e.kind {
            ExprKind::Int(n) => match expected {
                // sabitin tipi bağlamdan: `let b: u8 = 200;`
                Some(Type::IntN(w)) => {
                    let v = *n as i128;
                    if v < w.lo() || v > w.hi() {
                        return err(format!("{} değeri '{}' tipine sığmıyor ({}..{})", v, w.name(), w.lo(), w.hi()), span);
                    }
                    Type::IntN(*w)
                }
                _ => Type::Int,
            },
            ExprKind::UInt(n) => {
                let n = *n;
                if expected != Some(&Type::IntN(IntW::U64)) {
                    return err(format!("{} sayısı int'e sığmıyor (int 64 bit işaretlidir); u64 tipinde kullanın: let x: u64 = {};", n, n), span);
                }
                e.kind = ExprKind::Int(n as i64);
                Type::IntN(IntW::U64)
            }
            ExprKind::Float(_) => Type::Float,
            ExprKind::Bool(_) => Type::Bool,
            ExprKind::Str(_) => Type::Str,
            ExprKind::Interp(parts) => {
                for p in parts.iter_mut() {
                    if let Some(x) = p.expr_mut() {
                        if self.expr(x, None)? == Type::Void {
                            return err("değeri olmayan bir ifade metne yerleştirilemez", x.span);
                        }
                    }
                    if let Part::Fmt(x, sp) = p {
                        let x = std::mem::replace(x, Expr::new(ExprKind::Int(0), span));
                        let mut low = self.lower_fmt(x, &sp.clone())?;
                        self.expr(&mut low, None)?;
                        *p = Part::Expr(low);
                    }
                }
                Type::Str
            }
            ExprKind::Var(n) => self.lookup_var(n).map(|v| v.0).unwrap(),
            ExprKind::If(c, then, els) => self.if_expr(c, then, els.as_mut(), expected, span)?,
            ExprKind::ToDyn(..) => return err("iç hata: dyn dönüşümü iki kez denetlendi", span),
            ExprKind::Match(x, arms) => self.check_match(x, arms, span, Some(expected))?,
            ExprKind::FnRef(_) => return err("iç hata: fonksiyon değeri iki kez denetlendi", span),
            ExprKind::Lambda(l) => self.lambda(l, expected, span)?,
            ExprKind::Const(n) => self.consts[n.as_str()].clone(),
            ExprKind::Unary(UnOp::Neg, x) => {
                if let (ExprKind::Int(n), Some(Type::IntN(w))) = (&x.kind, expected) {
                    if w.signed() {
                        // negatif sabit: `let x: i8 = -128;`
                        let v = -(*n as i128);
                        if v < w.lo() {
                            return err(format!("{} değeri '{}' tipine sığmıyor ({}..{})", v, w.name(), w.lo(), w.hi()), span);
                        }
                        e.kind = ExprKind::Int(v as i64);
                        return Ok(Type::IntN(*w));
                    }
                }
                let t = self.expr(x, expected)?;
                if self.user_op(&t, "Neg") {
                    // -a  =>  a.neg()
                    let inner = std::mem::replace(&mut **x, Expr::new(ExprKind::Int(0), span));
                    e.kind = ExprKind::Call { callee: Callee::Method(Box::new(inner), "neg".into()), args: vec![], parens: true };
                    return self.expr(e, expected);
                }
                match t {
                    Type::Int | Type::Float => {}
                    Type::IntN(w) if w.signed() => {}
                    Type::IntN(w) => return err(format!("'-' işlemi işaretsiz '{}' tipine uygulanamaz", w.name()), span),
                    Type::Named(..) => {
                        return err(format!("'-' işlemi '{}' tipine uygulanamaz ('{}' için Neg trait'ini uygulayın: impl Neg for {} {{ fn neg(self) -> {} {{ ... }} }})", t, t, t, t), span)
                    }
                    Type::Param(_) => return err(format!("'-' işlemi '{}' tipine uygulanamaz (tip parametresine sınır ekleyin: {}: Neg)", t, t), span),
                    _ => return err(format!("'-' işlemi '{}' tipine uygulanamaz", t), span),
                }
                t
            }
            ExprKind::Unary(UnOp::Not, x) => {
                // bool için mantıksal, int için bit düzeyinde değil
                let t = self.expr(x, expected.filter(|t| matches!(t, Type::Int | Type::IntN(_) | Type::Bool)))?;
                if !matches!(t, Type::Int | Type::IntN(_) | Type::Bool) {
                    return err(format!("'!' işlemi '{}' tipine uygulanamaz (bool ya da int bekleniyordu)", t), span);
                }
                t
            }
            ExprKind::Binary(op, l, r) => {
                let op = *op;
                use BinOp::*;
                let int_lit = |x: &Expr| {
                    matches!(x.kind, ExprKind::Int(_) | ExprKind::UInt(_)) || matches!(&x.kind, ExprKind::Unary(UnOp::Neg, y) if matches!(y.kind, ExprKind::Int(_)))
                };
                let arith = matches!(op, Add | Sub | Mul | Div | Mod | BitAnd | BitOr | BitXor | Shl | Shr);
                let lexp = if arith { expected.filter(|t| matches!(t, Type::IntN(_))).cloned() } else { None };
                let lt = if lexp.is_some() {
                    self.expr(l, lexp.as_ref())?
                } else if int_lit(l) && !int_lit(r) && !matches!(op, Shl | Shr) {
                    // `1 + x`: sabitin tipi diğer işlenenden (x: u8 ise 1 de u8)
                    let rt0 = self.expr(r, None)?;
                    self.expr(l, Some(&rt0).filter(|t| matches!(t, Type::IntN(_))))?
                } else {
                    self.expr(l, None)?
                };
                if matches!(op, BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge)
                    && !matches!(lt, Type::Int | Type::IntN(_) | Type::Float | Type::Str)
                    && self.implements(&lt, "Ord", 0)
                {
                    // a < b  =>  a.cmp(b) < 0
                    let lhs = std::mem::replace(&mut **l, Expr::new(ExprKind::Int(0), span));
                    let rhs = std::mem::replace(&mut **r, Expr::new(ExprKind::Int(0), span));
                    let rspan = rhs.span;
                    let mut call = Expr::new(
                        ExprKind::Call {
                            callee: Callee::Method(Box::new(lhs), "cmp".into()),
                            args: vec![Arg { inout: false, expr: rhs, span: rspan }],
                            parens: true,
                        },
                        span,
                    );
                    self.expr(&mut call, None)?;
                    let mut zero = Expr::new(ExprKind::Int(0), span);
                    zero.ty = Type::Int;
                    **l = call;
                    **r = zero;
                    return Ok(Type::Bool);
                }
                if let Some((tr, m)) = op_trait(op) {
                    if self.user_op(&lt, tr) {
                        // a + b  =>  a.add(b)
                        let lhs = std::mem::replace(&mut **l, Expr::new(ExprKind::Int(0), span));
                        let rhs = std::mem::replace(&mut **r, Expr::new(ExprKind::Int(0), span));
                        let rspan = rhs.span;
                        e.kind = ExprKind::Call {
                            callee: Callee::Method(Box::new(lhs), m.into()),
                            args: vec![Arg { inout: false, expr: rhs, span: rspan }],
                            parens: true,
                        };
                        return self.expr(e, expected);
                    }
                }
                let rt = self.expr(r, Some(&lt))?;
                self.binop_type(op, &lt, &rt, span)?
            }
            ExprKind::Field(base, fname) => {
                let bt = self.expr(base, None)?;
                self.field_ty(&bt, fname, span)?
            }
            ExprKind::Index(base, idx) => {
                let bt = self.expr(base, None)?;
                self.expect_ty(idx, &Type::Int)?;
                match bt {
                    Type::Array(t) => *t,
                    Type::Str => return err("metinler indekslenemez; s.substr(i, i + 1) ya da s.chars() kullanın", span),
                    other => return err(format!("'{}' tipi indekslenemez", other), span),
                }
            }
            ExprKind::ArrayLit(items) => {
                let mut elem: Option<Type> = match expected {
                    Some(Type::Array(t)) => Some((**t).clone()),
                    _ => None,
                };
                for it in items.iter_mut() {
                    let t = self.expr(it, elem.as_ref())?;
                    match &elem {
                        Some(et) if *et != t => return Err(mismatch(et, &t, it.span)),
                        Some(_) => {}
                        None => {
                            if t == Type::Void {
                                return err("değeri olmayan bir ifade diziye konamaz", it.span);
                            }
                            elem = Some(t);
                        }
                    }
                }
                match elem {
                    Some(t) => Type::Array(Box::new(t)),
                    None => return err("boş dizinin tipi çıkarılamıyor; tip notu ekleyin: let a: [int] = [];", span),
                }
            }
            ExprKind::StructLit(name, fields) if fields.last().is_some_and(|f| f.0 == "..") => {
                // P { x: 1, ..taban }  =>  match taban { __t => P { x: 1, y: __t.y, ... } }
                static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
                let (_, base, bspan) = fields.pop().unwrap();
                let Some(def) = self.env.structs.get(name.as_str()).cloned() else {
                    return err(format!("bilinmeyen struct '{}'", name), span);
                };
                let tmp = format!("__taban{}", N.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
                let mut fs = std::mem::take(fields);
                for f in &def.fields {
                    if !fs.iter().any(|x| x.0 == f.name) {
                        let v = Expr::new(ExprKind::Var(tmp.clone()), bspan);
                        fs.push((f.name.clone(), Expr::new(ExprKind::Field(Box::new(v), f.name.clone()), bspan), bspan));
                    }
                }
                let lit = Expr::new(ExprKind::StructLit(name.clone(), fs), span);
                let arm = Arm { pats: vec![Pattern { kind: PatKind::Bind(tmp), span: bspan }], guard: None, body: vec![Stmt::Expr(lit)] };
                let sname = name.clone();
                e.kind = ExprKind::Match(Box::new(base), vec![arm]);
                let r = self.expr(e, expected);
                if r.is_err() {
                    if let ExprKind::Match(b, _) = &e.kind {
                        if b.ty != Type::Unknown && b.ty.head().as_deref() != Some(sname.as_str()) {
                            return err(format!("'..' tabanı '{}' tipinde olmalı, '{}' verildi", sname, b.ty), bspan);
                        }
                    }
                }
                return r;
            }
            ExprKind::StructLit(name, fields) => self.struct_lit(name, fields, expected, span)?,
            ExprKind::Call { callee, args, parens } => self.call(callee, args, *parens, expected, span)?,
            ExprKind::Try(inner) => {
                let t = self.expr(inner, None)?;
                match (&t, &self.ret) {
                    (Type::Named(n, a), Type::Named(rn, _)) if n == "Option" && rn == "Option" => a[0].clone(),
                    (Type::Named(n, a), Type::Named(rn, ra)) if n == "Result" && rn == "Result" => {
                        if a[1] != ra[1] {
                            return err(
                                format!("'?' hata tipi uyuşmuyor: ifade '{}' hatası taşıyor, fonksiyon '{}' döndürüyor", a[1], ra[1]),
                                span,
                            );
                        }
                        a[0].clone()
                    }
                    (Type::Named(n, _), _) if n == "Option" || n == "Result" => {
                        return err(format!("'?' yalnızca {} döndüren fonksiyonlarda kullanılabilir", n), span)
                    }
                    _ => return err(format!("'?' yalnızca Option ya da Result değerlerine uygulanabilir, '{}' verildi", t), span),
                }
            }
        })
    }

    fn struct_lit(
        &mut self,
        name: &str,
        fields: &mut [(String, Expr, Span)],
        expected: Option<&Type>,
        span: Span,
    ) -> R<Type> {
        let Some(def) = self.env.structs.get(name).cloned() else {
            if self.env.enums.contains_key(name) {
                return err(format!("'{}' bir enum; değer oluşturmak için '{}::Varyant(...)' kullanın", name, name), span);
            }
            let s = did_you_mean(name, self.env.structs.keys().map(String::as_str));
            return err(format!("bilinmeyen struct '{}'{}", name, s), span);
        };
        let mut map = HashMap::new();
        if let Some(Type::Named(en, eargs)) = expected {
            if en == name && eargs.len() == def.tparams.len() {
                map = param_map(&def.tparams, eargs);
            }
        }
        let mut seen = HashSet::new();
        for (fname, fe, fspan) in fields.iter_mut() {
            let Some(f) = def.fields.iter().find(|f| f.name == *fname) else {
                let s = did_you_mean(fname, def.fields.iter().map(|f| f.name.as_str()));
                return err(format!("'{}' struct'ında '{}' alanı yok{}", name, fname, s), *fspan);
            };
            if !seen.insert(fname.clone()) {
                return err(format!("'{}' alanı birden fazla verildi", fname), *fspan);
            }
            let want = subst(&f.ty, &map);
            let exp = is_concrete(&want).then_some(want);
            let t = self.expr(fe, exp.as_ref())?;
            if !unify(&f.ty, &t, &mut map) {
                return Err(mismatch(&subst(&f.ty, &map), &t, fe.span));
            }
        }
        if let Some(f) = def.fields.iter().find(|f| !seen.contains(&f.name)) {
            return err(format!("'{}' alanı eksik", f.name), span);
        }
        let args = self.bind_all(&def.tparams, &map, name, span)?;
        Ok(Type::Named(name.to_string(), args))
    }

    fn bind_all(&self, tps: &[String], map: &HashMap<String, Type>, what: &str, span: Span) -> R<Vec<Type>> {
        tps.iter()
            .map(|p| {
                map.get(p).cloned().ok_or_else(|| {
                    Error::new(
                        format!("'{}' için '{}' tip parametresi çıkarılamadı; tip notu ekleyin (örn. let x: Option<int> = None;)", what, p),
                        span,
                    )
                })
            })
            .collect()
    }

    fn construct_variant(
        &mut self,
        edef: &EnumDef,
        idx: usize,
        args: &mut [Arg],
        parens: bool,
        expected: Option<&Type>,
        span: Span,
    ) -> R<Type> {
        let v = &edef.variants[idx];
        if v.fields.is_empty() && !args.is_empty() {
            return err(format!("'{}' varyantı değer taşımaz", v.name), span);
        }
        if !v.fields.is_empty() && (!parens || args.len() != v.fields.len()) {
            return err(format!("'{}' varyantı {} değer bekliyor, {} verildi", v.name, v.fields.len(), args.len()), span);
        }
        let mut map = HashMap::new();
        if let Some(Type::Named(en, eargs)) = expected {
            if *en == edef.name && eargs.len() == edef.tparams.len() {
                // beklenen tip kısmen bilinebilir (`Result<?, str>`): yalnızca somut argümanlar kullanılır
                map = param_map(&edef.tparams, eargs);
                map.retain(|_, t| is_concrete(t));
            }
        }
        for (a, ft) in args.iter_mut().zip(&v.fields) {
            if a.inout {
                return err("varyant oluştururken '&' kullanılmaz", a.span);
            }
            let want = subst(ft, &map);
            let exp = is_concrete(&want).then_some(want);
            let t = self.expr(&mut a.expr, exp.as_ref())?;
            if !unify(ft, &t, &mut map) {
                return Err(mismatch(&subst(ft, &map), &t, a.span));
            }
        }
        let what = format!("{}::{}", edef.name, v.name);
        let targs = self.bind_all(&edef.tparams, &map, &what, span)?;
        Ok(Type::Named(edef.name.clone(), targs))
    }

    fn call(
        &mut self,
        callee: &mut Callee,
        args: &mut Vec<Arg>,
        parens: bool,
        expected: Option<&Type>,
        span: Span,
    ) -> R<Type> {
        match callee.clone() {
            Callee::Name(n) => {
                if let Some((t, _)) = self.lookup_var(&n) {
                    if matches!(t, Type::Fn(..)) {
                        let mut v = Expr::new(ExprKind::Var(n), span);
                        self.expr(&mut v, None)?;
                        *callee = Callee::Value(Box::new(v));
                        return self.call(callee, args, parens, expected, span);
                    }
                    return err(format!("'{}' bir değişken, fonksiyon değil ('{}' tipinde)", n, t), span);
                }
                if self.fns.contains_key(&n) {
                    let (key, ret) = self.call_fn(&n, args, None, &[], expected, span)?;
                    *callee = Callee::Fn(key);
                    Ok(ret)
                } else if let Some(&i) = self.extern_idx.get(&n) {
                    *callee = Callee::Builtin(Builtin::Extern(i));
                    self.call_builtin(Builtin::Extern(i), args, span)
                } else if let Some(b) = builtin_fn(&n) {
                    *callee = Callee::Builtin(b);
                    self.call_builtin(b, args, span)
                } else if let Some(en) = self.find_variant(&n, expected, span)? {
                    *callee = Callee::Path(en, n);
                    self.call(callee, args, parens, expected, span)
                } else {
                    err(format!("tanımsız fonksiyon '{}'{}", n, self.suggest_fn(&n)), span)
                }
            }
            Callee::Value(..) => {
                let Callee::Value(mut fe) = std::mem::replace(callee, Callee::Name(String::new())) else { unreachable!() };
                let ft = self.expr(&mut fe, None)?;
                let Type::Fn(ps, r) = ft else {
                    return err(format!("'{}' tipinde bir değer çağrılamaz", ft), span);
                };
                if args.len() != ps.len() {
                    return err(format!("fonksiyon {} argüman bekliyor, {} verildi", ps.len(), args.len()), span);
                }
                for (a, pt) in args.iter_mut().zip(&ps) {
                    if a.inout {
                        return err("fonksiyon değerlerine '&' ile argüman geçirilemez", a.span);
                    }
                    let t = self.expr(&mut a.expr, Some(pt))?;
                    if t != *pt {
                        return Err(mismatch(pt, &t, a.span));
                    }
                }
                *callee = Callee::Value(fe);
                Ok(*r)
            }
            Callee::Path(tn, m) => {
                // generic gövdede `T::m()`
                if let Some(t) = self.cur_map.get(&tn).cloned() {
                    if let Type::Param(p) = &t {
                        let tr = self.trait_with_method(p, &m, span)?;
                        let sig = format!("{}::{}", tr, m);
                        if self.trait_sigs[&sig].params.first().is_some_and(|x| x.name == "self") {
                            return err(format!("'{}' bir metot; 'x.{}(...)' biçiminde çağırın", m, m), span);
                        }
                        let (_, ret) = self.call_fn(&sig, args, None, &[("Self".into(), t.clone())], expected, span)?;
                        self.record_trait_call(&sig, span);
                        *callee = Callee::Fn(String::new());
                        return Ok(ret);
                    }
                    let Some(h) = t.head() else {
                        return err(format!("'{}' tipinin statik metodu yok", t), span);
                    };
                    *callee = Callee::Path(h, m);
                    return self.call(callee, args, parens, expected, span);
                }
                if let Some(edef) = self.env.enums.get(&tn).cloned() {
                    if let Some(idx) = edef.variants.iter().position(|v| v.name == m) {
                        let t = self.construct_variant(&edef, idx, args, parens, expected, span)?;
                        *callee = Callee::Variant(idx);
                        return Ok(t);
                    }
                }
                let mut full = format!("{}::{}", tn, m);
                if !self.fns.contains_key(&full) && self.overloads.contains_key(&full) && parens {
                    full = self.select_overload(&full, args, false, expected, span)?;
                }
                if self.fns.contains_key(&full) {
                    if !parens {
                        return err(
                            format!("'{}' bir fonksiyon; çağırmak için '{}(...)' yazın ya da değer olarak bir fonksiyon tipine atayın", full, full),
                            span,
                        );
                    }
                    let (key, ret) = self.call_fn(&full, args, None, &[], expected, span)?;
                    *callee = Callee::Fn(key);
                    Ok(ret)
                } else if self.traits.contains_key(&tn) {
                    err(format!("trait metotları tip üzerinden çağrılır: 'Tip::{}(...)' ya da generic kodda 'T::{}(...)'", m, m), span)
                } else if !self.arity.contains_key(&tn) && !builtin_head(&tn) {
                    err(format!("bilinmeyen tip '{}'{}", tn, self.suggest_type(&tn)), span)
                } else {
                    let pre = format!("{}::", tn);
                    let variants: Vec<String> = self.env.enums.get(tn.as_str()).map(|e| e.variants.iter().map(|v| v.name.clone()).collect()).unwrap_or_default();
                    let methods = self.fns.keys().filter_map(|k| k.strip_prefix(pre.as_str()));
                    let s = did_you_mean(&m, variants.iter().map(String::as_str).chain(methods));
                    err(format!("'{}' tipinde '{}' adında bir metot ya da varyant yok{}", tn, m, s), span)
                }
            }
            Callee::Method(..) => {
                let Callee::Method(recv_box, m) = std::mem::replace(callee, Callee::Name(String::new())) else {
                    unreachable!()
                };
                let mut recv = *recv_box;
                let rspan = recv.span;
                let pinfo = if self.place_root_is_local(&recv) { Some(self.place(&mut recv)?) } else { None };
                let rt = match &pinfo {
                    Some((t, _, _)) => t.clone(),
                    None => self.expr(&mut recv, None)?,
                };
                let need_mut = |me: &Self, pinfo: &Option<(Type, String, bool)>| -> R<Option<String>> {
                    match pinfo {
                        Some((_, root, true)) => Ok(Some(root.clone())),
                        Some((_, root, false)) => err(
                            me.immutable_msg(root, &format!("'{}' metodunu çağırmak için 'var' ile tanımlayın", m)),
                            rspan,
                        ),
                        None => err(format!("'{}' metodu alıcısını değiştirir; bir değişken üzerinde çağrılmalı", m), rspan),
                    }
                };
                // yerleşik metotlar
                if let Some(b) = builtin_method(&rt, &m) {
                    if b == Builtin::ASort {
                        let Type::Array(elem) = &rt else { unreachable!() };
                        if !matches!(**elem, Type::Int | Type::IntN(_) | Type::Float | Type::Str) {
                            // Ord uygulayan tiplerin dizileri prelude'daki sıralama ile sıralanır
                            if !self.implements(elem, "Ord", 0) {
                                return err(
                                    format!("sort() için dizinin eleman tipi '{}' Ord trait'ini uygulamalı (ya da sort_by kullanın)", elem),
                                    span,
                                );
                            }
                            if !args.is_empty() {
                                return err("sort() argüman almaz", span);
                            }
                            need_mut(self, &pinfo)?;
                            args.insert(0, Arg { inout: true, expr: recv, span: rspan });
                            let (key, ret) = self.call_fn("__sort_ord", args, None, &[], None, span)?;
                            *callee = Callee::Fn(key);
                            return Ok(ret);
                        }
                    }
                    let inout = mutates(b);
                    if inout {
                        need_mut(self, &pinfo)?;
                    }
                    args.insert(0, Arg { inout, expr: recv, span: rspan });
                    *callee = Callee::Builtin(b);
                    return self.method_builtin(b, &rt, &mut args[1..], span);
                }
                // generic gövdede T tipinde bir değer: trait sınırlarından
                if let Type::Param(p) = &rt {
                    let tr = self.trait_with_method(p, &m, span)?;
                    let sig = format!("{}::{}", tr, m);
                    let (is_self, inout) = match self.trait_sigs[&sig].params.first() {
                        Some(x) if x.name == "self" => (true, x.inout),
                        _ => (false, false),
                    };
                    if !is_self {
                        return err(format!("'{}' statik bir metot; 'T::{}(...)' biçiminde çağırın", m, m), span);
                    }
                    let root = if inout { need_mut(self, &pinfo)? } else { None };
                    args.insert(0, Arg { inout, expr: recv, span: rspan });
                    let (_, ret) = self.call_fn(&sig, args, Some((rt.clone(), root)), &[], expected, span)?;
                    self.record_trait_call(&sig, span);
                    *callee = Callee::Fn(String::new());
                    return Ok(ret);
                }
                if let Type::Dyn(tr) = &rt {
                    let slots = self.dyn_slots(tr);
                    let Some(i) = slots.iter().position(|s| s.name == m) else {
                        let in_trait = std::iter::once(tr.clone())
                            .chain(self.super_closure(tr))
                            .any(|t| self.trait_sigs.contains_key(&format!("{}::{}", t, m)));
                        return err(
                            if in_trait {
                                format!("'{}' metodu 'dyn {}' üzerinden çağrılamaz (statik, generic, 'inout self' alıyor ya da imzasında Self geçiyor)", m, tr)
                            } else {
                                format!("'dyn {}' tipinin '{}' adında bir metodu yok", tr, m)
                            },
                            span,
                        );
                    };
                    let slot = slots[i].clone();
                    self.args_typed(args, &slot.params, &m, span)?;
                    args.insert(0, Arg { inout: false, expr: recv, span: rspan });
                    *callee = Callee::DynMethod(i);
                    return Ok(slot.ret);
                }
                let Some(head) = rt.head() else {
                    return err(format!("'{}' tipinin metodu yok", rt), span);
                };
                let mut full = format!("{}::{}", head, m);
                if !self.fns.contains_key(&full) && self.overloads.contains_key(&full) {
                    full = self.select_overload(&full, args, true, expected, span)?;
                }
                let (is_self, inout) = match self.fns.get(&full) {
                    None => {
                        // fonksiyon tipinde bir alan: nesne.f(x)
                        if let Some(Type::Fn(..)) = self.env.struct_fields(&rt).and_then(|fs| fs.into_iter().find(|(n, _)| *n == m)).map(|(_, t)| t) {
                            let fe = Expr::new(ExprKind::Field(Box::new(recv), m.clone()), rspan);
                            *callee = Callee::Value(Box::new(fe));
                            return self.call(callee, args, parens, expected, span);
                        }
                        let hint = match self.traits.iter().filter(|(_, t)| t.raw.iter().any(|(f, _)| f.name == m)).map(|(n, _)| n.as_str()).min() {
                            Some(tr) => format!(" ('{}' trait'ini uygulamayı düşünün)", tr),
                            None => self.suggest_method(&rt, &m),
                        };
                        return err(format!("'{}' tipinin '{}' adında bir metodu yok{}", rt, m, hint), span);
                    }
                    Some(f) => match f.params.first() {
                        Some(p) if p.name == "self" => (true, p.inout),
                        _ => (false, false),
                    },
                };
                if !is_self {
                    return err(format!("'{}' statik bir fonksiyon; '{}(...)' biçiminde çağırın", full, full), span);
                }
                let root = if inout { need_mut(self, &pinfo)? } else { None };
                args.insert(0, Arg { inout, expr: recv, span: rspan });
                let (key, ret) = self.call_fn(&full, args, Some((rt.clone(), root)), &[], expected, span)?;
                *callee = Callee::Fn(key);
                Ok(ret)
            }
            Callee::Fn(_) | Callee::Builtin(_) | Callee::Variant(_) | Callee::DynMethod(_) => {
                err("iç hata: çağrı iki kez denetlendi", span)
            }
        }
    }

    /// Katı `p` parametresinin sınırlarından `m` metodunu sağlayan trait.
    /// Aynı adlı metodu sağlayan generic trait örnekleri arasından, argüman tiplerine ve
    /// (gerekirse) beklenen dönüş tipine göre seçer. `method`: ilk parametre `self`'tir.
    fn select_overload(&mut self, base: &str, args: &[Arg], method: bool, expected: Option<&Type>, span: Span) -> R<String> {
        let mut cands = self.overloads[base].clone();
        let template = |c: &String| c.rsplit('@').next().is_some_and(|s| s.starts_with('t'));
        if cands.iter().any(template) {
            cands.retain(|c| !self.derived.contains(c));
        }
        if cands.len() == 1 {
            return Ok(cands[0].clone());
        }
        // argümanların tipleri (bağlamsız çıkarılamayanlar her adaya uyar)
        let mut arg_tys = vec![];
        for a in args {
            let mut x = a.expr.clone();
            let saved = (self.errors.len(), self.syms.len());
            let t = self.expr(&mut x, None).ok();
            self.errors.truncate(saved.0);
            self.syms.truncate(saved.1);
            arg_tys.push(t);
        }
        let skip = usize::from(method);
        let fits = |f: &FnDef, ret_check: bool| -> bool {
            if f.params.len() != args.len() + skip {
                return false;
            }
            let mut map = HashMap::new();
            let args_ok = f.params[skip..].iter().zip(&arg_tys).all(|(p, t)| match t {
                Some(t) => unify(&p.ty, t, &mut map),
                None => true,
            });
            args_ok && (!ret_check || expected.is_none_or(|e| unify(&f.ret, e, &mut map)))
        };
        let mut ok: Vec<String> = cands.iter().filter(|c| fits(&self.fns[*c], false)).cloned().collect();
        if ok.len() > 1 {
            if let Some(e) = expected {
                ok.retain(|c| fits(&self.fns[c], true));
                if ok.is_empty() {
                    return err(format!("'{}' metodunun '{}' sonucu veren bir uygulaması yok", base.rsplit("::").next().unwrap_or(base), e), span);
                }
            }
        }
        let inst = |c: &str| -> String {
            let suf = c.rsplit('@').next().unwrap_or("");
            match suf.strip_prefix('t').and_then(|k| k.parse::<usize>().ok()) {
                Some(k) => self.trait_templates.get(k).cloned().unwrap_or_default(),
                None => suf.parse::<usize>().ok().and_then(|n| self.inst_names.get(n).cloned()).unwrap_or_default(),
            }
        };
        let m = base.rsplit("::").next().unwrap_or(base);
        match ok.len() {
            1 => Ok(ok.remove(0)),
            0 => {
                let names: Vec<String> = cands.iter().map(|c| inst(c)).collect();
                err(format!("'{}' metodunun argümanlarla uyuşan uygulaması yok (uygulamalar: {})", m, names.join(", ")), span)
            }
            _ => {
                let names: Vec<String> = ok.iter().map(|c| inst(c)).collect();
                err(
                    format!("'{}' çağrısı belirsiz: birden fazla uygulama uyuyor ({}); sonucu bir tip notuyla belirtin (örn. let x: int = ...)", m, names.join(", ")),
                    span,
                )
            }
        }
    }

    fn trait_with_method(&self, p: &str, m: &str, span: Span) -> R<String> {
        let bounds = self.cur_bounds.get(p).cloned().unwrap_or_default();
        let owners: Vec<&String> = bounds.iter().filter(|b| self.trait_sigs.contains_key(&format!("{}::{}", b, m))).collect();
        let pn = p.trim_end_matches('\'');
        match owners.len() {
            1 => Ok(owners[0].clone()),
            0 => {
                let mut cands: Vec<&str> = self
                    .traits
                    .iter()
                    .filter(|(_, t)| t.raw.iter().any(|(f, _)| f.name == m))
                    .map(|(n, _)| n.as_str())
                    .collect();
                cands.sort();
                let hint = match cands.first() {
                    Some(tr) => format!("; trait sınırı ekleyin: {}: {}", pn, tr),
                    None => String::new(),
                };
                err(format!("'{}' tipinin '{}' adında bir metodu yok{}", pn, m, hint), span)
            }
            _ => err(format!("'{}' metodu birden fazla trait sınırında var; belirsiz", m), span),
        }
    }

    /// Fonksiyonun değer olarak kullanılması: `let f = cift;`, `xs.map(Nokta::uzunluk)`.
    fn fn_value(&mut self, name: &str, expected: Option<&Type>, span: Span) -> R<(String, Type)> {
        let f = &self.fns[name];
        if f.params.iter().any(|p| p.inout) {
            return err(format!("'{}' inout parametre alıyor; değer olarak kullanılamaz", name), span);
        }
        let (tparams, bounds) = (f.tparams.clone(), f.bounds.clone());
        let fty = Type::Fn(f.params.iter().map(|p| p.ty.clone()).collect(), Box::new(f.ret.clone()));
        let mut map = HashMap::new();
        if let Some(exp) = expected {
            if !unify(&fty, exp, &mut map) {
                return Err(mismatch(exp, &fty, span));
            }
        }
        self.infer_from_bounds(&bounds, &mut map, span)?;
        let targs = self.bind_all(&tparams, &map, name, span)?;
        self.check_bounds(name, &bounds, &map, span)?;
        let key = self.instantiate(name, targs, span)?;
        Ok((key, subst(&fty, &map)))
    }

    /// Kapanış ifadesi.
    fn lambda(&mut self, l: &mut Lambda, expected: Option<&Type>, span: Span) -> R<Type> {
        let (exp_ps, exp_r) = match expected {
            Some(Type::Fn(ps, r)) => (Some(ps.clone()), Some((**r).clone())),
            _ => (None, None),
        };
        if let Some(ps) = &exp_ps {
            if ps.len() != l.params.len() {
                return err(format!("bu kapanış {} parametre almalı, {} yazılmış", ps.len(), l.params.len()), span);
            }
        }
        let mut ptys = vec![];
        for (i, (name, ann, pspan)) in l.params.iter().enumerate() {
            let t = match (ann, &exp_ps) {
                (Some(t), Some(ps)) => {
                    if is_concrete(&ps[i]) && ps[i] != *t {
                        return Err(mismatch(&ps[i], t, *pspan));
                    }
                    t.clone()
                }
                (Some(t), None) => t.clone(),
                (None, Some(ps)) if is_concrete(&ps[i]) => ps[i].clone(),
                _ => {
                    return err(
                        format!("'{}' parametresinin tipi çıkarılamıyor; tipini yazın: fn({}: int) => ...", name, name),
                        *pspan,
                    )
                }
            };
            ptys.push(t);
        }
        let ret = match (&l.ret, &exp_r) {
            (Some(r), _) => r.clone(),
            (None, Some(r)) if is_concrete(r) => r.clone(),
            _ => Type::Unknown,
        };
        let saved_ret = std::mem::replace(&mut self.ret, ret.clone());
        let saved_loops = std::mem::replace(&mut self.loops, 0);
        let saved_labels = std::mem::take(&mut self.labels);
        self.lambdas.push(LamFrame { base: self.scopes.len(), captures: vec![] });
        self.scopes.push(HashMap::new());
        let r = (|| -> R<Type> {
            for ((name, _, pspan), t) in l.params.iter().zip(&ptys) {
                self.declare(name, VarInfo { ty: t.clone(), mutable: false, def: Span::default() }, *pspan)?;
            }
            if l.expr_body {
                let Some(Stmt::Expr(e)) = l.body.first_mut() else { unreachable!() };
                // dönüş tipi kısmen biliniyorsa (`Result<U, str>`) ipucu olarak verilir
                let want = if ret != Type::Unknown && ret != Type::Void {
                    Some(ret.clone())
                } else {
                    exp_r.clone().filter(|r| matches!(r, Type::Named(_, a) if a.iter().any(is_concrete)))
                };
                let t = self.expr(e, want.as_ref())?;
                let rt = if ret == Type::Unknown { t.clone() } else { ret.clone() };
                if rt != Type::Void {
                    if t != rt {
                        return Err(mismatch(&rt, &t, e.span));
                    }
                    let e = std::mem::replace(e, Expr::new(ExprKind::Int(0), span));
                    let espan = e.span;
                    l.body = vec![Stmt::Return { value: Some(e), span: espan }];
                }
                Ok(rt)
            } else if l.tail && matches!(l.body.last(), Some(Stmt::Expr(_))) {
                self.scopes.push(HashMap::new());
                let r = (|| -> R<Type> {
                    let (last, init) = l.body.split_last_mut().unwrap();
                    for s in init.iter_mut() {
                        self.stmt(s)?;
                    }
                    let Stmt::Expr(e) = last else { unreachable!() };
                    let want = (self.ret != Type::Unknown && self.ret != Type::Void).then(|| self.ret.clone());
                    let t = self.expr(e, want.as_ref())?;
                    let rt = if self.ret == Type::Unknown { t.clone() } else { self.ret.clone() };
                    if rt != Type::Void {
                        if t != rt {
                            return Err(mismatch(&rt, &t, e.span));
                        }
                        let e = std::mem::replace(e, Expr::new(ExprKind::Int(0), span));
                        let espan = e.span;
                        *last = Stmt::Return { value: Some(e), span: espan };
                    }
                    Ok(rt)
                })();
                self.scopes.pop();
                r
            } else {
                self.block(&mut l.body)?;
                let rt = if self.ret == Type::Unknown { Type::Void } else { self.ret.clone() };
                if rt != Type::Void && !returns(&l.body) {
                    return err("kapanış her yolda değer döndürmüyor", span);
                }
                Ok(rt)
            }
        })();
        self.scopes.pop();
        let frame = self.lambdas.pop().unwrap();
        self.ret = saved_ret;
        self.loops = saved_loops;
        self.labels = saved_labels;
        let rt = r?;
        l.captures = frame.captures;
        l.param_tys = ptys.clone();
        l.ret_ty = rt.clone();
        Ok(Type::Fn(ptys, Box::new(rt)))
    }

    /// Kullanıcı fonksiyonu çağrısı: argümanları denetler, tip parametrelerini çıkarır, örneği oluşturur.
    fn call_fn(
        &mut self,
        name: &str,
        args: &mut [Arg],
        recv: Option<(Type, Option<String>)>,
        pre: &[(String, Type)],
        expected: Option<&Type>,
        span: Span,
    ) -> R<(String, Type)> {
        let (tparams, bounds, params, ret) = {
            let f = self.fns.get(name).or_else(|| self.trait_sigs.get(name)).expect("fonksiyon yok");
            (
                f.tparams.clone(),
                f.bounds.clone(),
                f.params.iter().map(|p| (p.ty.clone(), p.inout)).collect::<Vec<_>>(),
                f.ret.clone(),
            )
        };
        let off = usize::from(recv.is_some());
        if args.len() != params.len() {
            return err(
                format!("'{}' {} argüman bekliyor, {} verildi", name, params.len() - off, args.len() - off),
                span,
            );
        }
        let mut map: HashMap<String, Type> = pre.iter().cloned().collect();
        // beklenen dönüş tipinden çıkan ipucu: tipi kendinden belli olmayan argümanlar
        // (`[]`, `None`, ...) için beklenen tip olarak kullanılır (`let s: Shared<[str]> = Shared::new([]);`)
        let hint: Option<HashMap<String, Type>> = expected.filter(|e| is_concrete(e) && !mentions_dyn(e)).and_then(|e| {
            let mut h = map.clone();
            unify(&ret, e, &mut h).then_some(h)
        });
        let mut roots = HashSet::new();
        for (i, (a, (pty, pinout))) in args.iter_mut().zip(params.iter()).enumerate() {
            let t = if i == 0 && recv.is_some() {
                let (rt, root) = recv.clone().unwrap();
                if let Some(r) = root {
                    roots.insert(r);
                }
                rt
            } else {
                if *pinout && !a.inout {
                    return err("bu parametre 'inout'; argümanı '&' ile geçirin", a.span);
                }
                if !*pinout && a.inout {
                    return err("bu parametre 'inout' değil; '&' işaretini kaldırın", a.span);
                }
                if a.inout {
                    let (t, root, m) = self.place(&mut a.expr)?;
                    if !m {
                        return err(self.immutable_msg(&root, "inout geçirmek için 'var' ile tanımlayın"), a.span);
                    }
                    if !roots.insert(root.clone()) {
                        return err(
                            format!("'{}' aynı çağrıya birden fazla kez inout geçirilemez (dışlayıcılık kuralı)", root),
                            a.span,
                        );
                    }
                    t
                } else {
                    let mut want = subst(pty, &map);
                    if !is_concrete(&want) {
                        if let Some(h) = &hint {
                            let w2 = subst(&want, h);
                            if is_concrete(&w2) && !mentions_dyn(&w2) {
                                want = w2;
                            }
                        }
                    }
                    // kapanışlar kısmen bilinen tiplerden de yararlanır (parametre tipleri için)
                    let exp = (is_concrete(&want) || matches!(a.expr.kind, ExprKind::Lambda(_))).then_some(want);
                    self.expr(&mut a.expr, exp.as_ref())?
                }
            };
            if !unify(pty, &t, &mut map) {
                return Err(mismatch(&subst(pty, &map), &t, a.span));
            }
            if i == 0 && recv.is_some() && !bounds.is_empty() {
                // alıcının tipi bilinince sınırlardan çıkan parametreler (kapanış argümanları için):
                // `TakeIter<Sayac>` + `I: Iterator<T>` => T = int
                let mut m2 = map.clone();
                if self.infer_from_bounds(&bounds, &mut m2, span).is_ok() {
                    map = m2;
                }
            }
        }
        if let Some(exp) = expected {
            if tparams.iter().any(|p| !map.contains_key(p)) {
                let mut m2 = map.clone();
                if unify(&ret, exp, &mut m2) {
                    map = m2;
                }
            }
        }
        self.infer_from_bounds(&bounds, &mut map, span)?;
        let targs = self.bind_all(&tparams, &map, name, span)?;
        self.check_bounds(name, &bounds, &map, span)?;
        let key = self.instantiate(name, targs, span)?;
        Ok((key, subst(&ret, &map)))
    }

    fn args_typed(&mut self, args: &mut [Arg], tys: &[Type], name: &str, span: Span) -> R<()> {
        if args.len() != tys.len() {
            return err(format!("'{}' {} argüman bekliyor, {} verildi", name, tys.len(), args.len()), span);
        }
        for (a, t) in args.iter_mut().zip(tys) {
            if a.inout {
                return err(format!("'{}' '&' ile argüman almaz", name), a.span);
            }
            let at = self.expr(&mut a.expr, Some(t))?;
            if at != *t {
                return Err(mismatch(t, &at, a.span));
            }
        }
        Ok(())
    }

    fn one_any(&mut self, args: &mut [Arg], name: &str, span: Span) -> R<Type> {
        if args.len() != 1 {
            return err(format!("'{}' tek argüman alır", name), span);
        }
        if args[0].inout {
            return err(format!("'{}' '&' ile argüman almaz", name), args[0].span);
        }
        let t = self.expr(&mut args[0].expr, None)?;
        if t == Type::Void {
            return err("değeri olmayan bir ifade kullanılamaz", args[0].span);
        }
        Ok(t)
    }

    fn call_builtin(&mut self, b: Builtin, args: &mut [Arg], span: Span) -> R<Type> {
        use Builtin::*;
        use Type::*;
        Ok(match b {
            Print | Write => {
                self.one_any(args, "print", span)?;
                Void
            }
            ToStr => {
                self.one_any(args, "to_str", span)?;
                Str
            }
            Repr => {
                self.one_any(args, "repr", span)?;
                Str
            }
            ToInt => {
                let t = self.one_any(args, "to_int", span)?;
                if !matches!(t, Int | IntN(_) | Float) {
                    return err(format!("to_int bir sayı ister, '{}' verildi (metinler için parse_int kullanın)", t), span);
                }
                Int
            }
            ToW(w) => {
                let t = self.one_any(args, w.name(), span)?;
                if !matches!(t, Int | IntN(_)) {
                    return err(format!("{}(x) bir tamsayı ister, '{}' verildi (float için önce to_int kullanın)", w.name(), t), span);
                }
                IntN(w)
            }
            ToFloat => {
                let t = self.one_any(args, "to_float", span)?;
                if !matches!(t, Int | IntN(_) | Float) {
                    return err(format!("to_float int ya da float ister, '{}' verildi (metinler için parse_float kullanın)", t), span);
                }
                Float
            }
            ParseInt => {
                self.args_typed(args, &[Str], "parse_int", span)?;
                opt(Int)
            }
            ParseFloat => {
                self.args_typed(args, &[Str], "parse_float", span)?;
                opt(Float)
            }
            Chr => {
                self.args_typed(args, &[Int], "chr", span)?;
                Str
            }
            FromByte => {
                self.args_typed(args, &[Int], "from_byte", span)?;
                Str
            }
            Spawn => {
                if args.len() != 1 || args[0].inout {
                    return err("spawn bir fonksiyon alır: spawn(fn() => ...)", span);
                }
                let t = self.expr(&mut args[0].expr, None)?;
                match t {
                    Fn(ps, r) if ps.is_empty() => Named("Task".into(), vec![*r]),
                    other => return err(format!("spawn parametresiz bir fonksiyon ister (fn() => ...), '{}' verildi", other), args[0].expr.span),
                }
            }
            CpuCount => {
                self.args_typed(args, &[], "cpu_count", span)?;
                Int
            }
            ChanNew => {
                self.args_typed(args, &[], "__chan_new", span)?;
                Int
            }
            ReadLine => {
                self.args_typed(args, &[], "read_line", span)?;
                opt(Str)
            }
            Args => {
                self.args_typed(args, &[], "args", span)?;
                Array(Box::new(Str))
            }
            ReadFile => {
                self.args_typed(args, &[Str], "read_file", span)?;
                result(Str, Str)
            }
            WriteFile => {
                self.args_typed(args, &[Str, Str], "write_file", span)?;
                result(Int, Str)
            }
            Panic => {
                self.args_typed(args, &[Str], "panic", span)?;
                Void
            }
            Assert => {
                if args.len() == 1 {
                    self.args_typed(args, &[Bool], "assert", span)?;
                } else {
                    self.args_typed(args, &[Bool, Str], "assert", span)?;
                }
                Void
            }
            Exit => {
                self.args_typed(args, &[Int], "exit", span)?;
                Void
            }
            Abs => {
                let t = self.one_any(args, "abs", span)?;
                if !matches!(t, Int | Float) {
                    return err(format!("abs int ya da float ister, '{}' verildi", t), span);
                }
                t
            }
            Sqrt | Floor | Ceil | Round => {
                self.args_typed(args, &[Float], "matematik fonksiyonu", span)?;
                Float
            }
            Math1(i) => {
                self.args_typed(args, &[Float], MATH1[i as usize].0, span)?;
                Float
            }
            Math2(i) => {
                self.args_typed(args, &[Float, Float], MATH2[i as usize].0, span)?;
                Float
            }
            Pow => {
                self.args_typed(args, &[Float, Float], "pow", span)?;
                Float
            }
            Rand => {
                self.args_typed(args, &[Int, Int], "rand", span)?;
                Int
            }
            ClockMs => {
                self.args_typed(args, &[], "clock_ms", span)?;
                Int
            }
            Hash => {
                self.one_any(args, "hash", span)?;
                Int
            }
            Extern(i) => {
                let sig = self.externs[i as usize].clone();
                self.args_typed(args, &sig.params, &sig.name, span)?;
                sig.ret
            }
            _ => return err("iç hata: metot serbest fonksiyon olarak çağrıldı", span),
        })
    }

    fn method_builtin(&mut self, b: Builtin, recv: &Type, args: &mut [Arg], span: Span) -> R<Type> {
        use Builtin::*;
        use Type::*;
        let elem = match recv {
            Array(e) => (**e).clone(),
            _ => Unknown,
        };
        let arr = |t: Type| Array(Box::new(t));
        let (tys, ret): (Vec<Type>, Type) = match b {
            IntArith(k) => (vec![recv.clone()], if k < 3 { recv.clone() } else { opt(recv.clone()) }),
            SLen => (vec![], Int),
            SSubstr => (vec![Int, Int], Str),
            SContains | SStartsWith | SEndsWith => (vec![Str], Bool),
            SFind => (vec![Str], opt(Int)),
            SSplit => (vec![Str], arr(Str)),
            STrim | SUpper | SLower => (vec![], Str),
            SReplace => (vec![Str, Str], Str),
            SRepeat => (vec![Int], Str),
            SChars => (vec![], arr(Str)),
            SByte => (vec![Int], Int),
            TaskJoin => (vec![], match recv {
                Named(_, ta) => ta[0].clone(),
                _ => Unknown,
            }),
            TaskDetach => (vec![], Void),
            ChanSend | ChanRecv | ChanTryRecv => {
                let t = match recv {
                    Named(_, ta) => ta[0].clone(),
                    _ => Unknown,
                };
                if matches!(b, ChanSend) {
                    (vec![t], Void)
                } else {
                    (vec![], opt(t))
                }
            }
            ChanClose => (vec![], Void),
            ALen => (vec![], Int),
            APush => (vec![elem.clone()], Void),
            APop => (vec![], elem.clone()),
            AInsert => (vec![Int, elem.clone()], Void),
            ARemove => (vec![Int], elem.clone()),
            ASlice => (vec![Int, Int], recv.clone()),
            AContains => (vec![elem.clone()], Bool),
            AIndexOf => (vec![elem.clone()], opt(Int)),
            AReverse | AClear => (vec![], Void),
            ASort => {
                if !matches!(elem, Int | IntN(_) | Float | Str) {
                    return err(format!("sort() yalnızca int, float ve str dizilerinde çalışır, '{}' verildi", recv), span);
                }
                (vec![], Void)
            }
            AJoin => {
                if elem != Str {
                    return err(format!("join() yalnızca [str] dizilerinde çalışır, '{}' verildi", recv), span);
                }
                (vec![Str], Str)
            }
            _ => return err("iç hata: bilinmeyen metot", span),
        };
        self.args_typed(args, &tys, "metot", span)?;
        Ok(ret)
    }
}

/// Bir tanım adının çıplak biçimi: tip argümanları (`<...>`) ve aşırı yükleme eki (`@n`) atılır.
fn base_name(n: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for ch in n.chars() {
        match ch {
            '<' => depth += 1,
            '>' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    match out.split_once('@') {
        Some((a, _)) => a.to_string(),
        None => out,
    }
}

/// Açık örnek argümanındaki soyut tip parametrelerini (`T'`) çağrının tip değişkenlerine (`T`) çevirir.
fn unprime(t: &Type) -> Type {
    match t {
        Type::Param(p) => Type::Param(p.trim_end_matches('\'').to_string()),
        Type::Array(e) => Type::Array(Box::new(unprime(e))),
        Type::Named(n, a) => Type::Named(n.clone(), a.iter().map(unprime).collect()),
        Type::Fn(ps, r) => Type::Fn(ps.iter().map(unprime).collect(), Box::new(unprime(r))),
        t => t.clone(),
    }
}

fn has_rigid(t: &Type) -> bool {
    match t {
        Type::Param(p) => crate::types::is_rigid(p),
        Type::Array(e) => has_rigid(e),
        Type::Named(_, a) => a.iter().any(has_rigid),
        Type::Fn(ps, r) => ps.iter().any(has_rigid) || has_rigid(r),
        _ => false,
    }
}

fn params_in(t: &Type, out: &mut Vec<String>) {
    match t {
        Type::Param(p) => {
            if !out.contains(p) {
                out.push(p.clone())
            }
        }
        Type::Array(e) => params_in(e, out),
        Type::Named(_, a) => a.iter().for_each(|x| params_in(x, out)),
        Type::Fn(ps, r) => {
            ps.iter().for_each(|x| params_in(x, out));
            params_in(r, out)
        }
        _ => {}
    }
}

/// Kapsayıcılık denetimi için sadeleştirilmiş desen.
#[derive(Clone, Debug)]
enum Pat {
    Wild,
    Ctor(Ctor, Vec<Pat>),
}

#[derive(Clone, Debug, PartialEq)]
enum Ctor {
    Variant(usize),
    Tuple,
    Bool(bool),
    /// tamsayı ya da metin sabiti (sonsuz küme)
    Lit(String),
    /// dizi deseni: `pre` baştaki, `post` sondaki eleman sayısı; `var`: `..` var (en az pre+post eleman)
    Arr { pre: usize, post: usize, var: bool },
}

impl Pat {
    fn of(p: &Pattern) -> Pat {
        match &p.kind {
            PatKind::Wildcard | PatKind::Bind(_) | PatKind::Ident(_) => Pat::Wild,
            PatKind::Int(n) => Pat::Ctor(Ctor::Lit(n.to_string()), vec![]),
            PatKind::Range(a, b) => Pat::Ctor(Ctor::Lit(format!("{a}..={b}")), vec![]),
            PatKind::Str(s) => Pat::Ctor(Ctor::Lit(format!("{:?}", s)), vec![]),
            PatKind::Bool(b) => Pat::Ctor(Ctor::Bool(*b), vec![]),
            PatKind::Variant { subs, idx, .. } => Pat::Ctor(Ctor::Variant(*idx), subs.iter().map(Pat::of).collect()),
            PatKind::Tuple(subs) => Pat::Ctor(Ctor::Tuple, subs.iter().map(Pat::of).collect()),
            PatKind::Slice { pre, rest, post } => Pat::Ctor(
                Ctor::Arr { pre: pre.len(), post: post.len(), var: rest.is_some() },
                pre.iter().chain(post.iter()).map(Pat::of).collect(),
            ),
        }
    }
}

/// Aritmetik işlecin trait'i ve metodu.
fn op_trait(op: BinOp) -> Option<(&'static str, &'static str)> {
    Some(match op {
        BinOp::Add => ("Add", "add"),
        BinOp::Sub => ("Sub", "sub"),
        BinOp::Mul => ("Mul", "mul"),
        BinOp::Div => ("Div", "div"),
        BinOp::Mod => ("Rem", "rem"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{did_you_mean, edit_distance};

    #[test]
    fn yazim_onerisi() {
        assert_eq!(edit_distance("sayac", "sayc"), 1);
        assert_eq!(edit_distance("uzunluk", "uzunlkuk"), 1);
        assert_eq!(edit_distance("ab", "ba"), 1);
        assert_eq!(did_you_mean("sayc", ["sayac", "sonuc"]), "; bunu mu demek istediniz: 'sayac'?");
        assert_eq!(did_you_mean("x", ["toplam"]), "");
        assert_eq!(did_you_mean("prnt", ["print", "__gizli", "geo.prnt"]), "; bunu mu demek istediniz: 'print'?");
    }
}
