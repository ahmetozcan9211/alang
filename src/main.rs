use alang::error::{self, Error, SourceMap};
use alang::{ast, checker, codegen, interp, load_source, lsp, read_disk, PRELUDE};
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::io::{self, BufRead, Write};
use std::process::{self, Command};
use std::time::{SystemTime, UNIX_EPOCH};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn usage() -> ! {
    eprint!(
        "alang {VERSION}: lifetime'sız bellek güvenliği olan sistem programlama dili

kullanım:
  alang run <dosya.al> [argümanlar...]   derle ve çalıştır
  alang build <dosya.al> [-o çıktı]      çalıştırılabilir dosya üret
  alang check <dosya.al>                 yalnızca hataları denetle
  alang emit-c <dosya.al>                üretilen C kodunu yazdır
  alang interp <dosya.al> [argümanlar...] C derleyicisi olmadan yorumlayıcıyla çalıştır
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
    if !matches!(cmd.as_str(), "run" | "build" | "check" | "emit-c" | "interp") || args.len() < 2 {
        usage();
    }
    let file = args[1].as_str();
    let rest = &args[2..];

    let mut sm = SourceMap::default();
    let checked = match check_file(file, &mut sm) {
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

    if cmd == "interp" {
        process::exit(run_interp(checked, rest));
    }
    let c_src = codegen::generate(&checked);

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
            let mut out = output.unwrap_or_else(|| PathBuf::from(Path::new(file).file_stem().unwrap()));
            // Windows'ta çalıştırılabilir dosyalar .exe uzantısı ister.
            if !env::consts::EXE_EXTENSION.is_empty() && out.extension().is_none() {
                out.set_extension(env::consts::EXE_EXTENSION);
            }
            cc(&c_src, &out);
            eprintln!("derlendi: {}", out.display());
        }
        _ => {
            let mut exe = env::temp_dir().join(format!("alang-run-{}", process::id()));
            exe.set_extension(env::consts::EXE_EXTENSION);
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

/// Giriş dosyasını (ve içe aktardıklarını) ayrıştırır ve denetler.
fn check_file(path: &str, sm: &mut SourceMap) -> Result<checker::Checked, Vec<Error>> {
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

    checker::check(prog)
}

/// Konsol ve dosya sistemiyle çalışan yorumlayıcı ortamı.
struct NativeHost {
    out: io::BufWriter<io::Stdout>,
    args: Vec<String>,
}

impl interp::Host for NativeHost {
    fn write(&mut self, b: &[u8]) {
        let _ = self.out.write_all(b);
    }
    fn read_line(&mut self) -> Option<Vec<u8>> {
        let _ = self.out.flush();
        let mut buf = vec![];
        match io::stdin().lock().read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => None,
            Ok(_) => {
                if buf.last() == Some(&b'\n') {
                    buf.pop();
                }
                Some(buf)
            }
        }
    }
    fn read_file(&mut self, path: &[u8]) -> Result<Vec<u8>, String> {
        fs::read(String::from_utf8_lossy(path).as_ref()).map_err(io_msg)
    }
    fn write_file(&mut self, path: &[u8], data: &[u8]) -> Result<(), String> {
        fs::write(String::from_utf8_lossy(path).as_ref(), data).map_err(io_msg)
    }
    fn args(&self) -> Vec<Vec<u8>> {
        self.args.iter().map(|a| a.as_bytes().to_vec()).collect()
    }
    fn clock_ms(&mut self) -> i64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
    }
    fn seed(&mut self) -> u64 {
        let n = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
        n.wrapping_mul(0x9E3779B97F4A7C15) ^ process::id() as u64
    }
}

/// C'deki strerror ile aynı metin ("No such file or directory").
fn io_msg(e: io::Error) -> String {
    let m = e.to_string();
    match m.find(" (os error") {
        Some(i) => m[..i].to_string(),
        None => m,
    }
}

/// Programı yorumlayıcıyla çalıştırır (C derleyicisi gerekmez); çıkış kodunu döndürür.
fn run_interp(checked: checker::Checked, args: &[String]) -> i32 {
    let args = args.to_vec();
    // derin özyineleme için geniş yığınlı bir iş parçacığında çalıştır
    let h = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            let mut host = NativeHost { out: io::BufWriter::new(io::stdout()), args };
            let r = interp::run(&checked, &mut host, u64::MAX, 100_000);
            let _ = host.out.flush();
            match r {
                interp::Outcome::Exit(n) => n as i32,
                interp::Outcome::Panic(m) => {
                    eprintln!("panik: {}", m);
                    101
                }
                interp::Outcome::Limit => {
                    eprintln!("panik: adım sınırı aşıldı");
                    101
                }
            }
        })
        .expect("iş parçacığı başlatılamadı");
    h.join().unwrap_or(101)
}

fn cc(c_src: &str, out: &Path) {
    let c_path = env::temp_dir().join(format!("alang-{}.c", process::id()));
    if let Err(e) = fs::write(&c_path, c_src) {
        eprintln!("hata: geçici C dosyası yazılamadı: {e}");
        process::exit(1);
    }
    let extra: Vec<String> = env::var("ALANG_CFLAGS")
        .map(|v| v.split_whitespace().map(String::from).collect())
        .unwrap_or_default();
    // CC verilmemişse sırayla cc, gcc ve clang denenir (Windows'ta genellikle cc yoktur).
    let candidates: Vec<String> = match env::var("CC") {
        Ok(c) if !c.trim().is_empty() => vec![c],
        _ => ["cc", "gcc", "clang"].map(String::from).to_vec(),
    };
    let mut compiler = candidates[0].clone();
    let mut status = Err(std::io::Error::from(std::io::ErrorKind::NotFound));
    for c in &candidates {
        compiler = c.clone();
        // CC birden fazla sözcük içerebilir, örn. "zig cc".
        let mut parts = c.split_whitespace();
        let Some(prog) = parts.next() else { continue };
        status = Command::new(prog)
            .args(parts)
            .args(["-std=c11", "-O2", "-w", "-fno-strict-aliasing"])
            .args(&extra)
            .arg("-o")
            .arg(out)
            .arg(&c_path)
            .arg("-lm")
            .status();
        if !matches!(&status, Err(e) if e.kind() == std::io::ErrorKind::NotFound) {
            break;
        }
    }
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
            if e.kind() == std::io::ErrorKind::NotFound {
                eprintln!(
                    "hata: C derleyicisi bulunamadı (denenen: {}). Bir C derleyicisi kurun (GCC, Clang ya da zig cc) \
                     ve gerekirse CC ortam değişkeniyle belirtin; C derleyicisi olmadan çalıştırmak için: alang interp {}",
                    candidates.join(", "),
                    env::args().nth(2).unwrap_or_else(|| "<dosya.al>".into())
                );
            } else {
                eprintln!("hata: C derleyicisi '{compiler}' çalıştırılamadı: {e}");
            }
            process::exit(1);
        }
    }
}
