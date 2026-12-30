//! alang derleyicisinin kütüphanesi: komut satırı aracı (`alang`), dil sunucusu
//! ve tarayıcıdaki playground (WebAssembly) bunu kullanır.

pub mod ast;
pub mod checker;
pub mod codegen;
pub mod error;
pub mod interp;
pub mod lexer;
pub mod lsp;
pub mod parser;
pub mod fmt;
pub mod pkg;
pub mod sys;
pub mod types;
#[cfg(target_arch = "wasm32")]
mod wasm;

use error::{Error, SourceMap};
use std::collections::HashSet;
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

/// Kaynağı ayrıştırıp programa ekler; içe aktarılan dosyaları da yükler.
pub fn load_source(
    path: String,
    src: String,
    sm: &mut SourceMap,
    prog: &mut ast::Program,
    seen: &mut HashSet<PathBuf>,
    ld: &Loader,
) -> Result<(), Error> {
    let idx = sm.add(path.clone(), src.clone());
    let toks = lexer::lex(&src, idx)?;
    let parsed = parser::parse(toks)?;
    let is_std = path.starts_with("<std>/");
    let dir = if is_std { PathBuf::from("<std>") } else { Path::new(&path).parent().map(Path::to_path_buf).unwrap_or_default() };
    prog.structs.extend(parsed.prog.structs);
    prog.enums.extend(parsed.prog.enums);
    prog.fns.extend(parsed.prog.fns);
    prog.consts.extend(parsed.prog.consts);
    prog.traits.extend(parsed.prog.traits);
    prog.impls.extend(parsed.prog.impls);
    prog.externs.extend(parsed.prog.externs);
    for mut n in parsed.prog.natives {
        if n.kind != ast::NativeKind::Lib {
            let std_name = if is_std { Some(n.name.clone()) } else { n.name.strip_prefix("std/").map(String::from) };
            if let Some(sn) = std_name {
                n.name = sn;
                let Some((_, c)) = STD_C.iter().find(|(f, _)| *f == n.name) else {
                    return Err(Error::new(format!("standart kütüphanede '{}' yok", n.name), n.span));
                };
                n.content = c.to_string();
                n.name = format!("<std>/{}", n.name);
            } else {
                let target = dir.join(&n.name);
                n.content = (ld.read)(&target).map_err(|e| Error::new(format!("'{}' okunamadı: {}", n.name, e), n.span))?;
                n.name = canonical(&target).unwrap_or(target).to_string_lossy().into_owned();
            }
        }
        prog.natives.push(n);
    }
    for (imp, span) in parsed.imports {
        match resolve_import(&dir, &imp, ld).map_err(|m| Error::new(m, span))? {
            Target::Std(name, isrc) => {
                let key = format!("<std>/{}.al", name);
                if seen.insert(PathBuf::from(&key)) {
                    load_source(key, isrc.to_string(), sm, prog, seen, ld)?;
                }
            }
            Target::File(target) => {
                let canon = canonical(&target)
                    .map_err(|e| Error::new(format!("'{}' içe aktarılamadı: {}", imp, e), span))?;
                if !seen.insert(canon) {
                    continue;
                }
                let isrc = (ld.read)(&target).map_err(|e| Error::new(format!("'{}' okunamadı: {}", imp, e), span))?;
                load_source(target.to_string_lossy().into_owned(), isrc, sm, prog, seen, ld)?;
            }
        }
    }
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
