//! Soyut sözdizimi ağacı (AST).

use crate::error::Span;
use std::fmt;

/// Sabit genişlikli tamsayı tipleri (`int` 64 bit işaretlidir ve ayrı tutulur).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum IntW {
    I8,
    I16,
    I32,
    U8,
    U16,
    U32,
    U64,
}

impl IntW {
    pub const ALL: [IntW; 7] = [IntW::I8, IntW::I16, IntW::I32, IntW::U8, IntW::U16, IntW::U32, IntW::U64];
    pub fn name(self) -> &'static str {
        match self {
            IntW::I8 => "i8",
            IntW::I16 => "i16",
            IntW::I32 => "i32",
            IntW::U8 => "u8",
            IntW::U16 => "u16",
            IntW::U32 => "u32",
            IntW::U64 => "u64",
        }
    }
    pub fn from_name(s: &str) -> Option<IntW> {
        IntW::ALL.into_iter().find(|w| w.name() == s)
    }
    pub fn signed(self) -> bool {
        matches!(self, IntW::I8 | IntW::I16 | IntW::I32)
    }
    pub fn bits(self) -> u32 {
        match self {
            IntW::I8 | IntW::U8 => 8,
            IntW::I16 | IntW::U16 => 16,
            IntW::I32 | IntW::U32 => 32,
            IntW::U64 => 64,
        }
    }
    pub fn lo(self) -> i128 {
        if self.signed() {
            -(1i128 << (self.bits() - 1))
        } else {
            0
        }
    }
    pub fn hi(self) -> i128 {
        if self.signed() {
            (1i128 << (self.bits() - 1)) - 1
        } else {
            (1i128 << self.bits()) - 1
        }
    }
    /// C karşılığı
    pub fn ctype(self) -> &'static str {
        match self {
            IntW::I8 => "int8_t",
            IntW::I16 => "int16_t",
            IntW::I32 => "int32_t",
            IntW::U8 => "uint8_t",
            IntW::U16 => "uint16_t",
            IntW::U32 => "uint32_t",
            IntW::U64 => "uint64_t",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Type {
    Int,
    /// `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `u64`
    IntN(IntW),
    Float,
    Bool,
    Str,
    Void,
    /// `[T]`: dinamik dizi
    Array(Box<Type>),
    /// struct ya da enum; tip argümanlarıyla: `Option<int>`
    Named(String, Vec<Type>),
    /// Fonksiyon tipi: `fn(int, str) -> bool`
    Fn(Vec<Type>, Box<Type>),
    /// Trait nesnesi: `dyn Sekil` (trait'i uygulayan herhangi bir tipin değeri)
    Dyn(String),
    /// generic tanım içindeki tip parametresi: `T`.
    /// Sonu `'` ile biten adlar soyut denetimdeki "katı" (rigid) parametrelerdir.
    Param(String),
    /// Tip denetiminden önceki yer tutucu.
    Unknown,
}

impl Type {
    /// Metot adlarında kullanılan tip başı: `Nokta`, `int`, `[]`.
    pub fn head(&self) -> Option<String> {
        Some(match self {
            Type::Int => "int".into(),
            Type::IntN(w) => w.name().into(),
            Type::Float => "float".into(),
            Type::Bool => "bool".into(),
            Type::Str => "str".into(),
            Type::Array(_) => "[]".into(),
            Type::Named(n, _) => n.clone(),
            _ => return None,
        })
    }
}

/// İç adın kullanıcıya gösterilen biçimi: modül ayırıcısı `.` yerine `::` (`geo.Nokta` → `geo::Nokta`).
pub fn user_name(n: &str) -> std::borrow::Cow<'_, str> {
    if n.contains('.') {
        n.replace('.', "::").into()
    } else {
        n.into()
    }
}

/// Değer yazdırılırken kullanılan ad: modül öneki atılır (`geo.Nokta` → `Nokta`).
/// Tuple tipi mi (`(A, B)` → `__T2<A, B>`)? Eleman sayısını döndürür.
pub fn tuple_arity(n: &str) -> Option<usize> {
    n.strip_prefix("__T").and_then(|k| k.parse().ok())
}

/// En büyük tuple (prelude'da `__T2` … `__T8` tanımlıdır).
pub const MAX_TUPLE: usize = 8;

pub fn print_name(n: &str) -> &str {
    n.rsplit('.').next().unwrap_or(n)
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Type::Int => write!(f, "int"),
            Type::IntN(w) => write!(f, "{}", w.name()),
            Type::Float => write!(f, "float"),
            Type::Bool => write!(f, "bool"),
            Type::Str => write!(f, "str"),
            Type::Void => write!(f, "void"),
            Type::Array(t) => write!(f, "[{}]", t),
            Type::Named(n, args) if tuple_arity(n).is_some() => {
                let a: Vec<String> = args.iter().map(|t| t.to_string()).collect();
                write!(f, "({})", a.join(", "))
            }
            Type::Named(n, args) if args.is_empty() => write!(f, "{}", user_name(n)),
            Type::Named(n, args) => {
                let a: Vec<String> = args.iter().map(|t| t.to_string()).collect();
                write!(f, "{}<{}>", user_name(n), a.join(", "))
            }
            Type::Fn(ps, r) => {
                let a: Vec<String> = ps.iter().map(|t| t.to_string()).collect();
                write!(f, "fn({})", a.join(", "))?;
                if **r != Type::Void {
                    write!(f, " -> {}", r)?;
                }
                Ok(())
            }
            Type::Param(p) => write!(f, "{}", p.trim_end_matches('\'')),
            Type::Dyn(t) => write!(f, "dyn {}", user_name(t)),
            Type::Unknown => write!(f, "?"),
        }
    }
}

#[derive(Debug, Default)]
pub struct Program {
    pub structs: Vec<StructDef>,
    pub enums: Vec<EnumDef>,
    pub fns: Vec<FnDef>,
    pub consts: Vec<ConstDef>,
    pub traits: Vec<TraitDef>,
    pub impls: Vec<ImplDef>,
    /// `extern fn ad(...) -> T;`: C ile yazılmış fonksiyonlar (gövdesiz).
    pub externs: Vec<FnDef>,
    /// `extern include/object/lib "...";`: programla birlikte derlenecek C kodu ve kütüphaneler.
    pub natives: Vec<Native>,
    /// `as` ile yüklenen modüllerin önekleri (iç adlar `önek.Ad` biçimindedir)
    pub modules: Vec<String>,
    /// Argümanlı trait başvuruları (`Donustur<str>`): metinde `Donustur<#id>` olarak geçer;
    /// kimlik → (argümanlar, konum). Denetimden önce somut trait örneklerine çevrilir.
    pub trait_args: Vec<(usize, Vec<Type>, Span)>,
    /// `impl<T> Ad<T> for ...` şablonlarının gösterim adları (`Ad<T>`); metotları `tip::m@t<k>` adını alır
    pub trait_templates: Vec<String>,
    /// trait'in varsayılan gövdesinden kopyalanan metotlar (görünürlük denetlenmez)
    pub default_copies: Vec<String>,
    /// generic trait örnekleri: (örnek adı, trait, argümanlar); açık örneklerde argümanlar `T'` içerir
    pub trait_insts: Vec<(String, String, Vec<Type>)>,
    /// şablon impl'ler: (trait, argümanlar, impl'in tip parametreleri, tip)
    pub trait_tmpl: Vec<(String, Vec<Type>, Vec<String>, Type)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NativeKind {
    /// C dosyası üretilen koda metin olarak eklenir (çalışma zamanı yardımcılarını kullanabilir).
    Include,
    /// C dosyası ayrıca derlenir (önbelleğe alınır) ve programa bağlanır.
    Object,
    /// Sistem kütüphanesi (`-l` ile bağlanır).
    Lib,
}

#[derive(Debug, Clone)]
pub struct Native {
    pub kind: NativeKind,
    /// Include/Object için dosyanın tam yolu, Lib için kütüphane adı
    /// (isteğe bağlı platform öneki: "windows:ws2_32").
    pub name: String,
    /// Include/Object için dosyanın içeriği.
    pub content: String,
    /// Object için ek C derleyici bayrakları (`extern object "a.c" "-DX=1";`).
    pub flags: String,
    pub span: Span,
}

/// `trait Ad { fn m(self) -> T; fn varsayilan(self) { ... } }`
#[derive(Debug, Clone)]
pub struct TraitDef {
    pub name: String,
    /// Generic trait'in tip parametreleri: `trait Donustur<T>`
    pub tparams: Vec<String>,
    /// Üst trait'ler: `trait A: B + C`
    pub supers: Vec<String>,
    /// Gövdesi olan metotlar varsayılan uygulamadır.
    pub methods: Vec<(FnDef, bool)>,
    pub span: Span,
    /// `pub` ile işaretlendi mi (değilse yalnızca tanımlandığı dosyada görünür)
    pub public: bool,
}

/// `impl<T: B> Trait for Tip { ... }`
#[derive(Debug, Clone)]
pub struct ImplDef {
    pub trait_name: String,
    pub tparams: Vec<String>,
    pub bounds: Vec<(String, Vec<String>)>,
    pub self_ty: Type,
    pub fns: Vec<FnDef>,
    pub span: Span,
    /// `impl<T> Ad<T> for ...` şablonundan somut bir örnek için üretildi
    pub from_template: bool,
}

#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub tparams: Vec<String>,
    pub fields: Vec<Field>,
    pub span: Span,
    /// `pub` ile işaretlendi mi (değilse yalnızca tanımlandığı dosyada görünür)
    pub public: bool,
}

#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub span: Span,
    /// `pub` alan (değilse yalnızca struct'ın tanımlandığı dosyada kullanılabilir)
    pub public: bool,
}

#[derive(Debug, Clone)]
pub struct EnumDef {
    pub name: String,
    pub tparams: Vec<String>,
    pub variants: Vec<Variant>,
    pub span: Span,
    /// `pub` ile işaretlendi mi (değilse yalnızca tanımlandığı dosyada görünür)
    pub public: bool,
}

#[derive(Debug, Clone)]
pub struct Variant {
    pub name: String,
    pub fields: Vec<Type>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ConstDef {
    pub name: String,
    pub ty: Type,
    pub value: Expr,
    pub span: Span,
    /// `pub` ile işaretlendi mi (değilse yalnızca tanımlandığı dosyada görünür)
    pub public: bool,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: Type,
    pub inout: bool,
    pub span: Span,
}

/// Fonksiyon ya da metot. Metotların adı `Tip::metot` biçimindedir.
#[derive(Debug, Clone)]
pub struct FnDef {
    pub name: String,
    pub tparams: Vec<String>,
    /// Tip parametresi sınırları: `T: Show + Ord`
    pub bounds: Vec<(String, Vec<String>)>,
    pub params: Vec<Param>,
    pub ret: Type,
    pub body: Vec<Stmt>,
    pub span: Span,
    /// `pub` ile işaretlendi mi (değilse yalnızca tanımlandığı dosyada görünür)
    pub public: bool,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let { name: String, mutable: bool, ty: Option<Type>, value: Expr, span: Span },
    Assign { target: Expr, op: Option<BinOp>, value: Expr, span: Span },
    Expr(Expr),
    Return { value: Option<Expr>, span: Span },
    If { cond: Expr, then: Vec<Stmt>, els: Option<Vec<Stmt>> },
    While { cond: Expr, body: Vec<Stmt> },
    ForRange { var: String, start: Expr, end: Expr, body: Vec<Stmt>, span: Span },
    ForEach { var: String, iter: Expr, body: Vec<Stmt>, span: Span },
    Break(Span),
    Continue(Span),
    Match { scrutinee: Expr, arms: Vec<Arm>, span: Span },
    /// `'dis: for ... { }`: etiketli döngü (gövde her zaman bir döngüdür)
    Labeled { label: String, body: Box<Stmt>, span: Span },
    /// `break 'dis;`
    BreakTo(String, Span),
    /// `continue 'dis;`
    ContinueTo(String, Span),
}

#[derive(Debug, Clone)]
pub struct Arm {
    pub pats: Vec<Pattern>,
    /// `desen if koşul => ...`
    pub guard: Option<Expr>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct Pattern {
    pub kind: PatKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum PatKind {
    Wildcard,
    /// Çözümlenmemiş tek ad: varyant mı yoksa bağlama mı olduğuna denetleyici karar verir.
    Ident(String),
    Bind(String),
    Int(i64),
    Str(String),
    Bool(bool),
    /// `Some(x)`, `Option::None`, `Some(Sayi(n))`: alt desenler iç içe olabilir.
    Variant { enum_name: Option<String>, name: String, subs: Vec<Pattern>, idx: usize },
    /// `(a, _, Some(x))`
    Tuple(Vec<Pattern>),
    /// `1..=5` (iki uç dahil; `1..5` ayrıştırıcıda `1..=4` olur)
    Range(i64, i64),
    /// `[a, b]`, `[ilk, ..geri]`, `[a, .., z]`: dizi deseni. `rest`: `..` yoksa None,
    /// `..` için Some(None), `..ad` için Some(Some(ad)) (kalan elemanlar yeni bir diziye bağlanır).
    Slice { pre: Vec<Pattern>, rest: Option<Option<String>>, post: Vec<Pattern> },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

impl BinOp {
    pub fn symbol(self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Mod => "%",
            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Le => "<=",
            BinOp::Gt => ">",
            BinOp::Ge => ">=",
            BinOp::And => "&&",
            BinOp::Or => "||",
            BinOp::BitAnd => "&",
            BinOp::BitOr => "|",
            BinOp::BitXor => "^",
            BinOp::Shl => "<<",
            BinOp::Shr => ">>",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
    /// Tip denetleyici tarafından doldurulur.
    pub ty: Type,
}

impl Expr {
    pub fn new(kind: ExprKind, span: Span) -> Self {
        Expr { kind, span, ty: Type::Unknown }
    }
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    Int(i64),
    /// i64'e sığmayan sabit; yalnızca u64 beklenen yerde geçerlidir (denetleyici `Int`'e çevirir)
    UInt(u64),
    Float(f64),
    Bool(bool),
    Str(String),
    /// `"merhaba {ad}"`
    Interp(Vec<Part>),
    Var(String),
    /// Denetleyicinin çözdüğü sabit adı.
    Const(String),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Call { callee: Callee, args: Vec<Arg>, parens: bool },
    Field(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    StructLit(String, Vec<(String, Expr, Span)>),
    ArrayLit(Vec<Expr>),
    /// `ifade?`
    Try(Box<Expr>),
    /// Kapanış (closure): `fn(x: int) => x * 2` ya da `fn(x) { ... }`
    Lambda(Box<Lambda>),
    /// Değer olarak kullanılan fonksiyon (denetleyici çözer; örnek anahtarı).
    FnRef(String),
    /// İfade olarak `if`: her dalın son deyimi (bir `Expr` deyimi) dalın değeridir.
    /// `else` yoksa değeri yoktur (void).
    If(Box<Expr>, Vec<Stmt>, Option<Vec<Stmt>>),
    /// İfade olarak `match`: her kolun son deyimi kolun değeridir.
    Match(Box<Expr>, Vec<Arm>),
    /// Değerin `dyn Trait`'e çevrilmesi (denetleyici ekler): `Checked::vtables` indeksi.
    ToDyn(Box<Expr>, usize),
}

#[derive(Debug, Clone)]
pub struct Lambda {
    pub params: Vec<(String, Option<Type>, Span)>,
    pub ret: Option<Type>,
    /// `=> ifade` biçimi ayrıştırıcıda tek bir `Expr` deyimine çevrilir; `expr_body` bunu işaretler.
    pub body: Vec<Stmt>,
    pub expr_body: bool,
    /// Blok gövdesinin son deyimi noktalı virgülsüz bir ifade: değeri kapanışın sonucudur.
    pub tail: bool,
    /// Denetleyicinin doldurdukları: yakalanan değişkenler ve parametre tipleri.
    pub captures: Vec<(String, Type)>,
    pub param_tys: Vec<Type>,
    pub ret_ty: Type,
}

#[derive(Debug, Clone)]
pub enum Part {
    Lit(String),
    Expr(Expr),
    /// `{x:.2}` gibi biçim belirteçli ifade; denetleyici bunu `Expr`'e indirger.
    Fmt(Expr, FmtSpec),
}

impl Part {
    pub fn expr_mut(&mut self) -> Option<&mut Expr> {
        match self {
            Part::Lit(_) => None,
            Part::Expr(x) | Part::Fmt(x, _) => Some(x),
        }
    }
}

/// Biçim belirteci: `[[dolgu]hiza][+][0][genişlik][.hassasiyet][tür]`
#[derive(Debug, Clone, Default)]
pub struct FmtSpec {
    pub fill: Option<char>,
    pub align: Option<char>,
    pub plus: bool,
    pub zero: bool,
    pub width: usize,
    pub prec: Option<usize>,
    pub kind: Option<char>,
    pub text: String,
}

#[derive(Debug, Clone)]
pub enum Callee {
    // ayrıştırıcının ürettikleri
    Name(String),
    Path(String, String),
    Method(Box<Expr>, String),
    /// Fonksiyon tipinde bir değerin çağrılması: `f(3)`, `(g)(1)`
    Value(Box<Expr>),
    // denetleyicinin çözdükleri
    Fn(String),
    Builtin(Builtin),
    Variant(usize),
    /// `dyn` değer üzerinde metot çağrısı (alıcı ilk argümandır): vtable'daki sıra.
    DynMethod(usize),
}

#[derive(Debug, Clone)]
pub struct Arg {
    /// `&x` biçiminde geçirildiyse true.
    pub inout: bool,
    pub expr: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Builtin {
    // serbest fonksiyonlar
    Print,
    Write,
    ToStr,
    Repr,
    ToInt,
    ToFloat,
    ParseInt,
    ParseFloat,
    ReadLine,
    Args,
    ReadFile,
    WriteFile,
    Panic,
    Assert,
    Exit,
    Abs,
    Sqrt,
    Pow,
    Floor,
    Ceil,
    Round,
    /// tek argümanlı float fonksiyonları: MATH1[i]
    Math1(u8),
    /// iki argümanlı float fonksiyonları: MATH2[i]
    Math2(u8),
    Rand,
    ClockMs,
    Hash,
    Chr,
    FromByte,
    /// `spawn(f)`: görevi başlatır
    Spawn,
    CpuCount,
    /// `Task<T>` metotları
    TaskJoin,
    TaskDetach,
    /// `u8(x)`, `i32(x)`, ...: aralığı denetlenen tamsayı dönüşümü
    ToW(IntW),
    /// kanallar: `__chan_new()` ve `Chan<T>` metotları
    ChanNew,
    ChanSend,
    ChanRecv,
    ChanTryRecv,
    ChanClose,
    /// tamsayı metotları: 0..3 wrapping_add/sub/mul, 3..6 checked_add/sub/mul
    IntArith(u8),
    // str metotları
    SLen,
    SSubstr,
    SContains,
    SStartsWith,
    SEndsWith,
    SFind,
    SSplit,
    STrim,
    SUpper,
    SLower,
    SReplace,
    SRepeat,
    SChars,
    SByte,
    // dizi metotları
    ALen,
    APush,
    APop,
    AInsert,
    ARemove,
    ASlice,
    AContains,
    AIndexOf,
    AReverse,
    ASort,
    AJoin,
    AClear,
    /// `extern fn` ile bildirilmiş C fonksiyonu: `Checked::externs` indeksi.
    Extern(u16),
}

// ---- yardımcılar ----

/// Tipteki `Self` adını verilen tiple değiştirir.
pub fn replace_self_ty(t: &mut Type, st: &Type) {
    match t {
        Type::Named(n, args) if n == "Self" && args.is_empty() => *t = st.clone(),
        Type::Named(_, args) => args.iter_mut().for_each(|a| replace_self_ty(a, st)),
        Type::Array(e) => replace_self_ty(e, st),
        Type::Fn(ps, r) => {
            ps.iter_mut().for_each(|p| replace_self_ty(p, st));
            replace_self_ty(r, st);
        }
        _ => {}
    }
}

/// Bir fonksiyondaki tüm `Self` kullanımlarını (tipler, struct değerleri, `Self::m()` yolları) değiştirir.
pub fn replace_self_in_fn(f: &mut FnDef, st: &Type) {
    let head = st.head().unwrap_or_default();
    for p in &mut f.params {
        replace_self_ty(&mut p.ty, st);
    }
    replace_self_ty(&mut f.ret, st);
    walk_stmts(&mut f.body, &mut |e| match &mut e.kind {
        ExprKind::StructLit(n, _) if n == "Self" => *n = head.clone(),
        ExprKind::Call { callee: Callee::Path(n, _), .. } if n == "Self" => *n = head.clone(),
        ExprKind::Lambda(l) => {
            for (_, t, _) in &mut l.params {
                if let Some(t) = t {
                    replace_self_ty(t, st);
                }
            }
            if let Some(r) = &mut l.ret {
                replace_self_ty(r, st);
            }
        }
        _ => {}
    }, &mut |s| {
        if let Stmt::Let { ty: Some(t), .. } = s {
            replace_self_ty(t, st);
        }
    });
}

fn rename_param_ty(t: &mut Type, from: &str, to: &str) {
    match t {
        Type::Named(n, a) if a.is_empty() && n == from => *n = to.to_string(),
        Type::Named(_, a) => a.iter_mut().for_each(|x| rename_param_ty(x, from, to)),
        Type::Array(e) => rename_param_ty(e, from, to),
        Type::Fn(ps, r) => {
            ps.iter_mut().for_each(|x| rename_param_ty(x, from, to));
            rename_param_ty(r, from, to)
        }
        _ => {}
    }
}

/// Metodun kendi tip parametrelerinden `avoid` ile çakışanları yeniden adlandırır
/// (trait'in varsayılan metodu, aynı adlı parametresi olan bir impl'e kopyalanırken).
pub fn rename_clashing_tparams(f: &mut FnDef, avoid: &[String]) {
    for i in 0..f.tparams.len() {
        let from = f.tparams[i].clone();
        if !avoid.contains(&from) {
            continue;
        }
        let mut k = 2;
        let to = loop {
            let c = format!("{from}{k}");
            if !avoid.contains(&c) && !f.tparams.contains(&c) {
                break c;
            }
            k += 1;
        };
        f.tparams[i] = to.clone();
        for (n, _) in &mut f.bounds {
            if *n == from {
                *n = to.clone();
            }
        }
        for p in &mut f.params {
            rename_param_ty(&mut p.ty, &from, &to);
        }
        rename_param_ty(&mut f.ret, &from, &to);
        walk_stmts(&mut f.body, &mut |e| {
            if let ExprKind::Lambda(l) = &mut e.kind {
                for (_, t, _) in &mut l.params {
                    if let Some(t) = t {
                        rename_param_ty(t, &from, &to);
                    }
                }
                if let Some(r) = &mut l.ret {
                    rename_param_ty(r, &from, &to);
                }
            }
        }, &mut |s| {
            if let Stmt::Let { ty: Some(t), .. } = s {
                rename_param_ty(t, &from, &to);
            }
        });
    }
}

/// Deyimleri ve içlerindeki tüm ifadeleri (kapanış gövdeleri dahil) dolaşır.
pub fn walk_stmts(stmts: &mut [Stmt], fe: &mut dyn FnMut(&mut Expr), fs: &mut dyn FnMut(&mut Stmt)) {
    for s in stmts {
        fs(s);
        match s {
            Stmt::Let { value, .. } => walk_expr(value, fe, fs),
            Stmt::Assign { target, value, .. } => {
                walk_expr(target, fe, fs);
                walk_expr(value, fe, fs);
            }
            Stmt::Expr(e) => walk_expr(e, fe, fs),
            Stmt::Return { value, .. } => {
                if let Some(v) = value {
                    walk_expr(v, fe, fs);
                }
            }
            Stmt::If { cond, then, els } => {
                walk_expr(cond, fe, fs);
                walk_stmts(then, fe, fs);
                if let Some(e) = els {
                    walk_stmts(e, fe, fs);
                }
            }
            Stmt::While { cond, body } => {
                walk_expr(cond, fe, fs);
                walk_stmts(body, fe, fs);
            }
            Stmt::ForRange { start, end, body, .. } => {
                walk_expr(start, fe, fs);
                walk_expr(end, fe, fs);
                walk_stmts(body, fe, fs);
            }
            Stmt::ForEach { iter, body, .. } => {
                walk_expr(iter, fe, fs);
                walk_stmts(body, fe, fs);
            }
            Stmt::Match { scrutinee, arms, .. } => {
                walk_expr(scrutinee, fe, fs);
                for a in arms {
                    if let Some(g) = &mut a.guard {
                        walk_expr(g, fe, fs);
                    }
                    walk_stmts(&mut a.body, fe, fs);
                }
            }
            Stmt::Break(_) | Stmt::Continue(_) | Stmt::BreakTo(..) | Stmt::ContinueTo(..) => {}
            Stmt::Labeled { body, .. } => walk_stmts(std::slice::from_mut(&mut **body), fe, fs),
        }
    }
}

pub fn walk_expr(e: &mut Expr, fe: &mut dyn FnMut(&mut Expr), fs: &mut dyn FnMut(&mut Stmt)) {
    fe(e);
    match &mut e.kind {
        ExprKind::Interp(ps) => {
            for p in ps {
                if let Some(x) = p.expr_mut() {
                    walk_expr(x, fe, fs);
                }
            }
        }
        ExprKind::Unary(_, x) | ExprKind::Field(x, _) | ExprKind::Try(x) | ExprKind::ToDyn(x, _) => walk_expr(x, fe, fs),
        ExprKind::Binary(_, a, b) | ExprKind::Index(a, b) => {
            walk_expr(a, fe, fs);
            walk_expr(b, fe, fs);
        }
        ExprKind::Call { callee, args, .. } => {
            match callee {
                Callee::Method(r, _) | Callee::Value(r) => walk_expr(r, fe, fs),
                _ => {}
            }
            for a in args {
                walk_expr(&mut a.expr, fe, fs);
            }
        }
        ExprKind::StructLit(_, fs2) => {
            for (_, x, _) in fs2 {
                walk_expr(x, fe, fs);
            }
        }
        ExprKind::ArrayLit(xs) => {
            for x in xs {
                walk_expr(x, fe, fs);
            }
        }
        ExprKind::Lambda(l) => walk_stmts(&mut l.body, fe, fs),
        ExprKind::If(c, t, e) => {
            walk_expr(c, fe, fs);
            walk_stmts(t, fe, fs);
            if let Some(e) = e {
                walk_stmts(e, fe, fs);
            }
        }
        ExprKind::Match(x, arms) => {
            walk_expr(x, fe, fs);
            for a in arms {
                if let Some(g) = &mut a.guard {
                    walk_expr(g, fe, fs);
                }
                walk_stmts(&mut a.body, fe, fs);
            }
        }
        _ => {}
    }
}

/// Tek argümanlı float fonksiyonları (alang adı, C adı).
pub const MATH1: [(&str, &str); 15] = [
    ("sin", "sin"),
    ("cos", "cos"),
    ("tan", "tan"),
    ("asin", "asin"),
    ("acos", "acos"),
    ("atan", "atan"),
    ("sinh", "sinh"),
    ("cosh", "cosh"),
    ("tanh", "tanh"),
    ("exp", "exp"),
    ("ln", "log"),
    ("log10", "log10"),
    ("log2", "log2"),
    ("cbrt", "cbrt"),
    ("trunc", "trunc"),
];

/// İki argümanlı float fonksiyonları (alang adı, C adı).
pub const MATH2: [(&str, &str); 2] = [("atan2", "atan2"), ("hypot", "hypot")];
