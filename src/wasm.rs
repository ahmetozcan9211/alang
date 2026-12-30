//! Tarayıcıdaki playground için WebAssembly arayüzü.
//!
//! JavaScript tarafı `alloc` ile bellek alır, kaynak kodu oraya yazar ve
//! `run` / `check` / `emit_c` çağırır. Sonuç JSON olarak döner: işaretçisi
//! dönüş değeridir, uzunluğu `result_len()` ile alınır.

use crate::checker::{self, Checked};
use crate::error::{Error, SourceMap};
use crate::interp::{self, Host, Outcome};
use crate::lsp::{write_json, Json};
use crate::{ast, codegen, load_source, Loader, PRELUDE};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

#[link(wasm_import_module = "env")]
extern "C" {
    /// Unix zamanı (milisaniye): `Date.now()`.
    fn al_now() -> f64;
    /// [0, 1) aralığında rastgele sayı: `Math.random()`.
    fn al_random() -> f64;
    /// Program çıktısı: anında JavaScript'e aktarılır (program yarıda kalsa da kaybolmaz).
    fn al_write(p: *const u8, n: usize);
}

thread_local! {
    static RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Çıktı sınırı (sonsuz döngüde yazdırma tarayıcıyı boğmasın).
const MAX_OUTPUT: usize = 4 << 20;

#[no_mangle]
pub extern "C" fn alloc(n: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(n.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `p` ve `n`, daha önce `alloc(n)` ile alınmış bir bloğu göstermelidir.
#[no_mangle]
pub unsafe extern "C" fn dealloc(p: *mut u8, n: usize) {
    drop(Vec::from_raw_parts(p, 0, n.max(1)));
}

#[no_mangle]
pub extern "C" fn result_len() -> usize {
    RESULT.with(|r| r.borrow().len())
}

unsafe fn text(p: *const u8, n: usize) -> String {
    String::from_utf8_lossy(std::slice::from_raw_parts(p, n)).into_owned()
}

fn finish(v: Json) -> *const u8 {
    let mut out = String::new();
    write_json(&v, &mut out);
    RESULT.with(|r| {
        *r.borrow_mut() = out.into_bytes();
        r.borrow().as_ptr()
    })
}

fn obj(kv: Vec<(&str, Json)>) -> Json {
    Json::Obj(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn st(s: impl Into<String>) -> Json {
    Json::Str(s.into())
}

/// Kaynağı ayrıştırıp denetler. Playground'da tek dosya vardır; `import` desteklenmez.
fn front(src: &str) -> (SourceMap, Result<Checked, Vec<Error>>) {
    let mut sm = SourceMap::default();
    let mut prog = ast::Program::default();
    let no_files = |p: &Path| -> std::io::Result<String> {
        Err(std::io::Error::other(format!(
            "playground'da yalnızca tek dosya vardır ({} kullanılamaz)",
            p.display()
        )))
    };
    let ld = Loader::new(&no_files);
    let mut seen = crate::Seen::default();
    if let Err(e) = load_source("<prelude>".into(), PRELUDE.into(), &mut sm, &mut prog, &mut seen, &ld) {
        return (sm, Err(vec![e]));
    }
    if let Err(e) = load_source("main.al".into(), src.to_string(), &mut sm, &mut prog, &mut seen, &ld) {
        return (sm, Err(vec![e]));
    }
    let r = checker::check(prog);
    (sm, r)
}

/// Derleme hataları: metin (terminal biçiminde) ve editör işaretleri için konumlar.
fn errors_json(sm: &SourceMap, errs: &[Error]) -> (Json, Json) {
    let mut txt = String::new();
    let mut list = vec![];
    for e in errs {
        txt.push_str(&sm.render(e));
        if e.span.file == 1 {
            list.push(obj(vec![
                ("line", Json::Num(e.span.line as f64)),
                ("col", Json::Num(e.span.col as f64)),
                ("msg", st(crate::i18n::t(&e.msg))),
            ]));
        }
    }
    if !errs.is_empty() {
        txt.push_str(&format!("\n{}\n", crate::i18n::summary(errs.len())));
    }
    (st(txt), Json::Arr(list))
}

struct WebHost {
    written: usize,
    truncated: bool,
    stdin: Vec<u8>,
    pos: usize,
    files: HashMap<Vec<u8>, Vec<u8>>,
}

impl Host for WebHost {
    fn write(&mut self, b: &[u8]) {
        let room = MAX_OUTPUT.saturating_sub(self.written);
        let n = room.min(b.len());
        if n < b.len() {
            self.truncated = true;
        }
        if n > 0 {
            unsafe { al_write(b.as_ptr(), n) };
            self.written += n;
        }
    }
    fn read_line(&mut self) -> Option<Vec<u8>> {
        if self.pos >= self.stdin.len() {
            return None;
        }
        let rest = &self.stdin[self.pos..];
        let end = rest.iter().position(|&c| c == b'\n');
        let line = rest[..end.unwrap_or(rest.len())].to_vec();
        self.pos += end.map_or(rest.len(), |e| e + 1);
        Some(line)
    }
    fn read_file(&mut self, path: &[u8]) -> Result<Vec<u8>, String> {
        self.files.get(path).cloned().ok_or_else(|| "No such file or directory".to_string())
    }
    fn write_file(&mut self, path: &[u8], data: &[u8]) -> Result<(), String> {
        self.files.insert(path.to_vec(), data.to_vec());
        Ok(())
    }
    fn args(&self) -> Vec<Vec<u8>> {
        vec![]
    }
    fn clock_ms(&mut self) -> i64 {
        unsafe { al_now() as i64 }
    }
    fn seed(&mut self) -> u64 {
        unsafe { (al_random() * 9007199254740992.0) as u64 ^ (al_now() as u64).wrapping_mul(0x9E3779B97F4A7C15) }
    }
    fn sys(&mut self, name: &str, _args: &[crate::sys::Arg]) -> Result<crate::sys::Val, String> {
        Err(crate::i18n::t(&format!(
            "playground'da ağ, süreç, dosya sistemi ve C kütüphaneleri kullanılamaz ({}); programı bilgisayarınızda 'alang run' ile çalıştırın",
            name
        )))
    }
}

/// Programı denetler ve yorumlayıcıyla çalıştırır.
///
/// # Safety
/// İşaretçiler `alloc` ile alınmış ve verilen uzunlukta geçerli UTF-8 içermelidir.
#[no_mangle]
pub unsafe extern "C" fn run(src: *const u8, src_len: usize, input: *const u8, input_len: usize, max_steps: f64) -> *const u8 {
    let src = text(src, src_len);
    let input = std::slice::from_raw_parts(input, input_len).to_vec();
    let (sm, r) = front(&src);
    let checked = match r {
        Ok(c) => c,
        Err(errs) => {
            let (t, l) = errors_json(&sm, &errs);
            return finish(obj(vec![("ok", Json::Bool(false)), ("errors", t), ("diags", l)]));
        }
    };
    let mut host = WebHost { written: 0, truncated: false, stdin: input, pos: 0, files: HashMap::new() };
    // asıl derinlik sınırı tarayıcının yığınıdır; aşılırsa JavaScript tarafı "yığın taşması" bildirir
    let outcome = interp::run(&checked, &mut host, max_steps as u64, 100_000);
    let (exit, panic, limit) = match outcome {
        Outcome::Exit(n) => (n, Json::Null, false),
        Outcome::Panic(m) => (101, st(crate::i18n::t(&m)), false),
        Outcome::Limit => (101, Json::Null, true),
    };
    finish(obj(vec![
        ("ok", Json::Bool(true)),
        ("truncated", Json::Bool(host.truncated)),
        ("exit", Json::Num(exit as f64)),
        ("panic", panic),
        ("limit", Json::Bool(limit)),
    ]))
}

/// Mesaj dili: 1 İngilizce, 0 Türkçe.
#[no_mangle]
pub extern "C" fn set_lang(en: u32) {
    crate::i18n::set_english(en != 0);
}

/// Yalnızca denetler (editördeki hata işaretleri için).
///
/// # Safety
/// `run` ile aynı.
#[no_mangle]
pub unsafe extern "C" fn check(src: *const u8, src_len: usize) -> *const u8 {
    let (sm, r) = front(&text(src, src_len));
    let errs = r.err().unwrap_or_default();
    let (t, l) = errors_json(&sm, &errs);
    finish(obj(vec![("ok", Json::Bool(errs.is_empty())), ("errors", t), ("diags", l)]))
}

/// Üretilen C kodu.
///
/// # Safety
/// `run` ile aynı.
#[no_mangle]
pub unsafe extern "C" fn emit_c(src: *const u8, src_len: usize) -> *const u8 {
    let (sm, r) = front(&text(src, src_len));
    match r {
        Ok(c) => finish(obj(vec![("ok", Json::Bool(true)), ("c", st(codegen::generate(&c)))])),
        Err(errs) => {
            let (t, l) = errors_json(&sm, &errs);
            finish(obj(vec![("ok", Json::Bool(false)), ("errors", t), ("diags", l)]))
        }
    }
}
