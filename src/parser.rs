//! Özyinelemeli iniş (recursive descent) ayrıştırıcı.

use crate::ast::*;
use crate::error::{Error, Span};
use crate::lexer::{lex_from, Tok, Token};

pub struct Parsed {
    pub prog: Program,
    pub imports: Vec<(String, Span)>,
}

pub fn parse(toks: Vec<Token>) -> Result<Parsed, Error> {
    Parser::new(toks).items()
}

struct Parser {
    toks: Vec<Token>,
    pos: usize,
    /// `if x { ... }` içinde `x { ... }` struct değeri sanılmasın diye.
    no_struct: bool,
}

impl Parser {
    fn new(toks: Vec<Token>) -> Self {
        Parser { toks, pos: 0, no_struct: false }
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
            match self.peek().clone() {
                Tok::Eof => break,
                Tok::Import => {
                    let sp = self.advance().span;
                    let Tok::Str(path) = self.peek().clone() else { return self.err("dosya yolu (metin)") };
                    self.advance();
                    self.expect(Tok::Semi)?;
                    imports.push((path, sp));
                }
                Tok::Const => {
                    self.advance();
                    let (name, span) = self.ident("sabit adı")?;
                    self.expect(Tok::Colon)?;
                    let ty = self.ty()?;
                    self.expect(Tok::Eq)?;
                    let value = self.expr()?;
                    self.expect(Tok::Semi)?;
                    prog.consts.push(ConstDef { name, ty, value, span });
                }
                Tok::Struct => prog.structs.push(self.struct_def()?),
                Tok::Enum => prog.enums.push(self.enum_def()?),
                Tok::Impl => {
                    let fs = self.impl_block()?;
                    prog.fns.extend(fs);
                }
                Tok::Fn => prog.fns.push(self.fn_def(None)?),
                _ => return self.err("'fn', 'struct', 'enum', 'impl', 'const' ya da 'import'"),
            }
        }
        Ok(Parsed { prog, imports })
    }

    fn tparams(&mut self) -> Result<Vec<String>, Error> {
        if !self.eat(&Tok::Lt) {
            return Ok(vec![]);
        }
        self.list(Tok::Gt, |p| Ok(p.ident("tip parametresi")?.0))
    }

    fn struct_def(&mut self) -> Result<StructDef, Error> {
        self.expect(Tok::Struct)?;
        let (name, span) = self.ident("struct adı")?;
        let tparams = self.tparams()?;
        self.expect(Tok::LBrace)?;
        let fields = self.list(Tok::RBrace, |p| {
            let (fname, fspan) = p.ident("alan adı")?;
            p.expect(Tok::Colon)?;
            let ty = p.ty()?;
            Ok(Field { name: fname, ty, span: fspan })
        })?;
        Ok(StructDef { name, tparams, fields, span })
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
        Ok(EnumDef { name, tparams, variants, span })
    }

    fn impl_block(&mut self) -> Result<Vec<FnDef>, Error> {
        self.expect(Tok::Impl)?;
        let tps = self.tparams()?;
        let (tname, _) = self.ident("tip adı")?;
        let targs = if self.eat(&Tok::Lt) { self.list(Tok::Gt, |p| p.ty())? } else { vec![] };
        let self_ty = Type::Named(tname.clone(), targs);
        self.expect(Tok::LBrace)?;
        let mut fs = vec![];
        while !self.eat(&Tok::RBrace) {
            if !self.check(&Tok::Fn) {
                return self.err("'fn' ya da '}'");
            }
            fs.push(self.fn_def(Some((&tname, &self_ty, &tps)))?);
        }
        Ok(fs)
    }

    fn ty(&mut self) -> Result<Type, Error> {
        if self.eat(&Tok::LBracket) {
            let inner = self.ty()?;
            self.expect(Tok::RBracket)?;
            return Ok(Type::Array(Box::new(inner)));
        }
        let (name, _) = self.ident("tip adı")?;
        let args = if self.eat(&Tok::Lt) { self.list(Tok::Gt, |p| p.ty())? } else { vec![] };
        Ok(match (name.as_str(), args.is_empty()) {
            ("int", true) => Type::Int,
            ("float", true) => Type::Float,
            ("bool", true) => Type::Bool,
            ("str", true) => Type::Str,
            _ => Type::Named(name, args),
        })
    }

    fn fn_def(&mut self, imp: Option<(&str, &Type, &[String])>) -> Result<FnDef, Error> {
        self.expect(Tok::Fn)?;
        let (name, span) = self.ident("fonksiyon adı")?;
        let own_tps = self.tparams()?;
        self.expect(Tok::LParen)?;
        let mut params: Vec<Param> = vec![];
        while !self.check(&Tok::RParen) {
            let inout = self.eat(&Tok::Inout);
            let (pname, pspan) = self.ident("parametre adı")?;
            if pname == "self" {
                let Some((_, st, _)) = imp else {
                    return Err(Error::new("'self' yalnızca impl bloklarındaki metotlarda kullanılabilir", pspan));
                };
                if !params.is_empty() {
                    return Err(Error::new("'self' ilk parametre olmalı", pspan));
                }
                params.push(Param { name: pname, ty: st.clone(), inout, span: pspan });
            } else {
                self.expect(Tok::Colon)?;
                let ty = self.ty()?;
                params.push(Param { name: pname, ty, inout, span: pspan });
            }
            if !self.eat(&Tok::Comma) {
                break;
            }
        }
        self.expect(Tok::RParen)?;
        let ret = if self.eat(&Tok::Arrow) { self.ty()? } else { Type::Void };
        let body = self.block()?;
        let (name, tparams) = match imp {
            Some((tn, _, itps)) => (format!("{}::{}", tn, name), itps.iter().cloned().chain(own_tps).collect()),
            None => (name, own_tps),
        };
        Ok(FnDef { name, tparams, params, ret, body, span })
    }

    // ---- deyimler ----

    fn block(&mut self) -> Result<Vec<Stmt>, Error> {
        self.expect(Tok::LBrace)?;
        self.with_struct(true, |p| {
            let mut stmts = vec![];
            while !p.check(&Tok::RBrace) {
                if p.check(&Tok::Eof) {
                    return p.err("'}'");
                }
                stmts.push(p.stmt()?);
            }
            p.advance();
            Ok(stmts)
        })
    }

    fn stmt(&mut self) -> Result<Stmt, Error> {
        match self.peek().clone() {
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
                self.advance();
                let cond = self.cond()?;
                let body = self.block()?;
                Ok(Stmt::While { cond, body })
            }
            Tok::For => self.for_stmt(),
            Tok::Match => self.match_stmt(),
            _ => {
                let s = self.simple_stmt()?;
                self.expect(Tok::Semi)?;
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
                Ok(Stmt::Break(span))
            }
            Tok::Continue => {
                self.advance();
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

    fn cond(&mut self) -> Result<Expr, Error> {
        self.with_struct(false, |p| p.expr())
    }

    fn if_stmt(&mut self) -> Result<Stmt, Error> {
        self.expect(Tok::If)?;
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

    fn for_stmt(&mut self) -> Result<Stmt, Error> {
        self.expect(Tok::For)?;
        let (var, span) = self.ident("döngü değişkeni")?;
        self.expect(Tok::In)?;
        let first = self.cond()?;
        if self.eat(&Tok::DotDot) {
            let end = self.cond()?;
            let body = self.block()?;
            Ok(Stmt::ForRange { var, start: first, end, body, span })
        } else {
            let body = self.block()?;
            Ok(Stmt::ForEach { var, iter: first, body, span })
        }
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
            self.expect(Tok::FatArrow)?;
            let body = if self.check(&Tok::LBrace) {
                self.block()?
            } else {
                let s = self.with_struct(true, |p| p.simple_stmt())?;
                self.eat(&Tok::Semi);
                vec![s]
            };
            self.eat(&Tok::Comma);
            arms.push(Arm { pats, body });
        }
        Ok(Stmt::Match { scrutinee, arms, span })
    }

    fn pattern(&mut self) -> Result<Pattern, Error> {
        let span = self.span();
        let kind = match self.peek().clone() {
            Tok::Int(n) => {
                self.advance();
                PatKind::Int(n)
            }
            Tok::Minus => {
                self.advance();
                match self.peek().clone() {
                    Tok::Int(n) => {
                        self.advance();
                        PatKind::Int(-n)
                    }
                    _ => return self.err("sayı"),
                }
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
                        (Some(n), self.ident("varyant adı")?.0)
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
            Tok::Plus => (BinOp::Add, 5),
            Tok::Minus => (BinOp::Sub, 5),
            Tok::Star => (BinOp::Mul, 6),
            Tok::Slash => (BinOp::Div, 6),
            Tok::Percent => (BinOp::Mod, 6),
            _ => return None,
        })
    }

    /// Öncelik tırmanma (precedence climbing); tüm işleçler sola bağlıdır.
    fn binary(&mut self, min_prec: u8) -> Result<Expr, Error> {
        let mut lhs = self.unary()?;
        while let Some((op, prec)) = Self::binop(self.peek()) {
            if prec < min_prec {
                break;
            }
            let span = self.advance().span;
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
            } else {
                break;
            }
        }
        Ok(e)
    }

    fn primary(&mut self) -> Result<Expr, Error> {
        let span = self.span();
        let kind = match self.peek().clone() {
            Tok::Int(n) => {
                self.advance();
                ExprKind::Int(n)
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
            Tok::LParen => {
                self.advance();
                let e = self.with_struct(true, |p| p.expr())?;
                self.expect(Tok::RParen)?;
                return Ok(e);
            }
            Tok::LBracket => {
                self.advance();
                let items = self.with_struct(true, |p| p.list(Tok::RBracket, |p| p.expr()))?;
                ExprKind::ArrayLit(items)
            }
            Tok::Ident(name) => {
                self.advance();
                if self.eat(&Tok::ColonColon) {
                    let (m, _) = self.ident("metot ya da varyant adı")?;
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
                    let fields = self.with_struct(true, |p| {
                        p.list(Tok::RBrace, |p| {
                            let (fname, fspan) = p.ident("alan adı")?;
                            p.expect(Tok::Colon)?;
                            let e = p.expr()?;
                            Ok((fname, e, fspan))
                        })
                    })?;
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
            let inner: String = chars[start..j].iter().collect();
            let sub_span = Span { col: span.col + 1 + start, ..span };
            let toks = lex_from(&inner, sub_span)?;
            let mut p = Parser::new(toks);
            let e = p.expr()?;
            if !p.check(&Tok::Eof) {
                return p.err("metin içindeki ifadenin sonu ('}')");
            }
            if !lit.is_empty() {
                parts.push(Part::Lit(std::mem::take(&mut lit)));
            }
            parts.push(Part::Expr(e));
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
