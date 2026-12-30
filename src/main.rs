mod ast;
mod checker;
mod codegen;
mod error;
mod lexer;
mod lsp;
mod parser;
mod types;

use error::{Error, SourceMap};
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

pub(crate) const PRELUDE: &str = include_str!("prelude.al");
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn usage() -> ! {
    eprint!(
        "alang {VERSION}: lifetime'sız bellek güvenliği olan sistem programlama dili

kullanım:
  alang run <dosya.al> [argümanlar...]   derle ve çalıştır
  alang build <dosya.al> [-o çıktı]      çalıştırılabilir dosya üret
  alang check <dosya.al>                 yalnızca hataları denetle
  alang emit-c <dosya.al>                üretilen C kodunu yazdır
  alang lsp                              dil sunucusunu başlat (editörler için)
  alang version                          sürümü yazdır

ortam değişkenleri:
  CC            kullanılacak C derleyicisi (varsayılan: cc)
  ALANG_CFLAGS  C derleyicisine eklenecek bayraklar (örn. -g -fsanitize=address)
"
    );
    process::exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first() else { usage() };
    if cmd == "lsp" {
        lsp::run();
        return;
    }
    if matches!(cmd.as_str(), "version" | "--version" | "-v") {
        println!("alang {VERSION}");
        return;
    }
    if !matches!(cmd.as_str(), "run" | "build" | "check" | "emit-c") || args.len() < 2 {
        usage();
    }
    let file = args[1].as_str();
    let rest = &args[2..];

    let mut sm = SourceMap::default();
    let c_src = match compile(file, &mut sm) {
        Ok(c) => c,
        Err(errors) => {
            for e in &errors {
                eprint!("{}", sm.render(e));
            }
            let n = errors.len();
            eprintln!("\n{} hata bulundu; derleme durduruldu.", n);
            process::exit(1);
        }
    };

    match cmd.as_str() {
        "check" => eprintln!("hata yok: {}", file),
        "emit-c" => print!("{c_src}"),
        "build" => {
            let mut output: Option<PathBuf> = None;
            let mut i = 0;
            while i < rest.len() {
                if rest[i] == "-o" && i + 1 < rest.len() {
                    output = Some(PathBuf::from(&rest[i + 1]));
                    i += 2;
                } else {
                    eprintln!("bilinmeyen argüman: {}", rest[i]);
                    process::exit(2);
                }
            }
            let out = output.unwrap_or_else(|| PathBuf::from(Path::new(file).file_stem().unwrap()));
            cc(&c_src, &out);
            eprintln!("derlendi: {}", out.display());
        }
        _ => {
            let exe = env::temp_dir().join(format!("alang-run-{}", process::id()));
            cc(&c_src, &exe);
            let status = Command::new(&exe).args(rest).status();
            let _ = fs::remove_file(&exe);
            match status {
                Ok(s) => process::exit(s.code().unwrap_or(1)),
                Err(e) => {
                    eprintln!("program çalıştırılamadı: {e}");
                    process::exit(1);
                }
            }
        }
    }
}

/// Giriş dosyasını (ve içe aktardıklarını) C koduna çevirir.
fn compile(path: &str, sm: &mut SourceMap) -> Result<String, Vec<Error>> {
    let mut prog = ast::Program::default();
    load_source("<prelude>".into(), PRELUDE.into(), sm, &mut prog, &mut HashSet::new(), &read_disk).map_err(|e| vec![e])?;

    let entry = Path::new(path);
    let src = fs::read_to_string(entry).map_err(|e| {
        sm.add(path.to_string(), String::new());
        vec![Error::new(format!("'{}' okunamadı: {}", path, e), error::Span { file: 1, line: 1, col: 1 })]
    })?;
    let mut seen = HashSet::new();
    if let Ok(c) = entry.canonicalize() {
        seen.insert(c);
    }
    load_source(path.to_string(), src, sm, &mut prog, &mut seen, &read_disk).map_err(|e| vec![e])?;

    let checked = checker::check(prog)?;
    Ok(codegen::generate(&checked))
}

fn read_disk(p: &Path) -> std::io::Result<String> {
    fs::read_to_string(p)
}

/// Kaynağı ayrıştırıp programa ekler; içe aktarılan dosyaları `read` ile okur
/// (dil sunucusu, editörde açık ama kaydedilmemiş dosyaları da böyle verir).
pub(crate) fn load_source(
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

fn cc(c_src: &str, out: &Path) {
    let c_path = env::temp_dir().join(format!("alang-{}.c", process::id()));
    if let Err(e) = fs::write(&c_path, c_src) {
        eprintln!("hata: geçici C dosyası yazılamadı: {e}");
        process::exit(1);
    }
    let compiler = env::var("CC").unwrap_or_else(|_| "cc".into());
    let extra: Vec<String> = env::var("ALANG_CFLAGS")
        .map(|v| v.split_whitespace().map(String::from).collect())
        .unwrap_or_default();
    let status = Command::new(&compiler)
        .args(["-std=c11", "-O2", "-w", "-fno-strict-aliasing"])
        .args(&extra)
        .arg("-o")
        .arg(out)
        .arg(&c_path)
        .arg("-lm")
        .status();
    match status {
        Ok(s) if s.success() => {
            let _ = fs::remove_file(&c_path);
        }
        Ok(_) => {
            eprintln!(
                "hata: C derleyicisi başarısız oldu (bu bir alang derleyici hatasıdır; C kodu: {})",
                c_path.display()
            );
            process::exit(1);
        }
        Err(e) => {
            let _ = fs::remove_file(&c_path);
            eprintln!("hata: C derleyicisi '{compiler}' çalıştırılamadı: {e}");
            process::exit(1);
        }
    }
}
