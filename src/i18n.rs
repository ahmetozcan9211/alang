//! Derleyici mesajlarının İngilizcesi.
//!
//! Mesajlar kaynakta Türkçe yazılır; İngilizce seçildiyse (`--lang en` ya da `ALANG_LANG=en`)
//! çıktıya giden her mesaj buradaki tabloyla çevrilir. Tablodaki Türkçe kalıplarda `{}` herhangi bir
//! metni (çevrilmeden), `{t}` ise kendisi de çevrilecek bir metni yakalar; `{{` ve `}}` düz süslü
//! parantezdir. İngilizce şablondaki `{}` yakalananları aynı sırayla, `{0}`, `{1}` ... ise sırasıyla
//! yerleştirir.

use std::sync::atomic::{AtomicBool, Ordering};

static EN: AtomicBool = AtomicBool::new(false);

pub fn set_english(on: bool) {
    EN.store(on, Ordering::Relaxed);
}

pub fn english() -> bool {
    EN.load(Ordering::Relaxed)
}

/// `ALANG_LANG` ortam değişkenine bakar (`en...` İngilizce, diğerleri Türkçe).
pub fn init_from_env() {
    if let Ok(v) = std::env::var("ALANG_LANG") {
        set_english(v.to_ascii_lowercase().starts_with("en"));
    }
}

/// Mesajı seçili dile çevirir.
pub fn t(msg: &str) -> String {
    if !english() {
        return msg.to_string();
    }
    translate(msg)
}

/// Çalışma zamanı C kaynağındaki mesajları seçili dile çevirir.
pub fn runtime_c(src: &str) -> String {
    let mut s = src.to_string();
    if english() {
        for (a, b) in RUNTIME {
            if s.contains(a) {
                s = s.replace(a, b);
            }
        }
    }
    s
}

/// "N hata bulundu" özeti (tekil/çoğul).
pub fn summary(n: usize) -> String {
    if english() {
        format!("{} error{} found; compilation stopped.", n, if n == 1 { "" } else { "s" })
    } else {
        format!("{} hata bulundu; derleme durduruldu.", n)
    }
}

/// Seçili dile göre iki metinden birini seçer.
pub fn pick<'a>(tr: &'a str, en: &'a str) -> &'a str {
    if english() {
        en
    } else {
        tr
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Hole {
    Raw,
    Tr,
}

/// Kalıbı düz parçalara ve aralarındaki deliklere ayırır.
fn split(pat: &str) -> (Vec<String>, Vec<Hole>) {
    let mut lits = vec![String::new()];
    let mut holes = vec![];
    let b: Vec<char> = pat.chars().collect();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            '{' if b.get(i + 1) == Some(&'{') => {
                lits.last_mut().unwrap().push('{');
                i += 2;
            }
            '}' if b.get(i + 1) == Some(&'}') => {
                lits.last_mut().unwrap().push('}');
                i += 2;
            }
            '{' if b.get(i + 1) == Some(&'}') => {
                holes.push(Hole::Raw);
                lits.push(String::new());
                i += 2;
            }
            '{' if b.get(i + 1) == Some(&'t') && b.get(i + 2) == Some(&'}') => {
                holes.push(Hole::Tr);
                lits.push(String::new());
                i += 3;
            }
            c => {
                lits.last_mut().unwrap().push(c);
                i += 1;
            }
        }
    }
    (lits, holes)
}

/// Kalıp mesajın tamamıyla eşleşirse yakalananları döndürür.
fn matches(pat: &str, msg: &str) -> Option<Vec<(String, Hole)>> {
    let (lits, holes) = split(pat);
    let rest = msg.strip_prefix(lits[0].as_str())?;
    if holes.is_empty() {
        return rest.is_empty().then(Vec::new);
    }
    let mut caps = vec![];
    let mut cur = rest;
    for (k, h) in holes.iter().enumerate() {
        let lit = &lits[k + 1];
        if k + 1 == holes.len() {
            let c = cur.strip_suffix(lit.as_str())?;
            caps.push((c.to_string(), *h));
        } else if lit.is_empty() {
            caps.push((String::new(), *h));
        } else {
            let at = cur.find(lit.as_str())?;
            caps.push((cur[..at].to_string(), *h));
            cur = &cur[at + lit.len()..];
        }
    }
    Some(caps)
}

fn fill(tpl: &str, caps: &[String]) -> String {
    let b: Vec<char> = tpl.chars().collect();
    let mut out = String::new();
    let mut next = 0;
    let mut i = 0;
    while i < b.len() {
        if b[i] == '{' && b.get(i + 1) == Some(&'{') {
            out.push('{');
            i += 2;
        } else if b[i] == '}' && b.get(i + 1) == Some(&'}') {
            out.push('}');
            i += 2;
        } else if b[i] == '{' {
            let mut j = i + 1;
            let mut num = String::new();
            while j < b.len() && b[j].is_ascii_digit() {
                num.push(b[j]);
                j += 1;
            }
            if j < b.len() && b[j] == '}' {
                let k = if num.is_empty() {
                    next += 1;
                    next - 1
                } else {
                    num.parse().unwrap_or(0)
                };
                out.push_str(caps.get(k).map(|s| s.as_str()).unwrap_or(""));
                i = j + 1;
            } else {
                out.push('{');
                i += 1;
            }
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

fn translate(msg: &str) -> String {
    // yazım önerisi eki ayrı çevrilir
    const DYM: &str = "; bunu mu demek istediniz: '";
    if let Some(i) = msg.rfind(DYM) {
        if msg.ends_with("'?") {
            let name = &msg[i + DYM.len()..msg.len() - 2];
            return format!("{}; did you mean '{}'?", translate(&msg[..i]), name);
        }
    }
    for (tr, en) in MESSAGES {
        if let Some(caps) = matches(tr, msg) {
            let caps: Vec<String> = caps.into_iter().map(|(c, h)| if h == Hole::Tr { translate(&c) } else { c }).collect();
            return fill(en, &caps);
        }
    }
    let mut s = msg.to_string();
    for (a, b) in FRAGMENTS {
        if s.contains(a) {
            s = s.replace(a, b);
        }
    }
    s
}

/// Tam eşleşme bulunamazsa uygulanan parça çevirileri.
const FRAGMENTS: &[(&str, &str)] = &[(" ya da ", " or "), ("(metin)", "(string)")];

/// Çalışma zamanı C kaynağındaki metin sabitleri (İngilizce derlemede değiştirilir).
pub const RUNTIME: &[(&str, &str)] = &[
    // prelude / std (alang kaynağı)
    ("\"None değeri üzerinde unwrap() çağrıldı\"", "\"called unwrap() on a None value\""),
    ("\"Err değeri üzerinde unwrap() çağrıldı: {e}\"", "\"called unwrap() on an Err value: {e}\""),
    ("\"Ok değeri üzerinde unwrap_err() çağrıldı\"", "\"called unwrap_err() on an Ok value\""),
    ("\"chunks: parça boyu pozitif olmalı\"", "\"chunks: the chunk size must be positive\""),
    ("\"windows: pencere boyu pozitif olmalı\"", "\"windows: the window size must be positive\""),
    ("\"with() yalnızca JSON nesnelerinde kullanılabilir\"", "\"with() can only be used on JSON objects\""),
    ("\"push() yalnızca JSON dizilerinde kullanılabilir\"", "\"push() can only be used on JSON arrays\""),
    ("\"panik: ", "\"panic: "),
    ("\"bellek yetersiz\"", "\"out of memory\""),
    ("\"indeks sınır dışı: indeks %lld, uzunluk %lld\"", "\"index out of bounds: index %lld, length %lld\""),
    ("\"geçersiz aralık: [%lld, %lld), uzunluk %lld\"", "\"invalid range: [%lld, %lld), length %lld\""),
    ("\"toplama taşması\"", "\"addition overflow\""),
    ("\"çıkarma taşması\"", "\"subtraction overflow\""),
    ("\"çarpma taşması\"", "\"multiplication overflow\""),
    ("\"bölme taşması\"", "\"division overflow\""),
    ("\"sıfıra bölme\"", "\"division by zero\""),
    ("\"eksi taşması\"", "\"negation overflow\""),
    ("\"abs taşması\"", "\"abs overflow\""),
    ("\"kaydırma miktarı 0 ile 63 arasında olmalı\"", "\"shift amount must be between 0 and 63\""),
    ("\"kaydırma miktarı 0 ile ", "\"shift amount must be between 0 and "),
    ("\" arasında olmalı\"", "\"\""),
    ("\"değer int aralığına sığmıyor\"", "\"value does not fit in int\""),
    ("\"değer u64 aralığına sığmıyor\"", "\"value does not fit in u64\""),
    ("\"float değeri int'e sığmıyor\"", "\"float value does not fit in int\""),
    ("\"değer \" #N \" aralığına sığmıyor\"", "\"value does not fit in \" #N"),
    ("\"rand: alt sınır üst sınırdan büyük\"", "\"rand: lower bound is greater than upper bound\""),
    ("\"repeat: negatif tekrar sayısı\"", "\"repeat: negative count\""),
    ("\"split: ayraç boş olamaz (karakterler için chars() kullanın)\"", "\"split: separator cannot be empty (use chars() for characters)\""),
    ("\"from_byte: bayt 0-255 aralığında olmalı, %lld verildi\"", "\"from_byte: byte must be in 0-255, got %lld\""),
    ("\"chr: geçersiz kod noktası %lld\"", "\"chr: invalid code point %lld\""),
    ("\"boş diziden pop() yapılamaz\"", "\"pop() on an empty array\""),
    ("\"ulaşılamaz kod\"", "\"unreachable code\""),
    ("\"görev başlatılamadı\"", "\"could not start task\""),
    ("\"geçersiz görev\"", "\"invalid task\""),
    (
        "\"görev zaten beklendi ya da bırakıldı (join/detach bir kez çağrılabilir)\"",
        "\"task already joined or detached (join/detach can be called once)\"",
    ),
    ("\"geçersiz kanal\"", "\"invalid channel\""),
    ("\"kapalı bir kanala send() yapılamaz\"", "\"send() on a closed channel\""),
    ("\"kanal zaten kapalı (close() bir kez çağrılabilir)\"", "\"channel already closed (close() can be called once)\""),
    ("\"geçersiz ya da kapatılmış tanıtıcı\"", "\"invalid or closed handle\""),
    ("\"ağ hatası\"", "\"network error\""),
    ("\"zaman aşımı\"", "\"timed out\""),
    ("\"geçersiz port: %lld\"", "\"invalid port: %lld\""),
    ("\"adres çözümlenemedi: %s (%s)\"", "\"could not resolve address: %s (%s)\""),
    ("\"adres çözümlenemedi: %s\"", "\"could not resolve address: %s\""),
    ("\"bağlanılamadı\"", "\"could not connect\""),
    ("\"recv: uzunluk pozitif olmalı\"", "\"recv: length must be positive\""),
    ("\"zaman aşımı negatif olamaz\"", "\"timeout cannot be negative\""),
    ("\"sistem hatası\"", "\"system error\""),
    ("\"'%s' çalıştırılamadı: %s\"", "\"could not run '%s': %s\""),
    ("\"ortam değişkeni tanımlı değil: %s\"", "\"environment variable not set: %s\""),
    ("\"klasör oluşturulamadı (aynı adda bir dosya var)\"", "\"could not create directory (a file with that name exists)\""),
    ("\"yazma tamamlanamadı\"", "\"write incomplete\""),
    ("\"assert başarısız (satır %lld)\"", "\"assertion failed (line %lld)\""),
    ("\"assert başarısız\"", "\"assertion failed\""),
];

/// Mesaj kalıpları: (Türkçe, İngilizce). Özel kalıplar genel olanlardan önce gelir.
const MESSAGES: &[(&str, &str)] = &[
    // ---- genel çıktı ----
    ("{t}\n{} hata bulundu; derleme durduruldu.", "{}\n{} errors found; compilation stopped."),
    ("\n{} hata bulundu; derleme durduruldu.", "\n{} errors found; compilation stopped."),
    ("\n{} hata bulundu; derleme durduruldu.\n", "\n{} errors found; compilation stopped.\n"),
    ("hata: {t}", "error: {}"),
    ("panik: {t}", "panic: {}"),
    ("panik: adım sınırı aşıldı", "panic: step limit exceeded"),
    // ---- sözcük çözümleyici ----
    ("kapanmamış blok yorumu ('*/' eksik)", "unterminated block comment (missing '*/')"),
    ("geçersiz tuple alanı", "invalid tuple field"),
    ("'0{}' sonrasında rakam bekleniyordu", "expected digits after '0{}'"),
    ("'{}' {} tabanında geçerli bir rakam değil", "'{}' is not a valid digit in base {}"),
    ("'0{}' sayısı çok büyük (en büyük tamsayı tipi 64 bittir)", "number '0{}' is too large (the largest integer type has 64 bits)"),
    ("geçersiz ondalıklı sayı '{}'", "invalid floating-point number '{}'"),
    ("'{}' sayısı çok büyük (en büyük tamsayı tipi 64 bittir)", "number '{}' is too large (the largest integer type has 64 bits)"),
    ("kapanmamış metin (\" eksik)", "unterminated string (missing \")"),
    ("\\x kaçışı iki onaltılık basamak ister ve en fazla \\x7F olabilir", "\\x escape needs two hex digits and can be at most \\x7F"),
    ("\\u kaçışı \\u{{1F600}} biçiminde geçerli bir kod noktası ister", "\\u escape needs a valid code point, like \\u{{1F600}}"),
    (
        "geçersiz kaçış dizisi (\\n, \\t, \\r, \\0, \\\\, \\\", \\x41, \\u{{1F600}} desteklenir)",
        "invalid escape sequence (\\n, \\t, \\r, \\0, \\\\, \\\", \\x41, \\u{{1F600}} are supported)",
    ),
    ("beklenmeyen karakter '{}'", "unexpected character '{}'"),
    // ---- ayrıştırıcı ----
    ("';' eksik", "missing ';'"),
    ("ifade", "an expression"),
    ("desen", "a pattern"),
    ("sayı", "a number"),
    ("alan adı", "a field name"),
    ("alan ya da metot adı", "a field or method name"),
    ("değişken adı", "a variable name"),
    ("dosya ya da kütüphane adı (metin)", "a file or library name (string)"),
    ("dosya yolu (metin)", "a file path (string)"),
    ("döngü değişkeni", "a loop variable"),
    ("enum adı", "an enum name"),
    ("fonksiyon adı", "a function name"),
    ("metin içindeki ifadenin sonu ('}}')", "the end of the expression in the string ('}}')"),
    ("metot ya da varyant adı", "a method or variant name"),
    ("modül adı", "a module name"),
    ("parametre adı", "a parameter name"),
    ("sabit adı", "a constant name"),
    ("struct adı", "a struct name"),
    ("tip adı", "a type name"),
    ("tip parametresi", "a type parameter"),
    ("trait adı", "a trait name"),
    ("üst trait adı", "a supertrait name"),
    ("varyant adı", "a variant name"),
    ("impl bloklarına 'pub' yazılmaz; metotlara tek tek 'pub fn' yazın", "'pub' is not allowed on impl blocks; write 'pub fn' on each method"),
    ("'pub' sonrasında 'fn', 'struct', 'enum', 'trait' ya da 'const' bekleniyordu", "expected 'fn', 'struct', 'enum', 'trait' or 'const' after 'pub'"),
    ("modül adları küçük harfle başlamalı", "module names must start with a lowercase letter"),
    ("extern fonksiyonların gövdesi olmaz; ';' ile bitirin", "extern functions have no body; end them with ';'"),
    ("'extern' sonrasında 'fn', 'include', 'object' ya da 'lib' bekleniyordu", "expected 'fn', 'include', 'object' or 'lib' after 'extern'"),
    (
        "struct ve enum tip parametrelerine trait sınırı yazılamaz; sınırı metotlara ya da impl bloğuna yazın",
        "struct and enum type parameters cannot have trait bounds; put the bound on the methods or the impl block",
    ),
    ("trait tip parametrelerine sınır yazılamaz; sınırı metotları kullanan yere yazın", "trait type parameters cannot have bounds; put the bound where the methods are used"),
    ("'for' öncesinde bir trait adı bekleniyordu", "expected a trait name before 'for'"),
    ("'{}' tipi için impl yazılamaz", "cannot write an impl for type '{}'"),
    ("trait metotlarına 'pub' yazılmaz; trait'in kendisi kadar görünürler", "'pub' is not allowed on trait methods; they are as visible as the trait itself"),
    ("boş tuple '()' tipi yok; değer döndürmeyen fonksiyonlarda dönüş tipini yazmayın", "there is no empty tuple type '()'; leave out the return type of functions that return nothing"),
    ("'impl Trait' yalnızca bir parametrenin tipi olarak yazılabilir; burada bir tip parametresi kullanın (fn f<T: Trait>)", "'impl Trait' can only be written as a parameter's type; use a type parameter here (fn f<T: Trait>)"),
    ("'{}' prelude'da tanımlı bir tiptir; başka bir ad seçin", "'{}' is a type defined in the prelude; choose another name"),
    ("'{}' prelude'da tanımlı bir trait'tir; başka bir ad seçin", "'{}' is a trait defined in the prelude; choose another name"),
    ("'where' içinde bilinmeyen tip parametresi '{}'", "unknown type parameter '{}' in 'where'"),
    ("bilinmeyen tip parametresi '{}'", "unknown type parameter '{}'"),
    ("'self' yalnızca impl bloklarındaki metotlarda kullanılabilir", "'self' can only be used in methods inside impl blocks"),
    ("'self' ilk parametre olmalı", "'self' must be the first parameter"),
    (
        "tuple açarken yalnızca adlar, '_' ve iç içe tuple'lar yazılabilir; diğer desenler için 'match' ya da 'let ... else' kullanın",
        "only names, '_' and nested tuples can be used when unpacking a tuple; use 'match' or 'let ... else' for other patterns",
    ),
    ("burada bir tuple deseni bekleniyordu: (a, b)", "expected a tuple pattern here: (a, b)"),
    ("desenli 'let' bir 'else' bloğu ister: let Some(x) = ifade else {{ return ...; }};", "a 'let' with a pattern needs an 'else' block: let Some(x) = expr else {{ return ...; }};"),
    ("'let ... else' bloğu return, break, continue, panic ya da exit ile bitmeli", "the 'let ... else' block must end with return, break, continue, panic or exit"),
    ("döngü etiketi ('{}:) yalnızca while, loop ve for döngülerine verilebilir", "a loop label ('{}:) can only be given to while, loop and for loops"),
    ("'..taban' struct değişmezinin son öğesi olmalı", "'..base' must be the last item of a struct literal"),
    ("boş tuple deseni '()' yok", "there is no empty tuple pattern '()'"),
    ("aralık deseni boş; alt sınır üst sınırdan büyük olamaz", "empty range pattern; the lower bound cannot be greater than the upper bound"),
    ("iç içe adlı fonksiyon tanımlanamaz; kapanış için 'fn(x) => ...' yazın", "named functions cannot be nested; write 'fn(x) => ...' for a closure"),
    ("kapanış parametreleri 'inout' olamaz", "closure parameters cannot be 'inout'"),
    ("metinde eşleşmeyen '}}' (düz '}}' için '}}}}' yazın)", "unmatched '}}' in string (write '}}}}' for a literal '}}')"),
    ("metinde kapanmamış '{{' (düz '{{' için '{{{{' yazın)", "unclosed '{{' in string (write '{{{{' for a literal '{{')"),
    (
        "geçersiz biçim belirteci ':{}' (örnekler: {{x:.2}}, {{n:5}}, {{s:<10}}, {{n:08}}, {{n:x}}, {{s:*^9}})",
        "invalid format spec ':{}' (examples: {{x:.2}}, {{n:5}}, {{s:<10}}, {{n:08}}, {{n:x}}, {{s:*^9}})",
    ),
    ("{t} (metindeki '{{...}}' bir ifade olarak okunur; düz '{{' için '{{{{' yazın)", "{} ('{{...}}' in a string is read as an expression; write '{{{{' for a literal '{{')"),
    // ---- modüller ve paketler ----
    ("standart kütüphanede '{}' modülü yok (modüller: {})", "the standard library has no module '{}' (modules: {})"),
    ("'{}' paketi indirilmemiş; proje klasöründe 'alang fetch' çalıştırın", "package '{}' is not downloaded; run 'alang fetch' in the project folder"),
    (
        "'{}' adında bir paket yok; alang.toml dosyasına ekleyin (alang add {} --git <adres>) ya da dosya yolu verin (\"{}.al\")",
        "there is no package named '{}'; add it to alang.toml (alang add {} --git <url>) or give a file path (\"{}.al\")",
    ),
    ("standart kütüphanede '{}' yok", "the standard library has no '{}'"),
    ("'{}' okunamadı: {}", "could not read '{}': {}"),
    ("'{}' içe aktarılamadı: {}", "could not import '{}': {}"),
    ("'{}' modül adı bu dosyada zaten kullanılıyor", "module name '{}' is already used in this file"),
    ("'{}' bulunamadı", "'{}' not found"),
    ("playground'da yalnızca tek dosya vardır ({} kullanılamaz)", "the playground has a single file only ({} cannot be used)"),
    (
        "playground'da ağ, süreç, dosya sistemi ve C kütüphaneleri kullanılamaz ({}); programı bilgisayarınızda 'alang run' ile çalıştırın",
        "network, processes, the file system and C libraries are not available in the playground ({}); run the program on your computer with 'alang run'",
    ),
    // ---- tip denetimi ----
    ("'main' fonksiyonu bulunamadı", "function 'main' not found"),
    ("'main' parametre almamalı; dönüş tipi yok ya da int olmalı", "'main' must take no parameters and return nothing or int"),
    ("tip uyuşmazlığı: '{}' bekleniyordu, '{}' bulundu", "type mismatch: expected '{}', found '{}'"),
    ("tanımsız değişken '{}'", "undefined variable '{}'"),
    ("tanımsız fonksiyon '{}'", "undefined function '{}'"),
    ("'{}' zaten tanımlı (alang gölgelemeye izin vermez)", "'{}' is already defined (alang does not allow shadowing)"),
    ("'{}' {} argüman bekliyor, {} verildi", "'{}' expects {} arguments, {} given"),
    ("fonksiyon {} argüman bekliyor, {} verildi", "the function expects {} arguments, {} given"),
    ("'{}' tek argüman alır", "'{}' takes one argument"),
    ("'{}' '&' ile argüman almaz", "'{}' does not take '&' arguments"),
    ("'{}' adı zaten kullanılıyor", "the name '{}' is already used"),
    ("'{}' alanı birden fazla tanımlanmış", "field '{}' is defined more than once"),
    ("'{}' alanı birden fazla verildi", "field '{}' is given more than once"),
    ("'{}' alanı eksik", "field '{}' is missing"),
    ("'{}' aynı çağrıya birden fazla kez inout geçirilemez (dışlayıcılık kuralı)", "'{}' cannot be passed as inout more than once in the same call (exclusivity rule)"),
    ("'{}' bir değişken, fonksiyon değil ('{}' tipinde)", "'{}' is a variable, not a function (of type '{}')"),
    ("'{}' bir enum; değer oluşturmak için '{}::Varyant(...)' kullanın", "'{}' is an enum; use '{}::Variant(...)' to create a value"),
    ("'{}' bir enum; içindeki değerlere 'match' ile erişin", "'{}' is an enum; use 'match' to get at its values"),
    (
        "'{}' bir fonksiyon; çağırmak için '{}(...)' yazın ya da değer olarak bir fonksiyon tipine atayın",
        "'{}' is a function; write '{}(...)' to call it, or assign it to a function type to use it as a value",
    ),
    ("'{}' bir metot; 'x.{}(...)' biçiminde çağırın", "'{}' is a method; call it as 'x.{}(...)'"),
    ("'{}' bir sabit; değiştirilemez", "'{}' is a constant; it cannot be changed"),
    ("'{}' bir sabitin adı; başka bir ad seçin", "'{}' is the name of a constant; choose another name"),
    ("'{}' bir tip adı; trait için başka bir ad seçin", "'{}' is a type name; choose another name for the trait"),
    ("'{}' bir trait, tip değil; generic bir parametre kullanın: fn f<T: {}>(x: T)", "'{}' is a trait, not a type; use a generic parameter: fn f<T: {}>(x: T)"),
    ("'{}' birden fazla enum'da var ({}); 'Enum::{}' biçiminde yazın", "'{}' exists in more than one enum ({}); write 'Enum::{}'"),
    ("'{}' değiştirilemez; {t}", "'{}' cannot be changed; {}"),
    ("'{}' değiştirilemez", "'{}' cannot be changed"),
    ("değiştirmek için 'var' ile tanımlayın (parametreler için 'inout')", "declare it with 'var' to change it ('inout' for parameters)"),
    ("inout geçirmek için 'var' ile tanımlayın", "declare it with 'var' to pass it as inout"),
    ("'{}' metodunu çağırmak için 'var' ile tanımlayın", "declare it with 'var' to call the '{}' method"),
    ("'{}' enum'unda '{}' varyantı yok", "enum '{}' has no variant '{}'"),
    ("'{}' fonksiyonu her yolda değer döndürmüyor", "function '{}' does not return a value on every path"),
    ("'{}' fonksiyonu zaten tanımlı", "function '{}' is already defined"),
    ("'{}' inout parametre alıyor; değer olarak kullanılamaz", "'{}' takes inout parameters; it cannot be used as a value"),
    ("'{}' için '{}' tip parametresi çıkarılamadı; tip notu ekleyin (örn. let x: Option<int> = None;)", "could not infer type parameter '{1}' for '{0}'; add a type annotation (e.g. let x: Option<int> = None;)"),
    ("'{}' için '{}' trait'inin '{}' metodu uygulanmamış", "method '{2}' of trait '{1}' is not implemented for '{0}'"),
    ("'{}' için '{}' uygulanmış ama üst trait'i '{}' uygulanmamış; 'impl {} for {}' ekleyin", "'{1}' is implemented for '{0}' but its supertrait '{2}' is not; add 'impl {3} for {4}'"),
    ("'{}' işlemi için '{}' tipi Ord trait'ini uygulamalı (generic kodda: T: Ord)", "type '{1}' must implement the Ord trait for '{0}' (in generic code: T: Ord)"),
    ("'{}' işlemi '{}' ve '{}' tiplerine uygulanamaz{t}", "operator '{}' cannot be applied to '{}' and '{}'{}"),
    (" (dönüştürmek için to_int / to_float kullanın){t}", " (use to_int / to_float to convert){}"),
    (" (dönüştürmek için {} kullanın){t}", " (use {} to convert){}"),
    (" (tip parametresine sınır ekleyin: {}: {})", " (add a bound to the type parameter: {}: {})"),
    (
        " ('{}' için {} trait'ini uygulayın: impl {} for {} {{ fn {}(self, other: {}) -> {} {{ ... }} }})",
        " (implement the {1} trait for '{0}': impl {2} for {3} {{ fn {4}(self, other: {5}) -> {6} {{ ... }} }})",
    ),
    ("'{}' kapanış tarafından yakalandı; kapanışlar değerleri kopyalayarak yakalar ve bu kopyalar değiştirilemez (paylaşılan, değiştirilebilir bir değer için Shared::new(...) kullanın)", "'{}' was captured by a closure; closures capture values by copying them, and those copies cannot be changed (use Shared::new(...) for a shared, changeable value)"),
    ("'{}' metodu 'dyn {}' üzerinden çağrılamaz (statik, generic, 'inout self' alıyor ya da imzasında Self geçiyor)", "method '{}' cannot be called through 'dyn {}' (it is static, generic, takes 'inout self' or mentions Self in its signature)"),
    ("'{}' metodu '{}' trait'inde yok", "method '{}' is not in trait '{}'"),
    ("'{}' metodu alıcısını değiştirir; bir değişken üzerinde çağrılmalı", "method '{}' changes its receiver; it must be called on a variable"),
    ("'{}' metodu birden fazla trait sınırında var; belirsiz", "method '{}' exists in more than one trait bound; ambiguous"),
    ("'{}' metodu trait'te birden fazla tanımlanmış", "method '{}' is defined more than once in the trait"),
    ("'{}' metodunun '{}' sonucu veren bir uygulaması yok", "method '{}' has no implementation returning '{}'"),
    ("'{}' metodunun argümanlarla uyuşan uygulaması yok (uygulamalar: {})", "method '{}' has no implementation matching the arguments (implementations: {})"),
    ("'{}' metodunun imzası '{}' trait'indekiyle uyuşmuyor; beklenen: {}", "the signature of method '{}' does not match the one in trait '{}'; expected: {}"),
    ("'{}' parametresi birden fazla tanımlanmış", "parameter '{}' is defined more than once"),
    ("'{}' parametresinin tipi çıkarılamıyor; tipini yazın: fn({}: int) => ...", "cannot infer the type of parameter '{}'; write its type: fn({}: int) => ..."),
    ("'{}' sabiti zaten tanımlı", "constant '{}' is already defined"),
    ("'{}' statik bir fonksiyon; '{}(...)' biçiminde çağırın", "'{}' is a static function; call it as '{}(...)'"),
    ("'{}' statik bir metot; 'T::{}(...)' biçiminde çağırın", "'{}' is a static method; call it as 'T::{}(...)'"),
    ("'{}' struct'ında '{}' alanı yok", "struct '{}' has no field '{}'"),
    ("'{}' tip parametresi birden fazla kez yazılmış", "type parameter '{}' is written more than once"),
    ("'{}' tipi '{}' trait'ini birden fazla argümanla uyguluyor; '{}' çıkarılamıyor, tip notuyla belirtin", "type '{}' implements trait '{}' with more than one argument; '{}' cannot be inferred, give it with a type annotation"),
    ("'{}' tipi '{}' trait'ini uygulamıyor ('{}' için {}: {} gerekli; {t})", "type '{}' does not implement trait '{}' ('{}' requires {}: {}; {})"),
    ("'{}' tipi '{}' trait'ini uygulamıyor ('{}' için {}: {} gerekli)", "type '{}' does not implement trait '{}' ('{}' requires {}: {})"),
    ("'{}' tipi '{}' trait'ini uygulamıyor ({}: {} gerekli)", "type '{}' does not implement trait '{}' ({}: {} required)"),
    ("'{}' tipi '{}' trait'ini uygulamıyor; 'dyn {}' olarak kullanılamaz (bir 'impl {} for {}' bloğu ekleyin)", "type '{}' does not implement trait '{}'; it cannot be used as 'dyn {}' (add an 'impl {} for {}' block)"),
    ("'{}' tipi '{}' trait'ini uygulamıyor{t}", "type '{}' does not implement trait '{}'{}"),
    ("trait sınırı ekleyin: {}: {}", "add a trait bound: {}: {}"),
    ("'impl {} for {}' ekleyin", "add 'impl {} for {}'"),
    ("; trait sınırı ekleyin: {}: {}", "; add a trait bound: {}: {}"),
    ("'{}' tipi bir enum değil; varyant deseni kullanılamaz", "type '{}' is not an enum; a variant pattern cannot be used"),
    ("'{}' değişkeni kullanılmıyor (bilerek kullanılmıyorsa adını '_{}' yapın)", "variable '{}' is never used (if that is intended, name it '_{}')"),
    ("bu kol hiçbir zaman seçilmez: önceki '{}' kolu her değeri yakalar", "this arm can never be chosen: the earlier '{}' arm catches every value"),
    ("'{}', '{}' tipinin bir varyantı değil", "'{}' is not a variant of type '{}'"),
    ("'{}' tipi bir dizi değil; dizi deseni kullanılamaz", "type '{}' is not an array; an array pattern cannot be used"),
    ("bir dizi deseninde en fazla bir '..' olabilir", "an array pattern can contain at most one '..'"),
    ("'{}' tipi bir tuple değil; '.{}' yalnızca tuple'larda kullanılır", "type '{}' is not a tuple; '.{}' is only used on tuples"),
    ("'{}' tipi bir tuple değil; tuple deseni kullanılamaz", "type '{}' is not a tuple; a tuple pattern cannot be used"),
    ("'{}' tipi indekslenemez", "type '{}' cannot be indexed"),
    (
        "'{}' tipi kendini (doğrudan ya da dolaylı) değer olarak içeriyor; boyutu sonsuz olurdu. Döngü bir enum'dan geçmeli (örn. 'next: Option<Dugum>') ya da dizi ([T]) kullanılmalı",
        "type '{}' contains itself by value (directly or indirectly), so its size would be infinite. The cycle must go through an enum (e.g. 'next: Option<Node>') or an array ([T])",
    ),
    ("'{}' tipi zaten tanımlı", "type '{}' is already defined"),
    ("'{}' tipi {} tip argümanı alır, {} verildi", "type '{}' takes {} type arguments, {} given"),
    ("'{}' tipinde '{}' adında bir metot ya da varyant yok", "type '{}' has no method or variant named '{}'"),
    ("'{}' tipinde '{}' alanı yok", "type '{}' has no field '{}'"),
    ("'{}' tipinde bir değer döndürülmeli", "a value of type '{}' must be returned"),
    ("'{}' tipinde bir değer çağrılamaz", "a value of type '{}' cannot be called"),
    ("'{}' tipinin '{}' adında bir metodu yok{t}", "type '{}' has no method named '{}'{}"),
    (" ('{}' trait'ini uygulamayı düşünün)", " (consider implementing the '{}' trait)"),
    ("'{}' tipinin '{}' alanı iç bir alandır; tipin metotlarını kullanın", "field '{1}' of type '{0}' is internal; use the type's methods"),
    (
        "'{}' tipinin '{}' alanı özel; yalnızca tanımlandığı dosyada kullanılabilir (dışarıya açmak için alanın başına 'pub' yazın)",
        "field '{1}' of type '{0}' is private; it can only be used in the file that defines it (write 'pub' before the field to export it)",
    ),
    ("'{}' tipinin alanı yok", "type '{}' has no fields"),
    ("'{}' tipinin metodu yok", "type '{}' has no methods"),
    ("'{}' tipinin statik metodu yok", "type '{}' has no static methods"),
    ("'{}' trait'i '{}' için zaten uygulanmış", "trait '{}' is already implemented for '{}'"),
    ("'{}' trait'i kendi üst trait'i olamaz (döngü)", "trait '{}' cannot be its own supertrait (cycle)"),
    ("'{}' trait'i zaten tanımlı", "trait '{}' is already defined"),
    ("'{}' trait'i {} tip argümanı alır: '{}<...>' yazın", "trait '{}' takes {} type arguments: write '{}<...>'"),
    ("'{}' trait'i {} tip argümanı alır, {} verildi", "trait '{}' takes {} type arguments, {} given"),
    ("'{}' generic bir trait değil; tip argümanı verilemez", "'{}' is not a generic trait; it cannot take type arguments"),
    ("'{}' trait örnekleri sonsuz bir zincir oluşturuyor", "instances of trait '{}' form an infinite chain"),
    (
        "'dyn' tipinde trait argümanı tip parametresi ('{}') olamaz; somut bir tip yazın (örn. dyn {}<int>) ya da bir trait sınırı kullanın",
        "a trait argument of a 'dyn' type cannot be a type parameter ('{}'); write a concrete type (e.g. dyn {}<int>) or use a trait bound",
    ),
    ("'{}' tuple'ı {} eleman taşır, desende {} verildi", "tuple '{}' has {} elements, the pattern gives {}"),
    ("'{}' tuple'ında {}. eleman yok (elemanlar: 0..{})", "tuple '{}' has no element {} (elements: 0..{})"),
    ("'{}' varyantı birden fazla tanımlanmış", "variant '{}' is defined more than once"),
    ("'{}' varyantı değer taşımaz", "variant '{}' carries no value"),
    ("'{}' varyantı {} değer bekliyor, {} verildi", "variant '{}' expects {} values, {} given"),
    ("'{}' varyantı {} değer taşır, desende {} verildi", "variant '{}' carries {} values, the pattern gives {}"),
    ("'{}' yerleşik bir fonksiyon adıdır", "'{}' is the name of a built-in function"),
    ("'{}' yerleşik bir metot; başka bir ad seçin", "'{}' is a built-in method; choose another name"),
    ("'{}' yerleşik bir tip adıdır", "'{}' is the name of a built-in type"),
    ("'{}' çağrısı belirsiz: birden fazla uygulama uyuyor ({}); sonucu bir tip notuyla belirtin (örn. let x: int = ...)", "call to '{}' is ambiguous: more than one implementation fits ({}); give the result a type annotation (e.g. let x: int = ...)"),
    ("'{}' özel bir {t}; yalnızca tanımlandığı dosyada kullanılabilir (dışarıya açmak için başına 'pub' yazın)", "'{}' is a private {}; it can only be used in the file that defines it (write 'pub' before it to export it)"),
    ("fonksiyon", "function"),
    ("metot", "method"),
    ("tip", "type"),
    ("sabit", "constant"),
    ("trait", "trait"),
    ("'{}=' sonucu '{}' tipinde, hedef '{}' tipinde", "the result of '{}=' has type '{}', the target has type '{}'"),
    ("'|' ile birleştirilen desenler değişken bağlayamaz", "patterns joined with '|' cannot bind variables"),
    ("atanabilir bir yer (değişken, alan ya da dizi elemanı) bekleniyordu", "expected an assignable place (a variable, field or array element)"),
    ("bilinmeyen tip '{}' için impl", "impl for unknown type '{}'"),
    ("bilinmeyen tip '{}'", "unknown type '{}'"),
    ("bilinmeyen struct '{}'", "unknown struct '{}'"),
    ("bilinmeyen trait '{}'", "unknown trait '{}'"),
    ("bilinmeyen üst trait '{}'", "unknown supertrait '{}'"),
    ("boş dizinin tipi çıkarılamıyor; tip notu ekleyin: let a: [int] = [];", "cannot infer the type of an empty array; add a type annotation: let a: [int] = [];"),
    ("bu dal bir değer üretmeli", "this branch must produce a value"),
    ("bu dal bir değer üretmiyor; dalın son satırı noktalı virgülsüz bir ifade olmalı", "this branch produces no value; its last line must be an expression without a semicolon"),
    ("bu fonksiyon değer döndürmez", "this function does not return a value"),
    ("bu ifadenin değeri yok (void)", "this expression has no value (void)"),
    ("bu kapanış {} parametre almalı, {} yazılmış", "this closure must take {} parameters, {} written"),
    ("bu parametre 'inout' değil; '&' işaretini kaldırın", "this parameter is not 'inout'; remove the '&'"),
    ("bu parametre 'inout'; argümanı '&' ile geçirin", "this parameter is 'inout'; pass the argument with '&'"),
    ("desen '{}' enum'una ait, ama eşleşen değer '{}' tipinde", "the pattern belongs to enum '{}', but the matched value has type '{}'"),
    ("değeri olmayan bir ifade diziye konamaz", "an expression without a value cannot be put in an array"),
    ("değeri olmayan bir ifade eşleştirilemez", "an expression without a value cannot be matched"),
    ("değeri olmayan bir ifade kullanılamaz", "an expression without a value cannot be used"),
    ("değeri olmayan bir ifade metne yerleştirilemez", "an expression without a value cannot be put in a string"),
    ("döngü etiketi '{} bulunamadı (etiket döngünün başına yazılır: '{}: for ...)", "loop label '{} not found (a label goes in front of the loop: '{}: for ...)"),
    ("döngü etiketi '{} zaten kullanımda (iç içe döngüler farklı etiketler almalı)", "loop label '{} is already in use (nested loops need different labels)"),
    (
        "extern fonksiyon '{}' tipini döndüremez (izin verilenler: void, int, i8...u64, float, bool, str, Result<..., str>)",
        "an extern function cannot return type '{}' (allowed: void, int, i8...u64, float, bool, str, Result<..., str>)",
    ),
    ("extern fonksiyon parametreleri 'inout' olamaz", "extern function parameters cannot be 'inout'"),
    ("extern fonksiyon parametresi '{}' tipinde olamaz (izin verilenler: int, i8...u64, float, bool, str, [str])", "an extern function parameter cannot have type '{}' (allowed: int, i8...u64, float, bool, str, [str])"),
    ("fonksiyon değerlerine '&' ile argüman geçirilemez", "arguments cannot be passed with '&' to function values"),
    ("fonksiyonlar karşılaştırılamaz", "functions cannot be compared"),
    ("join() yalnızca [str] dizilerinde çalışır, '{}' verildi", "join() only works on [str] arrays, got '{}'"),
    ("kapanış her yolda değer döndürmüyor", "the closure does not return a value on every path"),
    ("match tüm durumları kapsamıyor (eksik: {}); eksikleri ekleyin ya da '_' kolu kullanın", "match does not cover every case (missing: {}); add the missing cases or use a '_' arm"),
    ("metin üzerinde döngü için .chars() kullanın: for c in s.chars() {{ ... }}", "use .chars() to loop over a string: for c in s.chars() {{ ... }}"),
    ("metinler değiştirilemez ve indekslenemez; s.substr(i, j) ya da s.chars() kullanın", "strings cannot be changed or indexed; use s.substr(i, j) or s.chars()"),
    ("metinler indekslenemez; s.substr(i, i + 1) ya da s.chars() kullanın", "strings cannot be indexed; use s.substr(i, i + 1) or s.chars()"),
    ("sabitin değeri doğrudan yazılmış bir değer olmalı (örn. 42, 3.14, \"metin\")", "a constant's value must be a literal (e.g. 42, 3.14, \"text\")"),
    ("sabitler yalnızca tamsayı, float, bool ya da str olabilir", "constants can only be integers, float, bool or str"),
    ("sort() argüman almaz", "sort() takes no arguments"),
    ("sort() için dizinin eleman tipi '{}' Ord trait'ini uygulamalı (ya da sort_by kullanın)", "for sort() the element type '{}' must implement the Ord trait (or use sort_by)"),
    ("sort() yalnızca int, float ve str dizilerinde çalışır, '{}' verildi", "sort() only works on int, float and str arrays, got '{}'"),
    ("spawn bir fonksiyon alır: spawn(fn() => ...)", "spawn takes a function: spawn(fn() => ...)"),
    ("spawn parametresiz bir fonksiyon ister (fn() => ...), '{}' verildi", "spawn needs a function without parameters (fn() => ...), got '{}'"),
    ("to_float int ya da float ister, '{}' verildi (metinler için parse_float kullanın)", "to_float needs an int or float, got '{}' (use parse_float for strings)"),
    ("to_int bir sayı ister, '{}' verildi (metinler için parse_int kullanın)", "to_int needs a number, got '{}' (use parse_int for strings)"),
    ("abs int ya da float ister, '{}' verildi", "abs needs an int or float, got '{}'"),
    ("trait metotları tip üzerinden çağrılır: 'Tip::{}(...)' ya da generic kodda 'T::{}(...)'", "trait methods are called through a type: 'Type::{}(...)' or 'T::{}(...)' in generic code"),
    ("varyant oluştururken '&' kullanılmaz", "'&' is not used when building a variant"),
    ("yerleşik '{}' fonksiyonu değer olarak kullanılamaz; bir kapanış yazın: fn(x) => {}(x)", "built-in function '{}' cannot be used as a value; write a closure: fn(x) => {}(x)"),
    (
        "yerleşik tipler için 'impl Show' yazılamaz; '{}' tanımındaki '{}: Show' sınırını kaldırıp x.show() yerine to_str(x) kullanın (to_str her tipte çalışır)",
        "'impl Show' cannot be written for built-in types; remove the '{1}: Show' bound in '{0}' and use to_str(x) instead of x.show() (to_str works on every type)",
    ),
    ("yerleşik tiplerin gösterimi değiştirilemez", "the display of built-in types cannot be changed"),
    ("{} değeri '{}' tipine sığmıyor ({}..{})", "value {} does not fit in type '{}' ({}..{})"),
    ("{} sayısı int'e sığmıyor (int 64 bit işaretlidir); u64 tipinde kullanın: let x: u64 = {};", "{} does not fit in int (int is a signed 64-bit type); use it as u64: let x: u64 = {};"),
    ("{}(x) bir tamsayı ister, '{}' verildi (float için önce to_int kullanın)", "{}(x) needs an integer, got '{}' (for a float use to_int first)"),
    ("çok fazla generic örnek oluştu (sonsuz generic özyineleme olabilir)", "too many generic instances (there may be infinite generic recursion)"),
    ("'Self' yalnızca trait ve impl blokları içinde kullanılabilir", "'Self' can only be used inside trait and impl blocks"),
    ("'break' ve 'continue' yalnızca döngü içinde kullanılabilir", "'break' and 'continue' can only be used inside a loop"),
    ("'dyn {}' tipinin '{}' adında bir metodu yok", "type 'dyn {}' has no method named '{}'"),
    ("'dyn {}': '{}' adında bir trait yok", "'dyn {}': there is no trait named '{}'"),
    ("'else' dalı olmayan bir 'if' değer üretemez; bir 'else' dalı ekleyin", "an 'if' without an 'else' branch cannot produce a value; add an 'else' branch"),
    ("'for ... in' '{}' tipinde gezinemez; tip parametresine sınır ekleyin: {}: Iterator<Eleman>", "'for ... in' cannot iterate over type '{}'; add a bound to the type parameter: {}: Iterator<Item>"),
    (
        "'for ... in' bir dizi, aralık (a..b) ya da next(inout self) -> Option<T> metodu olan bir tip ister, '{}' verildi",
        "'for ... in' needs an array, a range (a..b) or a type with a next(inout self) -> Option<T> method, got '{}'",
    ),
    ("'for ... in' için '{}' tipinin next() metodu Option<T> döndürmeli ('{}' döndürüyor)", "for 'for ... in', the next() method of type '{}' must return Option<T> (it returns '{}')"),
    ("'!' işlemi '{}' tipine uygulanamaz (bool ya da int bekleniyordu)", "operator '!' cannot be applied to type '{}' (expected bool or int)"),
    ("'-' işlemi '{}' tipine uygulanamaz ('{}' için Neg trait'ini uygulayın: impl Neg for {} {{ fn neg(self) -> {} {{ ... }} }})", "operator '-' cannot be applied to type '{}' (implement the Neg trait for '{}': impl Neg for {} {{ fn neg(self) -> {} {{ ... }} }})"),
    ("'-' işlemi '{}' tipine uygulanamaz (tip parametresine sınır ekleyin: {}: Neg)", "operator '-' cannot be applied to type '{}' (add a bound to the type parameter: {}: Neg)"),
    ("'-' işlemi işaretsiz '{}' tipine uygulanamaz", "operator '-' cannot be applied to the unsigned type '{}'"),
    ("'-' işlemi '{}' tipine uygulanamaz", "operator '-' cannot be applied to type '{}'"),
    ("'..' tabanı '{}' tipinde olmalı, '{}' verildi", "the '..' base must have type '{}', got '{}'"),
    ("':{}' biçimi '{}' tipine uygulanamaz ({t})", "format ':{}' cannot be applied to type '{}' ({})"),
    ("'.n' hassasiyeti yalnızca float içindir", "'.n' precision is only for float"),
    ("x, X, b ve o yalnızca tamsayılar içindir", "x, X, b and o are only for integers"),
    ("'+' ve '0' yalnızca sayılar içindir", "'+' and '0' are only for numbers"),
    ("hassasiyet en fazla 17 basamak olabilir", "precision can be at most 17 digits"),
    ("'?' hata tipi uyuşmuyor: ifade '{}' hatası taşıyor, fonksiyon '{}' döndürüyor", "'?' error types do not match: the expression carries a '{}' error, the function returns '{}'"),
    ("'?' yalnızca Option ya da Result değerlerine uygulanabilir, '{}' verildi", "'?' can only be applied to Option or Result values, got '{}'"),
    ("'?' yalnızca {} döndüren fonksiyonlarda kullanılabilir", "'?' can only be used in functions that return {}"),
    ("'{}' özel; yalnızca tanımlandığı dosyada kullanılabilir", "'{}' is private; it can only be used in the file that defines it"),
    ("iç hata: {t}", "internal error: {}"),
    // ---- çalışma zamanı (yorumlayıcı) ----
    ("indeks sınır dışı: indeks {}, uzunluk {}", "index out of bounds: index {}, length {}"),
    ("geçersiz aralık: [{}, {}), uzunluk {}", "invalid range: [{}, {}), length {}"),
    ("toplama taşması", "addition overflow"),
    ("çıkarma taşması", "subtraction overflow"),
    ("çarpma taşması", "multiplication overflow"),
    ("bölme taşması", "division overflow"),
    ("sıfıra bölme", "division by zero"),
    ("eksi taşması", "negation overflow"),
    ("abs taşması", "abs overflow"),
    ("kaydırma miktarı 0 ile {} arasında olmalı", "shift amount must be between 0 and {}"),
    ("boş diziden pop() yapılamaz", "pop() on an empty array"),
    ("yığın taşması: özyineleme çok derin", "stack overflow: recursion too deep"),
    ("yığın taşması", "stack overflow"),
    ("geçersiz görev", "invalid task"),
    ("kilitlenme: görev kendi sonucunu bekliyor", "deadlock: a task is waiting for its own result"),
    ("görev zaten beklendi ya da bırakıldı (join/detach bir kez çağrılabilir)", "task already joined or detached (join/detach can be called once)"),
    ("geçersiz kanal", "invalid channel"),
    ("kapalı bir kanala send() yapılamaz", "send() on a closed channel"),
    ("kanal zaten kapalı (close() bir kez çağrılabilir)", "channel already closed (close() can be called once)"),
    ("kilitlenme: boş kanaldan recv() bekleniyor ama ona yazabilecek çalışmamış görev yok", "deadlock: recv() is waiting on an empty channel but no task that could write to it is left to run"),
    ("değer int aralığına sığmıyor", "value does not fit in int"),
    ("float değeri int'e sığmıyor", "float value does not fit in int"),
    ("değer {} aralığına sığmıyor", "value does not fit in {}"),
    ("assert başarısız (satır {})", "assertion failed (line {})"),
    ("assert başarısız: {}", "assertion failed: {}"),
    ("rand: alt sınır üst sınırdan büyük", "rand: lower bound is greater than upper bound"),
    ("split: ayraç boş olamaz (karakterler için chars() kullanın)", "split: separator cannot be empty (use chars() for characters)"),
    ("from_byte: bayt 0-255 aralığında olmalı, {} verildi", "from_byte: byte must be in 0-255, got {}"),
    ("chr: geçersiz kod noktası {}", "chr: invalid code point {}"),
    ("repeat: negatif tekrar sayısı", "repeat: negative count"),
    ("C fonksiyonu '{}' bu ortamda çalıştırılamaz", "C function '{}' cannot run in this environment"),
    ("C fonksiyonu '{}' yorumlayıcıda çalıştırılamaz; programı 'alang run' ile çalıştırın", "C function '{}' cannot run in the interpreter; run the program with 'alang run'"),
    ("geçersiz ya da kapatılmış tanıtıcı", "invalid or closed handle"),
    ("zaman aşımı", "timed out"),
    ("geçersiz port: {}", "invalid port: {}"),
    ("adres çözümlenemedi: {} ({})", "could not resolve address: {} ({})"),
    ("adres çözümlenemedi: {}", "could not resolve address: {}"),
    ("bağlanılamadı", "could not connect"),
    ("recv: uzunluk pozitif olmalı", "recv: length must be positive"),
    ("zaman aşımı negatif olamaz", "timeout cannot be negative"),
    ("'{}' çalıştırılamadı: {}", "could not run '{}': {}"),
    ("ortam değişkeni tanımlı değil: {}", "environment variable not set: {}"),
    ("klasör oluşturulamadı (aynı adda bir dosya var)", "could not create directory (a file with that name exists)"),
    ("yazma tamamlanamadı", "write incomplete"),
    // ---- komut satırı ----
    ("bu klasörde (ya da üstlerinde) alang.toml yok; 'alang init' ile proje oluşturun", "no alang.toml in this folder (or above it); create a project with 'alang init'"),
    ("  atlandı (zaten var): {}", "  skipped (already exists): {}"),
    ("{} yazılamadı: {}", "could not write {}: {}"),
    ("bağımlılıklar indiriliyor...", "fetching dependencies..."),
    ("geçersiz proje adı '{}' (harf, rakam, _ ve - kullanın)", "invalid project name '{}' (use letters, digits, _ and -)"),
    ("oluşturuldu: {}/ (çalıştırmak için: cd {} && alang run)", "created: {}/ (to run it: cd {} && alang run)"),
    ("oluşturuldu: {}", "created: {}"),
    ("geçersiz paket adı '{}'", "invalid package name '{}'"),
    ("bilinmeyen ya da eksik seçenek: {}", "unknown or missing option: {}"),
    ("--git <adres> ya da --path <klasör> seçeneklerinden biri gerekli", "one of --git <url> or --path <folder> is required"),
    ("eklendi: {} (kullanmak için: import \"{}\";)", "added: {} (to use it: import \"{}\";)"),
    ("kaldırıldı: {}", "removed: {}"),
    ("hata yok: {}", "no errors: {}"),
    ("bilinmeyen argüman: {}", "unknown argument: {}"),
    ("yazıldı: {}", "written: {}"),
    ("'{}' adında bir standart modül yok", "there is no standard module named '{}'"),
    ("bilinmeyen komut: {}", "unknown command: {}"),
    ("program çalıştırılamadı: {}", "could not run the program: {}"),
    ("atlandı (sözcük hatası var, önce 'alang check'): {}", "skipped (has a syntax error, run 'alang check' first): {}"),
    ("iç hata: biçimlendirme {} dosyasının anlamını değiştirirdi; lütfen bildirin", "internal error: formatting would change the meaning of {}; please report it"),
    ("biçimsiz: {}", "not formatted: {}"),
    ("biçimlendirildi: {}", "formatted: {}"),
    ("  BAŞARISIZ   {} ({} ms)", "  FAILED      {} ({} ms)"),
    ("  başarılı    {} ({} ms)", "  ok          {} ({} ms)"),
    ("test programı çalıştırılamadı: {}", "could not run the test program: {}"),
    ("test bulunamadı (test_ ile başlayan, parametresiz fonksiyonlar)", "no tests found (functions without parameters whose names start with test_)"),
    ("\nsonuç: {} başarılı, {} başarısız", "\nresult: {} passed, {} failed"),
    ("iş parçacığı başlatılamadı", "could not start a thread"),
    ("{} derleniyor (yalnızca ilk kullanımda)...", "compiling {} (first use only)..."),
    ("önbellek klasörü oluşturulamadı ({}): {}", "could not create the cache folder ({}): {}"),
    ("{} derlenemedi", "could not compile {}"),
    ("C derleyicisi '{}' çalıştırılamadı: {}", "could not run the C compiler '{}': {}"),
    ("geçici C dosyası yazılamadı: {}", "could not write the temporary C file: {}"),
    ("C derleyicisi başarısız oldu (bu bir alang derleyici hatasıdır; C kodu: {})", "the C compiler failed (this is a bug in the alang compiler; C code: {})"),
    ("C derleyicisi bulunamadı{t}", "no C compiler found{}"),
    ("derlendi: {}", "compiled: {}"),
    ("{}. satır: geçersiz kaçış dizisi", "line {}: invalid escape sequence"),
    ("{}. satır: kapanmamış metin", "line {}: unterminated string"),
    ("{}. satır: '=' eksik", "line {}: missing '='"),
    ("{}. satır: 'anahtar = değer' bekleniyordu", "line {}: expected 'key = value'"),
    ("{}. satır: değerden sonra beklenmeyen '{}'", "line {}: unexpected '{}' after the value"),
    ("{} okunamadı: {}", "could not read {}: {}"),
    ("{}: '{}' bağımlılığı için 'git' ya da 'path' gerekli", "{}: dependency '{}' needs 'git' or 'path'"),
    ("git çalıştırılamadı ({}); paketleri indirmek için git gerekli", "could not run git ({}); git is needed to download packages"),
    ("git {} başarısız: {}", "git {} failed: {}"),
    ("{}: '{}' bulunamadı", "{}: '{}' not found"),
    ("{} oluşturulamadı: {}", "could not create {}: {}"),
    ("'{}' paketi bulunamadı: {} içinde lib.al yok", "package '{}' not found: no lib.al in {}"),
    ("'{}' adında iki farklı paket var ({} ve {}); birini yeniden adlandırın", "there are two different packages named '{}' ({} and {}); rename one of them"),
    ("'{}' bir alang paketi değil: {} içinde lib.al yok", "'{}' is not an alang package: no lib.al in {}"),
    ("'{}' bağımlılığı yok", "there is no dependency '{}'"),
    // ---- genel kalıplar (en sonda) ----
    ("{t} bekleniyordu, '{}' bulundu", "expected {}, found '{}'"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ceviri() {
        set_english(true);
        assert_eq!(t("tanımsız değişken 'x'"), "undefined variable 'x'");
        assert_eq!(t("ifade bekleniyordu, '}' bulundu"), "expected an expression, found '}'");
        assert_eq!(t("'+' işlemi 'int' ve 'float' tiplerine uygulanamaz (dönüştürmek için to_int / to_float kullanın)"), "operator '+' cannot be applied to 'int' and 'float' (use to_int / to_float to convert)");
        assert_eq!(t("'Kutu' için 'Show' trait'inin 'show' metodu uygulanmamış"), "method 'show' of trait 'Show' is not implemented for 'Kutu'");
        assert_eq!(t("hiç bilinmeyen"), "hiç bilinmeyen");
        assert_eq!(t("'ifade' sabiti zaten tanımlı"), "constant 'ifade' is already defined");
        set_english(false);
        assert_eq!(t("tanımsız değişken 'x'"), "tanımsız değişken 'x'");
    }
}
