//! Yorumlayıcı: tip denetiminden geçmiş programı C'ye çevirmeden doğrudan çalıştırır.
//!
//! Tarayıcıdaki playground (WebAssembly) ve `alang interp` komutu bunu kullanır.
//! Davranış C çalışma zamanıyla birebir aynıdır: aynı çıktı biçimi, aynı panik
//! mesajları, aynı hash değerleri. Değerler referans sayımlıdır ve değiştirilirken
//! kopyalanır (copy-on-write); `inout` parametreleri "al, çağır, geri yaz" ile
//! uygulanır. Dışlayıcılık kuralı sayesinde bu, referansla geçirmeyle aynı sonucu verir.

use crate::ast::*;
use crate::checker::Checked;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

// ---------------------------------------------------------------- değerler

#[derive(Clone)]
pub enum V<'a> {
    Void,
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(Rc<[u8]>),
    Arr(Rc<Vec<V<'a>>>),
    /// Struct: alanlar tanım sırasıyla.
    Rec(Rc<Vec<V<'a>>>),
    Enum(u32, Rc<Vec<V<'a>>>),
    Fn(Rc<FnV<'a>>),
}

pub enum FnV<'a> {
    Named(&'a str),
    Lam(&'a Lambda, Vec<V<'a>>),
}

fn s(b: &[u8]) -> V<'static> {
    V::Str(Rc::from(b))
}

impl<'a> V<'a> {
    fn int(&self) -> i64 {
        match self {
            V::Int(n) => *n,
            _ => unreachable!("int bekleniyordu"),
        }
    }
    fn float(&self) -> f64 {
        match self {
            V::Float(f) => *f,
            V::Int(n) => *n as f64,
            _ => unreachable!("float bekleniyordu"),
        }
    }
    fn bool(&self) -> bool {
        match self {
            V::Bool(b) => *b,
            _ => unreachable!("bool bekleniyordu"),
        }
    }
    fn bytes(&self) -> &[u8] {
        match self {
            V::Str(b) => b,
            _ => unreachable!("str bekleniyordu"),
        }
    }
    fn arr(&self) -> &[V<'a>] {
        match self {
            V::Arr(a) => a,
            _ => unreachable!("dizi bekleniyordu"),
        }
    }
    fn arr_mut(&mut self) -> &mut Vec<V<'a>> {
        match self {
            V::Arr(a) => Rc::make_mut(a),
            _ => unreachable!("dizi bekleniyordu"),
        }
    }
}

fn elem_ty(t: &Type) -> Type {
    match t {
        Type::Array(e) => (**e).clone(),
        _ => Type::Void,
    }
}

fn eq(a: &V, b: &V) -> bool {
    match (a, b) {
        (V::Void, V::Void) => true,
        (V::Int(x), V::Int(y)) => x == y,
        (V::Float(x), V::Float(y)) => x == y,
        (V::Bool(x), V::Bool(y)) => x == y,
        (V::Str(x), V::Str(y)) => x == y,
        (V::Arr(x), V::Arr(y)) | (V::Rec(x), V::Rec(y)) => {
            Rc::ptr_eq(x, y) || (x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| eq(p, q)))
        }
        (V::Enum(t1, x), V::Enum(t2, y)) => t1 == t2 && x.iter().zip(y.iter()).all(|(p, q)| eq(p, q)),
        (V::Fn(x), V::Fn(y)) => Rc::ptr_eq(x, y),
        _ => false,
    }
}

// ---------------------------------------------------------------- C ile aynı biçimlendirme ve hash

/// C'deki `%.*g` biçimi.
fn fmt_g(v: f64, p: usize) -> String {
    let e = format!("{:.*e}", p - 1, v);
    let (mant, exp) = e.split_once('e').unwrap();
    let x: i32 = exp.parse().unwrap();
    if x < -4 || x >= p as i32 {
        let mut m = mant.to_string();
        if m.contains('.') {
            m = m.trim_end_matches('0').trim_end_matches('.').to_string();
        }
        format!("{}e{}{:02}", m, if x < 0 { '-' } else { '+' }, x.abs())
    } else {
        let dec = (p as i32 - 1 - x).max(0) as usize;
        let mut f = format!("{:.*}", dec, v);
        if f.contains('.') {
            f = f.trim_end_matches('0').trim_end_matches('.').to_string();
        }
        f
    }
}

/// C çalışma zamanındaki `al_str_f` ile aynı.
pub fn fmt_float(v: f64) -> String {
    if v.is_nan() {
        return "nan".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let mut p = 1;
    let mut t = fmt_g(v, 1);
    while p <= 17 {
        t = fmt_g(v, p);
        if t.parse::<f64>().ok() == Some(v) {
            break;
        }
        p += 1;
    }
    let p = p.min(17);
    if let Some(i) = t.find('e') {
        let x: i32 = t[i + 1..].parse().unwrap_or(0);
        if (0..16).contains(&x) {
            t = fmt_g(v, p.max(x as usize + 1));
        }
    }
    if !t.contains(['.', 'e', 'n']) {
        t.push_str(".0");
    }
    t
}

fn mix(mut h: u64) -> u64 {
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51afd7ed558ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ceb9fe1a85ec53);
    h ^= h >> 33;
    h
}

fn comb(a: u64, b: u64) -> u64 {
    mix(a.wrapping_mul(31).wrapping_add(b).wrapping_add(0x9e3779b97f4a7c15))
}

fn hash_bytes(b: &[u8]) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for &c in b {
        h ^= c as u64;
        h = h.wrapping_mul(1099511628211);
    }
    mix(h)
}

fn repr_str(b: &[u8], out: &mut Vec<u8>) {
    out.push(b'"');
    for &c in b {
        match c {
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\t' => out.extend_from_slice(b"\\t"),
            b'\r' => out.extend_from_slice(b"\\r"),
            c => out.push(c),
        }
    }
    out.push(b'"');
}

fn is_c_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r')
}

// ---------------------------------------------------------------- dış dünya

/// Yorumlayıcının dış dünyayla bağlantısı (konsol, dosyalar, saat).
pub trait Host {
    fn write(&mut self, b: &[u8]);
    fn read_line(&mut self) -> Option<Vec<u8>>;
    fn read_file(&mut self, path: &[u8]) -> Result<Vec<u8>, String>;
    fn write_file(&mut self, path: &[u8], data: &[u8]) -> Result<(), String>;
    fn args(&self) -> Vec<Vec<u8>>;
    fn clock_ms(&mut self) -> i64;
    fn seed(&mut self) -> u64;
    /// İşlemci sayısı (`cpu_count`).
    fn cpu_count(&mut self) -> i64 {
        1
    }
    /// Sistem çağrısı (`crate::sys::SYS[i]`). `R*` dönüşlü çağrılarda `Err` programa
    /// `Err(mesaj)` olarak, diğerlerinde panik olarak ulaşır.
    fn sys(&mut self, name: &str, args: &[crate::sys::Arg]) -> Result<crate::sys::Val, String> {
        let _ = args;
        Err(format!("C fonksiyonu '{}' bu ortamda çalıştırılamaz", name))
    }
}

/// Programın bitiş nedeni.
pub enum Stop<'a> {
    Panic(Vec<u8>),
    Exit(i64),
    /// `?` işlecinin erken dönüşü (çağrı sınırında yakalanır).
    Ret(V<'a>),
    /// Adım sınırı aşıldı (playground'da sonsuz döngüye karşı).
    Limit,
    /// İfade olarak if/match içindeki `break` / `continue` (en yakın blokta akışa çevrilir).
    Brk(Option<&'a str>),
    Cont(Option<&'a str>),
}

pub enum Outcome {
    /// Program bitti; çıkış kodu.
    Exit(i64),
    /// Panik: mesaj (çıkış kodu 101).
    Panic(String),
    Limit,
}

type R<'a, T> = Result<T, Stop<'a>>;

enum TaskSt<'a> {
    Pending(V<'a>),
    Running,
    Done(V<'a>),
    Gone,
}

/// Sabit genişlikli tamsayının değeri (u64 değerleri i64 bitleri olarak saklanır).
fn wval(w: IntW, n: i64) -> i128 {
    if w == IntW::U64 {
        n as u64 as i128
    } else {
        n as i128
    }
}

fn wback(w: IntW, v: i128) -> i64 {
    if w == IntW::U64 {
        v as u64 as i64
    } else {
        v as i64
    }
}

/// Değeri tipin bit sayısına keser (işaretli tiplerde işaret genişletilir).
fn wtrunc(w: IntW, v: i128) -> i128 {
    let bits = w.bits();
    let u = (v as u128) & ((1u128 << bits) - 1);
    if w.signed() && (u >> (bits - 1)) & 1 == 1 {
        u as i128 - (1i128 << bits)
    } else {
        u as i128
    }
}

fn panic<'a, T>(msg: impl Into<Vec<u8>>) -> R<'a, T> {
    Err(Stop::Panic(msg.into()))
}

/// Dal içindeki akışı (return/break/continue) ifade düzeyinde yukarı taşır.
fn flow_stop<'a>(f: Flow<'a>) -> R<'a, ()> {
    match f {
        Flow::Normal => Ok(()),
        Flow::Return(v) => Err(Stop::Ret(v)),
        Flow::Break(l) => Err(Stop::Brk(l)),
        Flow::Continue(l) => Err(Stop::Cont(l)),
    }
}

enum Flow<'a> {
    Normal,
    /// `break` (etiketliyse etiketi)
    Break(Option<&'a str>),
    Continue(Option<&'a str>),
    Return(V<'a>),
}

/// Döngü gövdesinin akışı: `None` döngü sürer; `Some(f)` döngüden `f` ile çıkılır.
fn loop_flow<'a>(f: Flow<'a>, label: Option<&str>) -> Option<Flow<'a>> {
    match f {
        Flow::Normal | Flow::Continue(None) => None,
        Flow::Continue(Some(l)) if Some(l) == label => None,
        Flow::Break(None) => Some(Flow::Normal),
        Flow::Break(Some(l)) if Some(l) == label => Some(Flow::Normal),
        other => Some(other),
    }
}

/// Atanabilir bir yerin yolu: kök değişken ve alan/indeks adımları.
enum Step {
    Field(usize),
    Index(i64),
}

struct Env<'a> {
    vars: Vec<(&'a str, V<'a>)>,
}

impl<'a> Env<'a> {
    fn get(&self, n: &str) -> &V<'a> {
        &self.vars.iter().rev().find(|(k, _)| *k == n).expect("tanımsız değişken").1
    }
    fn get_mut(&mut self, n: &str) -> &mut V<'a> {
        &mut self.vars.iter_mut().rev().find(|(k, _)| *k == n).expect("tanımsız değişken").1
    }
    fn set(&mut self, n: &'a str, v: V<'a>) {
        // ad gölgelenemez; aynı ad ancak kardeş bir blokta yeniden tanımlanabilir (o zaman eski kayıt silinmiştir)
        self.vars.push((n, v));
    }
}

pub struct Interp<'a, H: Host> {
    ch: &'a Checked,
    host: &'a mut H,
    fns: HashMap<&'a str, &'a FnDef>,
    fields: HashMap<&'a str, HashMap<&'a str, usize>>,
    consts: HashMap<&'a str, V<'a>>,
    rng: u64,
    /// Görevler: yorumlayıcı görevleri tek thread'de, sonuçları gerektiğinde (join, detach
    /// ya da boş bir kanaldan okuma) sırayla çalıştırır. Görevler değer paylaşmadığından
    /// sonuçlar aynıdır; yalnızca çıktıların sırası farklı olabilir.
    tasks: Vec<TaskSt<'a>>,
    /// Kanallar: kuyruk ve kapalı bayrağı
    chans: Vec<(VecDeque<V<'a>>, bool)>,
    steps: u64,
    max_steps: u64,
    depth: usize,
    max_depth: usize,
    none_tag: u32,
    some_tag: u32,
    ok_tag: u32,
    err_tag: u32,
    /// tip, içinde (iç içe) bir Map taşıyor mu: eşitliği yapısal değil anlamsal olan tipler
    has_map: HashMap<Type, bool>,
}

/// Programı çalıştırır. `max_steps`: deyim/çağrı sayısı sınırı; `max_depth`: çağrı derinliği sınırı.
pub fn run<H: Host>(ch: &Checked, host: &mut H, max_steps: u64, max_depth: usize) -> Outcome {
    let mut it = Interp {
        ch,
        host,
        fns: ch.fns.iter().map(|f| (f.name.as_str(), f)).collect(),
        fields: ch
            .env
            .structs
            .iter()
            .map(|(n, s)| (n.as_str(), s.fields.iter().enumerate().map(|(i, f)| (f.name.as_str(), i)).collect()))
            .collect(),
        consts: HashMap::new(),
        rng: 0,
        tasks: vec![],
        chans: vec![],
        steps: 0,
        max_steps,
        depth: 0,
        max_depth,
        none_tag: ch.env.variant_index("Option", "None") as u32,
        some_tag: ch.env.variant_index("Option", "Some") as u32,
        ok_tag: ch.env.variant_index("Result", "Ok") as u32,
        err_tag: ch.env.variant_index("Result", "Err") as u32,
        has_map: HashMap::new(),
    };
    for k in &ch.consts {
        let v = const_val(&k.value);
        it.consts.insert(k.name.as_str(), v);
    }
    match it.call("main", vec![]) {
        Ok((V::Int(n), _)) => Outcome::Exit(n),
        Ok(_) => Outcome::Exit(0),
        Err(Stop::Exit(n)) => Outcome::Exit(n),
        Err(Stop::Panic(m)) => Outcome::Panic(String::from_utf8_lossy(&m).into_owned()),
        Err(Stop::Limit) => Outcome::Limit,
        Err(Stop::Ret(_) | Stop::Brk(_) | Stop::Cont(_)) => Outcome::Exit(0),
    }
}

fn const_val<'a>(e: &Expr) -> V<'a> {
    match &e.kind {
        ExprKind::Int(n) => V::Int(*n),
        ExprKind::Float(f) => V::Float(*f),
        ExprKind::Bool(b) => V::Bool(*b),
        ExprKind::Str(t) => s(t.as_bytes()),
        ExprKind::Unary(UnOp::Neg, x) => match const_val(x) {
            V::Int(n) => V::Int(n.wrapping_neg()),
            V::Float(f) => V::Float(-f),
            v => v,
        },
        _ => V::Void,
    }
}

impl<'a, H: Host> Interp<'a, H> {
    fn tick(&mut self) -> R<'a, ()> {
        self.steps += 1;
        if self.steps > self.max_steps {
            return Err(Stop::Limit);
        }
        Ok(())
    }

    // ---- çağrılar ----

    /// Adlı fonksiyonu çağırır; dönüş değeri ve `inout` parametrelerin son değerleri.
    fn call(&mut self, key: &str, args: Vec<V<'a>>) -> R<'a, (V<'a>, Vec<V<'a>>)> {
        let f: &'a FnDef = self.fns.get(key).copied().unwrap_or_else(|| panic!("fonksiyon yok: {key}"));
        self.tick()?;
        self.depth += 1;
        if self.depth > self.max_depth {
            return panic("yığın taşması: özyineleme çok derin");
        }
        let mut env = Env { vars: Vec::with_capacity(f.params.len() + 4) };
        for (p, a) in f.params.iter().zip(args) {
            env.vars.push((p.name.as_str(), a));
        }
        let r = match self.block(&mut env, &f.body) {
            Ok(Flow::Return(v)) => Ok(v),
            Ok(_) => Ok(V::Void),
            Err(Stop::Ret(v)) => Ok(v),
            Err(e) => Err(e),
        };
        self.depth -= 1;
        let v = r?;
        let mut outs = vec![];
        if f.params.iter().any(|p| p.inout) {
            for (i, p) in f.params.iter().enumerate() {
                if p.inout {
                    outs.push(std::mem::replace(&mut env.vars[i].1, V::Void));
                }
            }
        }
        Ok((v, outs))
    }

    #[inline(never)]
    fn run_task(&mut self, i: usize) -> R<'a, ()> {
        let TaskSt::Pending(f) = std::mem::replace(&mut self.tasks[i], TaskSt::Running) else { unreachable!() };
        let r = self.call_value(&f, vec![])?;
        self.tasks[i] = TaskSt::Done(r);
        Ok(())
    }

    fn call_value(&mut self, f: &V<'a>, args: Vec<V<'a>>) -> R<'a, V<'a>> {
        let V::Fn(fv) = f else { unreachable!("fonksiyon değeri bekleniyordu") };
        match &**fv {
            FnV::Named(k) => Ok(self.call(k, args)?.0),
            FnV::Lam(l, caps) => {
                self.tick()?;
                self.depth += 1;
                if self.depth > self.max_depth {
                    return panic("yığın taşması: özyineleme çok derin");
                }
                let mut env = Env { vars: Vec::with_capacity(caps.len() + args.len() + 4) };
                for ((n, _), v) in l.captures.iter().zip(caps.iter()) {
                    env.vars.push((n.as_str(), v.clone()));
                }
                for ((n, _, _), v) in l.params.iter().zip(args) {
                    env.vars.push((n.as_str(), v));
                }
                let r = match self.block(&mut env, &l.body) {
                    Ok(Flow::Return(v)) => Ok(v),
                    Ok(_) => Ok(V::Void),
                    Err(Stop::Ret(v)) => Ok(v),
                    Err(e) => Err(e),
                };
                self.depth -= 1;
                r
            }
        }
    }

    // ---- deyimler ----

    fn block(&mut self, env: &mut Env<'a>, b: &'a [Stmt]) -> R<'a, Flow<'a>> {
        let mark = env.vars.len();
        for st in b {
            let f = self.stmt(env, st);
            match f {
                Ok(Flow::Normal) => {}
                Err(Stop::Brk(l)) => {
                    env.vars.truncate(mark);
                    return Ok(Flow::Break(l));
                }
                Err(Stop::Cont(l)) => {
                    env.vars.truncate(mark);
                    return Ok(Flow::Continue(l));
                }
                other => {
                    env.vars.truncate(mark);
                    return other;
                }
            }
        }
        env.vars.truncate(mark);
        Ok(Flow::Normal)
    }

    // Not: özyinelemeli yol üzerindeki fonksiyonlar (call, block, stmt, eval) küçük tutulur ve
    // ağır kollar ayrı, içine katılmayan fonksiyonlara taşınır. Tarayıcıda WebAssembly çerçeveleri
    // motorun sınırlı yığınında durur; çerçeveler küçüldükçe izin verilen özyineleme derinleşir.

    fn stmt(&mut self, env: &mut Env<'a>, st: &'a Stmt) -> R<'a, Flow<'a>> {
        self.tick()?;
        match st {
            Stmt::Let { name, value, .. } => {
                let v = self.eval(env, value)?;
                env.set(name, v);
            }
            Stmt::Expr(e) => {
                self.eval(env, e)?;
            }
            Stmt::Return { value, .. } => {
                let v = match value {
                    Some(e) => self.eval(env, e)?,
                    None => V::Void,
                };
                return Ok(Flow::Return(v));
            }
            Stmt::If { cond, then, els } => {
                if self.eval(env, cond)?.bool() {
                    return self.block(env, then);
                } else if let Some(e) = els {
                    return self.block(env, e);
                }
            }
            Stmt::Break(_) => return Ok(Flow::Break(None)),
            Stmt::Continue(_) => return Ok(Flow::Continue(None)),
            Stmt::BreakTo(l, _) => return Ok(Flow::Break(Some(l))),
            Stmt::ContinueTo(l, _) => return Ok(Flow::Continue(Some(l))),
            Stmt::Labeled { label, body, .. } => {
                let l = Some(label.as_str());
                return match &**body {
                    Stmt::While { cond, body } => self.while_loop(env, cond, body, l),
                    Stmt::ForRange { var, start, end, body, .. } => self.for_range(env, var, start, end, body, l),
                    Stmt::ForEach { var, iter, body, .. } => self.for_each(env, var, iter, body, l),
                    _ => unreachable!("etiket yalnızca döngülere verilir"),
                };
            }
            Stmt::Assign { target, op, value, .. } => self.assign(env, target, *op, value)?,
            Stmt::While { cond, body } => return self.while_loop(env, cond, body, None),
            Stmt::ForRange { var, start, end, body, .. } => return self.for_range(env, var, start, end, body, None),
            Stmt::ForEach { var, iter, body, .. } => return self.for_each(env, var, iter, body, None),
            Stmt::Match { scrutinee, arms, .. } => return self.match_stmt(env, scrutinee, arms),
        }
        Ok(Flow::Normal)
    }

    #[inline(never)]
    fn assign(&mut self, env: &mut Env<'a>, target: &'a Expr, op: Option<BinOp>, value: &'a Expr) -> R<'a, ()> {
        let v = self.eval(env, value)?;
        let path = self.path(env, target)?;
        match op {
            None => *self.place(env, target, &path)? = v,
            Some(op) => {
                let cur = std::mem::replace(self.place(env, target, &path)?, V::Void);
                let nv = self.binop(op, &target.ty, cur, v)?;
                *self.place(env, target, &path)? = nv;
            }
        }
        Ok(())
    }

    #[inline(never)]
    fn while_loop(&mut self, env: &mut Env<'a>, cond: &'a Expr, body: &'a [Stmt], label: Option<&'a str>) -> R<'a, Flow<'a>> {
        loop {
            if !self.eval(env, cond)?.bool() {
                break;
            }
            if let Some(out) = loop_flow(self.block(env, body)?, label) {
                return Ok(out);
            }
        }
        Ok(Flow::Normal)
    }

    #[inline(never)]
    fn for_range(&mut self, env: &mut Env<'a>, var: &'a str, start: &'a Expr, end: &'a Expr, body: &'a [Stmt], label: Option<&'a str>) -> R<'a, Flow<'a>> {
        let a = self.eval(env, start)?.int();
        let b = self.eval(env, end)?.int();
        let mut i = a;
        while i < b {
            let mark = env.vars.len();
            env.set(var, V::Int(i));
            let f = self.block(env, body);
            env.vars.truncate(mark);
            if let Some(out) = loop_flow(f?, label) {
                return Ok(out);
            }
            i += 1;
        }
        Ok(Flow::Normal)
    }

    #[inline(never)]
    fn for_each(&mut self, env: &mut Env<'a>, var: &'a str, iter: &'a Expr, body: &'a [Stmt], label: Option<&'a str>) -> R<'a, Flow<'a>> {
        let it = self.eval(env, iter)?;
        let n = it.arr().len();
        for k in 0..n {
            let mark = env.vars.len();
            env.set(var, it.arr()[k].clone());
            let f = self.block(env, body);
            env.vars.truncate(mark);
            if let Some(out) = loop_flow(f?, label) {
                return Ok(out);
            }
        }
        Ok(Flow::Normal)
    }

    #[inline(never)]
    /// İfade olarak if/match dalı: son ifadenin değerini döndürür; dal içindeki return/break/continue
    /// `Stop` olarak yukarı taşınır.
    fn value_branch(&mut self, env: &mut Env<'a>, body: &'a [Stmt], ty: &Type) -> R<'a, V<'a>> {
        let mark = env.vars.len();
        let r = self.value_branch_inner(env, body, ty);
        env.vars.truncate(mark);
        r
    }

    fn value_branch_inner(&mut self, env: &mut Env<'a>, body: &'a [Stmt], ty: &Type) -> R<'a, V<'a>> {
        let Some((last, init)) = body.split_last() else { return Ok(V::Void) };
        for st in init {
            flow_stop(self.stmt(env, st)?)?;
        }
        match last {
            Stmt::Expr(e) if e.ty == *ty && *ty != Type::Void => self.eval(env, e),
            s => {
                flow_stop(self.stmt(env, s)?)?;
                Ok(V::Void)
            }
        }
    }

    #[inline(never)]
    fn match_expr(&mut self, env: &mut Env<'a>, scrutinee: &'a Expr, arms: &'a [Arm], ty: &Type) -> R<'a, V<'a>> {
        let v = self.eval(env, scrutinee)?;
        for arm in arms {
            if arm.pats.iter().any(|p| pat_match(p, &v)) {
                let mark = env.vars.len();
                if arm.pats.len() == 1 {
                    pat_bind(&arm.pats[0], &v, env);
                }
                if let Some(g) = &arm.guard {
                    if !matches!(self.eval(env, g)?, V::Bool(true)) {
                        env.vars.truncate(mark);
                        continue;
                    }
                }
                let r = self.value_branch(env, &arm.body, ty);
                env.vars.truncate(mark);
                return r;
            }
        }
        Ok(V::Void)
    }

    fn match_stmt(&mut self, env: &mut Env<'a>, scrutinee: &'a Expr, arms: &'a [Arm]) -> R<'a, Flow<'a>> {
        let v = self.eval(env, scrutinee)?;
        for arm in arms {
            if arm.pats.iter().any(|p| pat_match(p, &v)) {
                let mark = env.vars.len();
                if arm.pats.len() == 1 {
                    pat_bind(&arm.pats[0], &v, env);
                }
                if let Some(g) = &arm.guard {
                    if !matches!(self.eval(env, g)?, V::Bool(true)) {
                        env.vars.truncate(mark);
                        continue;
                    }
                }
                let f = self.block(env, &arm.body);
                env.vars.truncate(mark);
                return f;
            }
        }
        Ok(Flow::Normal)
    }

    // ---- yerler (atama ve inout) ----

    /// Yerin yolunu hesaplar. İndeks ifadeleri C koduyla aynı sırada (dıştan içe) değerlendirilir.
    #[inline(never)]
    fn path(&mut self, env: &mut Env<'a>, e: &'a Expr) -> R<'a, Vec<Step>> {
        let mut steps = vec![];
        let mut cur = e;
        loop {
            match &cur.kind {
                ExprKind::Var(_) => break,
                ExprKind::Field(b, f) => {
                    let Type::Named(sn, _) = &b.ty else { unreachable!() };
                    steps.push(Step::Field(self.fields[sn.as_str()][f.as_str()]));
                    cur = b;
                }
                ExprKind::Index(b, i) => {
                    let iv = self.eval(env, i)?.int();
                    steps.push(Step::Index(iv));
                    cur = b;
                }
                _ => unreachable!("atanabilir olmayan yer"),
            }
        }
        steps.reverse();
        Ok(steps)
    }

    fn place<'e>(&self, env: &'e mut Env<'a>, e: &'a Expr, path: &[Step]) -> R<'a, &'e mut V<'a>> {
        let mut root = e;
        while let ExprKind::Field(b, _) | ExprKind::Index(b, _) = &root.kind {
            root = b;
        }
        let ExprKind::Var(n) = &root.kind else { unreachable!() };
        let mut v = env.get_mut(n);
        for st in path {
            v = match (st, v) {
                (Step::Field(i), V::Rec(r)) => &mut Rc::make_mut(r)[*i],
                (Step::Index(i), V::Arr(a)) => {
                    let n = a.len() as i64;
                    if *i < 0 || *i >= n {
                        return panic(format!("indeks sınır dışı: indeks {}, uzunluk {}", i, n));
                    }
                    &mut Rc::make_mut(a)[*i as usize]
                }
                _ => unreachable!("geçersiz yer"),
            };
        }
        Ok(v)
    }

    // ---- ifadeler ----

    fn eval(&mut self, env: &mut Env<'a>, e: &'a Expr) -> R<'a, V<'a>> {
        // sık kullanılan, küçük kollar burada; gerisi `eval_rest`te
        Ok(match &e.kind {
            ExprKind::Int(n) => V::Int(*n),
            ExprKind::Var(n) => env.get(n).clone(),
            ExprKind::Binary(op, l, r) if !matches!(op, BinOp::And | BinOp::Or) => {
                let a = self.eval(env, l)?;
                let b = self.eval(env, r)?;
                self.binop(*op, &l.ty, a, b)?
            }
            ExprKind::Call { callee: Callee::Fn(key), args, .. } if !args.iter().any(|a| a.inout) => {
                let vs = self.eval_args(env, args)?;
                self.call(key, vs)?.0
            }
            _ => self.eval_rest(env, e)?,
        })
    }

    #[inline(never)]
    fn eval_args(&mut self, env: &mut Env<'a>, args: &'a [Arg]) -> R<'a, Vec<V<'a>>> {
        let mut vs = Vec::with_capacity(args.len());
        for a in args {
            vs.push(self.eval(env, &a.expr)?);
        }
        Ok(vs)
    }

    #[inline(never)]
    fn eval_rest(&mut self, env: &mut Env<'a>, e: &'a Expr) -> R<'a, V<'a>> {
        Ok(match &e.kind {
            ExprKind::Int(n) => V::Int(*n),
            ExprKind::UInt(n) => V::Int(*n as i64),
            ExprKind::Float(f) => V::Float(*f),
            ExprKind::Bool(b) => V::Bool(*b),
            ExprKind::Str(t) => s(t.as_bytes()),
            ExprKind::Interp(parts) => {
                let mut out = vec![];
                for p in parts {
                    match p {
                        Part::Lit(t) => out.extend_from_slice(t.as_bytes()),
                        Part::Fmt(..) => unreachable!("biçim belirteci denetleyicide indirgenir"),
                        Part::Expr(x) => {
                            let v = self.eval(env, x)?;
                            self.to_text(&v, &x.ty, &mut out)?;
                        }
                    }
                }
                V::Str(Rc::from(out))
            }
            ExprKind::Var(n) => env.get(n).clone(),
            ExprKind::Const(n) => self.consts[n.as_str()].clone(),
            ExprKind::Unary(op, x) => {
                let v = self.eval(env, x)?;
                if let (Type::IntN(w), V::Int(n)) = (&x.ty, &v) {
                    let w = *w;
                    let a = wval(w, *n);
                    return Ok(match op {
                        UnOp::Neg => {
                            if -a < w.lo() || -a > w.hi() {
                                return panic("eksi taşması");
                            }
                            V::Int(wback(w, -a))
                        }
                        UnOp::Not => V::Int(wback(w, wtrunc(w, !a))),
                    });
                }
                match (op, v) {
                    (UnOp::Neg, V::Int(n)) => match n.checked_neg() {
                        Some(r) => V::Int(r),
                        None => return panic("eksi taşması"),
                    },
                    (UnOp::Neg, V::Float(f)) => V::Float(-f),
                    (UnOp::Not, V::Bool(b)) => V::Bool(!b),
                    (UnOp::Not, V::Int(n)) => V::Int(!n),
                    _ => unreachable!(),
                }
            }
            ExprKind::Binary(BinOp::And, l, r) => {
                V::Bool(self.eval(env, l)?.bool() && self.eval(env, r)?.bool())
            }
            ExprKind::Binary(BinOp::Or, l, r) => {
                V::Bool(self.eval(env, l)?.bool() || self.eval(env, r)?.bool())
            }
            ExprKind::Binary(op, l, r) => {
                let a = self.eval(env, l)?;
                let b = self.eval(env, r)?;
                self.binop(*op, &l.ty, a, b)?
            }
            ExprKind::Field(b, f) => {
                let bv = self.eval(env, b)?;
                let Type::Named(sn, _) = &b.ty else { unreachable!() };
                let i = self.fields[sn.as_str()][f.as_str()];
                match bv {
                    V::Rec(r) => r[i].clone(),
                    _ => unreachable!(),
                }
            }
            ExprKind::Index(b, i) => {
                let bv = self.eval(env, b)?;
                let iv = self.eval(env, i)?.int();
                let a = bv.arr();
                if iv < 0 || iv >= a.len() as i64 {
                    return panic(format!("indeks sınır dışı: indeks {}, uzunluk {}", iv, a.len()));
                }
                a[iv as usize].clone()
            }
            ExprKind::StructLit(name, fields) => {
                let idx = &self.fields[name.as_str()];
                let mut vals: Vec<Option<V<'a>>> = vec![None; idx.len()];
                for (fname, x, _) in fields {
                    let v = self.eval(env, x)?;
                    vals[self.fields[name.as_str()][fname.as_str()]] = Some(v);
                }
                V::Rec(Rc::new(vals.into_iter().map(|v| v.unwrap_or(V::Void)).collect()))
            }
            ExprKind::ArrayLit(items) => {
                let mut out = Vec::with_capacity(items.len());
                for x in items {
                    out.push(self.eval(env, x)?);
                }
                V::Arr(Rc::new(out))
            }
            ExprKind::Try(inner) => {
                let v = self.eval(env, inner)?;
                let V::Enum(tag, payload) = v else { unreachable!() };
                let Type::Named(fam, _) = &inner.ty else { unreachable!() };
                if fam == "Option" {
                    if tag == self.none_tag {
                        return Err(Stop::Ret(V::Enum(self.none_tag, Rc::new(vec![]))));
                    }
                } else if tag == self.err_tag {
                    return Err(Stop::Ret(V::Enum(self.err_tag, payload)));
                }
                payload[0].clone()
            }
            ExprKind::If(c, then, els) => {
                if self.eval(env, c)?.bool() {
                    self.value_branch(env, then, &e.ty)?
                } else if let Some(b) = els {
                    self.value_branch(env, b, &e.ty)?
                } else {
                    V::Void
                }
            }
            ExprKind::Match(x, arms) => self.match_expr(env, x, arms, &e.ty)?,
            ExprKind::ToDyn(x, vt) => {
                let v = self.eval(env, x)?;
                V::Enum(*vt as u32, Rc::new(vec![v]))
            }
            ExprKind::Lambda(l) => {
                let caps = l.captures.iter().map(|(n, _)| env.get(n).clone()).collect();
                V::Fn(Rc::new(FnV::Lam(l, caps)))
            }
            ExprKind::FnRef(k) => V::Fn(Rc::new(FnV::Named(k.as_str()))),
            ExprKind::Call { callee, args, .. } => match callee {
                Callee::Fn(key) => {
                    let has_inout = args.iter().any(|a| a.inout);
                    if !has_inout {
                        let mut vs = Vec::with_capacity(args.len());
                        for a in args {
                            vs.push(self.eval(env, &a.expr)?);
                        }
                        self.call(key, vs)?.0
                    } else {
                        self.call_inout(env, key, args)?
                    }
                }
                Callee::Value(fe) => {
                    let f = self.eval(env, fe)?;
                    let mut vs = Vec::with_capacity(args.len());
                    for a in args {
                        vs.push(self.eval(env, &a.expr)?);
                    }
                    self.call_value(&f, vs)?
                }
                Callee::Variant(idx) => {
                    let mut vs = Vec::with_capacity(args.len());
                    for a in args {
                        vs.push(self.eval(env, &a.expr)?);
                    }
                    V::Enum(*idx as u32, Rc::new(vs))
                }
                Callee::Builtin(b) => self.builtin(env, *b, args, e)?,
                Callee::DynMethod(slot) => {
                    let mut vs = self.eval_args(env, args)?;
                    let V::Enum(vt, p) = vs[0].clone() else { unreachable!("dyn değer bekleniyordu") };
                    vs[0] = p[0].clone();
                    let key = self.ch.vtables[vt as usize].methods[*slot].as_str();
                    self.call(key, vs)?.0
                }
                _ => unreachable!("çözümlenmemiş çağrı"),
            },
        })
    }

    /// `inout` argümanlı çağrı: önce değer argümanları, sonra yerler (C koduyla aynı sıra);
    /// yerlerdeki değerler alınır, fonksiyon çağrılır, son değerler geri yazılır.
    #[inline(never)]
    fn call_inout(&mut self, env: &mut Env<'a>, key: &str, args: &'a [Arg]) -> R<'a, V<'a>> {
        let mut vals: Vec<Option<V<'a>>> = Vec::with_capacity(args.len());
        for a in args {
            vals.push(if a.inout { None } else { Some(self.eval(env, &a.expr)?) });
        }
        let mut paths = vec![];
        for a in args {
            if a.inout {
                paths.push(Some(self.path(env, &a.expr)?));
            } else {
                paths.push(None);
            }
        }
        let mut vs = Vec::with_capacity(args.len());
        for ((a, v), p) in args.iter().zip(vals).zip(&paths) {
            vs.push(match v {
                Some(v) => v,
                None => std::mem::replace(self.place(env, &a.expr, p.as_ref().unwrap())?, V::Void),
            });
        }
        let (r, outs) = self.call(key, vs)?;
        let mut outs = outs.into_iter();
        for (a, p) in args.iter().zip(&paths) {
            if let Some(p) = p {
                *self.place(env, &a.expr, p)? = outs.next().unwrap_or(V::Void);
            }
        }
        Ok(r)
    }

    #[inline(never)]
    fn binop(&mut self, op: BinOp, t: &Type, a: V<'a>, b: V<'a>) -> R<'a, V<'a>> {
        use BinOp::*;
        Ok(match op {
            Eq => V::Bool(self.eq_t(&a, &b, t)),
            Ne => V::Bool(!self.eq_t(&a, &b, t)),
            _ => match (t, a, b) {
                (Type::Int, V::Int(x), V::Int(y)) => match op {
                    Add => V::Int(x.checked_add(y).map_or_else(|| panic("toplama taşması"), Ok)?),
                    Sub => V::Int(x.checked_sub(y).map_or_else(|| panic("çıkarma taşması"), Ok)?),
                    Mul => V::Int(x.checked_mul(y).map_or_else(|| panic("çarpma taşması"), Ok)?),
                    Div => {
                        if y == 0 {
                            return panic("sıfıra bölme");
                        }
                        if x == i64::MIN && y == -1 {
                            return panic("bölme taşması");
                        }
                        V::Int(x / y)
                    }
                    Mod => {
                        if y == 0 {
                            return panic("sıfıra bölme");
                        }
                        V::Int(if y == -1 { 0 } else { x % y })
                    }
                    Lt => V::Bool(x < y),
                    Le => V::Bool(x <= y),
                    Gt => V::Bool(x > y),
                    Ge => V::Bool(x >= y),
                    BitAnd => V::Int(x & y),
                    BitOr => V::Int(x | y),
                    BitXor => V::Int(x ^ y),
                    Shl | Shr => {
                        if !(0..=63).contains(&y) {
                            return panic("kaydırma miktarı 0 ile 63 arasında olmalı");
                        }
                        V::Int(if op == Shl { ((x as u64) << y) as i64 } else { x >> y })
                    }
                    _ => unreachable!(),
                },
                (Type::Bool, V::Bool(x), V::Bool(y)) if matches!(op, BitAnd | BitOr | BitXor) => V::Bool(match op {
                    BitAnd => x & y,
                    BitOr => x | y,
                    _ => x ^ y,
                }),
                (Type::IntN(w), V::Int(x), V::Int(y)) => {
                    let w = *w;
                    let (a, b) = (wval(w, x), wval(w, y));
                    let fit = |r: Option<i128>, msg: &str| -> R<'a, V<'a>> {
                        match r {
                            Some(r) if r >= w.lo() && r <= w.hi() => Ok(V::Int(wback(w, r))),
                            _ => panic(msg.to_string()),
                        }
                    };
                    match op {
                        Add => fit(a.checked_add(b), "toplama taşması")?,
                        Sub => fit(a.checked_sub(b), "çıkarma taşması")?,
                        Mul => fit(a.checked_mul(b), "çarpma taşması")?,
                        Div | Mod => {
                            if b == 0 {
                                return panic("sıfıra bölme");
                            }
                            if op == Div {
                                fit(Some(a / b), "bölme taşması")?
                            } else {
                                V::Int(wback(w, if b == -1 { 0 } else { a % b }))
                            }
                        }
                        BitAnd => V::Int(wback(w, a & b)),
                        BitOr => V::Int(wback(w, a | b)),
                        BitXor => V::Int(wback(w, a ^ b)),
                        Shl | Shr => {
                            // sağ işlenen int ya da aynı tip olabilir
                            if y < 0 || y >= w.bits() as i64 {
                                return panic(format!("kaydırma miktarı 0 ile {} arasında olmalı", w.bits() - 1));
                            }
                            V::Int(wback(w, if op == Shl { wtrunc(w, a << y) } else { a >> y }))
                        }
                        Lt => V::Bool(a < b),
                        Le => V::Bool(a <= b),
                        Gt => V::Bool(a > b),
                        Ge => V::Bool(a >= b),
                        _ => unreachable!(),
                    }
                }
                (Type::Float, V::Float(x), V::Float(y)) => match op {
                    Add => V::Float(x + y),
                    Sub => V::Float(x - y),
                    Mul => V::Float(x * y),
                    Div => V::Float(x / y),
                    Mod => V::Float(x % y),
                    Lt => V::Bool(x < y),
                    Le => V::Bool(x <= y),
                    Gt => V::Bool(x > y),
                    Ge => V::Bool(x >= y),
                    _ => unreachable!(),
                },
                (Type::Str, V::Str(x), V::Str(y)) => match op {
                    Add => {
                        let mut v = Vec::with_capacity(x.len() + y.len());
                        v.extend_from_slice(&x);
                        v.extend_from_slice(&y);
                        V::Str(Rc::from(v))
                    }
                    Lt => V::Bool(x < y),
                    Le => V::Bool(x <= y),
                    Gt => V::Bool(x > y),
                    Ge => V::Bool(x >= y),
                    _ => unreachable!(),
                },
                (Type::Array(_), V::Arr(x), V::Arr(y)) => {
                    let mut v = Vec::with_capacity(x.len() + y.len());
                    v.extend(x.iter().cloned());
                    v.extend(y.iter().cloned());
                    V::Arr(Rc::new(v))
                }
                _ => unreachable!("geçersiz işlem"),
            },
        })
    }

    // ---- metne çevirme ----

    /// `print`, `to_str` ve metin yerleştirme: metinler olduğu gibi, diğerleri gösterimleriyle.
    #[inline(never)]
    fn to_text(&mut self, v: &V<'a>, t: &Type, out: &mut Vec<u8>) -> R<'a, ()> {
        if *t == Type::Str {
            out.extend_from_slice(v.bytes());
            Ok(())
        } else {
            self.repr(v, t, out)
        }
    }

    /// İç içe gösterim (C'deki `al_str_*` fonksiyonları).
    #[inline(never)]
    fn repr(&mut self, v: &V<'a>, t: &Type, out: &mut Vec<u8>) -> R<'a, ()> {
        if let Some(k) = self.ch.show.get(t) {
            let (r, _) = self.call(k, vec![v.clone()])?;
            out.extend_from_slice(r.bytes());
            return Ok(());
        }
        match (t, v) {
            (Type::Dyn(_), V::Enum(vt, p)) => {
                let ty = self.ch.vtables[*vt as usize].ty.clone();
                return self.repr(&p[0], &ty, out);
            }
            (Type::Int, V::Int(n)) => out.extend_from_slice(n.to_string().as_bytes()),
            (Type::IntN(w), V::Int(n)) => out.extend_from_slice(wval(*w, *n).to_string().as_bytes()),
            (Type::Float, V::Float(f)) => out.extend_from_slice(fmt_float(*f).as_bytes()),
            (Type::Bool, V::Bool(b)) => out.extend_from_slice(if *b { b"true" } else { b"false" }),
            (Type::Str, V::Str(b)) => repr_str(b, out),
            (Type::Fn(..), _) => out.extend_from_slice(b"<fn>"),
            (Type::Array(et), V::Arr(a)) => {
                out.push(b'[');
                for (i, x) in a.iter().enumerate() {
                    if i > 0 {
                        out.extend_from_slice(b", ");
                    }
                    self.repr(x, et, out)?;
                }
                out.push(b']');
            }
            (Type::Named(n, _), V::Rec(r)) => {
                let fs = self.ch.env.struct_fields(t).unwrap();
                if tuple_arity(n).is_some() {
                    out.push(b'(');
                    for (i, ((_, ft), x)) in fs.iter().zip(r.iter()).enumerate() {
                        if i > 0 {
                            out.extend_from_slice(b", ");
                        }
                        self.repr(x, ft, out)?;
                    }
                    out.push(b')');
                } else if fs.is_empty() {
                    out.extend_from_slice(format!("{} {{}}", print_name(n)).as_bytes());
                } else {
                    out.extend_from_slice(format!("{} {{ ", print_name(n)).as_bytes());
                    for (i, ((fname, ft), x)) in fs.iter().zip(r.iter()).enumerate() {
                        if i > 0 {
                            out.extend_from_slice(b", ");
                        }
                        out.extend_from_slice(fname.as_bytes());
                        out.extend_from_slice(b": ");
                        self.repr(x, ft, out)?;
                    }
                    out.extend_from_slice(b" }");
                }
            }
            (Type::Named(..), V::Enum(tag, payload)) => {
                let vs = self.ch.env.enum_variants(t).unwrap();
                let (vn, pts) = &vs[*tag as usize];
                out.extend_from_slice(print_name(vn).as_bytes());
                if !pts.is_empty() {
                    out.push(b'(');
                    for (i, (x, pt)) in payload.iter().zip(pts).enumerate() {
                        if i > 0 {
                            out.extend_from_slice(b", ");
                        }
                        self.repr(x, pt, out)?;
                    }
                    out.push(b')');
                }
            }
            _ => out.push(b'?'),
        }
        Ok(())
    }

    /// Tip içinde (iç içe) Map var mı? (Map'li tiplerin eşitliği tipe göre hesaplanır.)
    fn has_map(&mut self, t: &Type) -> bool {
        if let Some(&b) = self.has_map.get(t) {
            return b;
        }
        // özyinelemeli tipler için: hesaplanırken "yok" say
        self.has_map.insert(t.clone(), false);
        let b = match t {
            Type::Named(n, a) if n == "Map" && a.len() == 2 => true,
            Type::Dyn(_) => true,
            Type::Array(et) => self.has_map(et),
            Type::Named(..) => {
                let mut parts: Vec<Type> = vec![];
                if let Some(fs) = self.ch.env.struct_fields(t) {
                    parts.extend(fs.into_iter().map(|(_, ft)| ft));
                } else if let Some(vs) = self.ch.env.enum_variants(t) {
                    parts.extend(vs.into_iter().flat_map(|(_, ps)| ps));
                }
                parts.iter().any(|p| self.has_map(p))
            }
            _ => false,
        };
        self.has_map.insert(t.clone(), b);
        b
    }

    /// `==`: Map'ler sıradan bağımsız (aynı anahtarlar, eşit değerler); diğerleri yapısal.
    fn eq_t(&mut self, a: &V<'a>, b: &V<'a>, t: &Type) -> bool {
        if matches!(t, Type::Int | Type::IntN(_) | Type::Float | Type::Bool | Type::Str | Type::Void) || !self.has_map(t) {
            return eq(a, b);
        }
        match (t, a, b) {
            (Type::Named(n, ta), V::Rec(x), V::Rec(y)) if n == "Map" && ta.len() == 2 => {
                let (kx, vx, ky, vy, sy) = (x[0].arr(), x[1].arr(), y[0].arr(), y[1].arr(), y[2].arr());
                if kx.len() != ky.len() {
                    return false;
                }
                let ns = sy.len() as i64;
                for i in 0..kx.len() {
                    let mut p = ((self.hash(&kx[i], &ta[0]) >> 1) as i64) % ns;
                    let mut j = None;
                    loop {
                        let sl = sy[p as usize].int();
                        if sl == 0 {
                            break;
                        }
                        if sl > 0 && self.eq_t(&ky[sl as usize - 1], &kx[i], &ta[0]) {
                            j = Some(sl as usize - 1);
                            break;
                        }
                        p = (p + 1) % ns;
                    }
                    match j {
                        Some(j) if self.eq_t(&vx[i], &vy[j], &ta[1]) => {}
                        _ => return false,
                    }
                }
                true
            }
            (Type::Dyn(_), V::Enum(v1, p), V::Enum(v2, q)) => {
                v1 == v2 && {
                    let ct = self.ch.vtables[*v1 as usize].ty.clone();
                    self.eq_t(&p[0], &q[0], &ct)
                }
            }
            (Type::Array(et), V::Arr(x), V::Arr(y)) => x.len() == y.len() && (0..x.len()).all(|i| self.eq_t(&x[i], &y[i], et)),
            (Type::Named(..), V::Rec(x), V::Rec(y)) => {
                let fs = self.ch.env.struct_fields(t).unwrap();
                (0..x.len()).all(|i| self.eq_t(&x[i], &y[i], &fs[i].1))
            }
            (Type::Named(..), V::Enum(t1, x), V::Enum(t2, y)) => {
                t1 == t2 && {
                    let vs = self.ch.env.enum_variants(t).unwrap();
                    let pts = vs[*t1 as usize].1.clone();
                    (0..x.len()).all(|i| self.eq_t(&x[i], &y[i], &pts[i]))
                }
            }
            _ => eq(a, b),
        }
    }

    fn hash(&self, v: &V<'a>, t: &Type) -> u64 {
        match (t, v) {
            (Type::Named(n, ta), V::Rec(r)) if n == "Map" && ta.len() == 2 => {
                // sıradan bağımsız: girdi hash'lerinin toplamı
                let (ks, vs) = (r[0].arr(), r[1].arr());
                let h = ks.iter().zip(vs.iter()).fold(17u64, |h, (k, v)| h.wrapping_add(comb(self.hash(k, &ta[0]), self.hash(v, &ta[1]))));
                comb(h, ks.len() as u64)
            }
            (Type::Dyn(_), V::Enum(vt, p)) => self.hash(&p[0], &self.ch.vtables[*vt as usize].ty),
            (_, V::Int(n)) => mix(*n as u64),
            (_, V::Bool(b)) => mix(if *b { 1 } else { 2 }),
            (_, V::Float(f)) => mix((if *f == 0.0 { 0.0f64 } else { *f }).to_bits()),
            (_, V::Str(b)) => hash_bytes(b),
            (Type::Array(et), V::Arr(a)) => a.iter().fold(7, |h, x| comb(h, self.hash(x, et))),
            (Type::Named(..), V::Rec(r)) => {
                let fs = self.ch.env.struct_fields(t).unwrap();
                r.iter().zip(&fs).fold(11, |h, (x, (_, ft))| comb(h, self.hash(x, ft)))
            }
            (Type::Named(..), V::Enum(tag, payload)) => {
                let vs = self.ch.env.enum_variants(t).unwrap();
                let pts = &vs[*tag as usize].1;
                payload.iter().zip(pts).fold(mix(*tag as u64), |h, (x, pt)| comb(h, self.hash(x, pt)))
            }
            (_, V::Fn(f)) => comb(Rc::as_ptr(f) as *const u8 as usize as u64, 0),
            _ => 0,
        }
    }

    fn none(&self) -> V<'a> {
        V::Enum(self.none_tag, Rc::new(vec![]))
    }
    fn some(&self, v: V<'a>) -> V<'a> {
        V::Enum(self.some_tag, Rc::new(vec![v]))
    }

    // ---- yerleşikler ----

    #[inline(never)]
    fn builtin(&mut self, env: &mut Env<'a>, b: Builtin, args: &'a [Arg], call: &'a Expr) -> R<'a, V<'a>> {
        use Builtin::*;
        // diziyi yerinde değiştiren metotlar: alıcı bir yerdir
        if matches!(b, APush | APop | AInsert | ARemove | AReverse | ASort | AClear) {
            let mut rest = vec![];
            for a in &args[1..] {
                rest.push(self.eval(env, &a.expr)?);
            }
            let path = self.path(env, &args[0].expr)?;
            let et = match &args[0].expr.ty {
                Type::Array(t) => (**t).clone(),
                _ => Type::Void,
            };
            let place = self.place(env, &args[0].expr, &path)?;
            let a = place.arr_mut();
            let n = a.len() as i64;
            let mut rest = rest.into_iter();
            return Ok(match b {
                APush => {
                    a.push(rest.next().unwrap());
                    V::Void
                }
                APop => match a.pop() {
                    Some(v) => v,
                    None => return panic("boş diziden pop() yapılamaz"),
                },
                AInsert => {
                    let i = rest.next().unwrap().int();
                    if i < 0 || i > n {
                        return panic(format!("indeks sınır dışı: indeks {}, uzunluk {}", i, n));
                    }
                    a.insert(i as usize, rest.next().unwrap());
                    V::Void
                }
                ARemove => {
                    let i = rest.next().unwrap().int();
                    if i < 0 || i >= n {
                        return panic(format!("indeks sınır dışı: indeks {}, uzunluk {}", i, n));
                    }
                    a.remove(i as usize)
                }
                AReverse => {
                    a.reverse();
                    V::Void
                }
                ASort => {
                    match et {
                        Type::Int => a.sort_by_key(|x| x.int()),
                        Type::IntN(w) => a.sort_by_key(|x| wval(w, x.int())),
                        Type::Float => a.sort_by(|x, y| x.float().partial_cmp(&y.float()).unwrap_or(std::cmp::Ordering::Equal)),
                        _ => a.sort_by(|x, y| x.bytes().cmp(y.bytes())),
                    }
                    V::Void
                }
                _ => {
                    a.clear();
                    V::Void
                }
            });
        }
        let mut a = Vec::with_capacity(args.len());
        for x in args {
            a.push(self.eval(env, &x.expr)?);
        }
        let t0 = args.first().map(|x| &x.expr.ty).unwrap_or(&Type::Void);
        Ok(match b {
            Spawn => {
                self.tasks.push(TaskSt::Pending(a[0].clone()));
                V::Rec(Rc::new(vec![V::Int(self.tasks.len() as i64)]))
            }
            TaskJoin | TaskDetach => {
                let V::Rec(f) = &a[0] else { unreachable!() };
                let id = f[0].int();
                if id < 1 || id as usize > self.tasks.len() {
                    return panic("geçersiz görev");
                }
                let i = id as usize - 1;
                if matches!(self.tasks[i], TaskSt::Pending(_)) {
                    self.run_task(i)?;
                }
                match std::mem::replace(&mut self.tasks[i], TaskSt::Gone) {
                    TaskSt::Done(v) => if b == TaskJoin { v } else { V::Void },
                    TaskSt::Running => return panic("kilitlenme: görev kendi sonucunu bekliyor"),
                    _ => return panic("görev zaten beklendi ya da bırakıldı (join/detach bir kez çağrılabilir)"),
                }
            }
            ChanNew => {
                self.chans.push((VecDeque::new(), false));
                V::Int(self.chans.len() as i64)
            }
            ChanSend | ChanRecv | ChanTryRecv | ChanClose => {
                let V::Rec(f) = &a[0] else { unreachable!() };
                let id = f[0].int();
                if id < 1 || id as usize > self.chans.len() {
                    return panic("geçersiz kanal");
                }
                let c = id as usize - 1;
                match b {
                    ChanSend => {
                        if self.chans[c].1 {
                            return panic("kapalı bir kanala send() yapılamaz");
                        }
                        self.chans[c].0.push_back(a[1].clone());
                        V::Void
                    }
                    ChanClose => {
                        if self.chans[c].1 {
                            return panic("kanal zaten kapalı (close() bir kez çağrılabilir)");
                        }
                        self.chans[c].1 = true;
                        V::Void
                    }
                    _ => {
                        // kuyruk boşsa, bekleyen görevleri ona yazana ya da kanal kapanana dek çalıştır
                        while self.chans[c].0.is_empty() && !self.chans[c].1 {
                            match self.tasks.iter().position(|t| matches!(t, TaskSt::Pending(_))) {
                                Some(i) => self.run_task(i)?,
                                None if b == ChanRecv => {
                                    return panic("kilitlenme: boş kanaldan recv() bekleniyor ama ona yazabilecek çalışmamış görev yok")
                                }
                                None => break,
                            }
                        }
                        match self.chans[c].0.pop_front() {
                            Some(v) => V::Enum(self.some_tag, Rc::new(vec![v])),
                            None => V::Enum(self.none_tag, Rc::new(vec![])),
                        }
                    }
                }
            }
            CpuCount => V::Int(self.host.cpu_count()),
            Print | Write => {
                let mut out = vec![];
                self.to_text(&a[0], t0, &mut out)?;
                if b == Print {
                    out.push(b'\n');
                }
                self.host.write(&out);
                V::Void
            }
            ToStr => {
                let mut out = vec![];
                self.to_text(&a[0], t0, &mut out)?;
                V::Str(Rc::from(out))
            }
            Repr => {
                let mut out = vec![];
                self.repr(&a[0], t0, &mut out)?;
                V::Str(Rc::from(out))
            }
            IntArith(k) => {
                let w = match t0 {
                    Type::IntN(w) => Some(*w),
                    _ => None,
                };
                let (x, y) = match w {
                    Some(w) => (wval(w, a[0].int()), wval(w, a[1].int())),
                    None => (a[0].int() as i128, a[1].int() as i128),
                };
                let r = match k % 3 {
                    0 => x + y,
                    1 => x - y,
                    _ => x.wrapping_mul(y),
                };
                let (lo, hi) = w.map_or((i64::MIN as i128, i64::MAX as i128), |w| (w.lo(), w.hi()));
                let back = |v: i128| match w {
                    Some(w) => wback(w, wtrunc(w, v)),
                    None => v as i64,
                };
                if k < 3 {
                    V::Int(back(r))
                } else if r >= lo && r <= hi {
                    self.some(V::Int(back(r)))
                } else {
                    self.none()
                }
            }
            ToInt => match &a[0] {
                V::Int(n) if *t0 == Type::IntN(IntW::U64) && *n < 0 => return panic("değer u64 aralığına sığmıyor"),
                V::Int(n) => V::Int(*n),
                V::Float(f) => {
                    if !(*f >= -9223372036854775808.0 && *f < 9223372036854775808.0) {
                        return panic("float değeri int'e sığmıyor");
                    }
                    V::Int(*f as i64)
                }
                _ => unreachable!(),
            },
            ToFloat => match (t0, &a[0]) {
                (Type::IntN(IntW::U64), V::Int(n)) => V::Float(*n as u64 as f64),
                _ => V::Float(a[0].float()),
            },
            ToW(w) => {
                let v = match t0 {
                    Type::IntN(s) => wval(*s, a[0].int()),
                    _ => a[0].int() as i128,
                };
                if v < w.lo() || v > w.hi() {
                    return panic(format!("değer {} aralığına sığmıyor", w.name()));
                }
                V::Int(wback(w, v))
            }
            ParseInt => {
                let t = a[0].bytes();
                match std::str::from_utf8(t).ok().filter(|x| !x.is_empty() && !is_c_space(t[0])).and_then(|x| x.parse::<i64>().ok()) {
                    Some(n) => self.some(V::Int(n)),
                    None => self.none(),
                }
            }
            ParseFloat => {
                let t = a[0].bytes();
                match std::str::from_utf8(t).ok().filter(|x| !x.is_empty() && !is_c_space(t[0])).and_then(|x| x.parse::<f64>().ok()) {
                    Some(f) => self.some(V::Float(f)),
                    None => self.none(),
                }
            }
            ReadLine => match self.host.read_line() {
                Some(mut l) => {
                    if l.last() == Some(&b'\r') {
                        l.pop();
                    }
                    self.some(V::Str(Rc::from(l)))
                }
                None => self.none(),
            },
            Args => V::Arr(Rc::new(self.host.args().into_iter().map(|x| V::Str(Rc::from(x))).collect())),
            ReadFile => match self.host.read_file(a[0].bytes()) {
                Ok(d) => V::Enum(self.ok_tag, Rc::new(vec![V::Str(Rc::from(d))])),
                Err(m) => V::Enum(self.err_tag, Rc::new(vec![s(m.as_bytes())])),
            },
            WriteFile => match self.host.write_file(a[0].bytes(), a[1].bytes()) {
                Ok(()) => V::Enum(self.ok_tag, Rc::new(vec![V::Int(a[1].bytes().len() as i64)])),
                Err(m) => V::Enum(self.err_tag, Rc::new(vec![s(m.as_bytes())])),
            },
            Panic => return Err(Stop::Panic(a[0].bytes().to_vec())),
            Assert => {
                if !a[0].bool() {
                    let msg = match a.get(1) {
                        Some(m) => m.bytes().to_vec(),
                        None => format!("assert başarısız (satır {})", call.span.line).into_bytes(),
                    };
                    return Err(Stop::Panic(msg));
                }
                V::Void
            }
            Exit => return Err(Stop::Exit(a[0].int())),
            Abs => match &a[0] {
                V::Int(n) => match n.checked_abs() {
                    Some(r) => V::Int(r),
                    None => return panic("abs taşması"),
                },
                V::Float(f) => V::Float(f.abs()),
                _ => unreachable!(),
            },
            Sqrt => V::Float(a[0].float().sqrt()),
            Floor => V::Float(a[0].float().floor()),
            Ceil => V::Float(a[0].float().ceil()),
            Round => V::Float(a[0].float().round()),
            Math1(i) => {
                let x = a[0].float();
                V::Float(match i {
                    0 => x.sin(),
                    1 => x.cos(),
                    2 => x.tan(),
                    3 => x.asin(),
                    4 => x.acos(),
                    5 => x.atan(),
                    6 => x.sinh(),
                    7 => x.cosh(),
                    8 => x.tanh(),
                    9 => x.exp(),
                    10 => x.ln(),
                    11 => x.log10(),
                    12 => x.log2(),
                    13 => x.cbrt(),
                    _ => x.trunc(),
                })
            }
            Math2(i) => {
                let (y, x) = (a[0].float(), a[1].float());
                V::Float(if i == 0 { y.atan2(x) } else { y.hypot(x) })
            }
            Pow => V::Float(a[0].float().powf(a[1].float())),
            Rand => {
                let (lo, hi) = (a[0].int(), a[1].int());
                if lo > hi {
                    return panic("rand: alt sınır üst sınırdan büyük");
                }
                if self.rng == 0 {
                    self.rng = self.host.seed();
                    if self.rng == 0 {
                        self.rng = 88172645463325252;
                    }
                }
                let mut st = self.rng;
                st ^= st << 13;
                st ^= st >> 7;
                st ^= st << 17;
                self.rng = st;
                let range = (hi as u64).wrapping_sub(lo as u64).wrapping_add(1);
                V::Int(if range != 0 { (lo as u64).wrapping_add(st % range) as i64 } else { st as i64 })
            }
            ClockMs => V::Int(self.host.clock_ms()),
            Hash => V::Int((self.hash(&a[0], t0) >> 1) as i64),
            Extern(i) => {
                use crate::sys::{Arg, Val};
                let sig = &self.ch.externs[i as usize];
                let sa: Vec<Arg> = sig
                    .params
                    .iter()
                    .zip(&a)
                    .map(|(p, v)| match p {
                        Type::Int => Arg::I(v.int()),
                        Type::Float => Arg::F(v.float()),
                        Type::Bool => Arg::B(v.bool()),
                        Type::Str => Arg::S(v.bytes()),
                        _ => Arg::As(v.arr().iter().map(|x| x.bytes()).collect()),
                    })
                    .collect();
                let r = self.host.sys(&sig.name, &sa);
                let conv = |v: Val| match v {
                    Val::V => V::Void,
                    Val::I(i) => V::Int(i),
                    Val::F(f) => V::Float(f),
                    Val::B(b) => V::Bool(b),
                    Val::S(b) => V::Str(Rc::from(b)),
                };
                if crate::sys::result_ok_type(&sig.ret).is_some() {
                    match r {
                        Ok(v) => V::Enum(self.ok_tag, Rc::new(vec![conv(v)])),
                        Err(m) => V::Enum(self.err_tag, Rc::new(vec![s(m.as_bytes())])),
                    }
                } else {
                    match r {
                        Ok(v) => conv(v),
                        Err(m) => return panic(m),
                    }
                }
            }
            SLen => V::Int(a[0].bytes().len() as i64),
            SSubstr => {
                let t = a[0].bytes();
                let (i, j, n) = (a[1].int(), a[2].int(), t.len() as i64);
                if i < 0 || j < i || j > n {
                    return panic(format!("geçersiz aralık: [{}, {}), uzunluk {}", i, j, n));
                }
                s(&t[i as usize..j as usize])
            }
            SContains => V::Bool(find(a[0].bytes(), a[1].bytes()).is_some()),
            SStartsWith => V::Bool(a[0].bytes().starts_with(a[1].bytes())),
            SEndsWith => V::Bool(a[0].bytes().ends_with(a[1].bytes())),
            SFind => match find(a[0].bytes(), a[1].bytes()) {
                Some(i) => self.some(V::Int(i as i64)),
                None => self.none(),
            },
            SSplit => {
                let (t, sep) = (a[0].bytes(), a[1].bytes());
                if sep.is_empty() {
                    return panic("split: ayraç boş olamaz (karakterler için chars() kullanın)");
                }
                let mut parts = vec![];
                let (mut start, mut i) = (0, 0);
                while i + sep.len() <= t.len() {
                    if &t[i..i + sep.len()] == sep {
                        parts.push(s(&t[start..i]));
                        i += sep.len();
                        start = i;
                    } else {
                        i += 1;
                    }
                }
                parts.push(s(&t[start..]));
                V::Arr(Rc::new(parts))
            }
            STrim => {
                let t = a[0].bytes();
                let mut i = 0;
                let mut j = t.len();
                while i < j && is_c_space(t[i]) {
                    i += 1;
                }
                while j > i && is_c_space(t[j - 1]) {
                    j -= 1;
                }
                s(&t[i..j])
            }
            SUpper => V::Str(Rc::from(crate::case_bytes(a[0].bytes(), true))),
            SLower => V::Str(Rc::from(crate::case_bytes(a[0].bytes(), false))),
            SReplace => {
                let (t, from, to) = (a[0].bytes(), a[1].bytes(), a[2].bytes());
                if from.is_empty() {
                    a[0].clone()
                } else {
                    let mut out = vec![];
                    let mut i = 0;
                    while i < t.len() {
                        if i + from.len() <= t.len() && &t[i..i + from.len()] == from {
                            out.extend_from_slice(to);
                            i += from.len();
                        } else {
                            out.push(t[i]);
                            i += 1;
                        }
                    }
                    V::Str(Rc::from(out))
                }
            }
            SByte => {
                let t = a[0].bytes();
                let i = a[1].int();
                if i < 0 || i >= t.len() as i64 {
                    return panic(format!("indeks sınır dışı: indeks {}, uzunluk {}", i, t.len()));
                }
                V::Int(t[i as usize] as i64)
            }
            FromByte => {
                let b = a[0].int();
                if !(0..=255).contains(&b) {
                    return panic(format!("from_byte: bayt 0-255 aralığında olmalı, {} verildi", b));
                }
                s(&[b as u8])
            }
            Chr => {
                let c = a[0].int();
                match u32::try_from(c).ok().and_then(char::from_u32) {
                    Some(ch) => {
                        let mut b = [0u8; 4];
                        s(ch.encode_utf8(&mut b).as_bytes())
                    }
                    None => return panic(format!("chr: geçersiz kod noktası {}", c)),
                }
            }
            SRepeat => {
                let n = a[1].int();
                if n < 0 {
                    return panic("repeat: negatif tekrar sayısı");
                }
                V::Str(Rc::from(a[0].bytes().repeat(n as usize)))
            }
            SChars => {
                let t = a[0].bytes();
                let mut parts = vec![];
                let mut i = 0;
                while i < t.len() {
                    let c = t[i];
                    let mut n = if c < 0x80 {
                        1
                    } else if c >> 5 == 6 {
                        2
                    } else if c >> 4 == 14 {
                        3
                    } else if c >> 3 == 30 {
                        4
                    } else {
                        1
                    };
                    if i + n > t.len() {
                        n = t.len() - i;
                    }
                    parts.push(s(&t[i..i + n]));
                    i += n;
                }
                V::Arr(Rc::new(parts))
            }
            ALen => V::Int(a[0].arr().len() as i64),
            ASlice => {
                let x = a[0].arr();
                let (i, j, n) = (a[1].int(), a[2].int(), x.len() as i64);
                if i < 0 || j < i || j > n {
                    return panic(format!("geçersiz aralık: [{}, {}), uzunluk {}", i, j, n));
                }
                V::Arr(Rc::new(x[i as usize..j as usize].to_vec()))
            }
            AContains => {
                let et = elem_ty(&args[0].expr.ty);
                V::Bool(a[0].arr().iter().any(|x| self.eq_t(x, &a[1], &et)))
            }
            AIndexOf => match {
                let et = elem_ty(&args[0].expr.ty);
                a[0].arr().iter().position(|x| self.eq_t(x, &a[1], &et))
            } {
                Some(i) => self.some(V::Int(i as i64)),
                None => self.none(),
            },
            AJoin => {
                let mut out = vec![];
                for (i, x) in a[0].arr().iter().enumerate() {
                    if i > 0 {
                        out.extend_from_slice(a[1].bytes());
                    }
                    out.extend_from_slice(x.bytes());
                }
                V::Str(Rc::from(out))
            }
            APush | APop | AInsert | ARemove | AReverse | ASort | AClear => unreachable!(),
        })
    }
}

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    if n.is_empty() {
        return Some(0);
    }
    h.windows(n.len()).position(|w| w == n)
}

fn pat_match(p: &Pattern, v: &V) -> bool {
    match (&p.kind, v) {
        (PatKind::Wildcard | PatKind::Bind(_), _) => true,
        (PatKind::Int(n), V::Int(x)) => n == x,
        (PatKind::Range(a, b), V::Int(x)) => a <= x && x <= b,
        (PatKind::Bool(b), V::Bool(x)) => b == x,
        (PatKind::Str(t), V::Str(x)) => t.as_bytes() == &x[..],
        (PatKind::Variant { subs, idx, .. }, V::Enum(tag, payload)) => {
            *idx as u32 == *tag && subs.iter().zip(payload.iter()).all(|(sp, x)| pat_match(sp, x))
        }
        (PatKind::Tuple(subs), V::Rec(fs)) => subs.iter().zip(fs.iter()).all(|(sp, x)| pat_match(sp, x)),
        (PatKind::Slice { pre, rest, post }, V::Arr(a)) => {
            let n = pre.len() + post.len();
            (if rest.is_some() { a.len() >= n } else { a.len() == n })
                && pre.iter().zip(a.iter()).all(|(sp, x)| pat_match(sp, x))
                && post.iter().zip(a[a.len() - post.len()..].iter()).all(|(sp, x)| pat_match(sp, x))
        }
        _ => false,
    }
}

fn pat_bind<'a>(p: &'a Pattern, v: &V<'a>, env: &mut Env<'a>) {
    match (&p.kind, v) {
        (PatKind::Bind(n), _) => env.set(n, v.clone()),
        (PatKind::Variant { subs, .. }, V::Enum(_, payload)) => {
            for (sp, x) in subs.iter().zip(payload.iter()) {
                pat_bind(sp, x, env);
            }
        }
        (PatKind::Tuple(subs), V::Rec(fs)) => {
            for (sp, x) in subs.iter().zip(fs.iter()) {
                pat_bind(sp, x, env);
            }
        }
        (PatKind::Slice { pre, rest, post }, V::Arr(a)) => {
            let end = a.len() - post.len();
            for (sp, x) in pre.iter().zip(a.iter()) {
                pat_bind(sp, x, env);
            }
            for (sp, x) in post.iter().zip(a[end..].iter()) {
                pat_bind(sp, x, env);
            }
            if let Some(Some(n)) = rest {
                env.set(n, V::Arr(Rc::new(a[pre.len()..end].to_vec())));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::fmt_float;

    #[test]
    fn float_bicimi_c_ile_ayni() {
        let cases = [
            (10.0, "10.0"),
            (100.0, "100.0"),
            (1e15, "1000000000000000.0"),
            (1e16, "1e+16"),
            (1e20, "1e+20"),
            (0.0001, "0.0001"),
            (0.00001, "1e-05"),
            (-20.0, "-20.0"),
            (12.5, "12.5"),
            (3.14159, "3.14159"),
            (0.1 + 0.2, "0.30000000000000004"),
            (123456789.0, "123456789.0"),
            (1.5e-7, "1.5e-07"),
            (-0.0, "-0.0"),
            (2.5e300, "2.5e+300"),
            (1.0 / 3.0, "0.3333333333333333"),
        ];
        for (v, want) in cases {
            assert_eq!(fmt_float(v), want, "{v}");
        }
    }
}
