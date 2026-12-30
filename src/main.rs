use alang::error::{self, Error, SourceMap};
use alang::{ast, checker, codegen, interp, load_source, lsp, pkg, read_disk, Loader, PRELUDE};
mod native;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::io::{self, BufRead, Write};
use std::process::{self, Command};
use std::time::{SystemTime, UNIX_EPOCH};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Seçili dile çevrilmiş `eprintln!` / `println!`.
macro_rules! say_err {
    ($($a:tt)*) => { eprintln!("{}", alang::i18n::t(&format!($($a)*))) };
}
macro_rules! say {
    ($($a:tt)*) => { println!("{}", alang::i18n::t(&format!($($a)*))) };
}

const USAGE_EN: &str = "alang {VERSION}: a systems programming language with memory safety and no lifetimes

usage:
  alang run [file.al] [args...]          compile and run
  alang build [file.al] [-o output]      build an executable
  alang check [file.al]                  only check for errors
  alang test [file.al]                   run the functions whose names start with test_
  alang fmt [files...] [--check]         format code (--check: only check)
  alang emit-c [file.al]                 print the generated C code
  alang interp [file.al] [args...]       run with the interpreter, without a C compiler
  alang doc [file.al | std/mod] [-o out.md|out.html] [--all]
                                         generate API docs from comments
  alang lsp                              start the language server (for editors)
  alang version                          print the version

  Without a file, the entry file of the project with alang.toml is used.
  --lang en|tr (or ALANG_LANG=en) selects the language of messages.

projects and packages:
  alang new <name>                       create a new project folder
  alang init                             make this folder a project (alang.toml)
  alang add <name> --git <url> [--tag t | --branch b | --rev r] [--dir folder]
  alang add <name> --path <folder>       add a dependency
  alang remove <name>                    remove a dependency
  alang fetch                            download dependencies (per alang.lock)
  alang update [name...]                 update dependencies to their latest versions

environment variables:
  CC            the C compiler to use (default: cc, gcc, clang in order)
  ALANG_CACHE   cache folder (compiled C objects, downloaded packages)
  ALANG_CFLAGS  extra flags for the C compiler (e.g. -g -fsanitize=address)
  ALANG_LANG    message language: en or tr (default tr)
";

fn usage() -> ! {
    if alang::i18n::english() {
        eprint!("{}", USAGE_EN.replace("{VERSION}", VERSION));
        process::exit(2);
    }
    eprint!(
        "alang {VERSION}: lifetime'sız bellek güvenliği olan sistem programlama dili

kullanım:
  alang run [dosya.al] [argümanlar...]   derle ve çalıştır
  alang build [dosya.al] [-o çıktı]      çalıştırılabilir dosya üret
  alang check [dosya.al]                 yalnızca hataları denetle
  alang test [dosya.al]                  test_ ile başlayan fonksiyonları çalıştır
  alang fmt [dosyalar...] [--check]      kodu standart biçime getir (--check: yalnızca denetle)
  alang emit-c [dosya.al]                üretilen C kodunu yazdır
  alang interp [dosya.al] [argümanlar...] C derleyicisi olmadan yorumlayıcıyla çalıştır
  alang doc [dosya.al | std/mod] [-o çıktı.md|çıktı.html] [--all]
                                         yorumlardan API belgesi üret
  alang lsp                              dil sunucusunu başlat (editörler için)
  alang version                          sürümü yazdır

  Dosya verilmezse alang.toml bulunan projenin giriş dosyası kullanılır.
  --lang tr|en (ya da ALANG_LANG=en) mesaj dilini seçer.

projeler ve paketler:
  alang new <ad>                         yeni proje klasörü oluştur
  alang init                             bu klasörü proje yap (alang.toml)
  alang add <ad> --git <adres> [--tag t | --branch b | --rev r] [--dir klasör]
  alang add <ad> --path <klasör>         bağımlılık ekle
  alang remove <ad>                      bağımlılığı kaldır
  alang fetch                            bağımlılıkları indir (alang.lock'a göre)
  alang update [ad...]                   bağımlılıkları en son sürümlerine güncelle

ortam değişkenleri:
  CC            kullanılacak C derleyicisi (varsayılan: sırayla cc, gcc, clang)
  ALANG_CACHE   önbellek klasörü (derlenmiş C nesneleri, indirilen paketler)
  ALANG_CFLAGS  C derleyicisine eklenecek bayraklar (örn. -g -fsanitize=address)
  ALANG_LANG    mesaj dili: tr ya da en (varsayılan tr)
"
    );
    process::exit(2);
}

fn fail(msg: impl std::fmt::Display) -> ! {
    say_err!("hata: {msg}");
    process::exit(1);
}

fn project_root() -> PathBuf {
    let cwd = env::current_dir().unwrap_or_else(|e| fail(e));
    pkg::find_root(&cwd).unwrap_or_else(|| fail("bu klasörde (ya da üstlerinde) alang.toml yok; 'alang init' ile proje oluşturun"))
}

fn valid_name(n: &str) -> bool {
    !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') && !n.starts_with('-') && n != "std"
}

fn write_new(path: &Path, content: &str) {
    if path.exists() {
        say_err!("  atlandı (zaten var): {}", path.display());
        return;
    }
    if let Err(e) = fs::write(path, content) {
        fail(format!("{} yazılamadı: {e}", path.display()));
    }
}

fn init_project(dir: &Path, name: &str) {
    if dir.join(pkg::MANIFEST).exists() {
        fail(format!("{} zaten var", dir.join(pkg::MANIFEST).display()));
    }
    write_new(&dir.join(pkg::MANIFEST), &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nmain = \"main.al\"\n\n[dependencies]\n"));
    write_new(&dir.join("main.al"), "fn main() {\n    print(\"Merhaba, dünya!\");\n}\n");
    write_new(&dir.join(".gitignore"), &format!("/{name}\n/{name}.exe\n"));
}

fn fetch_or_fail(root: &Path, update: bool, only: &[String]) {
    match pkg::fetch(root, update, only) {
        Ok(locked) => {
            for l in &locked {
                eprintln!("  {} {}", l.name, &l.rev[..l.rev.len().min(12)]);
            }
        }
        Err(e) => fail(e),
    }
}

/// Projenin git bağımlılıklarından indirilmemiş olan varsa indirir.
fn ensure_fetched(entry: &Path) {
    let Some(root) = pkg::find_root(entry) else { return };
    let Ok(m) = pkg::read_manifest(&root) else { return };
    let lock = pkg::read_lock(&root);
    let missing = m.deps.iter().any(|(name, src)| match src {
        pkg::Source::Git { url, dir, .. } => !lock
            .iter()
            .any(|l| &l.name == name && &l.git == url && &l.dir == dir && pkg::git_pkg_dir(l).join("lib.al").is_file()),
        pkg::Source::Path(_) => false,
    }) || lock.iter().any(|l| !pkg::git_pkg_dir(l).join("lib.al").is_file());
    if missing {
        say_err!("bağımlılıklar indiriliyor...");
        fetch_or_fail(&root, false, &[]);
    }
}

fn package_command(cmd: &str, args: &[String]) {
    match cmd {
        "new" => {
            let Some(name) = args.first() else { usage() };
            if !valid_name(name) {
                fail(format!("geçersiz proje adı '{name}' (harf, rakam, _ ve - kullanın)"));
            }
            let dir = PathBuf::from(name);
            if dir.exists() {
                fail(format!("'{name}' zaten var"));
            }
            fs::create_dir_all(&dir).unwrap_or_else(|e| fail(e));
            init_project(&dir, name);
            say_err!("oluşturuldu: {name}/ (çalıştırmak için: cd {name} && alang run)");
        }
        "init" => {
            let cwd = env::current_dir().unwrap_or_else(|e| fail(e));
            let name = cwd.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "proje".into());
            let name: String = name.chars().map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
            init_project(&cwd, &name);
            say_err!("oluşturuldu: alang.toml");
        }
        "add" => {
            let Some(name) = args.first() else { usage() };
            if !valid_name(name) {
                fail(format!("geçersiz paket adı '{name}'"));
            }
            let mut opt: std::collections::HashMap<&str, &str> = Default::default();
            let mut i = 1;
            while i < args.len() {
                let k = args[i].as_str();
                if !matches!(k, "--git" | "--path" | "--tag" | "--branch" | "--rev" | "--dir") || i + 1 >= args.len() {
                    fail(format!("bilinmeyen ya da eksik seçenek: {k}"));
                }
                opt.insert(k, args[i + 1].as_str());
                i += 2;
            }
            if opt.contains_key("--git") == opt.contains_key("--path") {
                fail("--git <adres> ya da --path <klasör> seçeneklerinden biri gerekli");
            }
            let root = project_root();
            let spec = pkg::dep_spec(
                opt.get("--git").copied(),
                opt.get("--path").copied(),
                opt.get("--tag").copied(),
                opt.get("--branch").copied(),
                opt.get("--rev").copied(),
                opt.get("--dir").copied(),
            );
            pkg::set_dependency(&root, name, Some(&spec)).unwrap_or_else(|e| fail(e));
            fetch_or_fail(&root, true, std::slice::from_ref(name));
            say_err!("eklendi: {name} (kullanmak için: import \"{name}\";)");
        }
        "remove" => {
            let Some(name) = args.first() else { usage() };
            let root = project_root();
            pkg::set_dependency(&root, name, None).unwrap_or_else(|e| fail(e));
            fetch_or_fail(&root, false, &[]);
            say_err!("kaldırıldı: {name}");
        }
        "fetch" => fetch_or_fail(&project_root(), false, &[]),
        "update" => fetch_or_fail(&project_root(), true, args),
        _ => usage(),
    }
}

fn main() {
    alang::i18n::init_from_env();
    let mut args: Vec<String> = env::args().skip(1).collect();
    // --lang en|tr: her yerde verilebilir
    if let Some(i) = args.iter().position(|a| a == "--lang" || a.starts_with("--lang=")) {
        let v = if let Some(v) = args[i].strip_prefix("--lang=") {
            let v = v.to_string();
            args.remove(i);
            v
        } else {
            args.remove(i);
            if i < args.len() { args.remove(i) } else { String::new() }
        };
        alang::i18n::set_english(v.to_ascii_lowercase().starts_with("en"));
        // alt süreçler (C derleyici çıktısı, test süreçleri) aynı dili görsün
        env::set_var("ALANG_LANG", if alang::i18n::english() { "en" } else { "tr" });
    }
    let Some(cmd) = args.first() else { usage() };
    if cmd == "lsp" {
        lsp::run();
        return;
    }
    if matches!(cmd.as_str(), "version" | "--version" | "-v") {
        println!("alang {VERSION}");
        return;
    }
    if cmd == "fmt" {
        process::exit(format_command(&args[1..]));
    }
    if cmd == "doc" {
        process::exit(doc_command(&args[1..]));
    }
    if matches!(cmd.as_str(), "new" | "init" | "add" | "remove" | "fetch" | "update") {
        package_command(cmd, &args[1..]);
        return;
    }
    if !matches!(cmd.as_str(), "run" | "build" | "check" | "emit-c" | "interp" | "test") {
        usage();
    }
    // dosya verilmediyse projenin giriş dosyası
    let (file, rest, project_name): (String, &[String], Option<String>) = match args.get(1) {
        Some(f) if f.ends_with(".al") => (f.clone(), &args[2..], None),
        _ => {
            let root = project_root();
            let m = pkg::read_manifest(&root).unwrap_or_else(|e| fail(e));
            (root.join(&m.main).to_string_lossy().into_owned(), &args[1..], Some(m.name))
        }
    };
    let file = file.as_str();
    ensure_fetched(Path::new(file));

    if cmd == "test" {
        process::exit(run_tests(file, project_name.is_some()));
    }

    let mut sm = SourceMap::default();
    let checked = check_file(file, &mut sm).unwrap_or_else(|e| report(&sm, &e));
    for w in checked.warnings.iter().filter(|w| !sm.is_builtin(w.span.file)) {
        eprint!("{}", sm.render_warning(w));
    }

    if cmd == "interp" {
        process::exit(run_interp(checked, rest));
    }
    let code = codegen::generate_full(&checked);

    match cmd.as_str() {
        "check" => say_err!("hata yok: {}", file),
        "emit-c" => print!("{}", code.c),
        "build" => {
            let mut output: Option<PathBuf> = None;
            let mut i = 0;
            while i < rest.len() {
                if rest[i] == "-o" && i + 1 < rest.len() {
                    output = Some(PathBuf::from(&rest[i + 1]));
                    i += 2;
                } else {
                    say_err!("bilinmeyen argüman: {}", rest[i]);
                    process::exit(2);
                }
            }
            let mut out = output.unwrap_or_else(|| match &project_name {
                Some(n) => PathBuf::from(n),
                None => PathBuf::from(Path::new(file).file_stem().unwrap()),
            });
            // Windows'ta çalıştırılabilir dosyalar .exe uzantısı ister.
            if !env::consts::EXE_EXTENSION.is_empty() && out.extension().is_none() {
                out.set_extension(env::consts::EXE_EXTENSION);
            }
            cc(&code, &out);
            say_err!("derlendi: {}", out.display());
        }
        _ => {
            let mut exe = env::temp_dir().join(format!("alang-run-{}", process::id()));
            exe.set_extension(env::consts::EXE_EXTENSION);
            cc(&code, &exe);
            let status = Command::new(&exe).args(rest).status();
            let _ = fs::remove_file(&exe);
            match status {
                Ok(s) => process::exit(s.code().unwrap_or(1)),
                Err(e) => {
                    say_err!("program çalıştırılamadı: {e}");
                    process::exit(1);
                }
            }
        }
    }
}

/// Giriş dosyasını (ve içe aktardıklarını) ayrıştırır ve denetler.
fn check_file(path: &str, sm: &mut SourceMap) -> Result<checker::Checked, Vec<Error>> {
    let prog = load_program(path, sm)?;
    checker::check(prog)
}

/// Giriş dosyasını, prelude'u ve içe aktarılanları ayrıştırır (denetlemez).
fn load_program(path: &str, sm: &mut SourceMap) -> Result<ast::Program, Vec<Error>> {
    let mut prog = ast::Program::default();
    let mut ld = Loader::new(&read_disk);
    ld.deps = pkg::deps_for(Path::new(path));
    let mut seen = alang::Seen::default();
    load_source("<prelude>".into(), PRELUDE.into(), sm, &mut prog, &mut seen, &ld).map_err(|e| vec![e])?;

    let entry = Path::new(path);
    let src = fs::read_to_string(entry).map_err(|e| {
        sm.add(path.to_string(), String::new());
        vec![Error::new(format!("'{}' okunamadı: {}", path, e), error::Span { file: 1, line: 1, col: 1 })]
    })?;
    if let Ok(c) = alang::canonical(entry) {
        seen.insert(c);
    }
    load_source(path.to_string(), src, sm, &mut prog, &mut seen, &ld).map_err(|e| vec![e])?;
    Ok(prog)
}

fn report(sm: &SourceMap, errors: &[Error]) -> ! {
    for e in errors {
        eprint!("{}", sm.render(e));
    }
    eprintln!("\n{}", alang::i18n::summary(errors.len()));
    process::exit(1);
}

/// `alang fmt`: dosyaları (verilmezse projedeki tüm .al dosyalarını) biçimlendirir.
/// `alang doc [dosya.al | std/modül] [-o çıktı.md|.html] [--all]`
fn doc_command(args: &[String]) -> i32 {
    let mut out: Option<PathBuf> = None;
    let mut all = false;
    let mut target: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" if i + 1 < args.len() => {
                out = Some(PathBuf::from(&args[i + 1]));
                i += 1;
            }
            "--all" => all = true,
            a if target.is_none() && !a.starts_with('-') => target = Some(a.to_string()),
            a => fail(format!("bilinmeyen argüman: {a}")),
        }
        i += 1;
    }
    let target = target.unwrap_or_else(|| {
        let root = project_root();
        let m = pkg::read_manifest(&root).unwrap_or_else(|e| fail(e));
        root.join(&m.main).to_string_lossy().into_owned()
    });
    let mut sm = SourceMap::default();
    let mut mods = vec![];
    // (gösterilen ad, dosya yolu; std modülleri için None)
    let mut queue: Vec<(String, Option<PathBuf>)> = vec![];
    if let Some(name) = target.strip_prefix("std/") {
        if !alang::STD.iter().any(|(n, _)| *n == name) {
            fail(format!("'{}' adında bir standart modül yok", target));
        }
        queue.push((target.clone(), None));
    } else {
        queue.push((target.clone(), Some(PathBuf::from(&target))));
    }
    let mut seen: Vec<PathBuf> = vec![];
    while let Some((shown, path)) = queue.pop() {
        let src = match &path {
            Some(p) => fs::read_to_string(p).unwrap_or_else(|e| fail(format!("{}: {}", p.display(), e))),
            None => alang::STD.iter().find(|(n, _)| Some(*n) == shown.strip_prefix("std/")).unwrap().1.to_string(),
        };
        let idx = sm.add(shown.clone(), src.clone());
        let parsed = alang::lexer::lex(&src, idx).and_then(alang::parser::parse).unwrap_or_else(|e| report(&sm, &[e]));
        mods.push(alang::doc::module(&shown, &src, &parsed.prog, all));
        // projenin kendi dosyaları (yerel .al importları) da belgelenir
        if let Some(p) = &path {
            let dir = p.parent().map(Path::to_path_buf).unwrap_or_default();
            for (imp, _, _) in parsed.imports.iter() {
                if imp.ends_with(".al") {
                    let q = dir.join(imp);
                    let key = q.canonicalize().unwrap_or_else(|_| q.clone());
                    if !seen.contains(&key) {
                        seen.push(key);
                        let shown = q.to_string_lossy().trim_start_matches("./").to_string();
                        queue.insert(0, (shown, Some(q)));
                    }
                }
            }
        }
        if let Some(p) = &path {
            seen.push(p.canonicalize().unwrap_or_else(|_| p.clone()));
        }
    }
    match out {
        None => print!("{}", alang::doc::markdown(&mods)),
        Some(o) => {
            let text = if o.extension().is_some_and(|e| e == "html" || e == "htm") {
                alang::doc::html(&mods, &target)
            } else {
                alang::doc::markdown(&mods)
            };
            fs::write(&o, text).unwrap_or_else(|e| fail(format!("{}: {}", o.display(), e)));
            say_err!("yazıldı: {}", o.display());
        }
    }
    0
}

fn format_command(args: &[String]) -> i32 {
    let check = args.iter().any(|a| a == "--check");
    let mut files: Vec<PathBuf> = args.iter().filter(|a| *a != "--check").map(PathBuf::from).collect();
    if files.is_empty() {
        let root = project_root();
        collect_al(&root, &mut files);
        files.sort();
    }
    let mut changed = 0;
    for f in &files {
        let src = fs::read_to_string(f).unwrap_or_else(|e| fail(format!("{}: {}", f.display(), e)));
        let out = alang::fmt::format(&src);
        if out == src {
            continue;
        }
        // güvenlik: biçimlendirme yalnızca boşlukları değiştirmeli
        let toks = |s: &str| alang::lexer::lex(s, 0).map(|ts| ts.into_iter().map(|t| t.tok).collect::<Vec<_>>());
        match (toks(&src), toks(&out)) {
            (Ok(a), Ok(b)) if a == b => {}
            (Err(_), _) => {
                say_err!("atlandı (sözcük hatası var, önce 'alang check'): {}", f.display());
                continue;
            }
            _ => fail(format!("iç hata: biçimlendirme {} dosyasının anlamını değiştirirdi; lütfen bildirin", f.display())),
        }
        changed += 1;
        if check {
            say!("biçimsiz: {}", f.display());
        } else {
            fs::write(f, out).unwrap_or_else(|e| fail(format!("{}: {}", f.display(), e)));
            say!("biçimlendirildi: {}", f.display());
        }
    }
    if check && changed > 0 {
        1
    } else {
        0
    }
}

fn collect_al(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "target" {
            continue;
        }
        if p.is_dir() {
            collect_al(&p, out);
        } else if p.extension().is_some_and(|x| x == "al") {
            out.push(p);
        }
    }
}

/// `alang test`: dosyadaki `test_` ile başlayan parametresiz fonksiyonları ayrı
/// süreçlerde çalıştırır (biri paniklerse diğerleri yine çalışır).
fn run_tests(entry: &str, project: bool) -> i32 {
    let mut files = vec![entry.to_string()];
    if project {
        if let Some(root) = pkg::find_root(Path::new(entry)) {
            if let Ok(rd) = fs::read_dir(root.join("tests")) {
                let mut extra: Vec<String> = rd
                    .filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "al"))
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect();
                extra.sort();
                files.extend(extra);
            }
        }
    }
    let (mut passed, mut failed) = (0, 0);
    for file in &files {
        let mut sm = SourceMap::default();
        let mut prog = load_program(file, &mut sm).unwrap_or_else(|e| report(&sm, &e));
        // giriş dosyası prelude'dan sonra yüklenir: dosya numarası 1
        let tests: Vec<String> = prog
            .fns
            .iter()
            .filter(|f| f.span.file == 1 && f.name.starts_with("test_") && f.params.is_empty() && f.ret == ast::Type::Void && f.tparams.is_empty())
            .map(|f| f.name.clone())
            .collect();
        if tests.is_empty() {
            continue;
        }
        prog.fns.retain(|f| f.name != "main");
        // test çalıştırıcısı ayrı bir dosyadan çağırır
        for f in prog.fns.iter_mut().filter(|f| tests.contains(&f.name)) {
            f.public = true;
        }
        let mut main_src = String::from("fn main() {\n    let a = args();\n    if a.len() == 0 {\n        return;\n    }\n");
        for t in &tests {
            main_src.push_str(&format!("    if a[0] == \"{t}\" {{\n        {t}();\n        return;\n    }}\n"));
        }
        main_src.push_str("}\n");
        let ld = Loader::new(&read_disk);
        if let Err(e) = load_source("<test>".into(), main_src, &mut sm, &mut prog, &mut alang::Seen::default(), &ld) {
            report(&sm, &[e]);
        }
        let checked = checker::check(prog).unwrap_or_else(|e| report(&sm, &e));
        let code = codegen::generate_full(&checked);
        let mut exe = env::temp_dir().join(format!("alang-test-{}", process::id()));
        exe.set_extension(env::consts::EXE_EXTENSION);
        cc(&code, &exe);
        let shown = env::current_dir().ok().and_then(|c| Path::new(file).strip_prefix(&c).ok().map(|p| p.display().to_string())).unwrap_or_else(|| file.clone());
        eprintln!("{} ({} {})", shown, tests.len(), if alang::i18n::english() && tests.len() != 1 { "tests" } else { "test" });
        for t in &tests {
            let t0 = std::time::Instant::now();
            let out = Command::new(&exe).arg(t).output();
            let ms = t0.elapsed().as_millis();
            match out {
                Ok(o) if o.status.success() => {
                    passed += 1;
                    say_err!("  ok          {t} ({ms} ms)");
                }
                Ok(o) => {
                    failed += 1;
                    say_err!("  BAŞARISIZ   {t} ({ms} ms)");
                    for line in String::from_utf8_lossy(&o.stdout).lines().chain(String::from_utf8_lossy(&o.stderr).lines()) {
                        eprintln!("      {line}");
                    }
                }
                Err(e) => fail(format!("test programı çalıştırılamadı: {e}")),
            }
        }
        let _ = fs::remove_file(&exe);
    }
    if passed + failed == 0 {
        say_err!("test bulunamadı (test_ ile başlayan, parametresiz fonksiyonlar)");
        return 0;
    }
    say_err!("\nsonuç: {passed} başarılı, {failed} başarısız");
    if failed > 0 { 1 } else { 0 }
}

/// Konsol ve dosya sistemiyle çalışan yorumlayıcı ortamı.
struct NativeHost {
    out: io::BufWriter<io::Stdout>,
    args: Vec<String>,
    native: native::Native,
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
    fn sys(&mut self, name: &str, args: &[alang::sys::Arg]) -> Result<alang::sys::Val, String> {
        let _ = self.out.flush();
        self.native.call(name, args)
    }
    fn cpu_count(&mut self) -> i64 {
        std::thread::available_parallelism().map(|n| n.get() as i64).unwrap_or(1)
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
            let mut host = NativeHost { out: io::BufWriter::new(io::stdout()), args, native: Default::default() };
            let r = interp::run(&checked, &mut host, u64::MAX, 100_000);
            let _ = host.out.flush();
            match r {
                interp::Outcome::Exit(n) => n as i32,
                interp::Outcome::Panic(m) => {
                    say_err!("panik: {}", m);
                    101
                }
                interp::Outcome::Limit => {
                    say_err!("panik: adım sınırı aşıldı");
                    101
                }
            }
        })
        .expect("iş parçacığı başlatılamadı");
    h.join().unwrap_or(101)
}

/// PATH'te bu adda çalıştırılabilir bir dosya var mı?
fn in_path(name: &str) -> bool {
    if name.contains('/') || name.contains('\\') {
        return Path::new(name).exists();
    }
    let Some(path) = env::var_os("PATH") else { return false };
    env::split_paths(&path).any(|d| {
        let p = d.join(name);
        p.is_file() || (!env::consts::EXE_EXTENSION.is_empty() && p.with_extension(env::consts::EXE_EXTENSION).is_file())
    })
}

/// Kullanılacak C derleyicisi (sözcüklerine ayrılmış, örn. ["zig", "cc"]).
/// CC verilmemişse sırayla cc, gcc ve clang denenir (Windows'ta genellikle cc yoktur).
fn find_cc() -> Vec<String> {
    let candidates: Vec<String> = match env::var("CC") {
        Ok(c) if !c.trim().is_empty() => vec![c],
        _ => ["cc", "gcc", "clang"].map(String::from).to_vec(),
    };
    for c in &candidates {
        let words: Vec<String> = c.split_whitespace().map(String::from).collect();
        if in_path(&words[0]) {
            return words;
        }
    }
    let file = env::args().nth(2).unwrap_or_else(|| alang::i18n::pick("<dosya.al>", "<file.al>").into());
    if alang::i18n::english() {
        eprintln!(
            "error: no C compiler found (tried: {}). Install a C compiler (GCC, Clang or zig cc) \
             and name it with the CC environment variable if needed; to run without a C compiler: alang interp {}",
            candidates.join(", "),
            file
        );
    } else {
        eprintln!(
            "hata: C derleyicisi bulunamadı (denenen: {}). Bir C derleyicisi kurun (GCC, Clang ya da zig cc) \
             ve gerekirse CC ortam değişkeniyle belirtin; C derleyicisi olmadan çalıştırmak için: alang interp {}",
            candidates.join(", "),
            file
        );
    }
    process::exit(1);
}

fn cc_command(words: &[String]) -> Command {
    let mut c = Command::new(&words[0]);
    c.args(&words[1..]);
    c
}

fn cache_dir() -> PathBuf {
    pkg::cache_dir()
}

/// `extern object` ile verilen bir C dosyasının bu C derleyicisiyle derlenmiş nesne
/// dosyası. İçerik ve derleyiciye göre önbelleğe alınır; yoksa derlenir.
fn object_file(words: &[String], name: &str, content: &str, flags: &str) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    words.hash(&mut h);
    content.hash(&mut h);
    flags.hash(&mut h);
    let stem = Path::new(name).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "c".into());
    let dir = cache_dir().join("obj");
    let obj = dir.join(format!("{}-{:016x}.o", stem, h.finish()));
    if obj.is_file() {
        return obj;
    }
    if content.len() > 1 << 20 {
        say_err!("{} derleniyor (yalnızca ilk kullanımda)...", Path::new(name).file_name().map(|f| f.to_string_lossy()).unwrap_or_default());
    }
    if let Err(e) = fs::create_dir_all(&dir) {
        say_err!("hata: önbellek klasörü oluşturulamadı ({}): {e}", dir.display());
        process::exit(1);
    }
    let tmp_o = dir.join(format!("{}-{}.tmp.o", stem, process::id()));
    // Derleyici kendi #include'larını bulabilsin diye dosya yerinde derlenir;
    // yer yoksa (ör. standart kütüphane) geçici bir kopya kullanılır.
    let src = Path::new(name);
    let (src_path, tmp_c) = if src.is_file() {
        (src.to_path_buf(), None)
    } else {
        let t = dir.join(format!("{}-{}.c", stem, process::id()));
        if let Err(e) = fs::write(&t, content) {
            say_err!("hata: {} yazılamadı: {e}", t.display());
            process::exit(1);
        }
        (t.clone(), Some(t))
    };
    let status = cc_command(words).args(["-O2", "-w", "-c"]).args(flags.split_whitespace()).arg("-o").arg(&tmp_o).arg(&src_path).status();
    if let Some(t) = tmp_c {
        let _ = fs::remove_file(t);
    }
    match status {
        Ok(s) if s.success() => {}
        Ok(_) => {
            say_err!("hata: {} derlenemedi", name);
            process::exit(1);
        }
        Err(e) => {
            say_err!("hata: C derleyicisi '{}' çalıştırılamadı: {e}", words.join(" "));
            process::exit(1);
        }
    }
    // başka bir alang süreci aynı anda derlemiş olabilir; rename atomiktir
    if fs::rename(&tmp_o, &obj).is_err() {
        let _ = fs::remove_file(&tmp_o);
    }
    obj
}

/// "windows:ws2_32" gibi platform önekli kütüphane adı bu platform için geçerliyse adı.
fn lib_for_platform(spec: &str) -> Option<&str> {
    let Some((plat, name)) = spec.split_once(':') else { return Some(spec) };
    let ok = match plat {
        "windows" => cfg!(windows),
        "unix" => cfg!(unix),
        "linux" => cfg!(target_os = "linux"),
        "macos" => cfg!(target_os = "macos"),
        _ => false,
    };
    ok.then_some(name)
}

fn cc(code: &codegen::Output, out: &Path) {
    let words = find_cc();
    let objects: Vec<PathBuf> = code.objects.iter().map(|(n, c, f)| object_file(&words, n, c, f)).collect();
    let c_path = env::temp_dir().join(format!("alang-{}.c", process::id()));
    if let Err(e) = fs::write(&c_path, &code.c) {
        say_err!("hata: geçici C dosyası yazılamadı: {e}");
        process::exit(1);
    }
    let extra: Vec<String> = env::var("ALANG_CFLAGS")
        .map(|v| v.split_whitespace().map(String::from).collect())
        .unwrap_or_default();
    let mut cmd = cc_command(&words);
    cmd.args(["-std=c11", "-O2", "-w", "-fno-strict-aliasing"]).args(&extra).arg("-o").arg(out).arg(&c_path);
    cmd.args(&objects);
    cmd.arg("-lm");
    for l in code.libs.iter().filter_map(|l| lib_for_platform(l)) {
        cmd.arg(format!("-l{l}"));
    }
    match cmd.status() {
        Ok(s) if s.success() => {
            let _ = fs::remove_file(&c_path);
        }
        Ok(_) => {
            say_err!("hata: C derleyicisi başarısız oldu (bu bir alang derleyici hatasıdır; C kodu: {})", c_path.display());
            process::exit(1);
        }
        Err(e) => {
            let _ = fs::remove_file(&c_path);
            say_err!("hata: C derleyicisi '{}' çalıştırılamadı: {e}", words.join(" "));
            process::exit(1);
        }
    }
}
