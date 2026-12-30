use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn alang() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_alang"));
    // tests/std/surec_unix.al bu değişkeni okur
    c.env("ALANG_TEST_DEGISKENI", "değer");
    c.env_remove("ALANG_LANG");
    c
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn al_files(dir: &str) -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
    let mut v: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "al"))
        .collect();
    v.sort();
    assert!(!v.is_empty(), "{} içinde .al dosyası yok", dir.display());
    v
}

fn output_tests() -> Vec<PathBuf> {
    let mut v = al_files("examples");
    v.extend(al_files("tests/bellek"));
    // standart kütüphane: ağ (yalnızca 127.0.0.1), JSON, süreçler, dosya sistemi
    v.extend(al_files("tests/std"));
    v
}

/// Her örneğin çıktısı yanındaki .out dosyasıyla birebir aynı olmalı.
#[test]
fn ornekler_dogru_cikti_verir() {
    for p in output_tests() {
        let expected = fs::read_to_string(p.with_extension("out"))
            .unwrap_or_else(|_| panic!("{} için .out dosyası yok", p.display()));
        let out = alang().arg("run").arg(&p).output().unwrap();
        assert!(out.status.success(), "{} başarısız:\n{}", p.display(), String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{}", p.display());
    }
}

/// Hatalı programlar reddedilmeli ve ilk satırdaki "// beklenen: ..." mesajını vermeli.
#[test]
fn hatali_programlar_reddedilir() {
    for p in al_files("tests/errors") {
        let src = fs::read_to_string(&p).unwrap();
        let want = src
            .lines()
            .next()
            .unwrap()
            .strip_prefix("// beklenen: ")
            .expect("ilk satır '// beklenen: ...' olmalı");
        let out = alang().arg("check").arg(&p).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{} kabul edilmemeliydi", p.display());
        assert!(stderr.contains(want), "{}: '{}' bekleniyordu, alınan:\n{}", p.display(), want, stderr);
    }
}

/// Çalışma zamanı hataları tanımsız davranış yerine 101 koduyla panik vermeli.
#[test]
fn calisma_zamani_hatalari_panik_verir() {
    for p in al_files("tests/panik") {
        let out = alang().arg("run").arg(&p).output().unwrap();
        assert_eq!(out.status.code(), Some(101), "{}", p.display());
        assert!(String::from_utf8_lossy(&out.stderr).contains("panik:"), "{}", p.display());
    }
}

/// ALANG_LANG=en ile derleyici ve çalışma zamanı mesajları İngilizce olmalı.
#[test]
fn ingilizce_mesajlar() {
    const TR: &[&str] = &["hata:", "bekleniyordu", "bulundu", "değil", "ekleyin", "kullanın", "yazın", "olmalı", "tanımsız", "panik"];
    for p in al_files("tests/errors") {
        let out = alang().env("ALANG_LANG", "en").arg("check").arg(&p).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        let first = stderr.lines().next().unwrap_or("");
        assert!(first.starts_with("error: "), "{}: {}", p.display(), first);
        for w in TR {
            assert!(!first.contains(w), "{}: çevrilmemiş mesaj: {}", p.display(), first);
        }
        assert!(stderr.contains("found; compilation stopped."), "{}", p.display());
    }
    for p in al_files("tests/panik") {
        let out = alang().env("ALANG_LANG", "en").arg("interp").arg(&p).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("panic: ") && !stderr.contains("panik: "), "{}: {}", p.display(), stderr);
    }
}

/// Kullanılmayan değişkenler uyarı verir ama derlemeyi durdurmaz; `_` ile başlayanlar uyarı vermez.
#[test]
fn kullanilmayan_degisken_uyarisi() {
    let dir = std::env::temp_dir().join(format!("alang_uyari_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let f = dir.join("u.al");
    fs::write(&f, "fn main() {\n    let fazla = 1;\n    let _bilerek = 2;\n    print(\"tamam\");\n}\n").unwrap();
    let out = alang().arg("run").arg(&f).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "tamam\n");
    assert!(stderr.contains("uyarı: 'fazla' değişkeni kullanılmıyor"), "{stderr}");
    assert!(!stderr.contains("_bilerek"), "{stderr}");
    let out = alang().env("ALANG_LANG", "en").arg("check").arg(&f).output().unwrap();
    assert!(String::from_utf8_lossy(&out.stderr).contains("warning: variable 'fazla' is never used"));
    fs::remove_dir_all(&dir).ok();
}

/// `alang doc` yorumlardan Markdown ve HTML belge üretmeli.
#[test]
fn belge_uretilir() {
    let out = alang().args(["doc", "std/json"]).output().unwrap();
    assert!(out.status.success());
    let md = String::from_utf8_lossy(&out.stdout);
    assert!(md.starts_with("# std/json"), "{md}");
    assert!(md.contains("fn json_parse(text: str) -> Result<Json, str>"), "{md}");
    assert!(md.contains("#### Json::get"), "{md}");
    let dir = std::env::temp_dir().join(format!("alang_doc_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let html = dir.join("api.html");
    let out = alang().args(["doc", "std/http", "-o"]).arg(&html).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let h = fs::read_to_string(&html).unwrap();
    assert!(h.starts_with("<!DOCTYPE html>") && h.contains("HttpServer") && h.contains("&lt;"), "html");
    fs::remove_dir_all(&dir).ok();
}

/// Yorumlayıcı (`alang interp`, playground'un da kullandığı) derlenmiş programla aynı çıktıyı vermeli.
#[test]
fn yorumlayici_ayni_cikti_verir() {
    for p in output_tests() {
        let expected = fs::read_to_string(p.with_extension("out")).unwrap();
        let out = alang().arg("interp").arg(&p).output().unwrap();
        assert!(out.status.success(), "{} başarısız:\n{}", p.display(), String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{}", p.display());
    }
    for p in al_files("tests/panik") {
        let c = alang().arg("run").arg(&p).output().unwrap();
        let i = alang().arg("interp").arg(&p).output().unwrap();
        assert_eq!(i.status.code(), Some(101), "{}", p.display());
        assert_eq!(i.stdout, c.stdout, "{}", p.display());
        assert_eq!(i.stderr, c.stderr, "{}", p.display());
    }
}

/// Tüm örnekler AddressSanitizer + UndefinedBehaviorSanitizer altında temiz çalışmalı.
#[test]
fn bellek_hatasi_yok() {
    for p in output_tests() {
        let out = alang()
            .env("ALANG_CFLAGS", "-g -O0 -fsanitize=address,undefined -fno-sanitize-recover=all")
            .arg("run")
            .arg(&p)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success() && !stderr.contains("ERROR"), "{}:\n{}", p.display(), stderr);
    }
}

/// Görev (thread) kullanan programlar ThreadSanitizer altında veri yarışı olmadan çalışmalı.
/// tests/gorev yorumlayıcıda çalıştırılmaz (görevler orada sırayla çalışır; sunucu testi bekler).
#[test]
fn veri_yarisi_yok() {
    let mut files = al_files("tests/gorev");
    files.push(root().join("tests/bellek/gorevler.al"));
    files.push(root().join("tests/bellek/kanallar.al"));
    // görevlerin yazdırma sırası belirsizdir: satırlar sıralanarak karşılaştırılır (satırlar bütün kalmalı)
    let sorted = |s: &str| {
        let mut v: Vec<String> = s.lines().map(String::from).collect();
        v.sort();
        v
    };
    for p in files {
        let expected = sorted(&fs::read_to_string(p.with_extension("out")).unwrap());
        let plain = alang().arg("run").arg(&p).output().unwrap();
        assert!(plain.status.success(), "{}:\n{}", p.display(), String::from_utf8_lossy(&plain.stderr));
        assert_eq!(sorted(&String::from_utf8_lossy(&plain.stdout)), expected, "{}", p.display());
        let out = alang().env("ALANG_CFLAGS", "-g -O1 -fsanitize=thread").arg("run").arg(&p).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        // bazı sistemlerde TSan hiç başlayamaz (desteklenmeyen derleyici ya da bellek düzeni): atla
        if stderr.contains("FATAL: ThreadSanitizer") || stderr.contains("unsupported option") || stderr.contains("not supported") {
            eprintln!("ThreadSanitizer kullanılamıyor, atlandı: {}", stderr.lines().next().unwrap_or(""));
            return;
        }
        assert!(out.status.success() && !stderr.contains("WARNING: ThreadSanitizer"), "{}:\n{}", p.display(), stderr);
        assert_eq!(sorted(&String::from_utf8_lossy(&out.stdout)), expected, "{}", p.display());
    }
}

/// macOS'ta `leaks` aracıyla bellek sızıntısı denetimi (araç yoksa atlanır).
#[test]
fn bellek_sizintisi_yok() {
    if Command::new("leaks").arg("--help").output().is_err() {
        return;
    }
    let dir = std::env::temp_dir().join(format!("alang-leaks-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for p in output_tests() {
        let exe = dir.join(p.file_stem().unwrap());
        let st = alang().arg("build").arg(&p).arg("-o").arg(&exe).output().unwrap();
        assert!(st.status.success(), "{} derlenemedi", p.display());
        let out = Command::new("leaks").arg("--atExit").arg("--").arg(&exe).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains(" 0 leaks for 0 total leaked bytes"), "{} bellek sızdırıyor:\n{}", p.display(), text);
    }
    let _ = fs::remove_dir_all(&dir);
}

/// Belgelerdeki her ```alang kod bloğu hatasız derlenmeli.
#[test]
fn dokuman_ornekleri_derlenir() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("alang-docs-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let mut count = 0;
    let mut docs = vec![root.join("README.md")];
    for sub in ["docs/tr", "docs/en"] {
        if let Ok(rd) = fs::read_dir(root.join(sub)) {
            docs.extend(rd.map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "md")));
        }
    }
    docs.sort();
    for doc in docs {
        let text = fs::read_to_string(&doc).unwrap();
        let mut in_block = false;
        let mut block = String::new();
        let mut start = 0;
        for (i, line) in text.lines().enumerate() {
            if !in_block && line.trim_start() == "```alang" {
                in_block = true;
                block.clear();
                start = i + 1;
            } else if in_block && line.trim_start() == "```" {
                in_block = false;
                count += 1;
                let f = dir.join(format!("ornek{}.al", count));
                fs::write(&f, &block).unwrap();
                let out = alang().arg("check").arg(&f).output().unwrap();
                assert!(
                    out.status.success(),
                    "{}:{} numaralı satırdaki örnek derlenmiyor:\n{}\n{}",
                    doc.display(),
                    start,
                    block,
                    String::from_utf8_lossy(&out.stderr)
                );
            } else if in_block {
                block.push_str(line);
                block.push('\n');
            }
        }
    }
    assert!(count > 0);
    let _ = fs::remove_dir_all(&dir);
}

/// `alang lsp` ile kısa bir oturum: açılış, tanılar, hover, tanıma git, kapanış.
#[test]
fn dil_sunucusu_calisir() {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::process::Stdio;

    let dir = std::env::temp_dir().join(format!("alang-lsp-test-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("deneme.al");
    let src = "struct Nokta {\n    x: int,\n}\n\nfn ikile(n: int) -> int {\n    return n * 2;\n}\n\nfn main() {\n    let p = Nokta { x: 4 };\n    print(ikile(p.x));\n}\n";
    fs::write(&file, src).unwrap();
    let uri = format!("file://{}", file.display());

    let mut child = alang().arg("lsp").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut send = |body: String| {
        write!(stdin, "Content-Length: {}\r\n\r\n{}", body.len(), body).unwrap();
        stdin.flush().unwrap();
    };
    let mut recv = || -> String {
        let mut len = 0;
        loop {
            let mut line = String::new();
            out.read_line(&mut line).unwrap();
            let line = line.trim();
            if line.is_empty() {
                break;
            }
            if let Some(v) = line.strip_prefix("Content-Length:") {
                len = v.trim().parse().unwrap();
            }
        }
        let mut buf = vec![0; len];
        out.read_exact(&mut buf).unwrap();
        String::from_utf8(buf).unwrap()
    };
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");

    send(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#.into());
    assert!(recv().contains("hoverProvider"));
    send(format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"{}","languageId":"alang","version":1,"text":"{}"}}}}}}"#,
        uri,
        esc(src)
    ));
    let diag = recv();
    assert!(diag.contains("publishDiagnostics") && diag.contains(r#""diagnostics":[]"#), "{diag}");

    let pos = |id: u32, method: &str, line: u32, ch: u32| {
        format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{{"textDocument":{{"uri":"{uri}"}},"position":{{"line":{line},"character":{ch}}}}}}}"#
        )
    };
    // `ikile(p.x)` üzerinde: imza ve tanım yeri
    send(pos(2, "textDocument/hover", 10, 11));
    let h = recv();
    assert!(h.contains("fn ikile(n: int) -> int"), "{h}");
    send(pos(3, "textDocument/definition", 10, 11));
    let d = recv();
    assert!(d.contains(r#""start":{"line":4,"character":3}"#), "{d}");
    // `p.x` alanı
    send(pos(4, "textDocument/hover", 10, 18));
    assert!(recv().contains("Nokta.x: int"));

    // hatalı değişiklik -> tanı
    let bad = src.replace("ikile(p.x)", "ikile(p.y)");
    send(format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didChange","params":{{"textDocument":{{"uri":"{}","version":2}},"contentChanges":[{{"text":"{}"}}]}}}}"#,
        uri,
        esc(&bad)
    ));
    let diag = recv();
    assert!(diag.contains("'y'") && diag.contains(r#""line":10"#), "{diag}");

    // biçimlendirme: dağınık girinti düzeltilir
    let messy = "fn main() {\nprint(1)  ;\n}\n";
    send(format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didChange","params":{{"textDocument":{{"uri":"{}","version":3}},"contentChanges":[{{"text":"{}"}}]}}}}"#,
        uri,
        esc(messy)
    ));
    recv();
    send(format!(r#"{{"jsonrpc":"2.0","id":8,"method":"textDocument/formatting","params":{{"textDocument":{{"uri":"{}"}},"options":{{"tabSize":4,"insertSpaces":true}}}}}}"#, uri));
    let f = recv();
    assert!(f.contains(r#""newText":"fn main() {\n    print(1);\n}\n""#), "{f}");

    send(r#"{"jsonrpc":"2.0","id":9,"method":"shutdown","params":null}"#.into());
    recv();
    send(r#"{"jsonrpc":"2.0","method":"exit"}"#.into());
    assert!(child.wait().unwrap().success());
    let _ = fs::remove_dir_all(&dir);
}

/// `alang fmt`: depodaki programlar zaten biçimli; dağınık bir dosya düzeltilir ve aynı çalışır.
#[test]
fn bicimlendirici_calisir() {
    let mut files = al_files("examples");
    files.extend(al_files("tests/bellek"));
    files.extend(al_files("tests/std"));
    let out = alang().arg("fmt").arg("--check").args(&files).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
    let dir = std::env::temp_dir().join(format!("alang-fmt-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let f = dir.join("d.al");
    fs::write(&f, "fn kare(x:int)->int{\nreturn x*x  ;\n}\nfn main(){\n\n\n      print(kare(7))\n}\n").unwrap();
    assert!(!alang().arg("fmt").arg("--check").arg(&f).output().unwrap().status.success());
    assert!(alang().arg("fmt").arg(&f).output().unwrap().status.success());
    assert_eq!(fs::read_to_string(&f).unwrap(), "fn kare(x: int) -> int {\n    return x * x;\n}\nfn main() {\n    print(kare(7))\n}\n");
    let r = alang().arg("run").arg(&f).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&r.stdout), "49\n");
    let _ = fs::remove_dir_all(&dir);
}

/// `extern fn`, `extern include`, `extern object` (bayraklarıyla) ve `extern lib`.
#[test]
fn c_fonksiyonlari_cagrilir() {
    let p = root().join("tests/ffi/ffi.al");
    let out = alang().arg("run").arg(&p).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stdout), fs::read_to_string(root().join("tests/ffi/ffi.out")).unwrap());
    // yorumlayıcı C kodu çalıştıramaz: açık bir mesajla panik
    let out = alang().arg("interp").arg(&p).output().unwrap();
    assert_eq!(out.status.code(), Some(101));
    assert!(String::from_utf8_lossy(&out.stderr).contains("yorumlayıcıda çalıştırılamaz"));
    // izin verilmeyen tipler reddedilir
    let out = alang().arg("check").arg(root().join("tests/ffi/ffi_hatali.al")).output().unwrap();
    let e = String::from_utf8_lossy(&out.stderr);
    assert!(e.contains("3 hata bulundu"), "{e}");
}

/// packages/sqlite: yol bağımlılığıyla bir proje, `alang run` ve `alang test`.
#[test]
fn sqlite_paketi_calisir() {
    let dir = root().join("tests/sqlite_proje");
    let out = alang().arg("run").current_dir(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stdout), fs::read_to_string(dir.join("main.out")).unwrap());
    let out = alang().arg("test").current_dir(&dir).output().unwrap();
    let e = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && e.contains("1 başarılı, 0 başarısız"), "{e}");
}

/// Paket yöneticisi: new, add (yol ve git), fetch, kilit dosyası, test, build, remove.
#[test]
fn paket_yoneticisi_calisir() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let base = std::env::temp_dir().join(format!("alang-pkg-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let cache = base.join("cache");
    let run = |args: &[&str], dir: &Path| {
        let out = alang().args(args).current_dir(dir).env("ALANG_CACHE", &cache).output().unwrap();
        (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    let git = |args: &[&str], dir: &Path| {
        let st = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(st.status.success(), "git {:?}: {}", args, String::from_utf8_lossy(&st.stderr));
    };
    // git'te bir paket (kendi yol bağımlılığıyla) ve iki sürüm
    let lib = base.join("matlib");
    fs::create_dir_all(lib.join("ic")).unwrap();
    fs::write(lib.join("alang.toml"), "[package]\nname = \"matlib\"\n\n[dependencies]\nic = { path = \"ic\" }\n").unwrap();
    fs::write(lib.join("ic/lib.al"), "pub fn ic_bir() -> int {\n    return 1;\n}\n").unwrap();
    fs::write(lib.join("lib.al"), "import \"ic\";\n\npub fn kare(x: int) -> int {\n    return x * x + ic_bir() - 1;\n}\n").unwrap();
    git(&["init", "-q"], &lib);
    git(&["add", "."], &lib);
    git(&["commit", "-qm", "v1"], &lib);
    git(&["tag", "v1"], &lib);
    fs::write(lib.join("lib.al"), "import \"ic\";\n\npub fn kare(x: int) -> int {\n    return x * x * 0 + 99;\n}\n").unwrap();
    git(&["commit", "-qam", "v2"], &lib);

    let (code, _, e) = run(&["new", "uyg"], &base);
    assert_eq!(code, Some(0), "{e}");
    let app = base.join("uyg");
    let (code, out, _) = run(&["run"], &app);
    assert_eq!((code, out.as_str()), (Some(0), "Merhaba, dünya!\n"));

    let url = format!("file://{}", lib.display());
    let (code, _, e) = run(&["add", "matlib", "--git", &url, "--tag", "v1"], &app);
    assert_eq!(code, Some(0), "{e}");
    let lock = fs::read_to_string(app.join("alang.lock")).unwrap();
    assert!(lock.contains("name = \"matlib\"") && lock.contains("rev = \""), "{lock}");
    fs::write(
        app.join("main.al"),
        "import \"matlib\";\n\nfn main() {\n    print(kare(7));\n}\n\nfn test_kare() {\n    assert(kare(3) == 9);\n}\n",
    )
    .unwrap();
    let (code, out, e) = run(&["run"], &app);
    assert_eq!((code, out.as_str()), (Some(0), "49\n"), "{e}");
    let (code, out, _) = run(&["interp"], &app);
    assert_eq!((code, out.as_str()), (Some(0), "49\n"));
    let (code, _, e) = run(&["test"], &app);
    assert!(code == Some(0) && e.contains("1 başarılı"), "{e}");

    // önbellek silinse bile kilitli sürüm yeniden indirilir
    fs::remove_dir_all(&cache).unwrap();
    let (code, out, e) = run(&["run"], &app);
    assert_eq!((code, out.as_str()), (Some(0), "49\n"), "{e}");

    // dal bağımlılığına geçip güncelleyince yeni sürüm gelir
    let (code, _, e) = run(&["add", "matlib", "--git", &url, "--branch", "HEAD"], &app);
    assert!(code != Some(0) || e.contains("matlib"), "{e}");
    let (_, _, _) = run(&["add", "matlib", "--git", &url], &app);
    let (code, out, e) = run(&["run"], &app);
    assert_eq!((code, out.as_str()), (Some(0), "99\n"), "{e}");

    // yol bağımlılığı ve kaldırma
    let (code, _, e) = run(&["add", "yerel", "--path", "../matlib/ic"], &app);
    assert_eq!(code, Some(0), "{e}");
    assert!(fs::read_to_string(app.join("alang.toml")).unwrap().contains("yerel = { path = \"../matlib/ic\" }"));
    let (code, _, _) = run(&["build", "-o", "cikti"], &app);
    assert_eq!(code, Some(0));
    let (code, _, e) = run(&["remove", "matlib"], &app);
    assert_eq!(code, Some(0), "{e}");
    let (code, _, e) = run(&["check"], &app);
    assert_eq!(code, Some(1));
    assert!(e.contains("'matlib' adında bir paket yok"), "{e}");
    let (code, _, e) = run(&["add", "x", "--git"], &app);
    assert_eq!(code, Some(1), "{e}");
    let _ = fs::remove_dir_all(&base);
}
