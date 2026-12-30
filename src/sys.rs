//! C fonksiyonları (FFI): `extern fn` ile bildirilen fonksiyonların çağrı kuralı.
//!
//! İzin verilen tipler ve C karşılıkları:
//! - parametreler: `int` → `int64_t`, `i8`...`u64` → `int8_t`...`uint64_t`, `float` → `double`, `bool` → `bool`,
//!   `str` → `AlStr *` (ödünç), `[str]` → `T_As *` (ödünç; boş dizi NULL olabilir)
//! - dönüş: `void`, `int`, `i8`...`u64`, `float`, `bool`, `str` (`AlStr *`, yeni ve sahipli)
//! - `Result<T, str>` dönüşü (T: int, float, bool, str):
//!   `bool f(..., T *out, AlStr **err)`; true dönerse `out`, false dönerse `err` doldurulur.
//!
//! Yorumlayıcı (`alang interp`) C kodunu çalıştıramaz; standart kütüphanenin C
//! fonksiyonlarının Rust karşılıkları `Host::sys` ile sağlanır.

use crate::ast::Type;

/// `extern fn` imzası (denetlenmiş).
#[derive(Debug, Clone)]
pub struct ExternSig {
    pub name: String,
    pub params: Vec<Type>,
    pub ret: Type,
}

pub fn param_ok(t: &Type) -> bool {
    match t {
        Type::Int | Type::IntN(_) | Type::Float | Type::Bool | Type::Str => true,
        Type::Array(e) => **e == Type::Str,
        _ => false,
    }
}

/// `Result<T, str>` ise T.
pub fn result_ok_type(t: &Type) -> Option<&Type> {
    match t {
        Type::Named(n, a) if n == "Result" && a.len() == 2 && a[1] == Type::Str => Some(&a[0]),
        _ => None,
    }
}

pub fn ret_ok(t: &Type) -> bool {
    match t {
        Type::Void | Type::Int | Type::IntN(_) | Type::Float | Type::Bool | Type::Str => true,
        _ => result_ok_type(t).is_some_and(|o| matches!(o, Type::Int | Type::IntN(_) | Type::Float | Type::Bool | Type::Str)),
    }
}

pub fn ctype(t: &Type) -> &'static str {
    match t {
        Type::Int => "int64_t",
        Type::IntN(w) => w.ctype(),
        Type::Float => "double",
        Type::Bool => "bool",
        Type::Str => "AlStr *",
        Type::Array(_) => "T_As *",
        _ => "void",
    }
}

/// Üretilen koda eklenecek C bildirimi.
pub fn prototype(s: &ExternSig) -> String {
    let mut ps: Vec<String> = s.params.iter().map(|p| ctype(p).to_string()).collect();
    let ret = match result_ok_type(&s.ret) {
        Some(o) => {
            ps.push(format!("{}*", ctype(o)));
            ps.push("AlStr **".into());
            "bool"
        }
        None => ctype(&s.ret),
    };
    if ps.is_empty() {
        ps.push("void".into());
    }
    format!("{} {}({});", ret, s.name, ps.join(", "))
}

/// Yorumlayıcıdaki argüman değerleri.
pub enum Arg<'a> {
    I(i64),
    F(f64),
    B(bool),
    S(&'a [u8]),
    As(Vec<&'a [u8]>),
}

impl<'a> Arg<'a> {
    pub fn int(&self) -> i64 {
        match self {
            Arg::I(i) => *i,
            _ => 0,
        }
    }
    pub fn float(&self) -> f64 {
        match self {
            Arg::F(f) => *f,
            _ => 0.0,
        }
    }
    pub fn bool(&self) -> bool {
        matches!(self, Arg::B(true))
    }
    pub fn bytes(&self) -> &'a [u8] {
        match self {
            Arg::S(s) => s,
            _ => &[],
        }
    }
    pub fn strs(&self) -> &[&'a [u8]] {
        match self {
            Arg::As(v) => v,
            _ => &[],
        }
    }
}

/// Yorumlayıcıdaki dönüş değeri (`Result` dönüşlerde `Err` hata metnidir).
pub enum Val {
    V,
    I(i64),
    F(f64),
    B(bool),
    S(Vec<u8>),
}
