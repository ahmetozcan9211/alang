//! Soyut sözdizimi ağacı (AST).

use crate::error::Span;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Type {
    Int,
    Float,
    Bool,
    Str,
    Void,
    /// `[T]`: dinamik dizi
    Array(Box<Type>),
    /// struct ya da enum; tip argümanlarıyla: `Option<int>`
    Named(String, Vec<Type>),
    /// generic tanım içindeki tip parametresi: `T`
    Param(String),
    /// Tip denetiminden önceki yer tutucu.
    Unknown,
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Type::Int => write!(f, "int"),
            Type::Float => write!(f, "float"),
            Type::Bool => write!(f, "bool"),
            Type::Str => write!(f, "str"),
            Type::Void => write!(f, "void"),
            Type::Array(t) => write!(f, "[{}]", t),
            Type::Named(n, args) if args.is_empty() => write!(f, "{}", n),
            Type::Named(n, args) => {
                let a: Vec<String> = args.iter().map(|t| t.to_string()).collect();
                write!(f, "{}<{}>", n, a.join(", "))
            }
            Type::Param(p) => write!(f, "{}", p),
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
}

#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub tparams: Vec<String>,
    pub fields: Vec<Field>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct EnumDef {
    pub name: String,
    pub tparams: Vec<String>,
    pub variants: Vec<Variant>,
    pub span: Span,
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
    pub params: Vec<Param>,
    pub ret: Type,
    pub body: Vec<Stmt>,
    pub span: Span,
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
}

#[derive(Debug, Clone)]
pub struct Arm {
    pub pats: Vec<Pattern>,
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
}

#[derive(Debug, Clone)]
pub enum Part {
    Lit(String),
    Expr(Expr),
}

#[derive(Debug, Clone)]
pub enum Callee {
    // ayrıştırıcının ürettikleri
    Name(String),
    Path(String, String),
    Method(Box<Expr>, String),
    // denetleyicinin çözdükleri
    Fn(String),
    Builtin(Builtin),
    Variant(usize),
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
    Rand,
    ClockMs,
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
}
