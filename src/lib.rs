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

/// Kaynağı ayrıştırıp programa ekler; içe aktarılan dosyaları `read` ile okur
/// (dil sunucusu, editörde açık ama kaydedilmemiş dosyaları da böyle verir).
pub fn load_source(
    path: String,
    src: String,
    sm: &mut SourceMap,
    prog: &mut ast::Program,
    seen: &mut HashSet<PathBuf>,
    read: &dyn Fn(&Path) -> std::io::Result<String>,
) -> Result<(), Error> {
    let idx = sm.add(path.clone(), src.clone());
    let toks = lexer::lex(&src, idx)?;
    let parsed = parser::parse(toks)?;
    prog.structs.extend(parsed.prog.structs);
    prog.enums.extend(parsed.prog.enums);
    prog.fns.extend(parsed.prog.fns);
    prog.consts.extend(parsed.prog.consts);
    prog.traits.extend(parsed.prog.traits);
    prog.impls.extend(parsed.prog.impls);
    let dir = Path::new(&path).parent().map(Path::to_path_buf).unwrap_or_default();
    for (imp, span) in parsed.imports {
        let target = dir.join(&imp);
        let canon = target
            .canonicalize()
            .map_err(|e| Error::new(format!("'{}' içe aktarılamadı: {}", imp, e), span))?;
        if !seen.insert(canon) {
            continue;
        }
        let isrc = read(&target).map_err(|e| Error::new(format!("'{}' okunamadı: {}", imp, e), span))?;
        load_source(target.to_string_lossy().into_owned(), isrc, sm, prog, seen, read)?;
    }
    Ok(())
}

