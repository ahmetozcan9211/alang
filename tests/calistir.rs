use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn alang() -> Command {
    Command::new(env!("CARGO_BIN_EXE_alang"))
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

    send(r#"{"jsonrpc":"2.0","id":9,"method":"shutdown","params":null}"#.into());
    recv();
    send(r#"{"jsonrpc":"2.0","method":"exit"}"#.into());
    assert!(child.wait().unwrap().success());
    let _ = fs::remove_dir_all(&dir);
}
