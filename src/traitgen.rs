//! Generic trait'ler: `trait Donustur<T> { ... }`.
//!
//! Generic bir trait, kullanıldığı her argüman listesi için ayrı, somut bir trait'e çevrilir
//! (`Donustur<str>`, `Donustur<int>`). Ayrıştırıcı argümanlı başvuruları `Donustur<#id>` olarak
//! bırakır; bu geçiş onları örnek adlarıyla değiştirir ve örnekleri (tip parametreleri yerine
//! konmuş olarak) programa ekler. Hatalı başvurular `Ad<?>` olarak işaretlenir; denetleyici
//! bunlar için ikinci bir hata vermez. Denetleyicinin geri kalanı örnekleri sıradan trait'ler gibi işler.

use crate::ast::*;
use crate::error::{Error, Span};
use std::collections::{HashMap, HashSet};

/// Tipin örnek adlarında kullanılan, kararlı metin biçimi (iç adlarla).
fn key(t: &Type) -> String {
    match t {
        Type::Int => "int".into(),
        Type::IntN(w) => w.name().into(),
        Type::Float => "float".into(),
        Type::Bool => "bool".into(),
        Type::Str => "str".into(),
        Type::Void => "void".into(),
        Type::Array(e) => format!("[{}]", key(e)),
        Type::Named(n, a) if a.is_empty() => n.clone(),
        Type::Named(n, a) => format!("{}<{}>", n, a.iter().map(key).collect::<Vec<_>>().join(", ")),
        Type::Fn(ps, r) => {
            let ps: Vec<String> = ps.iter().map(key).collect();
            if **r == Type::Void {
                format!("fn({})", ps.join(", "))
            } else {
                format!("fn({}) -> {}", ps.join(", "), key(r))
            }
        }
        Type::Dyn(d) => format!("dyn {}", d),
        Type::Param(p) => p.clone(),
        Type::Unknown => "?".into(),
    }
}

fn mentions(t: &Type, tps: &[String]) -> Option<String> {
    match t {
        Type::Named(n, a) => {
            if a.is_empty() && tps.contains(n) {
                return Some(n.clone());
            }
            a.iter().find_map(|x| mentions(x, tps))
        }
        Type::Array(e) => mentions(e, tps),
        Type::Fn(ps, r) => ps.iter().chain([&**r]).find_map(|x| mentions(x, tps)),
        _ => None,
    }
}

struct Expander {
    args: HashMap<usize, (Vec<Type>, Span)>,
    generic: HashMap<String, TraitDef>,
    made: HashSet<String>,
    out: Vec<TraitDef>,
    errors: Vec<Error>,
    depth: usize,
}

type Subst<'a> = Option<&'a HashMap<String, Type>>;

impl Expander {
    /// Trait başvurusunu çözer; argümanlıysa örnek adını döndürür (gerekirse örneği oluşturur).
    fn resolve(&mut self, s: &str, ctx: &[String], subst: Subst, span: Span) -> String {
        let Some(i) = s.find("<#") else {
            if self.generic.contains_key(s) {
                let n = self.generic[s].tparams.len();
                self.errors.push(Error::new(
                    format!("'{}' trait'i {} tip argümanı alır: '{}<...>' yazın", user_name(s), n, user_name(s)),
                    span,
                ));
                return format!("{s}<?>");
            }
            return s.to_string();
        };
        let base = s[..i].to_string();
        let id: usize = s[i + 2..s.len() - 1].parse().unwrap_or(usize::MAX);
        let Some((mut a, sp)) = self.args.get(&id).cloned() else { return base };
        for t in &mut a {
            self.ty(t, ctx, subst, sp);
        }
        if let Some(p) = a.iter().find_map(|t| mentions(t, ctx)) {
            self.errors.push(Error::new(
                format!(
                    "generic trait argümanı olarak tip parametresi ('{}') kullanılamaz; somut bir tip yazın (örn. {}<int>)",
                    p,
                    user_name(&base)
                ),
                sp,
            ));
            return format!("{base}<?>");
        }
        let Some(g) = self.generic.get(&base).cloned() else {
            self.errors.push(Error::new(format!("'{}' generic bir trait değil; tip argümanı verilemez", user_name(&base)), sp));
            return format!("{base}<?>");
        };
        if g.tparams.len() != a.len() {
            self.errors.push(Error::new(
                format!("'{}' trait'i {} tip argümanı alır, {} verildi", user_name(&base), g.tparams.len(), a.len()),
                sp,
            ));
            return format!("{base}<?>");
        }
        let name = format!("{}<{}>", base, a.iter().map(key).collect::<Vec<_>>().join(", "));
        if self.made.insert(name.clone()) {
            if self.depth > 16 {
                self.errors.push(Error::new(format!("'{}' trait örnekleri sonsuz bir zincir oluşturuyor", user_name(&base)), sp));
                return name;
            }
            self.depth += 1;
            self.make(g, a, &name);
            self.depth -= 1;
        }
        name
    }

    fn make(&mut self, g: TraitDef, args: Vec<Type>, name: &str) {
        let map: HashMap<String, Type> = g.tparams.iter().cloned().zip(args).collect();
        let mut t = g;
        t.name = name.to_string();
        t.tparams.clear();
        let span = t.span;
        let mut supers = std::mem::take(&mut t.supers);
        for s in &mut supers {
            *s = self.resolve(s, &[], Some(&map), span);
        }
        t.supers = supers;
        for (f, _) in &mut t.methods {
            self.func(f, &[], Some(&map));
        }
        self.out.push(t);
    }

    fn bounds(&mut self, b: &mut [(String, Vec<String>)], ctx: &[String], span: Span) {
        for (_, trs) in b.iter_mut() {
            for t in trs.iter_mut() {
                *t = self.resolve(t, ctx, None, span);
            }
        }
    }

    fn ty(&mut self, t: &mut Type, ctx: &[String], subst: Subst, span: Span) {
        match t {
            Type::Named(n, a) if a.is_empty() && subst.is_some_and(|m| m.contains_key(n)) => {
                *t = subst.unwrap()[n.as_str()].clone();
            }
            Type::Named(_, a) => {
                for x in a {
                    self.ty(x, ctx, subst, span);
                }
            }
            Type::Array(e) => self.ty(e, ctx, subst, span),
            Type::Fn(ps, r) => {
                for p in ps {
                    self.ty(p, ctx, subst, span);
                }
                self.ty(r, ctx, subst, span);
            }
            Type::Dyn(d) => {
                let s = d.clone();
                *d = self.resolve(&s, ctx, subst, span);
            }
            _ => {}
        }
    }

    fn func(&mut self, f: &mut FnDef, ctx: &[String], subst: Subst) {
        let span = f.span;
        let ctx: Vec<String> = ctx.iter().chain(&f.tparams).cloned().collect();
        let mut b = std::mem::take(&mut f.bounds);
        self.bounds(&mut b, &ctx, span);
        f.bounds = b;
        for p in &mut f.params {
            self.ty(&mut p.ty, &ctx, subst, span);
        }
        self.ty(&mut f.ret, &ctx, subst, span);
        self.stmts(&mut f.body, &ctx, subst, span);
    }

    fn stmts(&mut self, b: &mut [Stmt], ctx: &[String], subst: Subst, span: Span) {
        for s in b {
            match s {
                Stmt::Let { ty, value, .. } => {
                    if let Some(t) = ty {
                        self.ty(t, ctx, subst, span);
                    }
                    self.expr(value, ctx, subst, span);
                }
                Stmt::Assign { target, value, .. } => {
                    self.expr(target, ctx, subst, span);
                    self.expr(value, ctx, subst, span);
                }
                Stmt::Expr(e) => self.expr(e, ctx, subst, span),
                Stmt::Return { value: Some(v), .. } => self.expr(v, ctx, subst, span),
                Stmt::If { cond, then, els } => {
                    self.expr(cond, ctx, subst, span);
                    self.stmts(then, ctx, subst, span);
                    if let Some(e) = els {
                        self.stmts(e, ctx, subst, span);
                    }
                }
                Stmt::While { cond, body } => {
                    self.expr(cond, ctx, subst, span);
                    self.stmts(body, ctx, subst, span);
                }
                Stmt::ForRange { start, end, body, .. } => {
                    self.expr(start, ctx, subst, span);
                    self.expr(end, ctx, subst, span);
                    self.stmts(body, ctx, subst, span);
                }
                Stmt::ForEach { iter, body, .. } => {
                    self.expr(iter, ctx, subst, span);
                    self.stmts(body, ctx, subst, span);
                }
                Stmt::Match { scrutinee, arms, .. } => {
                    self.expr(scrutinee, ctx, subst, span);
                    for a in arms {
                        self.stmts(&mut a.body, ctx, subst, span);
                    }
                }
                _ => {}
            }
        }
    }

    fn expr(&mut self, e: &mut Expr, ctx: &[String], subst: Subst, span: Span) {
        match &mut e.kind {
            ExprKind::Interp(parts) => {
                for p in parts {
                    if let Part::Expr(x) = p {
                        self.expr(x, ctx, subst, span);
                    }
                }
            }
            ExprKind::Unary(_, x) | ExprKind::Field(x, _) | ExprKind::Try(x) | ExprKind::ToDyn(x, _) => self.expr(x, ctx, subst, span),
            ExprKind::Binary(_, a, b) | ExprKind::Index(a, b) => {
                self.expr(a, ctx, subst, span);
                self.expr(b, ctx, subst, span);
            }
            ExprKind::Call { callee, args, .. } => {
                if let Callee::Method(r, _) | Callee::Value(r) = callee {
                    self.expr(r, ctx, subst, span);
                }
                for a in args {
                    self.expr(&mut a.expr, ctx, subst, span);
                }
            }
            ExprKind::StructLit(_, fields) => {
                for (_, x, _) in fields {
                    self.expr(x, ctx, subst, span);
                }
            }
            ExprKind::ArrayLit(xs) => {
                for x in xs {
                    self.expr(x, ctx, subst, span);
                }
            }
            ExprKind::Lambda(l) => {
                for (_, t, _) in &mut l.params {
                    if let Some(t) = t {
                        self.ty(t, ctx, subst, span);
                    }
                }
                if let Some(r) = &mut l.ret {
                    self.ty(r, ctx, subst, span);
                }
                self.stmts(&mut l.body, ctx, subst, span);
            }
            ExprKind::If(c, t, els) => {
                self.expr(c, ctx, subst, span);
                self.stmts(t, ctx, subst, span);
                if let Some(x) = els {
                    self.stmts(x, ctx, subst, span);
                }
            }
            ExprKind::Match(s, arms) => {
                self.expr(s, ctx, subst, span);
                for a in arms {
                    self.stmts(&mut a.body, ctx, subst, span);
                }
            }
            _ => {}
        }
    }
}

/// Programdaki argümanlı trait başvurularını somut örneklere çevirir.
pub fn expand(p: &mut Program) -> Vec<Error> {
    if p.trait_args.is_empty() && p.traits.iter().all(|t| t.tparams.is_empty()) {
        return vec![];
    }
    let args = p.trait_args.drain(..).map(|(i, a, s)| (i, (a, s))).collect();
    let mut generic = HashMap::new();
    let mut plain = vec![];
    for t in p.traits.drain(..) {
        if t.tparams.is_empty() {
            plain.push(t);
        } else {
            generic.insert(t.name.clone(), t);
        }
    }
    let mut ex = Expander { args, generic, made: HashSet::new(), out: vec![], errors: vec![], depth: 0 };
    for t in &mut plain {
        let span = t.span;
        for s in &mut t.supers {
            *s = ex.resolve(s, &[], None, span);
        }
        for (f, _) in &mut t.methods {
            ex.func(f, &[], None);
        }
    }
    for f in &mut p.fns {
        ex.func(f, &[], None);
    }
    for i in &mut p.impls {
        let ctx = i.tparams.clone();
        i.trait_name = ex.resolve(&i.trait_name, &ctx, None, i.span);
        ex.bounds(&mut i.bounds, &ctx, i.span);
        ex.ty(&mut i.self_ty, &ctx, None, i.span);
        for f in &mut i.fns {
            ex.func(f, &[], None);
        }
    }
    for s in &mut p.structs {
        for f in &mut s.fields {
            ex.ty(&mut f.ty, &s.tparams, None, f.span);
        }
    }
    for e in &mut p.enums {
        for v in &mut e.variants {
            for t in &mut v.fields {
                ex.ty(t, &e.tparams, None, v.span);
            }
        }
    }
    for f in &mut p.externs {
        ex.func(f, &[], None);
    }
    plain.extend(ex.out);
    p.traits = plain;
    ex.errors
}
