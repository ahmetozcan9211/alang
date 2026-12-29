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
