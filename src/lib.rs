//! alang derleyicisinin kütüphanesi: komut satırı aracı (`alang`), dil sunucusu
//! ve tarayıcıdaki playground (WebAssembly) bunu kullanır.

pub mod ast;
pub mod checker;
pub mod codegen;
pub mod error;
pub mod interp;
pub mod lexer;
pub mod lsp;
pub mod modules;
pub mod parser;
pub mod fmt;
pub mod doc;
pub mod i18n;
pub mod pkg;
pub mod sys;
pub mod traitgen;
pub mod types;
#[cfg(target_arch = "wasm32")]
mod wasm;

use error::{Error, SourceMap};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Her programa eklenen standart prelude (alang ile yazılmıştır).
pub const PRELUDE: &str = include_str!("prelude.al");

pub fn read_disk(p: &Path) -> std::io::Result<String> {
    fs::read_to_string(p)
}

/// Derleyiciyle gelen standart kütüphane modülleri (`import "std/net";`).
pub const STD: &[(&str, &str)] = &[
    ("net", include_str!("std/net.al")),
    ("http", include_str!("std/http.al")),
    ("json", include_str!("std/json.al")),
    ("process", include_str!("std/process.al")),
    ("fs", include_str!("std/fs.al")),
];

/// Standart kütüphanenin C dosyaları (`extern include "net.c";`).
pub const STD_C: &[(&str, &str)] = &[
    ("handles.c", include_str!("std/handles.c")),
    ("net.c", include_str!("std/net.c")),
    ("os.c", include_str!("std/os.c")),
];

/// İçe aktarmaları çözmek için gerekenler.
pub struct Loader<'a> {
    /// Dosya okuyucu (dil sunucusu, editörde açık ama kaydedilmemiş dosyaları da böyle verir).
    pub read: &'a dyn Fn(&Path) -> std::io::Result<String>,
    /// Paket adı → paketin kök klasörü (`alang.toml` bağımlılıkları).
    pub deps: std::collections::HashMap<String, PathBuf>,
}

impl<'a> Loader<'a> {
    pub fn new(read: &'a dyn Fn(&Path) -> std::io::Result<String>) -> Self {
        Loader { read, deps: Default::default() }
    }
}

enum Target {
    Std(&'static str, &'static str),
    File(PathBuf),
}

fn resolve_import(dir: &Path, imp: &str, ld: &Loader) -> Result<Target, String> {
    if let Some(m) = imp.strip_prefix("std/") {
        let m = m.strip_suffix(".al").unwrap_or(m);
        return match STD.iter().find(|(n, _)| *n == m) {
            Some((n, src)) => Ok(Target::Std(n, src)),
            None => Err(format!(
                "standart kütüphanede '{}' modülü yok (modüller: {})",
                m,
                STD.iter().map(|(n, _)| format!("std/{n}")).collect::<Vec<_>>().join(", ")
            )),
        };
    }
    let (first, rest) = imp.split_once('/').unwrap_or((imp, ""));
    if let Some(root) = ld.deps.get(first) {
        if !root.is_dir() {
            return Err(format!("'{}' paketi indirilmemiş; proje klasöründe 'alang fetch' çalıştırın", first));
        }
        return Ok(Target::File(if rest.is_empty() { root.join("lib.al") } else { root.join(rest) }));
    }
    if dir.as_os_str() == "<std>" {
        return Err(format!("'{}' bulunamadı", imp));
    }
    if !imp.ends_with(".al") && !imp.contains('/') && !imp.contains('.') {
        return Err(format!(
            "'{}' adında bir paket yok; alang.toml dosyasına ekleyin (alang add {} --git <adres>) ya da dosya yolu verin (\"{}.al\")",
            imp, imp, imp
        ));
    }
    Ok(Target::File(dir.join(imp)))
}

/// Yüklenen dosyalar ve modül ad alanları.
#[derive(Default)]
pub struct Seen {
    /// dosya → `as` ile yüklendiyse modül öneki
    paths: HashMap<PathBuf, Option<String>>,
    /// önek → modülün üst düzey adları
    mods: HashMap<String, modules::ModInfo>,
}

impl Seen {
    /// Ana dosyayı yüklenmiş sayar (kendisini içe aktaran bir modül onu tekrar yüklemesin).
    pub fn insert(&mut self, p: PathBuf) -> bool {
        self.paths.insert(p, None).is_none()
    }
}

/// Kaynağı ayrıştırıp programa ekler; içe aktarılan dosyaları da yükler.
pub fn load_source(
    path: String,
    src: String,
    sm: &mut SourceMap,
    prog: &mut ast::Program,
    seen: &mut Seen,
    ld: &Loader,
) -> Result<(), Error> {
    load_module(path, src, None, sm, prog, seen, ld)
}

fn load_module(
    path: String,
    src: String,
    prefix: Option<String>,
    sm: &mut SourceMap,
    prog: &mut ast::Program,
    seen: &mut Seen,
    ld: &Loader,
) -> Result<(), Error> {
    let src = if path == "<prelude>" || path.starts_with("<std>/") { i18n::runtime_c(&src) } else { src };
    let idx = sm.add(path.clone(), src.clone());
    let toks = lexer::lex(&src, idx)?;
    let parsed = parser::parse(toks)?;
    let is_std = path.starts_with("<std>/");
    let dir = if is_std { PathBuf::from("<std>") } else { Path::new(&path).parent().map(Path::to_path_buf).unwrap_or_default() };
    let mut own = parsed.prog;
    if path == "<prelude>" {
        // prelude'un her tanımı her yerde görünür
        own.structs.iter_mut().for_each(|x| x.public = true);
        // tuple alanları (t.0) her yerden kullanılır
        for s in own.structs.iter_mut().filter(|s| ast::tuple_arity(&s.name).is_some()) {
            s.fields.iter_mut().for_each(|f| f.public = true);
        }
        own.enums.iter_mut().for_each(|x| x.public = true);
        own.fns.iter_mut().for_each(|x| x.public = true);
        own.consts.iter_mut().for_each(|x| x.public = true);
        own.traits.iter_mut().for_each(|x| x.public = true);
    }
    if let Some(p) = &prefix {
        seen.mods.insert(p.clone(), modules::ModInfo::of(&own));
    }
    // dosyanın kendi tanımları, içe aktardıklarından önce gelir
    let at = (prog.structs.len(), prog.enums.len(), prog.fns.len(), prog.consts.len(), prog.traits.len(), prog.impls.len(), prog.externs.len());
    for mut n in std::mem::take(&mut own.natives) {
        if n.kind != ast::NativeKind::Lib {
            let std_name = if is_std { Some(n.name.clone()) } else { n.name.strip_prefix("std/").map(String::from) };
            if let Some(sn) = std_name {
                n.name = sn;
                let Some((_, c)) = STD_C.iter().find(|(f, _)| *f == n.name) else {
                    return Err(Error::new(format!("standart kütüphanede '{}' yok", n.name), n.span));
                };
                n.content = i18n::runtime_c(c);
                n.name = format!("<std>/{}", n.name);
            } else {
                let target = dir.join(&n.name);
                n.content = (ld.read)(&target).map_err(|e| Error::new(format!("'{}' okunamadı: {}", n.name, e), n.span))?;
                n.name = canonical(&target).unwrap_or(target).to_string_lossy().into_owned();
            }
        }
        prog.natives.push(n);
    }
    let mut aliases: HashMap<String, Option<String>> = HashMap::new();
    let mut globs = vec![];
    for (imp, alias, span) in parsed.imports {
        let (key, disp, isrc) = match resolve_import(&dir, &imp, ld).map_err(|m| Error::new(m, span))? {
            Target::Std(name, isrc) => {
                let k = format!("<std>/{}.al", name);
                (PathBuf::from(&k), k, Some(isrc.to_string()))
            }
            Target::File(target) => {
                let canon = canonical(&target).map_err(|e| Error::new(format!("'{}' içe aktarılamadı: {}", imp, e), span))?;
                (canon, target.to_string_lossy().into_owned(), None)
            }
        };
        if let Some(a) = &alias {
            if aliases.contains_key(a) {
                return Err(Error::new(format!("'{}' modül adı bu dosyada zaten kullanılıyor", a), span));
            }
        }
        let pfx = match seen.paths.get(&key) {
            Some(p) => p.clone(),
            None => {
                // modül öneki `as` adıdır; başka bir modül aynı adı aldıysa sayı eklenir
                let pfx = alias.as_ref().map(|a| {
                    let mut p = a.clone();
                    let mut k = 2;
                    while seen.mods.contains_key(&p) {
                        p = format!("{a}{k}");
                        k += 1;
                    }
                    p
                });
                seen.paths.insert(key.clone(), pfx.clone());
                prog.modules.extend(pfx.clone());
                let text = match isrc {
                    Some(s) => s,
                    None => (ld.read)(Path::new(&disp)).map_err(|e| Error::new(format!("'{}' okunamadı: {}", imp, e), span))?,
                };
                load_module(disp, text, pfx.clone(), sm, prog, seen, ld)?;
                pfx
            }
        };
        match alias {
            Some(a) => {
                aliases.insert(a, pfx);
            }
            None => globs.extend(pfx),
        }
    }
    if prefix.is_some() || !aliases.is_empty() || !globs.is_empty() {
        modules::Ctx::new(prefix, aliases, globs, &seen.mods).program(&mut own);
    }
    prog.structs.splice(at.0..at.0, own.structs);
    prog.enums.splice(at.1..at.1, own.enums);
    prog.fns.splice(at.2..at.2, own.fns);
    prog.consts.splice(at.3..at.3, own.consts);
    prog.traits.splice(at.4..at.4, own.traits);
    prog.impls.splice(at.5..at.5, own.impls);
    prog.externs.splice(at.6..at.6, own.externs);
    prog.trait_args.extend(own.trait_args);
    Ok(())
}

/// `canonicalize`, ama Windows'taki `\\?\` önekini atar (C derleyicileri bu önekli yolları anlamaz).
pub fn canonical(p: &Path) -> std::io::Result<PathBuf> {
    let c = p.canonicalize()?;
    let s = c.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        return Ok(PathBuf::from(format!(r"\\{}", rest)));
    }
    if let Some(rest) = s.strip_prefix(r"\\?\") {
        return Ok(PathBuf::from(rest));
    }
    Ok(c)
}

/// Büyük/küçük harf dönüşümü: Unicode'un tek karakterlik (basit) eşlemeleri kullanılır
/// (örn. `ß` değişmez). Derlenen kod da yorumlayıcı da aynı kuralı izler.
pub fn case_map(c: char, upper: bool) -> char {
    // Unicode'un basit eşlemesinde İ (U+0130) -> i; tam eşleme ise iki karakterdir ("i̇")
    if !upper && c == '\u{130}' {
        return 'i';
    }
    let mut it: Box<dyn Iterator<Item = char>> = if upper { Box::new(c.to_uppercase()) } else { Box::new(c.to_lowercase()) };
    match (it.next(), it.next()) {
        (Some(m), None) => m,
        _ => c,
    }
}

/// Metnin harflerini dönüştürür; geçersiz UTF-8 baytları olduğu gibi kalır.
pub fn case_bytes(b: &[u8], upper: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    for ch in b.utf8_chunks() {
        for c in ch.valid().chars() {
            let mut buf = [0u8; 4];
            out.extend_from_slice(case_map(c, upper).encode_utf8(&mut buf).as_bytes());
        }
        out.extend_from_slice(ch.invalid());
    }
    out
}

/// C çalışma zamanı için eşleme tablosu: (kod noktası, karşılığı), sıralı.
pub fn case_table(upper: bool) -> Vec<(u32, u32)> {
    (0..=0x10FFFFu32).filter_map(char::from_u32).filter_map(|c| {
        let m = case_map(c, upper);
        (m != c).then_some((c as u32, m as u32))
    }).collect()
}
