# alang

**Rust kadar güvenli, ama lifetime ve borrow checker olmadan.**
*As safe as Rust, without lifetimes or a borrow checker.*

alang, C'ye derlenen, statik tipli bir sistem programlama dilidir. Bellek güvenliğini çöp toplayıcı kullanmadan, **değer semantiği** ile sağlar.
*alang is a statically typed systems programming language that compiles to C. It achieves memory safety without a garbage collector, through **value semantics**.*

```alang
enum Shape {
    Circle(float),
    Rect(float, float),
}

struct Stack<T> {
    items: [T],
}

impl<T> Stack<T> {
    fn push(inout self, x: T) {
        self.items.push(x);
    }
}

fn area(s: Shape) -> float {
    match s {
        Circle(r) => return 3.14159 * r * r,
        Rect(w, h) => return w * h,
    }
}

fn parse(s: str) -> Result<int, str> {
    match parse_int(s) {
        Some(n) => return Ok(n),
        None => return Err("not a number: {s}"),
    }
}

fn main() {
    var a = [1, 2, 3];
    let b = a;              // a value copy (cheap: copy-on-write)
    a.push(4);
    print("{a} {b}");       // [1, 2, 3, 4] [1, 2, 3]

    var st: Stack<Shape> = Stack { items: [] };
    st.push(Circle(1.0));
    st.push(Rect(2.0, 3.0));
    for s in st.items {
        print("{s} -> {area(s)}");
    }
    let big = st.items.filter(fn(s) => area(s) > 5.0);
    print(big);             // [Rect(2.0, 3.0)]
    print(parse("42"));     // Ok(42)
    print(parse("x"));      // Err("not a number: x")
}
```

## Belgeler / Documentation

| | Türkçe | English |
|---|---|---|
| Öğrenme rehberi / Guide | [docs/tr/rehber.md](docs/tr/rehber.md) | [docs/en/guide.md](docs/en/guide.md) |
| Başvuru kılavuzu / Reference | [docs/tr/referans.md](docs/tr/referans.md) | [docs/en/reference.md](docs/en/reference.md) |

### Web sitesi / Website

Belgeler, örneklerle birlikte bir web sitesine dönüştürülür (`site/`). `main` dalına yapılan her push'ta GitHub Actions siteyi üretip GitHub Pages'e yayınlar.
*The docs and examples are also published as a website (`site/`). On every push to `main`, GitHub Actions builds it and deploys it to GitHub Pages.*

```sh
# playground için önce WebAssembly modülü / for the playground, first the WebAssembly module:
rustup target add wasm32-unknown-unknown
RUSTFLAGS="-C link-arg=-zstack-size=16777216" cargo rustc --lib --release --target wasm32-unknown-unknown --crate-type cdylib
python3 site/build.py                          # site/_site/ altına üretir / builds into site/_site/
python3 -m http.server -d site/_site 8000      # http://localhost:8000
```

İlk kurulum / First-time setup: GitHub'da depo ayarlarında **Settings → Pages → Source: GitHub Actions** seçin. / In the repository settings on GitHub, choose **Settings → Pages → Source: GitHub Actions**.

## Hızlı başlangıç / Quick start

Gerekenler / Requirements: [Rust](https://rustup.rs) ve bir C derleyicisi / and a C compiler (`cc`, `clang` or `gcc`).
Windows'ta / On Windows: MSVC desteklenmez; LLVM `clang`, MinGW-w64 `gcc` ya da / or `CC="zig cc"` kullanın / use. Ayrıntılar / Details: [rehber §1](docs/tr/rehber.md#1-kurulum-ve-ilk-program) · [guide §1](docs/en/guide.md#1-installation-and-your-first-program)

```sh
cargo build --release
./target/release/alang run examples/merhaba.al
./target/release/alang build examples/hesap_makinesi.al -o hesap && ./hesap
cargo test                      # tüm testler / all tests
```

## Özellikler / Features

- **Tipler / Types:** `int`, `float`, `bool`, `str`, dinamik diziler `[T]` / growable arrays, `struct`, `enum` (veri taşıyan varyantlarla, özyinelemeli olabilir / with data-carrying variants, may be recursive), tuple'lar / tuples, sabit genişlikli tamsayılar / fixed-width integers (`i8`…`u64`)
- **Generic'ler / Generics:** generic fonksiyonlar, struct'lar, enum'lar ve metotlar; tip çıkarımı ve trait sınırlarıyla / generic functions, structs, enums and methods, with type inference and trait bounds
- **Trait'ler / Traits:** generic trait'ler, varsayılan metotlar, üst trait'ler, `dyn Trait` ile dinamik dağıtım, `Self`, statik metotlar, yerleşik tipler için impl, koşullu impl'ler, generic trait metotları, `Iterator<T>` ile `for` döngüsünde gezilebilen tipler ve tembel zincirler (`xs.iter().filter(...).map(...).take(3)`); `Ord` ve `Show` ile özel sıralama ve gösterim, `Add`/`Sub`/`Mul`/`Div`/`Rem`/`Neg` ile işleç aşırı yükleme / generic traits, default methods, supertraits, dynamic dispatch with `dyn Trait`, `Self`, static methods, impls for built-in types, conditional impls, generic trait methods, user iterators for `for` loops and lazy chains via `Iterator<T>`; custom ordering and printing via `Ord` and `Show`, operator overloading via `Add`/`Sub`/`Mul`/`Div`/`Rem`/`Neg`
- **Kapanışlar / Closures:** `fn(x) => x * 2`, fonksiyon tipleri / function types `fn(int) -> int`, kopyalayarak yakalama / capture by copy; `map`, `filter`, `fold`, `sort_by`...
- **match:** iç içe desenler, tuple, aralık (`1..=9`) ve dizi desenleri (`[ilk, ..geri]`), koşullu kollar (`x if x > 0`), `if let` / `while let`, kapsayıcılık denetimi / nested, tuple, range and array patterns, guards, `if let` / `while let`, exhaustiveness checking
- **Metin biçimlendirme / String formatting:** `"{ad} {x:.2} {n:>5} {k:08b}"`
- **Hata yönetimi / Error handling:** `Option<T>`, `Result<T, E>`, `?` operatörü / operator; `null` ve istisna yok / no null, no exceptions
- **Metotlar / Methods:** `impl` blokları, `self` / `inout self`
- **Bellek / Memory:** referans sayımı + copy-on-write, belirlenimci serbest bırakma, çöp toplayıcı yok / reference counting + copy-on-write, deterministic freeing, no GC
- **Güvenlik / Safety:** taşma, sıfıra bölme ve sınır dışı erişim tanımsız davranış değil, panik üretir / overflow, division by zero and out-of-bounds access panic instead of being undefined behaviour
- **Diğer / Also:** tuple'lar / tuples `(int, str)`, `if let` / `while let`, metin yerleştirme / string interpolation `"{x}"`, bit işlemleri / bitwise operators (`& | ^ << >>`), sabit genişlikli tamsayılar / fixed-width integers (`i8` … `u64`), `0x`/`0b`/`0o` sayıları / literals, `for` ve `loop` döngüleri / loops, `import` ile modüller ve `import ... as` ad alanları ve `pub` görünürlüğü / modules, namespaces and `pub` visibility, sabitler / constants, hash tabanlı / hash-based `Map<K, V>` ve / and `Set<T>`, dosya ve konsol G/Ç / file and console I/O
- **Standart modüller / Standard modules:** `std/net` (TCP, UDP, DNS), `std/http` (istemci ve sunucu / client and server, https), `std/json`, `std/process`, `std/fs`
- **Paketler / Packages:** `alang new`, `alang add` (git ya da yerel / git or local), `alang.toml` + `alang.lock`; örnek / example: [packages/sqlite](packages/sqlite) (SQLite veritabanı / database)
- **C arayüzü / C interface (FFI):** `extern fn`, `extern include/object/lib` ile C kütüphanelerini sarmalama / wrap C libraries
- **Görevler / Tasks:** `spawn`, `join`, `par_map`, `Chan<T>` kanalları / channels, kilitli paylaşılan hücre / locked shared cell `Shared<T>`; değer semantiği sayesinde veri yarışsız eşzamanlılık / data-race-free concurrency thanks to value semantics
- **Testler / Tests:** `alang test`, `test_*` fonksiyonlarını ayrı süreçlerde çalıştırır / runs `test_*` functions in separate processes
- **Araçlar / Tooling:** birden fazla hatayı birlikte raporlayan, yazım hatalarına öneri sunan Türkçe ya da İngilizce hata mesajları / multi-error reporting in Turkish or English (`--lang en`, `ALANG_LANG=en`) with precise locations and "did you mean" suggestions, biçimlendirici / formatter `alang fmt`, belge üretici / doc generator `alang doc` (Markdown / HTML), dil sunucusu / language server `alang lsp` (anlık hatalar, hover, tanıma git, tamamlama, biçimlendirme / live errors, hover, go to definition, completion, formatting), VS Code eklentisi / extension (`editors/vscode`)
- **Playground:** tarayıcıda çalıştırma / run alang in the browser — [ahmetozcan9211.github.io/alang/tr/playground.html](https://ahmetozcan9211.github.io/alang/tr/playground.html) (WebAssembly'ye derlenmiş yorumlayıcı / an interpreter compiled to WebAssembly); aynı yorumlayıcı komut satırında / the same interpreter on the command line: `alang interp`

## Ana fikir / The core idea

| Kural / Rule | Sonuç / Result |
|---|---|
| Atama ve parametre geçirme kopyalar / Assignment and parameter passing copy | Takma ad (aliasing) yok / No aliasing |
| Referans yalnızca `inout` ile, çağrı süresince / References exist only via `inout`, for one call | Sarkan referans yok, lifetime yok / No dangling references, no lifetimes |
| Dışlayıcılık: `f(&x, &x)` yasak / Exclusivity: `f(&x, &x)` is rejected | Paylaşılan değiştirme yok / No shared mutation |
| Copy-on-write | Kopyalama ucuz / Copies are cheap |

Ayrıntılar / Details: [rehber §17](docs/tr/rehber.md#17-bellek-modeli-alang-nasıl-güvenli-kalır) · [guide §17](docs/en/guide.md#17-the-memory-model-how-alang-stays-safe)

## Proje yapısı / Project layout

```text
src/
  lexer.rs      sözcük çözümleyici / tokenizer
  parser.rs     ayrıştırıcı → AST / parser → AST
  checker.rs    tip denetimi, trait'ler, generic örnekleme / type checking, traits, generic instantiation
  codegen.rs    C kodu üretimi, sahiplik / C code generation, ownership
  lsp.rs        dil sunucusu / language server
  interp.rs     yorumlayıcı (`alang interp`, playground) / interpreter
  wasm.rs       playground için WebAssembly arayüzü / WebAssembly interface for the playground
  lib.rs        kütüphane kökü, import çözümleme / library root, import resolution
  pkg.rs        paket yöneticisi / package manager
  fmt.rs        biçimlendirici / formatter
  sys.rs        C arayüzü tipleri / FFI types
  native.rs     yorumlayıcı için std C fonksiyonları / std C functions for the interpreter
  std/          standart modüller / standard modules (net, http, json, process, fs)
  main.rs       komut satırı / command line
  types.rs      tip ortamı / type environment
  prelude.al    standart prelude (alang ile yazılmış) / standard prelude (written in alang)
  runtime/      C çalışma zamanı / C runtime
packages/       paketler / packages (sqlite)
examples/       örnek programlar (+ beklenen çıktılar) / example programs (+ expected output)
tests/          hata, panik ve bellek testleri / error, panic and memory tests
docs/           belgeler / documentation (tr, en)
editors/vscode  VS Code eklentisi / extension
site/           web sitesi üreticisi / website generator
```

## Testler / Tests

`cargo test` şunları doğrular / verifies:

- her örnek beklenen çıktıyı verir / every example produces its expected output
- yorumlayıcı derlenmiş programla aynı çıktıyı ve panikleri verir / the interpreter matches the compiled program's output and panics
- hatalı programlar doğru mesajla reddedilir / invalid programs are rejected with the right message
- çalışma zamanı hataları panik verir / runtime errors panic
- AddressSanitizer + UBSan altında bellek hatası yoktur / no memory errors under AddressSanitizer + UBSan
- macOS `leaks` ile bellek sızıntısı yoktur / no memory leaks (macOS `leaks`)
- görevler ThreadSanitizer altında veri yarışı olmadan çalışır / tasks run without data races under ThreadSanitizer
- ağ, JSON, süreç, C arayüzü, SQLite paketi ve paket yöneticisi çalışır / networking, JSON, processes, FFI, the SQLite package and the package manager work
- belgelerdeki her kod örneği derlenir / every code example in the docs compiles
- dil sunucusu tanı, hover ve tanıma git isteklerini doğru yanıtlar / the language server answers diagnostics, hover and definition requests correctly

## Lisans / License

MIT, bkz. / see [LICENSE](LICENSE)
