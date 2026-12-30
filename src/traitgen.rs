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

/// Açık örnek argümanı mı (`T'` içeriyor)?
fn is_open(t: &Type) -> bool {
    match t {
        Type::Named(n, a) => n.ends_with('\'') || a.iter().any(is_open),
        Type::Array(e) => is_open(e),
        Type::Fn(ps, r) => ps.iter().any(is_open) || is_open(r),
        _ => false,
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

/// Tip parametresine bağlı trait argümanlı uygulama: `impl<T> Ad<T> for Kutu<T>`.
struct Template {
    imp: ImplDef,
    base: String,
    args: Vec<Type>,
}

/// `kalip` tipini (içinde `tps` tip parametreleri olabilir) somut `t` ile eşleştirir.
fn unify(kalip: &Type, t: &Type, tps: &[String], map: &mut HashMap<String, Type>) -> bool {
    match (kalip, t) {
        (Type::Named(n, a), _) if a.is_empty() && tps.contains(n) => match map.get(n) {
            Some(old) => old == t,
            None => {
                map.insert(n.clone(), t.clone());
                true
            }
        },
        (Type::Named(n, a), Type::Named(m, b)) => n == m && a.len() == b.len() && a.iter().zip(b).all(|(x, y)| unify(x, y, tps, map)),
        (Type::Array(x), Type::Array(y)) => unify(x, y, tps, map),
        (Type::Fn(ps, r), Type::Fn(qs, s)) => {
            ps.len() == qs.len() && ps.iter().zip(qs).all(|(x, y)| unify(x, y, tps, map)) && unify(r, s, tps, map)
        }
        _ => kalip == t,
    }
}

struct Expander {
    args: HashMap<usize, (Vec<Type>, Span)>,
    /// oluşturulan örnekler: (generic trait, argümanlar, örnek adı)
    insts: Vec<(String, Vec<Type>, String)>,
    /// trait'in varsayılan gövdesinden kopyalanan şablon metotları
    defaults: Vec<String>,
    /// sınırlarda tip parametresine bağlı argümanlara izin var mı (`K: Kaynak<T>`)
    open_ok: bool,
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
        if self.open_ok && a.iter().any(|t| mentions(t, ctx).is_some()) {
            // açık örnek: `T` yerine soyut denetimdeki adı `T'` konur (denetleyici bunu tip parametresi sayar)
            let open: HashMap<String, Type> = ctx.iter().map(|p| (p.clone(), Type::Named(format!("{p}'"), vec![]))).collect();
            for t in &mut a {
                self.ty(t, &[], Some(&open), sp);
            }
        }
        if let Some(p) = a.iter().find_map(|t| mentions(t, ctx)) {
            self.errors.push(Error::new(
                format!(
                    "'dyn' tipinde trait argümanı tip parametresi ('{}') olamaz; somut bir tip yazın (örn. dyn {}<int>) ya da bir trait sınırı kullanın",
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
            self.insts.push((base.clone(), a.clone(), name.clone()));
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

    /// `impl<T> Ad<T> for ...` başlığı: argümanlar impl'in tip parametrelerini içeriyorsa şablon bilgisi.
    fn template_args(&mut self, s: &str, ctx: &[String]) -> Option<(String, Vec<Type>)> {
        let i = s.find("<#")?;
        let base = s[..i].to_string();
        let id: usize = s[i + 2..s.len() - 1].parse().ok()?;
        let (a, _) = self.args.get(&id)?.clone();
        let g = self.generic.get(&base)?;
        if g.tparams.len() != a.len() || !a.iter().any(|t| mentions(t, ctx).is_some()) {
            return None;
        }
        Some((base, a))
    }

    /// Şablonun metotları, doğrudan çağrılar için generic metotlar olarak (`k.al()` gibi; örneklerden
    /// bağımsız). Yalnızca tip için o trait'in başka bir uygulaması yoksa üretilir.
    fn inherent(&mut self, t: &Template, k: usize) -> Vec<FnDef> {
        let Some(head) = t.imp.self_ty.head() else { return vec![] };
        let g = self.generic[&t.base].clone();
        let tmap: HashMap<String, Type> = g.tparams.iter().cloned().zip(t.args.iter().cloned()).collect();
        let before = self.errors.len();
        let mut out = vec![];
        for (m, has_body) in &g.methods {
            let name = format!("{}::{}", head, m.name);
            let mut f = match t.imp.fns.iter().find(|f| f.name == name) {
                Some(f) => {
                    let mut f = f.clone();
                    self.func(&mut f, &[], None);
                    f
                }
                None if *has_body => {
                    let mut f = m.clone();
                    rename_clashing_tparams(&mut f, &t.imp.tparams);
                    let (own_tps, own_bounds) = (f.tparams.clone(), f.bounds.clone());
                    f.name = name;
                    // önce trait'in parametreleri, sonra Self (Self'in içindeki impl parametreleri değişmesin)
                    self.func(&mut f, &t.imp.tparams, Some(&tmap));
                    f.tparams = t.imp.tparams.iter().chain(&own_tps).cloned().collect();
                    let mut b: Vec<(String, Vec<String>)> = t.imp.bounds.iter().chain(&own_bounds).cloned().collect();
                    let ctx: Vec<String> = t.imp.tparams.iter().chain(&own_tps).cloned().collect();
                    self.bounds(&mut b, &ctx, t.imp.span);
                    f.bounds = b;
                    replace_self_in_fn(&mut f, &t.imp.self_ty);
                    self.defaults.push(format!("{}::{}@t{}", head, m.name, k));
                    f
                }
                None => {
                    self.errors.truncate(before);
                    self.errors.push(Error::new(
                        format!("'{}' için '{}' trait'inin '{}' metodu uygulanmamış", user_name(&head), user_name(&t.base), m.name),
                        t.imp.span,
                    ));
                    return vec![];
                }
            };
            f.public = true;
            f.name = format!("{}::{}@t{}", head, m.name, k);
            out.push(f);
        }
        if self.errors.len() > before {
            // gövdede tip parametresine bağlı trait başvuruları var: yalnızca örnekler kullanılır
            self.errors.truncate(before);
            return vec![];
        }
        out
    }

    /// Şablonu, eşleşen somut bir trait örneği için uygular.
    fn apply(&mut self, t: &Template, args: &[Type], name: &str) -> Option<ImplDef> {
        let mut map = HashMap::new();
        if !t.args.iter().zip(args).all(|(a, c)| unify(a, c, &t.imp.tparams, &mut map)) {
            return None;
        }
        let mut imp = t.imp.clone();
        imp.from_template = true;
        imp.trait_name = name.to_string();
        imp.tparams.retain(|p| !map.contains_key(p));
        imp.bounds.retain(|(p, _)| !map.contains_key(p));
        let ctx = imp.tparams.clone();
        let span = imp.span;
        self.bounds_with(&mut imp.bounds, &ctx, Some(&map), span);
        self.ty(&mut imp.self_ty, &ctx, Some(&map), span);
        for f in &mut imp.fns {
            f.tparams.retain(|p| !map.contains_key(p));
            f.bounds.retain(|(p, _)| !map.contains_key(p));
            self.func(f, &[], Some(&map));
        }
        Some(imp)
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
        self.bounds_with(b, ctx, None, span)
    }

    fn bounds_with(&mut self, b: &mut [(String, Vec<String>)], ctx: &[String], subst: Subst, span: Span) {
        for (_, trs) in b.iter_mut() {
            for t in trs.iter_mut() {
                self.open_ok = true;
                *t = self.resolve(t, ctx, subst, span);
                self.open_ok = false;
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
        self.bounds_with(&mut b, &ctx, subst, span);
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
                Stmt::Labeled { body, .. } => self.stmts(std::slice::from_mut(&mut **body), ctx, subst, span),
                Stmt::Match { scrutinee, arms, .. } => {
                    self.expr(scrutinee, ctx, subst, span);
                    for a in arms {
                        if let Some(g) = &mut a.guard {
                            self.expr(g, ctx, subst, span);
                        }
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
                    if let Some(x) = p.expr_mut() {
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
                    if let Some(g) = &mut a.guard {
                        self.expr(g, ctx, subst, span);
                    }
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
    let mut ex = Expander { args, insts: vec![], defaults: vec![], open_ok: false, generic, made: HashSet::new(), out: vec![], errors: vec![], depth: 0 };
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
    let mut templates = vec![];
    for i in std::mem::take(&mut p.impls) {
        match ex.template_args(&i.trait_name, &i.tparams) {
            Some((base, args)) => templates.push(Template { imp: i, base, args }),
            None => p.impls.push(i),
        }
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
    // şablonlar: doğrudan çağrılar için generic metotlar, sonra her uyan örnek için somut impl
    // (yeni impl'ler yeni örnekler doğurabilir; yeni örnek kalmayana kadar sürer)
    for t in &templates {
        let k = p.trait_templates.len();
        let shown = format!("{}<{}>", user_name(&t.base), t.args.iter().map(key).collect::<Vec<_>>().join(", "));
        p.trait_templates.push(shown);
        let fs = ex.inherent(t, k);
        p.fns.extend(fs);
    }
    let mut done = 0;
    while done < ex.insts.len() {
        let (base, args, name) = ex.insts[done].clone();
        done += 1;
        if args.iter().any(is_open) {
            continue;
        }
        for t in templates.iter().filter(|t| t.base == base) {
            if let Some(imp) = ex.apply(t, &args, &name) {
                p.impls.push(imp);
            }
        }
    }
    p.default_copies = std::mem::take(&mut ex.defaults);
    p.trait_insts = ex.insts.iter().map(|(b, a, n)| (n.clone(), b.clone(), a.clone())).collect();
    p.trait_tmpl = templates.iter().map(|t| (t.base.clone(), t.args.clone(), t.imp.tparams.clone(), t.imp.self_ty.clone())).collect();
    plain.extend(ex.out);
    p.traits = plain;
    ex.errors
}
