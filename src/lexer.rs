//! Sözcük çözümleyici: kaynak metni token'lara böler.

use crate::error::{Error, Span};

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Int(i64),
    /// i64'e sığmayan, u64'e sığan tamsayı sabiti
    UInt(u64),
    Float(f64),
    Str(String),
    Ident(String),
    // anahtar kelimeler
    Fn,
    Let,
    Var,
    Const,
    Struct,
    Enum,
    Impl,
    Trait,
    Import,
    Extern,
    Return,
    If,
    Else,
    While,
    Loop,
    Pub,
    For,
    In,
    Break,
    Continue,
    Match,
    True,
    False,
    Inout,
    // semboller
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Colon,
    ColonColon,
    Semi,
    Dot,
    DotDot,
    /// `..=`
    DotDotEq,
    Arrow,
    FatArrow,
    Amp,
    Pipe,
    Question,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Eq,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    Caret,
    AmpEq,
    PipeEq,
    CaretEq,
    EqEq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Not,
    AndAnd,
    OrOr,
    /// döngü etiketi: `'dis`
    Label(String),
    Eof,
}

impl Tok {
    pub fn describe(&self) -> String {
        let s = match self {
            Tok::Int(n) => return n.to_string(),
            Tok::UInt(n) => return n.to_string(),
            Tok::Float(f) => return format!("{:?}", f),
            Tok::Str(s) => return format!("\"{}\"", s),
            Tok::Ident(s) => return s.clone(),
            Tok::Label(s) => return format!("'{}", s),
            Tok::Fn => "fn",
            Tok::Let => "let",
            Tok::Var => "var",
            Tok::Const => "const",
            Tok::Struct => "struct",
            Tok::Enum => "enum",
            Tok::Impl => "impl",
            Tok::Trait => "trait",
            Tok::Import => "import",
            Tok::Extern => "extern",
            Tok::Return => "return",
            Tok::If => "if",
            Tok::Else => "else",
            Tok::While => "while",
            Tok::Loop => "loop",
            Tok::Pub => "pub",
            Tok::For => "for",
            Tok::In => "in",
            Tok::Break => "break",
            Tok::Continue => "continue",
            Tok::Match => "match",
            Tok::True => "true",
            Tok::False => "false",
            Tok::Inout => "inout",
            Tok::LParen => "(",
            Tok::RParen => ")",
            Tok::LBrace => "{",
            Tok::RBrace => "}",
            Tok::LBracket => "[",
            Tok::RBracket => "]",
            Tok::Comma => ",",
            Tok::Colon => ":",
            Tok::ColonColon => "::",
            Tok::Semi => ";",
            Tok::Dot => ".",
            Tok::DotDot => "..",
            Tok::DotDotEq => "..=",
            Tok::Arrow => "->",
            Tok::FatArrow => "=>",
            Tok::Amp => "&",
            Tok::Pipe => "|",
            Tok::Question => "?",
            Tok::Plus => "+",
            Tok::Minus => "-",
            Tok::Star => "*",
            Tok::Slash => "/",
            Tok::Percent => "%",
            Tok::Eq => "=",
            Tok::PlusEq => "+=",
            Tok::MinusEq => "-=",
            Tok::StarEq => "*=",
            Tok::SlashEq => "/=",
            Tok::PercentEq => "%=",
            Tok::Caret => "^",
            Tok::AmpEq => "&=",
            Tok::PipeEq => "|=",
            Tok::CaretEq => "^=",
            Tok::EqEq => "==",
            Tok::Ne => "!=",
            Tok::Lt => "<",
            Tok::Le => "<=",
            Tok::Gt => ">",
            Tok::Ge => ">=",
            Tok::Not => "!",
            Tok::AndAnd => "&&",
            Tok::OrOr => "||",
            Tok::Eof => "dosya sonu",
        };
        s.to_string()
    }
}

#[derive(Debug, Clone)]
pub struct Token {
    pub tok: Tok,
    pub span: Span,
}

struct Lexer {
    chars: Vec<char>,
    pos: usize,
    file: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    fn peek_n(&self, n: usize) -> Option<char> {
        self.chars.get(self.pos + n).copied()
    }
    fn peek(&self) -> Option<char> {
        self.peek_n(0)
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }
    fn span(&self) -> Span {
        Span { file: self.file, line: self.line, col: self.col }
    }
    /// Sonraki karakter `next` ise onu tüketip `yes`, değilse `no` döndürür.
    fn follow(&mut self, next: char, yes: Tok, no: Tok) -> Tok {
        if self.peek() == Some(next) {
            self.bump();
            yes
        } else {
            no
        }
    }
}

pub fn lex(src: &str, file: usize) -> Result<Vec<Token>, Error> {
    lex_from(src, Span { file, line: 1, col: 1 })
}

/// Belirli bir konumdan başlayarak sözcük çözümler (metin içi ifadeler için).
pub fn lex_from(src: &str, start: Span) -> Result<Vec<Token>, Error> {
    let mut lx = Lexer { chars: src.chars().collect(), pos: 0, file: start.file, line: start.line, col: start.col };
    let mut toks = Vec::new();
    loop {
        // boşlukları ve yorumları atla
        loop {
            match lx.peek() {
                Some(c) if c.is_whitespace() => {
                    lx.bump();
                }
                Some('/') if lx.peek_n(1) == Some('/') => {
                    while let Some(c) = lx.peek() {
                        if c == '\n' {
                            break;
                        }
                        lx.bump();
                    }
                }
                Some('/') if lx.peek_n(1) == Some('*') => {
                    let span = lx.span();
                    lx.bump();
                    lx.bump();
                    loop {
                        match lx.peek() {
                            None => return Err(Error::new("kapanmamış blok yorumu ('*/' eksik)", span)),
                            Some('*') if lx.peek_n(1) == Some('/') => {
                                lx.bump();
                                lx.bump();
                                break;
                            }
                            _ => {
                                lx.bump();
                            }
                        }
                    }
                }
                _ => break,
            }
        }

        let span = lx.span();
        let Some(c) = lx.peek() else {
            toks.push(Token { tok: Tok::Eof, span });
            return Ok(toks);
        };

        let tok = if c.is_ascii_digit() && matches!(toks.last(), Some(Token { tok: Tok::Dot, .. })) {
            // tuple alanı: `t.0.1` (ondalık sayı olarak okunmaz)
            let mut s = String::new();
            while let Some(d) = lx.peek().filter(|d| d.is_ascii_digit()) {
                s.push(d);
                lx.bump();
            }
            Tok::Int(s.parse().map_err(|_| Error::new("geçersiz tuple alanı", span))?)
        } else if c.is_ascii_digit() {
            lex_number(&mut lx, span)?
        } else if c.is_alphabetic() || c == '_' {
            let mut s = String::new();
            while let Some(d) = lx.peek() {
                if d.is_alphanumeric() || d == '_' {
                    s.push(d);
                    lx.bump();
                } else {
                    break;
                }
            }
            keyword(&s).unwrap_or(Tok::Ident(s))
        } else if c == '"' {
            lex_string(&mut lx, span)?
        } else if c == '\'' && lx.peek_n(1).is_some_and(|d| d.is_alphabetic() || d == '_') {
            lx.bump();
            let mut s = String::new();
            while let Some(d) = lx.peek().filter(|d| d.is_alphanumeric() || *d == '_') {
                s.push(d);
                lx.bump();
            }
            Tok::Label(s)
        } else {
            lx.bump();
            match c {
                '(' => Tok::LParen,
                ')' => Tok::RParen,
                '{' => Tok::LBrace,
                '}' => Tok::RBrace,
                '[' => Tok::LBracket,
                ']' => Tok::RBracket,
                ',' => Tok::Comma,
                ';' => Tok::Semi,
                '?' => Tok::Question,
                ':' => lx.follow(':', Tok::ColonColon, Tok::Colon),
                '.' => match lx.follow('.', Tok::DotDot, Tok::Dot) {
                    Tok::DotDot => lx.follow('=', Tok::DotDotEq, Tok::DotDot),
                    t => t,
                },
                '+' => lx.follow('=', Tok::PlusEq, Tok::Plus),
                '*' => lx.follow('=', Tok::StarEq, Tok::Star),
                '/' => lx.follow('=', Tok::SlashEq, Tok::Slash),
                '%' => lx.follow('=', Tok::PercentEq, Tok::Percent),
                '-' => match lx.peek() {
                    Some('>') => {
                        lx.bump();
                        Tok::Arrow
                    }
                    Some('=') => {
                        lx.bump();
                        Tok::MinusEq
                    }
                    _ => Tok::Minus,
                },
                '=' => match lx.peek() {
                    Some('=') => {
                        lx.bump();
                        Tok::EqEq
                    }
                    Some('>') => {
                        lx.bump();
                        Tok::FatArrow
                    }
                    _ => Tok::Eq,
                },
                '!' => lx.follow('=', Tok::Ne, Tok::Not),
                '<' => lx.follow('=', Tok::Le, Tok::Lt),
                '>' => lx.follow('=', Tok::Ge, Tok::Gt),
                '&' => match lx.peek() {
                    Some('&') => {
                        lx.bump();
                        Tok::AndAnd
                    }
                    Some('=') => {
                        lx.bump();
                        Tok::AmpEq
                    }
                    _ => Tok::Amp,
                },
                '|' => match lx.peek() {
                    Some('|') => {
                        lx.bump();
                        Tok::OrOr
                    }
                    Some('=') => {
                        lx.bump();
                        Tok::PipeEq
                    }
                    _ => Tok::Pipe,
                },
                '^' => lx.follow('=', Tok::CaretEq, Tok::Caret),
                _ => return Err(Error::new(format!("beklenmeyen karakter '{}'", c), span)),
            }
        };
        toks.push(Token { tok, span });
    }
}

fn keyword(s: &str) -> Option<Tok> {
    Some(match s {
        "fn" => Tok::Fn,
        "let" => Tok::Let,
        "var" => Tok::Var,
        "const" => Tok::Const,
        "struct" => Tok::Struct,
        "enum" => Tok::Enum,
        "impl" => Tok::Impl,
        "trait" => Tok::Trait,
        "import" => Tok::Import,
        "extern" => Tok::Extern,
        "return" => Tok::Return,
        "if" => Tok::If,
        "else" => Tok::Else,
        "while" => Tok::While,
        "loop" => Tok::Loop,
        "pub" => Tok::Pub,
        "for" => Tok::For,
        "in" => Tok::In,
        "break" => Tok::Break,
        "continue" => Tok::Continue,
        "match" => Tok::Match,
        "true" => Tok::True,
        "false" => Tok::False,
        "inout" => Tok::Inout,
        _ => return None,
    })
}

fn lex_number(lx: &mut Lexer, span: Span) -> Result<Tok, Error> {
    // 0x (onaltılık), 0o (sekizlik), 0b (ikilik)
    if lx.peek() == Some('0') {
        let radix = match lx.peek_n(1) {
            Some('x') | Some('X') => 16,
            Some('o') | Some('O') => 8,
            Some('b') | Some('B') => 2,
            _ => 0,
        };
        if radix != 0 {
            lx.bump();
            let p = lx.bump().unwrap_or('x');
            let mut s = String::new();
            while let Some(d) = lx.peek() {
                if d.is_ascii_alphanumeric() || d == '_' {
                    if d != '_' {
                        s.push(d);
                    }
                    lx.bump();
                } else {
                    break;
                }
            }
            if s.is_empty() {
                return Err(Error::new(format!("'0{}' sonrasında rakam bekleniyordu", p), span));
            }
            if let Some(bad) = s.chars().find(|c| !c.is_digit(radix)) {
                return Err(Error::new(format!("'{}' {} tabanında geçerli bir rakam değil", bad, radix), span));
            }
            if let Ok(n) = i64::from_str_radix(&s, radix) {
                return Ok(Tok::Int(n));
            }
            let n = u64::from_str_radix(&s, radix).map_err(|_| Error::new(format!("'0{}{}' sayısı çok büyük (en büyük tamsayı tipi 64 bittir)", p, s), span))?;
            return Ok(Tok::UInt(n));
        }
    }
    let mut s = String::new();
    let mut is_float = false;
    let digits = |lx: &mut Lexer, s: &mut String| {
        while let Some(d) = lx.peek() {
            if d.is_ascii_digit() || d == '_' {
                if d != '_' {
                    s.push(d);
                }
                lx.bump();
            } else {
                break;
            }
        }
    };
    digits(lx, &mut s);
    // kesir kısmı: "1.5" (ama "0..10" aralığı değil)
    if lx.peek() == Some('.') && lx.peek_n(1).is_some_and(|c| c.is_ascii_digit()) {
        is_float = true;
        s.push('.');
        lx.bump();
        digits(lx, &mut s);
    }
    // üs: 1e9, 2.5E-3
    if matches!(lx.peek(), Some('e') | Some('E')) {
        let next = lx.peek_n(1);
        let next2 = lx.peek_n(2);
        let ok = next.is_some_and(|c| c.is_ascii_digit())
            || (matches!(next, Some('+') | Some('-')) && next2.is_some_and(|c| c.is_ascii_digit()));
        if ok {
            is_float = true;
            s.push('e');
            lx.bump();
            if let Some(sign @ ('+' | '-')) = lx.peek() {
                s.push(sign);
                lx.bump();
            }
            digits(lx, &mut s);
        }
    }
    if is_float {
        let f: f64 = s.parse().map_err(|_| Error::new(format!("geçersiz ondalıklı sayı '{}'", s), span))?;
        Ok(Tok::Float(f))
    } else {
        if let Ok(n) = s.parse::<i64>() {
            return Ok(Tok::Int(n));
        }
        let n: u64 = s
            .parse()
            .map_err(|_| Error::new(format!("'{}' sayısı çok büyük (en büyük tamsayı tipi 64 bittir)", s), span))?;
        Ok(Tok::UInt(n))
    }
}

fn lex_string(lx: &mut Lexer, span: Span) -> Result<Tok, Error> {
    lx.bump(); // açılış tırnağı
    let mut s = String::new();
    // `{ifade}` içindeyken derinlik > 0: ifade içindeki metinler ("{f("x")}") olduğu gibi kopyalanır.
    let mut depth = 0usize;
    loop {
        let esc_span = lx.span();
        if depth > 0 {
            match lx.bump() {
                None | Some('\n') => return Err(Error::new("kapanmamış metin (\" eksik)", span)),
                Some('{') => {
                    depth += 1;
                    s.push('{');
                }
                Some('}') => {
                    depth -= 1;
                    s.push('}');
                }
                Some('\\') => {
                    s.push('\\');
                    if let Some(c) = lx.bump() {
                        s.push(c);
                    }
                }
                Some('"') => {
                    s.push('"');
                    loop {
                        match lx.bump() {
                            None | Some('\n') => return Err(Error::new("kapanmamış metin (\" eksik)", span)),
                            Some('\\') => {
                                s.push('\\');
                                if let Some(c) = lx.bump() {
                                    s.push(c);
                                }
                            }
                            Some('"') => {
                                s.push('"');
                                break;
                            }
                            Some(c) => s.push(c),
                        }
                    }
                }
                Some(c) => s.push(c),
            }
            continue;
        }
        match lx.bump() {
            None | Some('\n') => return Err(Error::new("kapanmamış metin (\" eksik)", span)),
            Some('"') => break,
            Some('{') => {
                if lx.peek() == Some('{') {
                    lx.bump();
                    s.push_str("{{");
                } else {
                    depth = 1;
                    s.push('{');
                }
            }
            Some('\\') => match lx.bump() {
                Some('n') => s.push('\n'),
                Some('t') => s.push('\t'),
                Some('r') => s.push('\r'),
                Some('0') => s.push('\0'),
                Some('\\') => s.push('\\'),
                Some('"') => s.push('"'),
                Some('x') => {
                    let h: String = [lx.bump(), lx.bump()].iter().flatten().collect();
                    match u8::from_str_radix(&h, 16) {
                        Ok(v) if h.len() == 2 && v < 0x80 => s.push(v as char),
                        _ => return Err(Error::new("\\x kaçışı iki onaltılık basamak ister ve en fazla \\x7F olabilir", esc_span)),
                    }
                }
                Some('u') => {
                    let mut h = String::new();
                    let ok = lx.bump() == Some('{') && loop {
                        match lx.bump() {
                            Some('}') => break true,
                            Some(c) if c.is_ascii_hexdigit() && h.len() < 6 => h.push(c),
                            _ => break false,
                        }
                    };
                    match u32::from_str_radix(&h, 16).ok().and_then(char::from_u32) {
                        Some(c) if ok => s.push(c),
                        _ => return Err(Error::new("\\u kaçışı \\u{1F600} biçiminde geçerli bir kod noktası ister", esc_span)),
                    }
                }
                _ => {
                    return Err(Error::new(
                        "geçersiz kaçış dizisi (\\n, \\t, \\r, \\0, \\\\, \\\", \\x41, \\u{1F600} desteklenir)",
                        esc_span,
                    ))
                }
            },
            Some(ch) => s.push(ch),
        }
    }
    Ok(Tok::Str(s))
}
