//! Paket yöneticisi: `alang.toml` (proje bildirimi), `alang.lock` (kilit dosyası)
//! ve git depolarından indirilen bağımlılıklar.
//!
//! ```toml
//! [package]
//! name = "uygulama"
//! version = "0.1.0"
//! main = "main.al"
//!
//! [dependencies]
//! sqlite = { git = "https://github.com/kisi/depo", dir = "packages/sqlite", tag = "v1.0.0" }
//! yardimci = { path = "../yardimci" }
//! ```
//!
//! Bir paketin girişi kök klasöründeki `lib.al` dosyasıdır: `import "sqlite";`
//! onu, `import "sqlite/ek.al";` paketin içindeki başka bir dosyayı yükler.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const MANIFEST: &str = "alang.toml";
pub const LOCKFILE: &str = "alang.lock";

// ---- küçük bir TOML alt kümesi ----

#[derive(Debug, Clone, PartialEq)]
pub enum TomlVal {
    Str(String),
    Table(Vec<(String, TomlVal)>),
    Other(String),
}

impl TomlVal {
    fn get(&self, k: &str) -> Option<&str> {
        match self {
            TomlVal::Table(t) => t.iter().find(|(a, _)| a == k).and_then(|(_, v)| match v {
                TomlVal::Str(s) => Some(s.as_str()),
                _ => None,
            }),
            _ => None,
        }
    }
}

/// Bölümler: ("package", [(anahtar, değer)]). `[[package]]` dizileri ayrı bölümler olarak tekrarlanır.
pub type Toml = Vec<(String, Vec<(String, TomlVal)>)>;

fn parse_str(s: &str, line: usize) -> Result<(String, &str), String> {
    let q = s.chars().next().unwrap_or(' ');
    let mut out = String::new();
    let mut it = s[1..].char_indices();
    while let Some((i, c)) = it.next() {
        if c == q {
            return Ok((out, &s[1 + i + 1..]));
        }
        if c == '\\' && q == '"' {
            match it.next().map(|x| x.1) {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some('"') => out.push('"'),
                _ => return Err(format!("{}. satır: geçersiz kaçış dizisi", line)),
            }
        } else {
            out.push(c);
        }
    }
    Err(format!("{}. satır: kapanmamış metin", line))
}

fn parse_value(s: &str, line: usize) -> Result<(TomlVal, &str), String> {
    let s = s.trim_start();
    if s.starts_with('"') || s.starts_with('\'') {
        let (v, rest) = parse_str(s, line)?;
        return Ok((TomlVal::Str(v), rest));
    }
    if let Some(mut rest) = s.strip_prefix('{') {
        let mut t = vec![];
        loop {
            rest = rest.trim_start();
            if let Some(r) = rest.strip_prefix('}') {
                return Ok((TomlVal::Table(t), r));
            }
            let end = rest.find(|c: char| c == '=' || c == '}').ok_or(format!("{}. satır: '=' eksik", line))?;
            let key = rest[..end].trim().trim_matches('"').to_string();
            rest = rest[end..].strip_prefix('=').ok_or(format!("{}. satır: '=' eksik", line))?;
            let (v, r) = parse_value(rest, line)?;
            t.push((key, v));
            rest = r.trim_start();
            if let Some(r) = rest.strip_prefix(',') {
                rest = r;
            }
        }
    }
    let end = s.find([',', '}', '#']).unwrap_or(s.len());
    Ok((TomlVal::Other(s[..end].trim().to_string()), &s[end..]))
}

pub fn parse_toml(src: &str) -> Result<Toml, String> {
    let mut out: Toml = vec![(String::new(), vec![])];
    for (n, raw) in src.lines().enumerate() {
        let line = n + 1;
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if l.starts_with('[') {
            let name = l.trim_start_matches('[').split(']').next().unwrap_or("").trim().to_string();
            out.push((name, vec![]));
            continue;
        }
        let Some(eq) = l.find('=') else { return Err(format!("{}. satır: 'anahtar = değer' bekleniyordu", line)) };
        let key = l[..eq].trim().trim_matches('"').to_string();
        let (v, rest) = parse_value(&l[eq + 1..], line)?;
        let rest = rest.trim();
        if !rest.is_empty() && !rest.starts_with('#') {
            return Err(format!("{}. satır: değerden sonra beklenmeyen '{}'", line, rest));
        }
        out.last_mut().unwrap().1.push((key, v));
    }
    Ok(out)
}

// ---- bildirim ----

#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    Git { url: String, dir: String, reference: GitRef },
    Path(PathBuf),
}

#[derive(Debug, Clone, PartialEq)]
pub enum GitRef {
    Tag(String),
    Branch(String),
    Rev(String),
    Default,
}

#[derive(Debug, Clone)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    pub main: String,
    pub deps: Vec<(String, Source)>,
}

pub fn read_manifest(root: &Path) -> Result<Manifest, String> {
    let p = root.join(MANIFEST);
    let src = fs::read_to_string(&p).map_err(|e| format!("{} okunamadı: {}", p.display(), e))?;
    let t = parse_toml(&src).map_err(|e| format!("{}: {}", p.display(), e))?;
    let mut m = Manifest { name: String::new(), version: "0.1.0".into(), main: "main.al".into(), deps: vec![] };
    for (sec, kvs) in &t {
        match sec.as_str() {
            "package" => {
                for (k, v) in kvs {
                    if let TomlVal::Str(s) = v {
                        match k.as_str() {
                            "name" => m.name = s.clone(),
                            "version" => m.version = s.clone(),
                            "main" => m.main = s.clone(),
                            _ => {}
                        }
                    }
                }
            }
            "dependencies" => {
                for (name, v) in kvs {
                    let src = if let Some(url) = v.get("git") {
                        let reference = if let Some(t) = v.get("tag") {
                            GitRef::Tag(t.into())
                        } else if let Some(b) = v.get("branch") {
                            GitRef::Branch(b.into())
                        } else if let Some(r) = v.get("rev") {
                            GitRef::Rev(r.into())
                        } else {
                            GitRef::Default
                        };
                        Source::Git { url: url.into(), dir: v.get("dir").unwrap_or("").into(), reference }
                    } else if let Some(path) = v.get("path") {
                        Source::Path(root.join(path))
                    } else {
                        return Err(format!("{}: '{}' bağımlılığı için 'git' ya da 'path' gerekli", p.display(), name));
                    };
                    m.deps.push((name.clone(), src));
                }
            }
            _ => {}
        }
    }
    Ok(m)
}

/// `dosya`yı içeren projenin kök klasörü (alang.toml bulunan ilk üst klasör).
pub fn find_root(start: &Path) -> Option<PathBuf> {
    let abs = if start.is_absolute() { start.to_path_buf() } else { std::env::current_dir().ok()?.join(start) };
    let mut d = if abs.is_dir() { Some(abs.as_path()) } else { abs.parent() };
    while let Some(dir) = d {
        if dir.join(MANIFEST).is_file() {
            return Some(dir.to_path_buf());
        }
        d = dir.parent();
    }
    None
}

// ---- kilit dosyası ----

#[derive(Debug, Clone, PartialEq)]
pub struct Locked {
    pub name: String,
    pub git: String,
    pub dir: String,
    pub rev: String,
}

pub fn read_lock(root: &Path) -> Vec<Locked> {
    let Ok(src) = fs::read_to_string(root.join(LOCKFILE)) else { return vec![] };
    let Ok(t) = parse_toml(&src) else { return vec![] };
    t.iter()
        .filter(|(s, _)| s == "package")
        .map(|(_, kvs)| {
            let get = |k: &str| {
                kvs.iter()
                    .find(|(a, _)| a == k)
                    .and_then(|(_, v)| if let TomlVal::Str(s) = v { Some(s.clone()) } else { None })
                    .unwrap_or_default()
            };
            Locked { name: get("name"), git: get("git"), dir: get("dir"), rev: get("rev") }
        })
        .collect()
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn write_lock(root: &Path, pkgs: &[Locked]) -> Result<(), String> {
    let mut s = String::from("# alang tarafından üretildi; elle düzenlemeyin.\n");
    let mut sorted = pkgs.to_vec();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    for p in &sorted {
        s.push_str(&format!(
            "\n[[package]]\nname = {}\ngit = {}\ndir = {}\nrev = {}\n",
            quote(&p.name),
            quote(&p.git),
            quote(&p.dir),
            quote(&p.rev)
        ));
    }
    let p = root.join(LOCKFILE);
    fs::write(&p, s).map_err(|e| format!("{} yazılamadı: {}", p.display(), e))
}

// ---- önbellek ----

/// İndirilen paketlerin ve derlenmiş C nesnelerinin tutulduğu klasör.
pub fn cache_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("ALANG_CACHE") {
        return PathBuf::from(d);
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home.map(|h| h.join("Library").join("Caches"))
    } else {
        std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).or(home.map(|h| h.join(".cache")))
    };
    base.unwrap_or_else(std::env::temp_dir).join("alang")
}

/// Kilitli bir git paketinin indirildiği klasör (paketin kökü, `dir` dahil).
pub fn git_pkg_dir(l: &Locked) -> PathBuf {
    let short = &l.rev[..l.rev.len().min(12)];
    let mut p = cache_dir().join("pkgs").join(format!("{}-{}", l.name, short));
    if !l.dir.is_empty() {
        p = p.join(&l.dir);
    }
    p
}

/// Bu dosyanın projesindeki tüm bağımlılıklar (dolaylı olanlar dahil): ad → kök klasör.
/// Ağa çıkmaz; indirilmemiş git paketleri de listelenir (yolları henüz yoktur).
pub fn deps_for(entry: &Path) -> HashMap<String, PathBuf> {
    let mut out = HashMap::new();
    let Some(root) = find_root(entry) else { return out };
    let lock = read_lock(&root);
    for l in &lock {
        out.insert(l.name.clone(), git_pkg_dir(l));
    }
    // yol bağımlılıkları (ve onların yol bağımlılıkları)
    let mut work = vec![root];
    let mut seen = std::collections::HashSet::new();
    while let Some(r) = work.pop() {
        if !seen.insert(r.clone()) {
            continue;
        }
        let Ok(m) = read_manifest(&r) else { continue };
        for (name, src) in m.deps {
            match src {
                Source::Path(p) => {
                    let p = crate::canonical(&p).unwrap_or(p);
                    out.entry(name).or_insert_with(|| p.clone());
                    if p.join(MANIFEST).is_file() {
                        work.push(p);
                    }
                }
                Source::Git { .. } => {
                    if let Some(d) = out.get(&name) {
                        if d.join(MANIFEST).is_file() {
                            work.push(d.clone());
                        }
                    }
                }
            }
        }
    }
    out
}

// ---- indirme (git) ----

#[cfg(not(target_arch = "wasm32"))]
fn git(args: &[&str], cwd: Option<&Path>) -> Result<String, String> {
    let mut c = std::process::Command::new("git");
    c.args(args);
    if let Some(d) = cwd {
        c.current_dir(d);
    }
    let o = c.output().map_err(|e| format!("git çalıştırılamadı ({}); paketleri indirmek için git gerekli", e))?;
    if !o.status.success() {
        return Err(format!("git {} başarısız: {}", args.join(" "), String::from_utf8_lossy(&o.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Git referansını commit kimliğine çevirir.
#[cfg(not(target_arch = "wasm32"))]
fn resolve_rev(url: &str, r: &GitRef) -> Result<String, String> {
    if let GitRef::Rev(rev) = r {
        if rev.len() == 40 && rev.chars().all(|c| c.is_ascii_hexdigit()) {
            return Ok(rev.clone());
        }
    }
    let pats: Vec<String> = match r {
        GitRef::Tag(t) => vec![format!("refs/tags/{t}^{{}}"), format!("refs/tags/{t}")],
        GitRef::Branch(b) => vec![format!("refs/heads/{b}")],
        GitRef::Rev(x) => vec![x.clone()],
        GitRef::Default => vec!["HEAD".into()],
    };
    let out = git(&["ls-remote", url], None)?;
    for p in &pats {
        for line in out.lines() {
            let mut it = line.split_whitespace();
            if let (Some(sha), Some(name)) = (it.next(), it.next()) {
                if name == p {
                    return Ok(sha.to_string());
                }
            }
        }
    }
    if let GitRef::Rev(x) = r {
        // kısa commit kimliği: indirip çözmek gerekir
        return Ok(x.clone());
    }
    Err(format!("{}: '{:?}' bulunamadı", url, r))
}

/// Git paketini önbelleğe indirir (zaten varsa dokunmaz); tam commit kimliğini döndürür.
#[cfg(not(target_arch = "wasm32"))]
fn checkout(name: &str, url: &str, rev: &str) -> Result<String, String> {
    let pkgs = cache_dir().join("pkgs");
    fs::create_dir_all(&pkgs).map_err(|e| format!("{} oluşturulamadı: {}", pkgs.display(), e))?;
    if rev.len() == 40 {
        let dest = pkgs.join(format!("{}-{}", name, &rev[..12]));
        if dest.is_dir() {
            return Ok(rev.to_string());
        }
    }
    let tmp = pkgs.join(format!(".{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    eprintln!("  indiriliyor: {} ({})", name, url);
    let tmp_s = tmp.to_string_lossy().into_owned();
    git(&["clone", "--quiet", url, &tmp_s], None)?;
    git(&["checkout", "--quiet", rev], Some(&tmp))?;
    let full = git(&["rev-parse", "HEAD"], Some(&tmp))?.trim().to_string();
    let dest = pkgs.join(format!("{}-{}", name, &full[..12]));
    if dest.is_dir() {
        let _ = fs::remove_dir_all(&tmp);
    } else if let Err(e) = fs::rename(&tmp, &dest) {
        let _ = fs::remove_dir_all(&tmp);
        return Err(format!("{} oluşturulamadı: {}", dest.display(), e));
    }
    Ok(full)
}

/// Bağımlılıkları indirir ve kilit dosyasını yazar. `update`: kilitli sürümler yerine
/// bildirimdeki referansların en son hallerini kullan (yalnızca `only` adlıları, boşsa hepsini).
#[cfg(not(target_arch = "wasm32"))]
pub fn fetch(root: &Path, update: bool, only: &[String]) -> Result<Vec<Locked>, String> {
    let old = read_lock(root);
    let mut result: Vec<Locked> = vec![];
    let mut work: Vec<(String, Source, PathBuf)> = read_manifest(root)?.deps.into_iter().map(|(n, s)| (n, s, root.to_path_buf())).collect();
    work.reverse();
    let mut path_seen = std::collections::HashSet::new();
    while let Some((name, src, from)) = work.pop() {
        match src {
            Source::Path(p) => {
                if !p.join("lib.al").is_file() {
                    return Err(format!("'{}' paketi bulunamadı: {} içinde lib.al yok", name, p.display()));
                }
                let canon = crate::canonical(&p).unwrap_or(p.clone());
                if path_seen.insert(canon.clone()) && canon.join(MANIFEST).is_file() {
                    for (n, s) in read_manifest(&canon)?.deps.into_iter().rev() {
                        work.push((n, s, canon.clone()));
                    }
                }
            }
            Source::Git { url, dir, reference } => {
                let wanted_update = update && (only.is_empty() || only.contains(&name));
                let locked = old.iter().find(|l| l.name == name && l.git == url && l.dir == dir);
                let rev = match locked {
                    Some(l) if !wanted_update => l.rev.clone(),
                    _ => resolve_rev(&url, &reference)?,
                };
                if let Some(prev) = result.iter().find(|l| l.name == name) {
                    if prev.git != url || prev.dir != dir {
                        return Err(format!(
                            "'{}' adında iki farklı paket var ({} ve {}); birini yeniden adlandırın",
                            name, prev.git, url
                        ));
                    }
                    continue;
                }
                let full = checkout(&name, &url, &rev)?;
                let l = Locked { name: name.clone(), git: url, dir, rev: full };
                let pdir = git_pkg_dir(&l);
                if !pdir.join("lib.al").is_file() {
                    return Err(format!("'{}' bir alang paketi değil: {} içinde lib.al yok", name, pdir.display()));
                }
                if pdir.join(MANIFEST).is_file() {
                    for (n, s) in read_manifest(&pdir)?.deps.into_iter().rev() {
                        work.push((n, s, pdir.clone()));
                    }
                }
                result.push(l);
                let _ = from;
            }
        }
    }
    write_lock(root, &result)?;
    Ok(result)
}

/// alang.toml'daki [dependencies] bölümüne satır ekler ya da değiştirir (yorumlar korunur).
pub fn set_dependency(root: &Path, name: &str, spec: Option<&str>) -> Result<(), String> {
    let p = root.join(MANIFEST);
    let src = fs::read_to_string(&p).map_err(|e| format!("{} okunamadı: {}", p.display(), e))?;
    let mut lines: Vec<String> = src.lines().map(String::from).collect();
    let sec = lines.iter().position(|l| l.trim() == "[dependencies]");
    let sec = match sec {
        Some(i) => i,
        None => {
            if spec.is_none() {
                return Err(format!("'{}' bağımlılığı yok", name));
            }
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push("[dependencies]".into());
            lines.len() - 1
        }
    };
    let end = lines[sec + 1..].iter().position(|l| l.trim().starts_with('[')).map(|i| sec + 1 + i).unwrap_or(lines.len());
    let existing = (sec + 1..end).find(|&i| {
        let l = lines[i].trim();
        l.split('=').next().map(|k| k.trim().trim_matches('"')) == Some(name) && l.contains('=')
    });
    match (existing, spec) {
        (Some(i), Some(s)) => lines[i] = format!("{} = {}", name, s),
        (None, Some(s)) => {
            let mut at = end;
            while at > sec + 1 && lines[at - 1].trim().is_empty() {
                at -= 1;
            }
            lines.insert(at, format!("{} = {}", name, s));
        }
        (Some(i), None) => {
            lines.remove(i);
        }
        (None, None) => return Err(format!("'{}' bağımlılığı yok", name)),
    }
    let mut out = lines.join("\n");
    out.push('\n');
    fs::write(&p, out).map_err(|e| format!("{} yazılamadı: {}", p.display(), e))
}

pub fn dep_spec(git: Option<&str>, path: Option<&str>, tag: Option<&str>, branch: Option<&str>, rev: Option<&str>, dir: Option<&str>) -> String {
    let mut parts = vec![];
    if let Some(g) = git {
        parts.push(format!("git = {}", quote(g)));
        if let Some(d) = dir {
            parts.push(format!("dir = {}", quote(d)));
        }
        if let Some(t) = tag {
            parts.push(format!("tag = {}", quote(t)));
        } else if let Some(b) = branch {
            parts.push(format!("branch = {}", quote(b)));
        } else if let Some(r) = rev {
            parts.push(format!("rev = {}", quote(r)));
        }
    } else if let Some(p) = path {
        parts.push(format!("path = {}", quote(p)));
    }
    format!("{{ {} }}", parts.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_ayristirilir() {
        let t = parse_toml("[package]\nname = \"a\" # yorum\n[dependencies]\nx = { git = \"u\", tag = 'v1' }\ny = { path = \"../y\" }\n").unwrap();
        assert_eq!(t[1].0, "package");
        assert_eq!(t[1].1[0], ("name".into(), TomlVal::Str("a".into())));
        assert_eq!(t[2].1[0].1.get("tag"), Some("v1"));
        assert_eq!(t[2].1[1].1.get("path"), Some("../y"));
    }
}
