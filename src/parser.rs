//! Özyinelemeli iniş (recursive descent) ayrıştırıcı.

use crate::ast::*;
use crate::error::{Error, Span};
use crate::lexer::{lex_from, Tok, Token};

enum ImplItem {
    Inherent(Vec<FnDef>),
    Trait(ImplDef),
}

pub struct Parsed {
    pub prog: Program,
    /// (yol, `as` ile verilen ad, konum)
    pub imports: Vec<(String, Option<String>, Span)>,
}

pub fn parse(toks: Vec<Token>) -> Result<Parsed, Error> {
    Parser::new(toks).items()
}

struct Parser {
    toks: Vec<Token>,
    pos: usize,
    /// `if x { ... }` içinde `x { ... }` struct değeri sanılmasın diye.
    no_struct: bool,
    trait_args: Vec<(usize, Vec<Type>, Span)>,
}

/// Argümanlı trait başvuruları için program genelinde benzersiz kimlik.
static TRAIT_ARG_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl Parser {
    fn new(toks: Vec<Token>) -> Self {
        Parser { toks, pos: 0, no_struct: false, trait_args: vec![] }
    }

    /// Trait başvurusu: `Ad`, `modul::Ad` ya da `Ad<int, str>` (argümanlar kayda geçer).
    fn trait_ref(&mut self, what: &str) -> Result<String, Error> {
        let (n, sp) = self.qual_ident(what)?;
        if self.eat(&Tok::Lt) {
            let args = self.list(Tok::Gt, |p| p.ty())?;
            return Ok(self.trait_with_args(n, args, sp));
        }
        Ok(n)
    }

    fn trait_with_args(&mut self, n: String, args: Vec<Type>, sp: Span) -> String {
        let id = TRAIT_ARG_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.trait_args.push((id, args, sp));
        format!("{n}<#{id}>")
    }
    /// `Ad<#3>` yer tutuculu bir trait adının yazıldığı hali: `Ad<int>`.
    fn show_trait_ref(&self, b: &str) -> String {
        let Some((n, rest)) = b.split_once("<#") else { return b.to_string() };
        let id: usize = rest.trim_end_matches('>').parse().unwrap_or(usize::MAX);
        match self.trait_args.iter().find(|(i, _, _)| *i == id) {
            Some((_, args, _)) => format!("{}<{}>", n, args.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ")),
            None => b.to_string(),
        }
    }
    fn peek(&self) -> &Tok {
        &self.toks[self.pos].tok
    }
    fn span(&self) -> Span {
        self.toks[self.pos].span
    }
    fn advance(&mut self) -> Token {
        let t = self.toks[self.pos].clone();
        if self.pos + 1 < self.toks.len() {
            self.pos += 1;
        }
        t
    }
    fn check(&self, t: &Tok) -> bool {
        self.peek() == t
    }
    fn eat(&mut self, t: &Tok) -> bool {
        if self.check(t) {
            self.advance();
            true
        } else {
            false
        }
    }
    fn err<T>(&self, expected: &str) -> Result<T, Error> {
        Err(Error::new(
            format!("{} bekleniyordu, '{}' bulundu", expected, self.peek().describe()),
            self.span(),
        ))
    }
    fn expect(&mut self, t: Tok) -> Result<Span, Error> {
        if self.check(&t) {
            Ok(self.advance().span)
        } else if t == Tok::Semi && self.pos > 0 {
            // eksik ';' için önceki token'ın hemen arkasını göster
            let prev = &self.toks[self.pos - 1];
            let span = Span { col: prev.span.col + prev.tok.describe().chars().count(), ..prev.span };
            Err(Error::new("';' eksik", span))
        } else {
            self.err(&format!("'{}'", t.describe()))
        }
    }
    /// Nitelikli ad: `Ad` ya da `modul::Ad` (`a::b::C`).
    fn qual_ident(&mut self, what: &str) -> Result<(String, Span), Error> {
        let (mut n, sp) = self.ident(what)?;
        while self.check(&Tok::ColonColon) && matches!(self.toks.get(self.pos + 1).map(|t| &t.tok), Some(Tok::Ident(_))) {
            self.advance();
            let (m, _) = self.ident(what)?;
            n = format!("{n}::{m}");
        }
        Ok((n, sp))
    }
    fn ident(&mut self, what: &str) -> Result<(String, Span), Error> {
        if let Tok::Ident(s) = self.peek().clone() {
            let sp = self.advance().span;
            Ok((s, sp))
        } else {
            self.err(what)
        }
    }
    fn with_struct<T>(&mut self, allowed: bool, f: impl FnOnce(&mut Self) -> Result<T, Error>) -> Result<T, Error> {
        let saved = self.no_struct;
        self.no_struct = !allowed;
        let r = f(self);
        self.no_struct = saved;
        r
    }
    /// Virgülle ayrılmış liste; `close` token'ı tüketilir. Sondaki virgüle izin verilir.
    fn list<T>(&mut self, close: Tok, mut item: impl FnMut(&mut Self) -> Result<T, Error>) -> Result<Vec<T>, Error> {
        let mut v = vec![];
        while !self.check(&close) {
            v.push(item(self)?);
            if !self.eat(&Tok::Comma) {
                break;
            }
        }
        self.expect(close)?;
        Ok(v)
    }

    // ---- bildirimler ----

    fn items(&mut self) -> Result<Parsed, Error> {
        let mut prog = Program::default();
        let mut imports = vec![];
        loop {
            let public = if self.check(&Tok::Pub) {
                let psp = self.advance().span;
                match self.peek() {
                    Tok::Fn | Tok::Struct | Tok::Enum | Tok::Const | Tok::Trait => {}
                    Tok::Impl => {
                        return Err(Error::new("impl bloklarına 'pub' yazılmaz; metotlara tek tek 'pub fn' yazın", psp))
                    }
                    _ => return Err(Error::new("'pub' sonrasında 'fn', 'struct', 'enum', 'trait' ya da 'const' bekleniyordu", psp)),
                }
                Some(self.peek().clone())
            } else {
                None
            };
            match self.peek().clone() {
                Tok::Eof => break,
                Tok::Import => {
                    let sp = self.advance().span;
                    let Tok::Str(path) = self.peek().clone() else { return self.err("dosya yolu (metin)") };
                    self.advance();
                    let alias = if matches!(self.peek(), Tok::Ident(s) if s == "as") {
                        self.advance();
                        let (a, asp) = self.ident("modül adı")?;
                        if a.chars().next().is_some_and(|c| c.is_uppercase()) {
                            return Err(Error::new("modül adları küçük harfle başlamalı", asp));
                        }
                        Some(a)
                    } else {
                        None
                    };
                    self.expect(Tok::Semi)?;
                    imports.push((path, alias, sp));
                }
                Tok::Extern => {
                    let sp = self.advance().span;
                    if self.check(&Tok::Fn) {
                        let (f, has_body) = self.fn_def(None, true)?;
                        if has_body {
                            return Err(Error::new("extern fonksiyonların gövdesi olmaz; ';' ile bitirin", f.span));
                        }
                        prog.externs.push(f);
                    } else {
                        let (what, wsp) = self.ident("'fn', 'include', 'object' ya da 'lib'")?;
                        let kind = match what.as_str() {
                            "include" => NativeKind::Include,
                            "object" => NativeKind::Object,
                            "lib" => NativeKind::Lib,
                            _ => return Err(Error::new("'extern' sonrasında 'fn', 'include', 'object' ya da 'lib' bekleniyordu", wsp)),
                        };
                        let Tok::Str(name) = self.peek().clone() else { return self.err("dosya ya da kütüphane adı (metin)") };
                        self.advance();
                        let mut flags = String::new();
                        if let Tok::Str(f) = self.peek().clone() {
                            if kind != NativeKind::Object {
                                return self.err("';'");
                            }
                            self.advance();
                            flags = f;
                        }
                        self.expect(Tok::Semi)?;
                        prog.natives.push(Native { kind, name, content: String::new(), flags, span: sp });
                    }
                }
                Tok::Const => {
                    self.advance();
                    let (name, span) = self.ident("sabit adı")?;
                    self.expect(Tok::Colon)?;
                    let ty = self.ty()?;
                    self.expect(Tok::Eq)?;
                    let value = self.expr()?;
                    self.expect(Tok::Semi)?;
                    prog.consts.push(ConstDef { name, ty, value, span, public: false });
                }
                Tok::Struct => prog.structs.push(self.struct_def()?),
                Tok::Enum => prog.enums.push(self.enum_def()?),
                Tok::Impl => match self.impl_block()? {
                    ImplItem::Inherent(fs) => prog.fns.extend(fs),
                    ImplItem::Trait(i) => prog.impls.push(i),
                },
                Tok::Trait => prog.traits.push(self.trait_def()?),
                Tok::Fn => prog.fns.push(self.fn_def(None, false)?.0),
                _ => return self.err("'fn', 'struct', 'enum', 'trait', 'impl', 'const', 'extern' ya da 'import'"),
            }
            match public {
                Some(Tok::Fn) => prog.fns.last_mut().unwrap().public = true,
                Some(Tok::Struct) => prog.structs.last_mut().unwrap().public = true,
                Some(Tok::Enum) => prog.enums.last_mut().unwrap().public = true,
                Some(Tok::Const) => prog.consts.last_mut().unwrap().public = true,
                Some(Tok::Trait) => prog.traits.last_mut().unwrap().public = true,
                _ => {}
            }
        }
        prog.trait_args = std::mem::take(&mut self.trait_args);
        Ok(Parsed { prog, imports })
    }

    /// `<T, U: Show + Ord>`: tip parametreleri ve sınırları.
    fn tparams_bounded(&mut self) -> Result<(Vec<String>, Vec<(String, Vec<String>)>), Error> {
        if !self.eat(&Tok::Lt) {
            return Ok((vec![], vec![]));
        }
        let items = self.list(Tok::Gt, |p| {
            let (name, _) = p.ident("tip parametresi")?;
            let mut bounds = vec![];
            if p.eat(&Tok::Colon) {
                bounds.push(p.trait_ref("trait adı")?);
                while p.eat(&Tok::Plus) {
                    bounds.push(p.trait_ref("trait adı")?);
                }
            }
            Ok((name, bounds))
        })?;
        let names = items.iter().map(|(n, _)| n.clone()).collect();
        let bounds = items.into_iter().filter(|(_, b)| !b.is_empty()).collect();
        Ok((names, bounds))
    }

    /// `where T: A + B, U: C` (bağlamsal sözcük; dönüş tipinden ya da impl başlığından sonra).
    /// Sınırlar `bounds`'a eklenir; `tps` dışındaki adlar hatadır.
    fn where_clause(&mut self, tps: &[String], bounds: &mut Vec<(String, Vec<String>)>) -> Result<(), Error> {
        if !matches!(self.peek(), Tok::Ident(w) if w == "where") {
            return Ok(());
        }
        self.advance();
        loop {
            let (name, span) = self.ident("tip parametresi")?;
            if !tps.contains(&name) {
                return Err(Error::new(format!("'where' içinde bilinmeyen tip parametresi '{}'", name), span));
            }
            self.expect(Tok::Colon)?;
            let mut bs = vec![self.trait_ref("trait adı")?];
            while self.eat(&Tok::Plus) {
                bs.push(self.trait_ref("trait adı")?);
            }
            match bounds.iter_mut().find(|(n, _)| *n == name) {
                Some((_, v)) => v.extend(bs),
                None => bounds.push((name, bs)),
            }
            if !self.eat(&Tok::Comma) || matches!(self.peek(), Tok::LBrace | Tok::Semi) {
                break;
            }
        }
        Ok(())
    }

    /// Sınır alamayan tip parametreleri (struct ve enum).
    fn tparams(&mut self) -> Result<Vec<String>, Error> {
        let span = self.span();
        let (names, bounds) = self.tparams_bounded()?;
        if !bounds.is_empty() {
            return Err(Error::new(
                "struct ve enum tip parametrelerine trait sınırı yazılamaz; sınırı metotlara ya da impl bloğuna yazın",
                span,
            ));
        }
        Ok(names)
    }

    fn trait_def(&mut self) -> Result<TraitDef, Error> {
        self.expect(Tok::Trait)?;
        let (name, span) = self.ident("trait adı")?;
        let tspan = self.span();
        let (tparams, tbounds) = self.tparams_bounded()?;
        if !tbounds.is_empty() {
            return Err(Error::new("trait tip parametrelerine sınır yazılamaz; sınırı metotları kullanan yere yazın", tspan));
        }
        let mut supers = vec![];
        if self.eat(&Tok::Colon) {
            supers.push(self.trait_ref("üst trait adı")?);
            while self.eat(&Tok::Plus) {
                supers.push(self.trait_ref("üst trait adı")?);
            }
        }
        self.expect(Tok::LBrace)?;
        let self_ty = Type::Named("Self".into(), vec![]);
        let mut methods = vec![];
        while !self.eat(&Tok::RBrace) {
            if !self.check(&Tok::Fn) {
                return self.err("'fn' ya da '}'");
            }
            methods.push(self.fn_def(Some(("", &self_ty, &[], &[])), true)?);
        }
        Ok(TraitDef { name, tparams, supers, methods, span, public: false })
    }

    fn struct_def(&mut self) -> Result<StructDef, Error> {
        self.expect(Tok::Struct)?;
        let (name, span) = self.ident("struct adı")?;
        let tparams = self.tparams()?;
        self.expect(Tok::LBrace)?;
        let fields = self.list(Tok::RBrace, |p| {
            let public = p.eat(&Tok::Pub);
            let (fname, fspan) = p.ident("alan adı")?;
            p.expect(Tok::Colon)?;
            let ty = p.ty()?;
            Ok(Field { name: fname, ty, span: fspan, public })
        })?;
        Ok(StructDef { name, tparams, fields, span, public: false })
    }

    fn enum_def(&mut self) -> Result<EnumDef, Error> {
        self.expect(Tok::Enum)?;
        let (name, span) = self.ident("enum adı")?;
        let tparams = self.tparams()?;
        self.expect(Tok::LBrace)?;
        let variants = self.list(Tok::RBrace, |p| {
            let (vname, vspan) = p.ident("varyant adı")?;
            let fields = if p.eat(&Tok::LParen) { p.list(Tok::RParen, |p| p.ty())? } else { vec![] };
            Ok(Variant { name: vname, fields, span: vspan })
        })?;
        Ok(EnumDef { name, tparams, variants, span, public: false })
    }

    fn impl_block(&mut self) -> Result<ImplItem, Error> {
        let span = self.expect(Tok::Impl)?;
        let (tps, mut bounds) = self.tparams_bounded()?;
        let tspan = self.span();
        let first = self.ty()?;
        let (trait_name, self_ty) = if self.eat(&Tok::For) {
            match first {
                Type::Named(n, a) if a.is_empty() => (Some(n), self.ty()?),
                Type::Named(n, a) => (Some(self.trait_with_args(n, a, tspan)), self.ty()?),
                _ => return Err(Error::new("'for' öncesinde bir trait adı bekleniyordu", tspan)),
            }
        } else {
            (None, first)
        };
        let Some(head) = self_ty.head() else {
            return Err(Error::new(format!("'{}' tipi için impl yazılamaz", self_ty), tspan));
        };
        self.where_clause(&tps, &mut bounds)?;
        self.expect(Tok::LBrace)?;
        let mut fs = vec![];
        while !self.eat(&Tok::RBrace) {
            let public = if self.check(&Tok::Pub) {
                let psp = self.advance().span;
                if trait_name.is_some() {
                    return Err(Error::new("trait metotlarına 'pub' yazılmaz; trait'in kendisi kadar görünürler", psp));
                }
                true
            } else {
                false
            };
            if !self.check(&Tok::Fn) {
                return self.err("'fn' ya da '}'");
            }
            let mut f = self.fn_def(Some((&head, &self_ty, &tps, &bounds)), false)?.0;
            f.public = public;
            replace_self_in_fn(&mut f, &self_ty);
            fs.push(f);
        }
        Ok(match trait_name {
            Some(trait_name) => ImplItem::Trait(ImplDef { trait_name, tparams: tps, bounds, self_ty, fns: fs, span, from_template: false }),
            None => ImplItem::Inherent(fs),
        })
    }

    fn ty(&mut self) -> Result<Type, Error> {
        if self.check(&Tok::Impl) {
            let span = self.advance().span;
            return Err(Error::new("'impl Trait' yalnızca bir parametrenin tipi olarak yazılabilir; burada bir tip parametresi kullanın (fn f<T: Trait>)", span));
        }
        if self.check(&Tok::LParen) {
            // tuple tipi: (A, B)
            let span = self.advance().span;
            let ts = self.list(Tok::RParen, |p| p.ty())?;
            return match ts.len() {
                0 => Err(Error::new("boş tuple '()' tipi yok; değer döndürmeyen fonksiyonlarda dönüş tipini yazmayın", span)),
                1 => Ok(ts.into_iter().next().unwrap()),
                n if n > MAX_TUPLE => Err(Error::new(format!("tuple en fazla {} eleman alabilir", MAX_TUPLE), span)),
                n => Ok(Type::Named(format!("__T{n}"), ts)),
            };
        }
        if self.eat(&Tok::Fn) {
            self.expect(Tok::LParen)?;
            let ps = self.list(Tok::RParen, |p| p.ty())?;
            let ret = if self.eat(&Tok::Arrow) { self.ty()? } else { Type::Void };
            return Ok(Type::Fn(ps, Box::new(ret)));
        }
        if self.eat(&Tok::LBracket) {
            let inner = self.ty()?;
            self.expect(Tok::RBracket)?;
            return Ok(Type::Array(Box::new(inner)));
        }
        let (name, _) = self.qual_ident("tip adı")?;
        if name == "dyn" && matches!(self.peek(), Tok::Ident(_)) {
            let tr = self.trait_ref("trait adı")?;
            return Ok(Type::Dyn(tr));
        }
        let args = if self.eat(&Tok::Lt) { self.list(Tok::Gt, |p| p.ty())? } else { vec![] };
        Ok(match (name.as_str(), args.is_empty()) {
            ("int", true) | ("i64", true) => Type::Int,
            (w, true) if IntW::from_name(w).is_some() => Type::IntN(IntW::from_name(w).unwrap()),
            ("float", true) => Type::Float,
            ("bool", true) => Type::Bool,
            ("str", true) => Type::Str,
            _ => Type::Named(name, args),
        })
    }

    /// Fonksiyon ya da metot. `imp`: (tip başı, self tipi, impl tip parametreleri, sınırları).
    /// `in_trait` ise gövde yerine `;` gelebilir; dönen bool gövde olup olmadığıdır.
    #[allow(clippy::type_complexity)]
    fn fn_def(
        &mut self,
        imp: Option<(&str, &Type, &[String], &[(String, Vec<String>)])>,
        in_trait: bool,
    ) -> Result<(FnDef, bool), Error> {
        self.expect(Tok::Fn)?;
        let (name, span) = self.ident("fonksiyon adı")?;
        let (mut own_tps, mut own_bounds) = self.tparams_bounded()?;
        self.expect(Tok::LParen)?;
        let mut params: Vec<Param> = vec![];
        while !self.check(&Tok::RParen) {
            let inout = self.eat(&Tok::Inout);
            let (pname, pspan) = self.ident("parametre adı")?;
            if pname == "self" {
                let Some((_, st, _, _)) = imp else {
                    return Err(Error::new("'self' yalnızca impl bloklarındaki metotlarda kullanılabilir", pspan));
                };
                if !params.is_empty() {
                    return Err(Error::new("'self' ilk parametre olmalı", pspan));
                }
                params.push(Param { name: pname, ty: st.clone(), inout, span: pspan });
            } else {
                self.expect(Tok::Colon)?;
                let ty = if self.eat(&Tok::Impl) {
                    // `x: impl A + B`: adsız bir tip parametresinin kısaltması
                    let mut bs = vec![self.trait_ref("trait adı")?];
                    while self.eat(&Tok::Plus) {
                        bs.push(self.trait_ref("trait adı")?);
                    }
                    let shown: Vec<String> = bs.iter().map(|b| self.show_trait_ref(b)).collect();
                    let base = format!("impl {}", shown.join(" + "));
                    let mut tp = base.clone();
                    let mut k = 2;
                    while own_tps.contains(&tp) {
                        tp = format!("{} #{}", base, k);
                        k += 1;
                    }
                    own_tps.push(tp.clone());
                    own_bounds.push((tp.clone(), bs));
                    Type::Named(tp, vec![])
                } else {
                    self.ty()?
                };
                params.push(Param { name: pname, ty, inout, span: pspan });
            }
            if !self.eat(&Tok::Comma) {
                break;
            }
        }
        self.expect(Tok::RParen)?;
        let ret = if self.eat(&Tok::Arrow) { self.ty()? } else { Type::Void };
        let all_tps: Vec<String> = own_tps.iter().chain(imp.map(|i| i.2).unwrap_or(&[])).cloned().collect();
        self.where_clause(&all_tps, &mut own_bounds)?;
        let (body, has_body) = if in_trait && self.eat(&Tok::Semi) { (vec![], false) } else { (self.block()?, true) };
        let (name, tparams, bounds) = match imp {
            Some((_, _, _, _)) if in_trait => (name, own_tps, own_bounds),
            Some((tn, _, itps, ibounds)) => (
                format!("{}::{}", tn, name),
                itps.iter().cloned().chain(own_tps).collect(),
                ibounds.iter().cloned().chain(own_bounds).collect(),
            ),
            None => (name, own_tps, own_bounds),
        };
        Ok((FnDef { name, tparams, bounds, params, ret, body, span, public: false }, has_body))
    }

    // ---- deyimler ----

    fn block(&mut self) -> Result<Vec<Stmt>, Error> {
        self.expect(Tok::LBrace)?;
        self.with_struct(true, |p| {
            let stmts = p.stmts_until_brace()?;
            p.advance();
            Ok(stmts)
        })
    }

    /// `let (a, b) = ifade;` (ya da `var`): tuple açma. Geçici bir değişkene ve alanlarına çevrilir:
    /// `let __tup = ifade; let a = __tup._0; let b = __tup._1;`
    fn is_let_tuple(&self) -> bool {
        matches!(self.peek(), Tok::Let | Tok::Var) && matches!(self.toks.get(self.pos + 1).map(|t| &t.tok), Some(Tok::LParen))
    }

    fn let_tuple(&mut self) -> Result<Vec<Stmt>, Error> {
        let mutable = self.advance().tok == Tok::Var;
        let pat = self.pattern()?;
        let ty = if self.eat(&Tok::Colon) { Some(self.ty()?) } else { None };
        self.expect(Tok::Eq)?;
        let value = self.expr()?;
        self.expect(Tok::Semi)?;
        let span = pat.span;
        let tmp = format!("__tup{}", TRAIT_ARG_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
        let mut out = vec![Stmt::Let { name: tmp.clone(), mutable: false, ty, value, span }];
        out.extend(tuple_leaves(&pat, &tmp, mutable)?);
        Ok(out)
    }

    fn for_stmt(&mut self) -> Result<Stmt, Error> {
        self.expect(Tok::For)?;
        // `for (i, x) in ...`: geçici değişken ve gövdenin başında açma
        let (var, span, unpack) = if self.check(&Tok::LParen) {
            let pat = self.pattern()?;
            let tmp = format!("__tup{}", TRAIT_ARG_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
            let lets = tuple_leaves(&pat, &tmp, false)?;
            (tmp, pat.span, lets)
        } else {
            let (v, s) = self.ident("döngü değişkeni")?;
            (v, s, vec![])
        };
        self.expect(Tok::In)?;
        let first = self.cond()?;
        let with_unpack = |mut body: Vec<Stmt>| {
            let mut b = unpack.clone();
            b.append(&mut body);
            b
        };
        if self.check(&Tok::DotDot) || self.check(&Tok::DotDotEq) {
            let inclusive = self.advance().tok == Tok::DotDotEq;
            let mut end = self.cond()?;
            if inclusive {
                // `a..=b` → `a..b + 1`
                let es = end.span;
                end = Expr::new(ExprKind::Binary(BinOp::Add, Box::new(end), Box::new(Expr::new(ExprKind::Int(1), es))), es);
            }
            let body = with_unpack(self.block()?);
            Ok(Stmt::ForRange { var, start: first, end, body, span })
        } else {
            let body = with_unpack(self.block()?);
            Ok(Stmt::ForEach { var, iter: first, body, span })
        }
    }

}

/// Tuple desenini, `tmp` değişkeninin alanlarına bağlanan `let` deyimlerine çevirir.
fn tuple_leaves(pat: &Pattern, tmp: &str, mutable: bool) -> Result<Vec<Stmt>, Error> {
    let span = pat.span;
    let mut out = vec![];
    {
        fn leaves(p: &Pattern, base: Expr, mutable: bool, out: &mut Vec<Stmt>) -> Result<(), Error> {
            match &p.kind {
                PatKind::Ident(n) | PatKind::Bind(n) => {
                    out.push(Stmt::Let { name: n.clone(), mutable, ty: None, value: base, span: p.span });
                    Ok(())
                }
                PatKind::Wildcard => Ok(()),
                PatKind::Tuple(subs) => {
                    for (i, s) in subs.iter().enumerate() {
                        let f = Expr::new(ExprKind::Field(Box::new(base.clone()), format!("_{i}")), s.span);
                        leaves(s, f, mutable, out)?;
                    }
                    Ok(())
                }
                _ => Err(Error::new("tuple açarken yalnızca adlar, '_' ve iç içe tuple'lar yazılabilir; diğer desenler için 'match' ya da 'let ... else' kullanın", p.span)),
            }
        }
        if !matches!(pat.kind, PatKind::Tuple(_)) {
            return Err(Error::new("burada bir tuple deseni bekleniyordu: (a, b)", span));
        }
        leaves(pat, Expr::new(ExprKind::Var(tmp.to_string()), span), mutable, &mut out)?;
    }
    Ok(out)
}

impl Parser {
    /// `}` görülene kadar deyimler (`}` tüketilmez).
    fn stmts_until_brace(&mut self) -> Result<Vec<Stmt>, Error> {
        let mut stmts = vec![];
        while !self.check(&Tok::RBrace) {
            if self.check(&Tok::Eof) {
                return self.err("'}'");
            }
            if self.is_let_tuple() {
                stmts.extend(self.let_tuple()?);
                continue;
            }
            if self.is_let_else() {
                stmts.push(self.let_else(false)?);
                return Ok(stmts);
            }
            stmts.push(self.stmt()?);
        }
        Ok(stmts)
    }

    /// Değer üreten blok: `{ deyimler... son_ifade }`. Son ifade, bloğun son `Expr` deyimi olarak saklanır.
    fn value_block(&mut self) -> Result<Vec<Stmt>, Error> {
        self.expect(Tok::LBrace)?;
        self.with_struct(true, |p| {
            let stmts = p.value_stmts()?;
            p.advance();
            Ok(stmts)
        })
    }

    /// `}` görülene kadar değer bloğunun deyimleri (`}` tüketilmez). Son ifadeden sonra `;` gerekmez.
    fn value_stmts(&mut self) -> Result<Vec<Stmt>, Error> {
        let mut stmts = vec![];
        while !self.check(&Tok::RBrace) {
            if self.check(&Tok::Eof) {
                return self.err("'}'");
            }
            if self.is_let_else() {
                stmts.push(self.let_else(true)?);
                return Ok(stmts);
            }
            if self.is_let_tuple() {
                stmts.extend(self.let_tuple()?);
                continue;
            }
            match self.peek() {
                Tok::Let | Tok::Var | Tok::While | Tok::Loop | Tok::For => stmts.push(self.stmt()?),
                Tok::If | Tok::Match => {
                    let e = self.primary()?;
                    if self.check(&Tok::RBrace) {
                        stmts.push(Stmt::Expr(e));
                    } else {
                        self.eat(&Tok::Semi);
                        stmts.push(expr_stmt(e));
                    }
                }
                _ => {
                    let s = self.simple_stmt()?;
                    if !self.eat(&Tok::Semi) && !self.check(&Tok::RBrace) {
                        return self.err("';'");
                    }
                    stmts.push(s);
                }
            }
        }
        Ok(stmts)
    }

    /// `if koşul { ... } else { ... }` ifadesi.
    fn if_expr(&mut self) -> Result<Expr, Error> {
        let span = self.expect(Tok::If)?;
        if let Some((pat, e)) = self.if_let_head()? {
            let then = self.value_block()?;
            let els = if self.eat(&Tok::Else) {
                if self.check(&Tok::If) {
                    Some(vec![Stmt::Expr(self.if_expr()?)])
                } else {
                    Some(self.value_block()?)
                }
            } else {
                None
            };
            return Ok(Expr::new(ExprKind::Match(Box::new(e), Self::if_let_arms(pat, then, els, span)), span));
        }
        let cond = self.cond()?;
        let then = self.value_block()?;
        let els = if self.eat(&Tok::Else) {
            if self.check(&Tok::If) {
                Some(vec![Stmt::Expr(self.if_expr()?)])
            } else {
                Some(self.value_block()?)
            }
        } else {
            None
        };
        Ok(Expr::new(ExprKind::If(Box::new(cond), then, els), span))
    }

    /// `match x { desen => ifade, ... }` ifadesi.
    fn match_expr(&mut self) -> Result<Expr, Error> {
        let span = self.expect(Tok::Match)?;
        let scrutinee = self.cond()?;
        self.expect(Tok::LBrace)?;
        let mut arms = vec![];
        while !self.eat(&Tok::RBrace) {
            let mut pats = vec![self.pattern()?];
            while self.eat(&Tok::Pipe) {
                pats.push(self.pattern()?);
            }
            let guard = if self.eat(&Tok::If) { Some(self.with_struct(false, |p| p.expr())?) } else { None };
            self.expect(Tok::FatArrow)?;
            let block = self.check(&Tok::LBrace);
            let body = if block {
                self.value_block()?
            } else {
                let s = self.with_struct(true, |p| p.simple_stmt())?;
                self.eat(&Tok::Semi);
                vec![s]
            };
            if !self.eat(&Tok::Comma) && !block && !self.check(&Tok::RBrace) {
                return self.err("',' ya da '}'");
            }
            arms.push(Arm { pats, guard, body });
        }
        Ok(Expr::new(ExprKind::Match(Box::new(scrutinee), arms), span))
    }

    /// `let Some(x) = ...` biçiminde desenli bir let mi?
    fn is_let_else(&self) -> bool {
        if !self.check(&Tok::Let) || self.pos + 2 >= self.toks.len() {
            return false;
        }
        matches!(self.toks[self.pos + 1].tok, Tok::LBracket)
            || matches!(self.toks[self.pos + 1].tok, Tok::Ident(_)) && matches!(self.toks[self.pos + 2].tok, Tok::LParen | Tok::ColonColon)
    }

    /// `let DESEN = ifade else { ... };` ve bloğun geri kalanı:
    /// `match ifade { DESEN => { geri kalan }, _ => { else bloğu } }` olarak çevrilir.
    fn let_else(&mut self, value: bool) -> Result<Stmt, Error> {
        let span = self.expect(Tok::Let)?;
        let pat = self.pattern()?;
        self.expect(Tok::Eq)?;
        let value_expr = self.with_struct(false, |p| p.expr())?;
        if !self.eat(&Tok::Else) {
            return Err(Error::new(
                "desenli 'let' bir 'else' bloğu ister: let Some(x) = ifade else { return ...; };",
                span,
            ));
        }
        let els_span = self.span();
        let els = self.block()?;
        self.eat(&Tok::Semi);
        let diverges = match els.last() {
            Some(Stmt::Return { .. } | Stmt::Break(_) | Stmt::Continue(_) | Stmt::BreakTo(..) | Stmt::ContinueTo(..)) => true,
            Some(Stmt::Expr(e)) => matches!(&e.kind, ExprKind::Call { callee: Callee::Name(n), .. } if n == "panic" || n == "exit"),
            _ => false,
        };
        if !diverges {
            return Err(Error::new("'let ... else' bloğu return, break, continue, panic ya da exit ile bitmeli", els_span));
        }
        let rest = if value { self.value_stmts()? } else { self.stmts_until_brace()? };
        let arms = vec![Arm { pats: vec![pat], guard: None, body: rest }, Arm { pats: vec![Pattern { kind: PatKind::Wildcard, span: els_span }], guard: None, body: els }];
        if value {
            // değer bloğunda: geri kalanın değeri match ifadesinin değeri olur
            return Ok(Stmt::Expr(Expr::new(ExprKind::Match(Box::new(value_expr), arms), span)));
        }
        Ok(Stmt::Match { scrutinee: value_expr, arms, span })
    }

    fn stmt(&mut self) -> Result<Stmt, Error> {
        match self.peek().clone() {
            Tok::Label(label) => {
                let span = self.advance().span;
                self.expect(Tok::Colon)?;
                if !matches!(self.peek(), Tok::While | Tok::Loop | Tok::For) {
                    return Err(Error::new(format!("döngü etiketi ('{}:) yalnızca while, loop ve for döngülerine verilebilir", label), span));
                }
                let body = self.stmt()?;
                Ok(Stmt::Labeled { label, body: Box::new(body), span })
            }
            Tok::Let | Tok::Var => {
                let mutable = self.advance().tok == Tok::Var;
                let (name, span) = self.ident("değişken adı")?;
                let ty = if self.eat(&Tok::Colon) { Some(self.ty()?) } else { None };
                self.expect(Tok::Eq)?;
                let value = self.expr()?;
                self.expect(Tok::Semi)?;
                Ok(Stmt::Let { name, mutable, ty, value, span })
            }
            Tok::If => self.if_stmt(),
            Tok::While => {
                let span = self.advance().span;
                if let Some((pat, e)) = self.if_let_head()? {
                    // `while let` → `while true { match ifade { DESEN => { ... }, _ => { break; } } }`
                    let body = self.block()?;
                    let arms = Self::if_let_arms(pat, body, Some(vec![Stmt::Break(span)]), span);
                    let m = Stmt::Match { scrutinee: e, arms, span };
                    return Ok(Stmt::While { cond: Expr::new(ExprKind::Bool(true), span), body: vec![m] });
                }
                let cond = self.cond()?;
                let body = self.block()?;
                Ok(Stmt::While { cond, body })
            }
            Tok::Loop => {
                let span = self.advance().span;
                let body = self.block()?;
                Ok(Stmt::While { cond: Expr::new(ExprKind::Bool(true), span), body })
            }
            Tok::For => self.for_stmt(),
            Tok::Match => self.match_stmt(),
            _ => {
                let s = self.simple_stmt()?;
                // bloğun son deyiminden sonra ';' isteğe bağlıdır: `if a { print(1) }`
                if !self.check(&Tok::RBrace) {
                    self.expect(Tok::Semi)?;
                }
                Ok(s)
            }
        }
    }

    /// Noktalı virgülü olmayan basit deyim (match kollarında da kullanılır).
    fn simple_stmt(&mut self) -> Result<Stmt, Error> {
        let span = self.span();
        match self.peek().clone() {
            Tok::Return => {
                self.advance();
                let value = if matches!(self.peek(), Tok::Semi | Tok::Comma | Tok::RBrace) { None } else { Some(self.expr()?) };
                Ok(Stmt::Return { value, span })
            }
            Tok::Break => {
                self.advance();
                if let Tok::Label(l) = self.peek().clone() {
                    self.advance();
                    return Ok(Stmt::BreakTo(l, span));
                }
                Ok(Stmt::Break(span))
            }
            Tok::Continue => {
                self.advance();
                if let Tok::Label(l) = self.peek().clone() {
                    self.advance();
                    return Ok(Stmt::ContinueTo(l, span));
                }
                Ok(Stmt::Continue(span))
            }
            _ => {
                let e = self.expr()?;
                let op = match self.peek() {
                    Tok::Eq => Some(None),
                    Tok::PlusEq => Some(Some(BinOp::Add)),
                    Tok::MinusEq => Some(Some(BinOp::Sub)),
                    Tok::StarEq => Some(Some(BinOp::Mul)),
                    Tok::SlashEq => Some(Some(BinOp::Div)),
                    Tok::PercentEq => Some(Some(BinOp::Mod)),
                    Tok::AmpEq => Some(Some(BinOp::BitAnd)),
                    Tok::PipeEq => Some(Some(BinOp::BitOr)),
                    Tok::CaretEq => Some(Some(BinOp::BitXor)),
                    _ => None,
                };
                if let Some(op) = op {
                    let span = self.advance().span;
                    let value = self.expr()?;
                    Ok(Stmt::Assign { target: e, op, value, span })
                } else {
                    Ok(Stmt::Expr(e))
                }
            }
        }
    }

    /// Struct değişmezinin alanları (`{` okunduktan sonra): `ad: ifade`, kısa yazım `ad`
    /// (`ad: ad`) ve sonda güncelleme tabanı `..ifade` (`".."` adlı alan olarak saklanır).
    fn struct_fields(&mut self) -> Result<Vec<(String, Expr, Span)>, Error> {
        let fields = self.with_struct(true, |p| {
            p.list(Tok::RBrace, |p| {
                if p.check(&Tok::DotDot) {
                    let s = p.advance().span;
                    let e = p.expr()?;
                    return Ok(("..".to_string(), e, s));
                }
                let (fname, fspan) = p.ident("alan adı")?;
                if matches!(p.peek(), Tok::Comma | Tok::RBrace) {
                    return Ok((fname.clone(), Expr::new(ExprKind::Var(fname), fspan), fspan));
                }
                p.expect(Tok::Colon)?;
                let e = p.expr()?;
                Ok((fname, e, fspan))
            })
        })?;
        if let Some(i) = fields.iter().position(|f| f.0 == "..") {
            if i + 1 != fields.len() {
                return Err(Error::new("'..taban' struct değişmezinin son öğesi olmalı", fields[i].2));
            }
        }
        Ok(fields)
    }

    fn cond(&mut self) -> Result<Expr, Error> {
        self.with_struct(false, |p| p.expr())
    }

    /// `if let DESEN = ifade` başlığı (varsa): desen ve ifade.
    fn if_let_head(&mut self) -> Result<Option<(Pattern, Expr)>, Error> {
        if !self.eat(&Tok::Let) {
            return Ok(None);
        }
        let pat = self.pattern()?;
        self.expect(Tok::Eq)?;
        let e = self.with_struct(false, |p| p.expr())?;
        Ok(Some((pat, e)))
    }

    /// `if let` → `match ifade { DESEN => { ... }, _ => { else } }`
    fn if_let_arms(pat: Pattern, then: Vec<Stmt>, els: Option<Vec<Stmt>>, span: Span) -> Vec<Arm> {
        vec![Arm { pats: vec![pat], guard: None, body: then }, Arm { pats: vec![Pattern { kind: PatKind::Wildcard, span }], guard: None, body: els.unwrap_or_default() }]
    }

    fn if_stmt(&mut self) -> Result<Stmt, Error> {
        let span = self.expect(Tok::If)?;
        if let Some((pat, e)) = self.if_let_head()? {
            let then = self.block()?;
            let els = if self.eat(&Tok::Else) {
                if self.check(&Tok::If) {
                    Some(vec![self.if_stmt()?])
                } else {
                    Some(self.block()?)
                }
            } else {
                None
            };
            return Ok(Stmt::Match { scrutinee: e, arms: Self::if_let_arms(pat, then, els, span), span });
        }
        let cond = self.cond()?;
        let then = self.block()?;
        let els = if self.eat(&Tok::Else) {
            if self.check(&Tok::If) {
                Some(vec![self.if_stmt()?])
            } else {
                Some(self.block()?)
            }
        } else {
            None
        };
        Ok(Stmt::If { cond, then, els })
    }

    fn match_stmt(&mut self) -> Result<Stmt, Error> {
        let span = self.expect(Tok::Match)?;
        let scrutinee = self.cond()?;
        self.expect(Tok::LBrace)?;
        let mut arms = vec![];
        while !self.eat(&Tok::RBrace) {
            let mut pats = vec![self.pattern()?];
            while self.eat(&Tok::Pipe) {
                pats.push(self.pattern()?);
            }
            let guard = if self.eat(&Tok::If) { Some(self.with_struct(false, |p| p.expr())?) } else { None };
            self.expect(Tok::FatArrow)?;
            let body = if self.check(&Tok::LBrace) {
                self.block()?
            } else {
                let s = self.with_struct(true, |p| p.simple_stmt())?;
                self.eat(&Tok::Semi);
                vec![s]
            };
            self.eat(&Tok::Comma);
            arms.push(Arm { pats, guard, body });
        }
        Ok(Stmt::Match { scrutinee, arms, span })
    }

    /// Desendeki tamsayı (eksi işaretli olabilir).
    fn pat_int(&mut self) -> Result<i64, Error> {
        let neg = self.eat(&Tok::Minus);
        match self.peek().clone() {
            Tok::Int(n) => {
                self.advance();
                Ok(if neg { -n } else { n })
            }
            _ => self.err("sayı"),
        }
    }

    fn pattern(&mut self) -> Result<Pattern, Error> {
        let span = self.span();
        let kind = match self.peek().clone() {
            Tok::LParen => {
                self.advance();
                let subs = self.list(Tok::RParen, |p| p.pattern())?;
                match subs.len() {
                    0 => return Err(Error::new("boş tuple deseni '()' yok", span)),
                    1 => return Ok(subs.into_iter().next().unwrap()),
                    n if n > MAX_TUPLE => return Err(Error::new(format!("tuple en fazla {} eleman alabilir", MAX_TUPLE), span)),
                    _ => PatKind::Tuple(subs),
                }
            }
            Tok::LBracket => {
                self.advance();
                let (mut pre, mut post, mut rest) = (vec![], vec![], None);
                while !self.eat(&Tok::RBracket) {
                    let sp = self.span();
                    if self.eat(&Tok::DotDot) {
                        if rest.is_some() {
                            return Err(Error::new("bir dizi deseninde en fazla bir '..' olabilir", sp));
                        }
                        rest = Some(match self.peek().clone() {
                            Tok::Ident(n) if n != "_" => {
                                self.advance();
                                Some(n)
                            }
                            _ => None,
                        });
                    } else if rest.is_some() {
                        post.push(self.pattern()?);
                    } else {
                        pre.push(self.pattern()?);
                    }
                    if !self.eat(&Tok::Comma) {
                        self.expect(Tok::RBracket)?;
                        break;
                    }
                }
                PatKind::Slice { pre, rest, post }
            }
            Tok::Int(_) | Tok::Minus => {
                let lo = self.pat_int()?;
                let inclusive = if self.eat(&Tok::DotDotEq) {
                    true
                } else if self.eat(&Tok::DotDot) {
                    false
                } else {
                    return Ok(Pattern { kind: PatKind::Int(lo), span });
                };
                let hi = self.pat_int()?;
                let hi = if inclusive { hi } else { hi - 1 };
                if hi < lo {
                    return Err(Error::new("aralık deseni boş; alt sınır üst sınırdan büyük olamaz", span));
                }
                PatKind::Range(lo, hi)
            }
            Tok::Str(s) => {
                self.advance();
                PatKind::Str(s)
            }
            Tok::True => {
                self.advance();
                PatKind::Bool(true)
            }
            Tok::False => {
                self.advance();
                PatKind::Bool(false)
            }
            Tok::Ident(n) => {
                self.advance();
                if n == "_" {
                    PatKind::Wildcard
                } else {
                    let (enum_name, name) = if self.eat(&Tok::ColonColon) {
                        let (rest, _) = self.qual_ident("varyant adı")?;
                        let full = format!("{n}::{rest}");
                        let (e, v) = full.rsplit_once("::").unwrap();
                        (Some(e.to_string()), v.to_string())
                    } else {
                        (None, n)
                    };
                    if self.eat(&Tok::LParen) {
                        let subs = self.list(Tok::RParen, |p| p.pattern())?;
                        PatKind::Variant { enum_name, name, subs, idx: 0 }
                    } else if enum_name.is_some() {
                        PatKind::Variant { enum_name, name, subs: vec![], idx: 0 }
                    } else {
                        PatKind::Ident(name)
                    }
                }
            }
            _ => return self.err("desen"),
        };
        Ok(Pattern { kind, span })
    }

    // ---- ifadeler ----

    fn expr(&mut self) -> Result<Expr, Error> {
        self.binary(1)
    }

    fn binop(t: &Tok) -> Option<(BinOp, u8)> {
        Some(match t {
            Tok::OrOr => (BinOp::Or, 1),
            Tok::AndAnd => (BinOp::And, 2),
            Tok::EqEq => (BinOp::Eq, 3),
            Tok::Ne => (BinOp::Ne, 3),
            Tok::Lt => (BinOp::Lt, 4),
            Tok::Le => (BinOp::Le, 4),
            Tok::Gt => (BinOp::Gt, 4),
            Tok::Ge => (BinOp::Ge, 4),
            Tok::Pipe => (BinOp::BitOr, 5),
            Tok::Caret => (BinOp::BitXor, 6),
            Tok::Amp => (BinOp::BitAnd, 7),
            Tok::Plus => (BinOp::Add, 9),
            Tok::Minus => (BinOp::Sub, 9),
            Tok::Star => (BinOp::Mul, 10),
            Tok::Slash => (BinOp::Div, 10),
            Tok::Percent => (BinOp::Mod, 10),
            _ => return None,
        })
    }

    /// Sıradaki ikili işleç ve kaç belirteç tuttuğu. `<<` ve `>>` iki bitişik `<`/`>` olarak
    /// okunur (`Option<Option<int>>` yazımı bozulmasın diye ayrı belirteç değildirler).
    fn peek_binop(&self) -> Option<(BinOp, u8, usize)> {
        let t = self.peek();
        if matches!(t, Tok::Lt | Tok::Gt) {
            if let Some(n) = self.toks.get(self.pos + 1) {
                let s = self.span();
                if n.tok == *t && n.span.line == s.line && n.span.col == s.col + 1 {
                    return Some((if *t == Tok::Lt { BinOp::Shl } else { BinOp::Shr }, 8, 2));
                }
            }
        }
        Self::binop(t).map(|(o, p)| (o, p, 1))
    }

    /// Öncelik tırmanma (precedence climbing); tüm işleçler sola bağlıdır.
    fn binary(&mut self, min_prec: u8) -> Result<Expr, Error> {
        let mut lhs = self.unary()?;
        while let Some((op, prec, n)) = self.peek_binop() {
            if prec < min_prec {
                break;
            }
            let span = self.advance().span;
            if n == 2 {
                self.advance();
            }
            let rhs = self.binary(prec + 1)?;
            lhs = Expr::new(ExprKind::Binary(op, Box::new(lhs), Box::new(rhs)), span);
        }
        Ok(lhs)
    }

    fn unary(&mut self) -> Result<Expr, Error> {
        let span = self.span();
        let op = match self.peek() {
            Tok::Minus => UnOp::Neg,
            Tok::Not => UnOp::Not,
            _ => return self.postfix(),
        };
        self.advance();
        let inner = self.unary()?;
        Ok(Expr::new(ExprKind::Unary(op, Box::new(inner)), span))
    }

    fn call_args(&mut self) -> Result<Vec<Arg>, Error> {
        self.expect(Tok::LParen)?;
        self.with_struct(true, |p| {
            p.list(Tok::RParen, |p| {
                let span = p.span();
                let inout = p.eat(&Tok::Amp);
                let expr = p.expr()?;
                Ok(Arg { inout, expr, span })
            })
        })
    }

    fn postfix(&mut self) -> Result<Expr, Error> {
        let mut e = self.primary()?;
        loop {
            if self.eat(&Tok::Dot) {
                if let Tok::Int(k) = self.peek().clone() {
                    // tuple alanı: t.0
                    let span = self.advance().span;
                    e = Expr::new(ExprKind::Field(Box::new(e), format!("_{k}")), span);
                    continue;
                }
                let (name, span) = self.ident("alan ya da metot adı")?;
                if self.check(&Tok::LParen) {
                    let args = self.call_args()?;
                    e = Expr::new(ExprKind::Call { callee: Callee::Method(Box::new(e), name), args, parens: true }, span);
                } else {
                    e = Expr::new(ExprKind::Field(Box::new(e), name), span);
                }
            } else if self.check(&Tok::LBracket) {
                let span = self.advance().span;
                let idx = self.with_struct(true, |p| p.expr())?;
                self.expect(Tok::RBracket)?;
                e = Expr::new(ExprKind::Index(Box::new(e), Box::new(idx)), span);
            } else if self.check(&Tok::Question) {
                let span = self.advance().span;
                e = Expr::new(ExprKind::Try(Box::new(e)), span);
            } else if self.check(&Tok::LParen) {
                // fonksiyon değeri döndüren bir ifadenin çağrılması: make()(1), (f)(2), xs[0](3)
                let span = self.span();
                let args = self.call_args()?;
                e = Expr::new(ExprKind::Call { callee: Callee::Value(Box::new(e)), args, parens: true }, span);
            } else {
                break;
            }
        }
        Ok(e)
    }

    /// `fn(x: int, y) -> int => ifade` ya da `fn(x) { ... }`
    fn lambda(&mut self) -> Result<Expr, Error> {
        let span = self.expect(Tok::Fn)?;
        if !self.check(&Tok::LParen) {
            return Err(Error::new(
                "iç içe adlı fonksiyon tanımlanamaz; kapanış için 'fn(x) => ...' yazın",
                self.span(),
            ));
        }
        self.expect(Tok::LParen)?;
        let params = self.list(Tok::RParen, |p| {
            if p.check(&Tok::Inout) {
                return Err(Error::new("kapanış parametreleri 'inout' olamaz", p.span()));
            }
            let (name, pspan) = p.ident("parametre adı")?;
            let ty = if p.eat(&Tok::Colon) { Some(p.ty()?) } else { None };
            Ok((name, ty, pspan))
        })?;
        let ret = if self.eat(&Tok::Arrow) { Some(self.ty()?) } else { None };
        let mut tail = false;
        let (body, expr_body) = if self.eat(&Tok::FatArrow) {
            let e = self.with_struct(true, |p| p.expr())?;
            (vec![Stmt::Expr(e)], true)
        } else if self.check(&Tok::LBrace) {
            let body = self.block()?;
            // `}`'den önceki belirteç `;` değilse son ifade kapanışın değeridir.
            tail = matches!(body.last(), Some(Stmt::Expr(_)))
                && self.pos >= 2
                && self.toks[self.pos - 2].tok != Tok::Semi;
            (body, false)
        } else {
            return self.err("'=>' ya da '{'");
        };
        let lam = Lambda {
            params,
            ret,
            body,
            expr_body,
            tail,
            captures: vec![],
            param_tys: vec![],
            ret_ty: Type::Unknown,
        };
        Ok(Expr::new(ExprKind::Lambda(Box::new(lam)), span))
    }

    fn primary(&mut self) -> Result<Expr, Error> {
        let span = self.span();
        let kind = match self.peek().clone() {
            Tok::Int(n) => {
                self.advance();
                ExprKind::Int(n)
            }
            Tok::UInt(n) => {
                self.advance();
                ExprKind::UInt(n)
            }
            Tok::Float(f) => {
                self.advance();
                ExprKind::Float(f)
            }
            Tok::Str(s) => {
                self.advance();
                interp(s, span)?
            }
            Tok::True | Tok::False => ExprKind::Bool(self.advance().tok == Tok::True),
            Tok::Fn => return self.lambda(),
            Tok::If => return self.if_expr(),
            Tok::Match => return self.match_expr(),
            Tok::LBrace => {
                // blok ifadesi `{ deyimler...; değer }`: tek, her şeyi kapsayan kollu bir match olarak temsil edilir
                let body = self.value_block()?;
                let arm = Arm { pats: vec![Pattern { kind: PatKind::Wildcard, span }], guard: None, body };
                ExprKind::Match(Box::new(Expr::new(ExprKind::Bool(true), span)), vec![arm])
            }
            Tok::LParen => {
                self.advance();
                let e = self.with_struct(true, |p| p.expr())?;
                if !self.eat(&Tok::Comma) {
                    self.expect(Tok::RParen)?;
                    return Ok(e);
                }
                // tuple: (a, b, ...)
                let mut items = vec![e];
                let rest = self.with_struct(true, |p| p.list(Tok::RParen, |p| p.expr()))?;
                items.extend(rest);
                if items.len() > MAX_TUPLE {
                    return Err(Error::new(format!("tuple en fazla {} eleman alabilir", MAX_TUPLE), span));
                }
                let n = items.len();
                let fields = items.into_iter().enumerate().map(|(i, x)| (format!("_{i}"), x, span)).collect();
                ExprKind::StructLit(format!("__T{n}"), fields)
            }
            Tok::LBracket => {
                self.advance();
                let items = self.with_struct(true, |p| p.list(Tok::RBracket, |p| p.expr()))?;
                ExprKind::ArrayLit(items)
            }
            Tok::Ident(name) => {
                self.advance();
                if self.eat(&Tok::ColonColon) {
                    let (rest, _) = self.qual_ident("metot ya da varyant adı")?;
                    let full = format!("{name}::{rest}");
                    let (name, m) = full.rsplit_once("::").map(|(a, b)| (a.to_string(), b.to_string())).unwrap();
                    if self.check(&Tok::LBrace) && !self.no_struct && m.chars().next().is_some_and(|c| c.is_uppercase()) {
                        // modüldeki bir struct: `geo::Nokta { x: 1 }`
                        self.advance();
                        let fields = self.struct_fields()?;
                        return Ok(Expr::new(ExprKind::StructLit(full, fields), span));
                    }
                    if self.check(&Tok::LParen) {
                        let args = self.call_args()?;
                        ExprKind::Call { callee: Callee::Path(name, m), args, parens: true }
                    } else {
                        ExprKind::Call { callee: Callee::Path(name, m), args: vec![], parens: false }
                    }
                } else if self.check(&Tok::LParen) {
                    let args = self.call_args()?;
                    ExprKind::Call { callee: Callee::Name(name), args, parens: true }
                } else if self.check(&Tok::LBrace) && !self.no_struct {
                    self.advance();
                    let fields = self.struct_fields()?;
                    ExprKind::StructLit(name, fields)
                } else {
                    ExprKind::Var(name)
                }
            }
            _ => return self.err("ifade"),
        };
        Ok(Expr::new(kind, span))
    }
}

/// Deyim yerinde kullanılan bir `if`/`match` ifadesini deyime çevirir.
fn expr_stmt(e: Expr) -> Stmt {
    let span = e.span;
    match e.kind {
        ExprKind::If(c, then, els) => Stmt::If { cond: *c, then, els },
        ExprKind::Match(x, arms) => Stmt::Match { scrutinee: *x, arms, span },
        kind => Stmt::Expr(Expr::new(kind, span)),
    }
}

/// `"merhaba {ad}"` biçimindeki metni parçalara ayırır. `{{` ve `}}` düz süslü paranteze dönüşür.
fn interp(s: String, span: Span) -> Result<ExprKind, Error> {
    if !s.contains('{') && !s.contains('}') {
        return Ok(ExprKind::Str(s));
    }
    let chars: Vec<char> = s.chars().collect();
    let mut parts = vec![];
    let mut lit = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '{' && chars.get(i + 1) == Some(&'{') {
            lit.push('{');
            i += 2;
        } else if c == '}' && chars.get(i + 1) == Some(&'}') {
            lit.push('}');
            i += 2;
        } else if c == '}' {
            return Err(Error::new("metinde eşleşmeyen '}' (düz '}' için '}}' yazın)", span));
        } else if c == '{' {
            let start = i + 1;
            let mut depth = 1;
            let mut j = start;
            while j < chars.len() {
                match chars[j] {
                    '\\' => j += 1,
                    '"' => {
                        // ifade içindeki metin: kapanış tırnağına atla
                        j += 1;
                        while j < chars.len() && chars[j] != '"' {
                            if chars[j] == '\\' {
                                j += 1;
                            }
                            j += 1;
                        }
                    }
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            if j >= chars.len() {
                return Err(Error::new("metinde kapanmamış '{' (düz '{' için '{{' yazın)", span));
            }
            let mut inner: String = chars[start..j].iter().collect();
            let mut spec = None;
            if let Some(k) = spec_colon(&inner) {
                let text: String = inner[k + 1..].to_string();
                spec = Some(parse_spec(&text).ok_or_else(|| {
                    Error::new(
                        format!("geçersiz biçim belirteci ':{}' (örnekler: {{x:.2}}, {{n:5}}, {{s:<10}}, {{n:08}}, {{n:x}}, {{s:*^9}})", text),
                        span,
                    )
                })?);
                inner.truncate(k);
            }
            let sub_span = Span { col: span.col + 1 + start, ..span };
            let hint = |e: Error| Error::new(format!("{} (metindeki '{{...}}' bir ifade olarak okunur; düz '{{' için '{{{{' yazın)", e.msg), e.span);
            let toks = lex_from(&inner, sub_span).map_err(hint)?;
            let mut p = Parser::new(toks);
            let e = p.expr().map_err(hint)?;
            if !p.check(&Tok::Eof) {
                return p.err::<()>("metin içindeki ifadenin sonu ('}')").map_err(hint).map(|_| unreachable!());
            }
            if !lit.is_empty() {
                parts.push(Part::Lit(std::mem::take(&mut lit)));
            }
            parts.push(match spec {
                Some(sp) => Part::Fmt(e, sp),
                None => Part::Expr(e),
            });
            i = j + 1;
        } else {
            lit.push(c);
            i += 1;
        }
    }
    if !lit.is_empty() {
        parts.push(Part::Lit(lit));
    }
    Ok(ExprKind::Interp(parts))
}

/// Metin içi ifadede biçim belirtecini ayıran ':' (en dış düzeyde, '::' değil, sondaki).
fn spec_colon(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let mut depth = 0i32;
    let mut found = None;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b':' if depth == 0 => {
                if b.get(i + 1) == Some(&b':') {
                    i += 1;
                } else if i == 0 || b[i - 1] != b':' {
                    found = Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    found
}

/// `[[dolgu]hiza][+][0][genişlik][.hassasiyet][tür]`
fn parse_spec(text: &str) -> Option<FmtSpec> {
    let c: Vec<char> = text.chars().collect();
    let mut sp = FmtSpec { text: text.to_string(), ..Default::default() };
    let mut i = 0;
    let is_align = |ch: char| matches!(ch, '<' | '>' | '^');
    if c.len() >= 2 && is_align(c[1]) {
        sp.fill = Some(c[0]);
        sp.align = Some(c[1]);
        i = 2;
    } else if !c.is_empty() && is_align(c[0]) {
        sp.align = Some(c[0]);
        i = 1;
    }
    if c.get(i) == Some(&'+') {
        sp.plus = true;
        i += 1;
    }
    if c.get(i) == Some(&'0') {
        sp.zero = true;
        i += 1;
    }
    let mut w = String::new();
    while i < c.len() && c[i].is_ascii_digit() {
        w.push(c[i]);
        i += 1;
    }
    if !w.is_empty() {
        sp.width = w.parse().ok().filter(|&n: &usize| n <= 1000)?;
    }
    if c.get(i) == Some(&'.') {
        i += 1;
        let mut p = String::new();
        while i < c.len() && c[i].is_ascii_digit() {
            p.push(c[i]);
            i += 1;
        }
        sp.prec = Some(p.parse().ok()?);
    }
    if let Some(&k) = c.get(i) {
        if !matches!(k, 'x' | 'X' | 'b' | 'o') {
            return None;
        }
        sp.kind = Some(k);
        i += 1;
    }
    (i == c.len()).then_some(sp)
}
