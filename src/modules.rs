//! Modül ad alanları.
//!
//! `import "geo.al" as geo;` ile yüklenen bir modülün üst düzey adları (struct, enum, varyant,
//! trait, fonksiyon, sabit) yükleme sırasında `geo.Ad` biçiminde yeniden adlandırılır (iç adlarda
//! ayırıcı `.`'dır, metotlar `geo.Nokta::yeni` olur; kullanıcıya `geo::Nokta` olarak gösterilir).
//! Modülün kendi içindeki başvurular da (yerel değişkenlerin gölgelediği adlar hariç) aynı biçime çevrilir;
//! içe aktaran dosyadaki `geo::Ad` yazımları da modülün iç adına bağlanır. Böylece iki modül aynı
//! adı kullansa da çakışmaz ve denetleyici ile kod üretici adları olduğu gibi işler.
//! `as` olmadan içe aktarılan dosyalar, eskisi gibi ortak ad alanına girer.

use crate::ast::*;
use std::collections::{HashMap, HashSet};

/// Bir modülün üst düzey adları (yeniden adlandırılmadan önceki, çıplak biçimleriyle).
#[derive(Default, Clone, Debug)]
pub struct ModInfo {
    pub types: HashSet<String>,
    pub traits: HashSet<String>,
    /// Üst düzey fonksiyonlar ve sabitler
    pub values: HashSet<String>,
    /// enum adı → varyantları
    pub variants: HashMap<String, Vec<String>>,
    pub all_variants: HashSet<String>,
}

impl ModInfo {
    pub fn of(p: &Program) -> Self {
        let mut m = ModInfo::default();
        for s in &p.structs {
            m.types.insert(s.name.clone());
        }
        for e in &p.enums {
            m.types.insert(e.name.clone());
            let vs: Vec<String> = e.variants.iter().map(|v| v.name.clone()).collect();
            m.all_variants.extend(vs.iter().cloned());
            m.variants.insert(e.name.clone(), vs);
        }
        for t in &p.traits {
            m.traits.insert(t.name.clone());
        }
        for f in &p.fns {
            if !f.name.contains("::") {
                m.values.insert(f.name.clone());
            }
        }
        for c in &p.consts {
            m.values.insert(c.name.clone());
        }
        m
    }
}

/// Bir dosyanın ad çözümleme bağlamı.
pub struct Ctx<'a> {
    /// Dosyanın kendi öneki (`as` ile yüklendiyse)
    pub own: Option<String>,
    /// `as` adı → modül öneki (`None`: modül ortak ad alanında)
    pub aliases: HashMap<String, Option<String>>,
    /// `as` olmadan içe aktarılan ama başka bir yerde `as` ile yüklenmiş modüllerin önekleri
    pub globs: Vec<String>,
    /// önek → modül bilgisi
    pub mods: &'a HashMap<String, ModInfo>,
    tps: Vec<Vec<String>>,
    locals: Vec<HashSet<String>>,
}

impl<'a> Ctx<'a> {
    pub fn new(own: Option<String>, aliases: HashMap<String, Option<String>>, globs: Vec<String>, mods: &'a HashMap<String, ModInfo>) -> Self {
        Ctx { own, aliases, globs, mods, tps: vec![], locals: vec![] }
    }

    /// Adları çıplak olarak görülebilen modüller: önce dosyanın kendisi, sonra açık içe aktarmalar.
    fn open(&self) -> impl Iterator<Item = (&String, &ModInfo)> {
        self.own.iter().chain(self.globs.iter()).filter_map(|p| self.mods.get(p).map(|m| (p, m)))
    }

    fn join(p: &Option<String>, rest: &str) -> String {
        match p {
            Some(p) => format!("{p}.{rest}"),
            None => rest.to_string(),
        }
    }

    /// `takma::geri_kalan` biçimindeki adı çözer.
    fn qual(&self, name: &str) -> Option<String> {
        let (a, rest) = name.split_once("::")?;
        self.aliases.get(a).map(|p| Self::join(p, &rest.replace("::", ".")))
    }

    fn is_tparam(&self, n: &str) -> bool {
        self.tps.iter().any(|s| s.iter().any(|t| t == n))
    }

    fn is_local(&self, n: &str) -> bool {
        self.locals.iter().any(|s| s.contains(n))
    }

    fn bind(&mut self, n: &str) {
        if let Some(s) = self.locals.last_mut() {
            s.insert(n.to_string());
        }
    }

    fn ty_name(&self, n: &str) -> String {
        if let Some(q) = self.qual(n) {
            return q;
        }
        if self.is_tparam(n) || n.contains("::") {
            return n.to_string();
        }
        for (p, m) in self.open() {
            if m.types.contains(n) {
                return format!("{p}.{n}");
            }
        }
        n.to_string()
    }

    fn trait_name(&self, n: &str) -> String {
        // argümanlı başvuru: `Ad<#id>` (argümanlar kayıtta ayrıca çevrilir)
        if let Some(i) = n.find("<#") {
            return format!("{}{}", self.trait_name(&n[..i]), &n[i..]);
        }
        if let Some(q) = self.qual(n) {
            return q;
        }
        for (p, m) in self.open() {
            if m.traits.contains(n) {
                return format!("{p}.{n}");
            }
        }
        n.to_string()
    }

    /// Değer konumundaki çıplak ad: fonksiyon, sabit ya da varyant.
    fn value(&self, n: &str) -> String {
        if self.is_local(n) || n.contains("::") {
            return n.to_string();
        }
        for (p, m) in self.open() {
            if m.values.contains(n) || m.all_variants.contains(n) {
                return format!("{p}.{n}");
            }
        }
        n.to_string()
    }

    fn variant(&self, n: &str) -> Option<String> {
        for (p, m) in self.open() {
            if m.all_variants.contains(n) {
                return Some(format!("{p}.{n}"));
            }
        }
        None
    }

    /// İç adı `önek::Enum` olan bir enum'un varyantı: `önek::Varyant`.
    fn variant_in(&self, en: &str, v: &str) -> String {
        if let Some((p, e)) = en.split_once('.') {
            if let Some(m) = self.mods.get(p) {
                if m.variants.get(e).is_some_and(|vs| vs.iter().any(|x| x == v)) {
                    return format!("{p}.{v}");
                }
            }
        }
        v.to_string()
    }

    fn own_name(&self, n: &str) -> String {
        Self::join(&self.own, n)
    }

    // ---- program ----

    pub fn program(&mut self, p: &mut Program) {
        // argümanlı trait başvurularının argümanları (tip parametresi kapsamı burada bilinmez;
        // tip parametresi adları zaten modül adlarıyla çakışmadıkça olduğu gibi kalır)
        for (_, args, _) in &mut p.trait_args {
            for a in args {
                self.ty(a);
            }
        }
        for s in &mut p.structs {
            s.name = self.own_name(&s.name);
            self.tps.push(s.tparams.clone());
            for f in &mut s.fields {
                self.ty(&mut f.ty);
            }
            self.tps.pop();
        }
        for e in &mut p.enums {
            e.name = self.own_name(&e.name);
            self.tps.push(e.tparams.clone());
            for v in &mut e.variants {
                v.name = self.own_name(&v.name);
                for t in &mut v.fields {
                    self.ty(t);
                }
            }
            self.tps.pop();
        }
        for c in &mut p.consts {
            c.name = self.own_name(&c.name);
            self.ty(&mut c.ty);
            self.expr(&mut c.value);
        }
        for t in &mut p.traits {
            t.name = self.own_name(&t.name);
            for s in &mut t.supers {
                *s = self.trait_name(s);
            }
            self.tps.push(t.tparams.clone());
            for (f, _) in &mut t.methods {
                self.func(f, false);
            }
            self.tps.pop();
        }
        for i in &mut p.impls {
            i.trait_name = self.trait_name(&i.trait_name);
            self.tps.push(i.tparams.clone());
            self.bounds(&mut i.bounds);
            self.ty(&mut i.self_ty);
            for f in &mut i.fns {
                self.func(f, true);
            }
            self.tps.pop();
        }
        for f in &mut p.fns {
            let method = f.name.contains("::");
            if !method {
                f.name = self.own_name(&f.name);
            }
            self.func(f, method);
        }
        for f in &mut p.externs {
            for prm in &mut f.params {
                self.ty(&mut prm.ty);
            }
            self.ty(&mut f.ret);
        }
    }

    fn bounds(&mut self, b: &mut [(String, Vec<String>)]) {
        for (_, trs) in b.iter_mut() {
            for t in trs.iter_mut() {
                *t = self.trait_name(t);
            }
        }
    }

    /// `method`: adı `Tip::metot` biçiminde olan metot (tip başı çözülür).
    fn func(&mut self, f: &mut FnDef, method: bool) {
        if method {
            if let Some((head, m)) = f.name.rsplit_once("::") {
                f.name = format!("{}::{}", self.ty_name(head), m);
            }
        }
        self.tps.push(f.tparams.clone());
        self.bounds(&mut f.bounds);
        self.locals.push(HashSet::new());
        for prm in &mut f.params {
            self.ty(&mut prm.ty);
            self.bind(&prm.name.clone());
        }
        self.ty(&mut f.ret);
        self.stmts(&mut f.body);
        self.locals.pop();
        self.tps.pop();
    }

    fn ty(&mut self, t: &mut Type) {
        match t {
            Type::Named(n, args) => {
                if n != "Self" {
                    *n = self.ty_name(n);
                }
                for a in args {
                    self.ty(a);
                }
            }
            Type::Dyn(tr) => *tr = self.trait_name(tr),
            Type::Array(e) => self.ty(e),
            Type::Fn(ps, r) => {
                for p in ps {
                    self.ty(p);
                }
                self.ty(r);
            }
            _ => {}
        }
    }

    // ---- deyimler ----

    fn stmts(&mut self, b: &mut [Stmt]) {
        self.locals.push(HashSet::new());
        for s in b {
            self.stmt(s);
        }
        self.locals.pop();
    }

    fn stmt(&mut self, s: &mut Stmt) {
        match s {
            Stmt::Let { name, ty, value, .. } => {
                self.expr(value);
                if let Some(t) = ty {
                    self.ty(t);
                }
                let n = name.clone();
                self.bind(&n);
            }
            Stmt::Assign { target, value, .. } => {
                self.expr(target);
                self.expr(value);
            }
            Stmt::Expr(e) => self.expr(e),
            Stmt::Return { value, .. } => {
                if let Some(v) = value {
                    self.expr(v);
                }
            }
            Stmt::If { cond, then, els } => {
                self.expr(cond);
                self.stmts(then);
                if let Some(e) = els {
                    self.stmts(e);
                }
            }
            Stmt::While { cond, body } => {
                self.expr(cond);
                self.stmts(body);
            }
            Stmt::ForRange { var, start, end, body, .. } => {
                self.expr(start);
                self.expr(end);
                self.locals.push(HashSet::from([var.clone()]));
                self.stmts(body);
                self.locals.pop();
            }
            Stmt::ForEach { var, iter, body, .. } => {
                self.expr(iter);
                self.locals.push(HashSet::from([var.clone()]));
                self.stmts(body);
                self.locals.pop();
            }
            Stmt::Break(_) | Stmt::Continue(_) | Stmt::BreakTo(..) | Stmt::ContinueTo(..) => {}
            Stmt::Labeled { body, .. } => self.stmt(body),
            Stmt::Match { scrutinee, arms, .. } => {
                self.expr(scrutinee);
                self.arms(arms);
            }
        }
    }

    fn arms(&mut self, arms: &mut [Arm]) {
        for a in arms {
            self.locals.push(HashSet::new());
            for p in &mut a.pats {
                self.pattern(p);
            }
            if let Some(g) = &mut a.guard {
                self.expr(g);
            }
            self.stmts(&mut a.body);
            self.locals.pop();
        }
    }

    fn pattern(&mut self, p: &mut Pattern) {
        match &mut p.kind {
            PatKind::Ident(n) => match self.variant(n) {
                Some(v) => *n = v,
                None => {
                    let n = n.clone();
                    self.bind(&n);
                }
            },
            PatKind::Bind(n) => {
                let n = n.clone();
                self.bind(&n);
            }
            PatKind::Tuple(subs) => {
                for s in subs {
                    self.pattern(s);
                }
            }
            PatKind::Slice { pre, rest, post } => {
                for s in pre.iter_mut().chain(post.iter_mut()) {
                    self.pattern(s);
                }
                if let Some(Some(n)) = rest {
                    let n = n.clone();
                    self.bind(&n);
                }
            }
            PatKind::Variant { enum_name, name, subs, .. } => {
                match enum_name.clone() {
                    Some(e) if self.aliases.contains_key(&e) => {
                        *name = Self::join(&self.aliases[&e], name);
                        *enum_name = None;
                    }
                    Some(e) => {
                        let en = self.ty_name(&e);
                        *name = self.variant_in(&en, name);
                        *enum_name = Some(en);
                    }
                    None => {
                        if let Some(v) = self.variant(name) {
                            *name = v;
                        }
                    }
                }
                for s in subs {
                    self.pattern(s);
                }
            }
            _ => {}
        }
    }

    // ---- ifadeler ----

    fn expr(&mut self, e: &mut Expr) {
        match &mut e.kind {
            ExprKind::Var(n) => *n = self.value(n),
            ExprKind::Interp(parts) => {
                for p in parts {
                    if let Some(x) = p.expr_mut() {
                        self.expr(x);
                    }
                }
            }
            ExprKind::Unary(_, x) | ExprKind::Field(x, _) | ExprKind::Try(x) | ExprKind::ToDyn(x, _) => self.expr(x),
            ExprKind::Binary(_, a, b) | ExprKind::Index(a, b) => {
                self.expr(a);
                self.expr(b);
            }
            ExprKind::Call { callee, args, parens } => {
                for a in args.iter_mut() {
                    self.expr(&mut a.expr);
                }
                match callee {
                    Callee::Name(n) => *n = self.value(n),
                    Callee::Path(a, b) if self.aliases.contains_key(a.as_str()) => {
                        let target = Self::join(&self.aliases[a.as_str()], b);
                        if *parens {
                            *callee = Callee::Name(target);
                        } else {
                            // `geo::PI`, `geo::f` (değer olarak), `geo::Bos`
                            e.kind = ExprKind::Var(target);
                            return;
                        }
                    }
                    Callee::Path(a, b) => {
                        if a != "Self" {
                            *a = self.ty_name(a);
                        }
                        *b = self.variant_in(a, b);
                    }
                    Callee::Method(r, _) | Callee::Value(r) => self.expr(r),
                    _ => {}
                }
            }
            ExprKind::StructLit(n, fields) => {
                if n != "Self" {
                    *n = self.ty_name(n);
                }
                for (_, x, _) in fields {
                    self.expr(x);
                }
            }
            ExprKind::ArrayLit(xs) => {
                for x in xs {
                    self.expr(x);
                }
            }
            ExprKind::Lambda(l) => {
                self.locals.push(HashSet::new());
                for (n, t, _) in &mut l.params {
                    if let Some(t) = t {
                        self.ty(t);
                    }
                    let n = n.clone();
                    self.bind(&n);
                }
                if let Some(r) = &mut l.ret {
                    self.ty(r);
                }
                self.stmts(&mut l.body);
                self.locals.pop();
            }
            ExprKind::If(c, t, els) => {
                self.expr(c);
                self.stmts(t);
                if let Some(x) = els {
                    self.stmts(x);
                }
            }
            ExprKind::Match(s, arms) => {
                self.expr(s);
                self.arms(arms);
            }
            _ => {}
        }
    }
}

/// Kullanıcı bir prelude fonksiyonunu (aynı adla) geçersiz kıldığında prelude'un kendi içindeki
/// çağrılar yine prelude'un tanımına gitmeli: o tanım `prelude.ad` olarak yeniden adlandırılır ve
/// prelude'daki (dosya 0) başvurular ona bağlanır.
pub fn isolate_prelude(p: &mut Program) {
    let user: HashSet<&str> = p.fns.iter().filter(|f| f.span.file != 0 && !f.name.contains("::")).map(|f| f.name.as_str()).collect();
    let over: HashSet<String> = p.fns.iter().filter(|f| f.span.file == 0 && user.contains(f.name.as_str())).map(|f| f.name.clone()).collect();
    if over.is_empty() {
        return;
    }
    fn split<T>(v: &mut Vec<T>, file0: impl Fn(&T) -> bool) -> (Vec<bool>, Vec<T>, Vec<T>) {
        let mut mask = vec![];
        let (mut a, mut b) = (vec![], vec![]);
        for x in std::mem::take(v) {
            let z = file0(&x);
            mask.push(z);
            if z { a.push(x) } else { b.push(x) }
        }
        (mask, a, b)
    }
    fn join<T>(mask: Vec<bool>, a: Vec<T>, b: Vec<T>) -> Vec<T> {
        let (mut a, mut b) = (a.into_iter(), b.into_iter());
        mask.into_iter().map(|z| if z { a.next().unwrap() } else { b.next().unwrap() }).collect()
    }
    let mut tmp = Program::default();
    let (fm, fa, fb) = split(&mut p.fns, |f| f.span.file == 0);
    let (tm, ta, tb) = split(&mut p.traits, |t| t.span.file == 0);
    let (im, ia, ib) = split(&mut p.impls, |i| i.span.file == 0);
    let (cm, ca, cb) = split(&mut p.consts, |c| c.span.file == 0);
    (tmp.fns, tmp.traits, tmp.impls, tmp.consts) = (fa, ta, ia, ca);
    let mut mods = HashMap::new();
    mods.insert("prelude".to_string(), ModInfo { values: over.clone(), ..Default::default() });
    Ctx::new(None, HashMap::new(), vec!["prelude".to_string()], &mods).program(&mut tmp);
    for f in tmp.fns.iter_mut().filter(|f| over.contains(&f.name)) {
        f.name = format!("prelude.{}", f.name);
    }
    p.fns = join(fm, tmp.fns, fb);
    p.traits = join(tm, tmp.traits, tb);
    p.impls = join(im, tmp.impls, ib);
    p.consts = join(cm, tmp.consts, cb);
}
