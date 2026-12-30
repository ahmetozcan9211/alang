//! `alang fmt`: kaynak kodu standart biçime getirir.
//!
//! Biçimlendirici satır yapısını korur (satırları bölmez ya da birleştirmez); yorumlara ve
//! metin sabitlerine dokunmaz. Yaptıkları:
//! - girintiyi parantez derinliğine göre 4 boşlukla yeniden kurar
//!   (`.`, `&&`, `||`, `|` ile başlayan devam satırları bir düzey daha içeride)
//! - satır içindeki fazla boşlukları teke indirir, virgülden sonra bir boşluk bırakır,
//!   virgül, noktalı virgül ve kapanan parantezlerden önceki boşlukları siler,
//!   `{` öncesine bir boşluk koyar
//! - satır sonu boşluklarını siler, art arda boş satırları teke indirir,
//!   blok başındaki ve sonundaki boş satırları siler, dosyayı tek bir satır sonuyla bitirir

/// Satır başındaki tarayıcı durumu (önceki satırlardan taşan).
#[derive(Clone, Copy, PartialEq)]
enum Carry {
    Code,
    /// `/* ... */` içinde
    Block,
    /// metin içinde; `depth` > 0 ise metnin `{...}` yerleştirmesindeyiz
    Str,
}

struct Scan {
    carry: Carry,
    /// açık parantezlerin açıldığı satırlar (yalnızca kod içinde)
    open: Vec<usize>,
    line: usize,
    /// metin yerleştirme yığını: her açık metin için içindeki `{` derinliği
    interp: Vec<i32>,
}

pub fn format(src: &str) -> String {
    let mut sc = Scan { carry: Carry::Code, open: vec![], line: 0, interp: vec![] };
    let mut out: Vec<String> = vec![];
    // çok satırlı `where` yan tümcesindeyiz: `{` gelene kadar bir düzey içeride
    let mut in_where = false;
    for (ln, raw) in src.lines().enumerate() {
        sc.line = ln;
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if sc.carry != Carry::Code {
            // çok satırlı yorum ya da metin: satıra dokunma
            out.push(raw.trim_end().to_string());
            scan_line(raw, &mut sc);
            continue;
        }
        let t = raw.trim();
        if t.is_empty() {
            out.push(String::new());
            continue;
        }
        let body = respace(t);
        let lead = body.chars().take_while(|c| matches!(c, '}' | ')' | ']')).count() as i32;
        let cont = body.starts_with('.') && !body.starts_with("..")
            || body.starts_with("&&")
            || body.starts_with("||")
            || (body.starts_with('|') && !body.starts_with("||"));
        // aynı satırda açılan birden fazla parantez tek düzey girinti sayılır
        let k = sc.open.len().saturating_sub(lead as usize);
        let mut level = 0;
        for (i, l) in sc.open[..k].iter().enumerate() {
            if i == 0 || sc.open[i - 1] != *l {
                level += 1;
            }
        }
        if body.starts_with('{') {
            in_where = false;
        }
        let level = level + cont as i32 + in_where as i32;
        if body.ends_with('{') || body.ends_with(';') {
            in_where = false;
        } else if body == "where" || body.ends_with(" where") {
            in_where = true;
        }
        out.push(format!("{}{}", "    ".repeat(level as usize), body));
        scan_line(&body, &mut sc);
    }
    // boş satırlar: art arda olanları teke indir, blok başında/sonunda ve dosya başında/sonunda sil
    let mut res: Vec<String> = vec![];
    for (i, l) in out.iter().enumerate() {
        if l.is_empty() {
            let prev = res.last().map(|p: &String| p.trim_end());
            let next = out[i + 1..].iter().find(|x| !x.is_empty()).map(|x| x.trim_start());
            let after_open = prev.is_none_or(|p| p.ends_with('{') || p.ends_with('(') || p.ends_with('[') || p.is_empty());
            let before_close = next.is_none_or(|n| n.starts_with('}') || n.starts_with(')') || n.starts_with(']'));
            if after_open || before_close {
                continue;
            }
        }
        res.push(l.clone());
    }
    let mut s = res.join("\n");
    s.push('\n');
    s
}

/// Satırı tarar ve durumu günceller (girintiden bağımsız).
fn scan_line(line: &str, sc: &mut Scan) {
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match sc.carry {
            Carry::Block => {
                if b[i] == b'*' && b.get(i + 1) == Some(&b'/') {
                    sc.carry = Carry::Code;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            Carry::Str => {
                let d = sc.interp.last_mut().unwrap();
                match b[i] {
                    b'\\' if *d == 0 => i += 2,
                    b'"' if *d == 0 => {
                        sc.interp.pop();
                        sc.carry = if sc.interp.is_empty() { Carry::Code } else { Carry::Str };
                        i += 1;
                    }
                    b'{' if *d == 0 && b.get(i + 1) == Some(&b'{') => i += 2,
                    b'}' if *d == 0 && b.get(i + 1) == Some(&b'}') => i += 2,
                    b'{' => {
                        *d += 1;
                        i += 1;
                    }
                    b'}' if *d > 0 => {
                        *d -= 1;
                        i += 1;
                    }
                    b'"' => {
                        // yerleştirme içinde iç içe metin
                        sc.interp.push(0);
                        i += 1;
                    }
                    _ => i += 1,
                }
            }
            Carry::Code => match b[i] {
                b'/' if b.get(i + 1) == Some(&b'/') => return,
                b'/' if b.get(i + 1) == Some(&b'*') => {
                    sc.carry = Carry::Block;
                    i += 2;
                }
                b'"' => {
                    sc.carry = Carry::Str;
                    sc.interp.push(0);
                    i += 1;
                }
                b'{' | b'(' | b'[' => {
                    sc.open.push(sc.line);
                    i += 1;
                }
                b'}' | b')' | b']' => {
                    sc.open.pop();
                    i += 1;
                }
                _ => i += 1,
            },
        }
    }
}

/// Satır içi boşlukları düzenler; metinlere ve yorumlara dokunmaz.
/// Satırın başında açık bir metin ya da yorum olmadığı varsayılır.
fn respace(line: &str) -> String {
    let cs: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    let mut sc = Scan { carry: Carry::Code, open: vec![], line: 0, interp: vec![] };
    while i < cs.len() {
        let c = cs[i];
        if c == '/' && cs.get(i + 1) == Some(&'/') {
            // satır sonu yorumu olduğu gibi; önünde en az bir boşluk (hizalama korunur)
            if out.chars().last().is_some_and(|p| !p.is_whitespace()) {
                out.push(' ');
            }
            out.extend(&cs[i..]);
            return out.trim_end().to_string();
        }
        if c == '"' || (c == '/' && cs.get(i + 1) == Some(&'*')) {
            let start = i;
            scan_char_seq(&cs, &mut i, &mut sc);
            // metnin (ya da yorumun) satırda bittiği yere kadar kopyala
            while sc.carry != Carry::Code && i < cs.len() {
                scan_char_seq(&cs, &mut i, &mut sc);
            }
            out.extend(&cs[start..i]);
            continue;
        }
        if c.is_whitespace() {
            let mut j = i;
            while j < cs.len() && cs[j].is_whitespace() {
                j += 1;
            }
            let next = cs.get(j).copied();
            if next == Some('/') && cs.get(j + 1) == Some(&'/') && !out.is_empty() {
                // yorumdan önceki hizalama boşluğu korunur
                out.extend(cs[i..j].iter().map(|c| if *c == '\t' { ' ' } else { *c }));
                i = j;
                continue;
            }
            let prev = out.chars().last();
            let drop = matches!(next, Some(',' | ';' | ')' | ']'))
                || matches!(prev, Some('(' | '['))
                || next.is_none();
            if !drop {
                out.push(' ');
            }
            i = j;
            continue;
        }
        if let Some(op) = operator(&cs, i) {
            let n = op.chars().count();
            let mut j = i + n;
            while j < cs.len() && cs[j].is_whitespace() {
                j += 1;
            }
            let next = cs.get(j).copied();
            let t = out.trim_end().len();
            out.truncate(t);
            match op {
                // bitişik yazılanlar
                "::" | ".." | "..=" => {
                    // struct güncelleme tabanı: `P { x: 1, ..eski }`
                    if op == ".." && out.ends_with([',', '{']) {
                        out.push(' ');
                    }
                    out.push_str(op);
                }
                ":" => {
                    out.push(':');
                    if next.is_some_and(|c| !matches!(c, ')' | ']' | ',')) {
                        out.push(' ');
                    }
                }
                // iki yanında birer boşluk
                _ => {
                    if !out.is_empty() && !out.ends_with(['(', '[']) {
                        out.push(' ');
                    }
                    out.push_str(op);
                    if next.is_some_and(|c| !matches!(c, ')' | ']' | ',' | ';')) {
                        out.push(' ');
                    }
                }
            }
            i = j;
            continue;
        }
        if c == '{' {
            if let Some(p) = out.chars().last() {
                if !p.is_whitespace() && !matches!(p, '(' | '[' | '{') {
                    out.push(' ');
                }
            }
        }
        if c == '}' {
            if let Some(p) = out.chars().last() {
                if !p.is_whitespace() && p != '{' {
                    out.push(' ');
                }
            }
        }
        out.push(c);
        if c == '{' && cs.get(i + 1).is_some_and(|n| !n.is_whitespace() && *n != '}') {
            out.push(' ');
        }
        if c == '}' && cs.get(i + 1).is_some_and(|n| n.is_alphabetic()) {
            out.push(' ');
        }
        if c == ',' {
            if let Some(&n) = cs.get(i + 1) {
                if !n.is_whitespace() && !matches!(n, ')' | ']' | '}') {
                    out.push(' ');
                }
            }
        }
        i += 1;
    }
    out
}

/// `cs[i]`'de belirsiz olmayan bir operatör başlıyor mu? (`-`, `<`, `>`, `!`, `&` tekli ya da
/// generic olabildiği için dokunulmaz; `<<` ve `>>` bu yüzden bitişik kalır.)
fn operator(cs: &[char], i: usize) -> Option<&'static str> {
    if cs[i..].starts_with(&['.', '.', '=']) {
        return Some("..=");
    }
    const TWO: [&str; 18] = ["::", "..", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=", "/=", "%=", "|=", "&=", "^="];
    let two: String = cs[i..(i + 2).min(cs.len())].iter().collect();
    if let Some(op) = TWO.iter().find(|o| **o == two) {
        return Some(op);
    }
    let prev_val = |k: usize| k > 0 && cs[..k].iter().rev().find(|c| !c.is_whitespace()).is_some_and(|p| p.is_alphanumeric() || matches!(p, '_' | ')' | ']' | '"' | '}'));
    Some(match cs[i] {
        '=' => "=",
        ':' => ":",
        '|' => "|",
        '^' => "^",
        '*' => "*",
        '%' => "%",
        '/' if cs.get(i + 1) != Some(&'/') && cs.get(i + 1) != Some(&'*') => "/",
        '+' if prev_val(i) => "+",
        _ => return None,
    })
}

/// `cs[*i]`'den başlayıp bir karakter (ya da kaçış çifti) işler.
fn scan_char_seq(cs: &[char], i: &mut usize, sc: &mut Scan) {
    let s: String = cs[*i..(*i + 2).min(cs.len())].iter().collect();
    let before = sc.open.len();
    let one: String = cs[*i].to_string();
    // iki karakterlik dizileri (\x, {{, }}, */, /*) bir arada işle
    let two = matches!(s.as_str(), "*/" | "/*" | "{{" | "}}") || s.starts_with('\\');
    if two && s.chars().count() == 2 {
        scan_line(&s, sc);
        *i += 2;
    } else {
        scan_line(&one, sc);
        *i += 1;
    }
    sc.open.truncate(before);
}

#[cfg(test)]
mod tests {
    use super::format;

    #[test]
    fn girinti_ve_bosluklar() {
        let src = "fn  main( ) {\n  let x=[1,2 ,3];\n\n\n      if x.len()>0{\nprint(\"a,b  {x[0]}\");   // yorum  burada\n}\n\n}\n";
        let want = "fn main() {\n    let x = [1, 2, 3];\n\n    if x.len()>0 {\n        print(\"a,b  {x[0]}\");   // yorum  burada\n    }\n}\n";
        assert_eq!(format(src), want);
        assert_eq!(format(want), want);
    }

    #[test]
    fn cok_satirli_yorum_ve_zincir() {
        let src = "/* bir\n   iki */\nfn f() -> int {\nreturn [1, 2]\n.map(fn(x) => x)\n.len();\n}\n";
        let want = "/* bir\n   iki */\nfn f() -> int {\n    return [1, 2]\n        .map(fn(x) => x)\n        .len();\n}\n";
        assert_eq!(format(src), want);
    }

    #[test]
    fn bit_islemleri() {
        let src = "fn main() {\n    var d=1<<3;\n    d|=2;\n    d^=d^1;\n    d&=7;\n    print(d>>1|d);\n}\n";
        let want = "fn main() {\n    var d = 1<<3;\n    d |= 2;\n    d ^= d ^ 1;\n    d &= 7;\n    print(d>>1 | d);\n}\n";
        assert_eq!(format(src), want);
    }

    #[test]
    fn aralik_desenleri() {
        let src = "fn main() {\n    for i in 1 ..= 3 {\n        match i {\n            1..=2 => print(i),\n            _ if i > 2 => print(0),\n            _ => {}\n        }\n    }\n}\n";
        let want = "fn main() {\n    for i in 1..=3 {\n        match i {\n            1..=2 => print(i),\n            _ if i > 2 => print(0),\n            _ => {}\n        }\n    }\n}\n";
        assert_eq!(format(src), want);
    }

    #[test]
    fn struct_guncelleme() {
        let src = "fn main() {\n    let b = P { x: 1,..a };\n    let c = P {..a };\n    let d = P { x,  y };\n}\n";
        let want = "fn main() {\n    let b = P { x: 1, ..a };\n    let c = P { ..a };\n    let d = P { x, y };\n}\n";
        assert_eq!(format(src), want);
    }

    #[test]
    fn where_yan_tumcesi() {
        let src = "fn f<T>(x: T) -> T\nwhere\nT: Ord,\n{\nreturn x;\n}\n";
        let want = "fn f<T>(x: T) -> T\nwhere\n    T: Ord,\n{\n    return x;\n}\n";
        assert_eq!(format(src), want);
        assert_eq!(format(want), want);
    }
}
