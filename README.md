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
python3 site/build.py                          # site/_site/ altına üretir / builds into site/_site/
python3 -m http.server -d site/_site 8000      # http://localhost:8000
```

İlk kurulum / First-time setup: GitHub'da depo ayarlarında **Settings → Pages → Source: GitHub Actions** seçin. / In the repository settings on GitHub, choose **Settings → Pages → Source: GitHub Actions**.

## Hızlı başlangıç / Quick start

Gerekenler / Requirements: [Rust](https://rustup.rs) ve bir C derleyicisi / and a C compiler (`cc`, `clang` or `gcc`).

```sh
cargo build --release
./target/release/alang run examples/merhaba.al
./target/release/alang build examples/hesap_makinesi.al -o hesap && ./hesap
cargo test                      # tüm testler / all tests
```

## Özellikler / Features

- **Tipler / Types:** `int`, `float`, `bool`, `str`, dinamik diziler `[T]` / growable arrays, `struct`, `enum` (veri taşıyan varyantlarla / with data-carrying variants)
- **Generic'ler / Generics:** generic fonksiyonlar, struct'lar, enum'lar ve metotlar; tip çıkarımıyla / generic functions, structs, enums and methods, with type inference
- **match:** iç içe desenler ve kapsayıcılık denetimi / nested patterns and exhaustiveness checking
- **Hata yönetimi / Error handling:** `Option<T>`, `Result<T, E>`, `?` operatörü / operator; `null` ve istisna yok / no null, no exceptions
- **Metotlar / Methods:** `impl` blokları, `self` / `inout self`
- **Bellek / Memory:** referans sayımı + copy-on-write, belirlenimci serbest bırakma, çöp toplayıcı yok / reference counting + copy-on-write, deterministic freeing, no GC
- **Güvenlik / Safety:** taşma, sıfıra bölme ve sınır dışı erişim tanımsız davranış değil, panik üretir / overflow, division by zero and out-of-bounds access panic instead of being undefined behaviour
- **Diğer / Also:** metin yerleştirme / string interpolation `"{x}"`, `for` döngüleri / loops, `import` ile modüller / modules, sabitler / constants, `Map<K, V>`, dosya ve konsol G/Ç / file and console I/O
- **Araçlar / Tooling:** birden fazla hatayı birlikte raporlayan Türkçe hata mesajları / multi-error reporting with precise locations, VS Code sözdizimi renklendirme / syntax highlighting (`editors/vscode`)

## Ana fikir / The core idea

| Kural / Rule | Sonuç / Result |
|---|---|
| Atama ve parametre geçirme kopyalar / Assignment and parameter passing copy | Takma ad (aliasing) yok / No aliasing |
| Referans yalnızca `inout` ile, çağrı süresince / References exist only via `inout`, for one call | Sarkan referans yok, lifetime yok / No dangling references, no lifetimes |
| Dışlayıcılık: `f(&x, &x)` yasak / Exclusivity: `f(&x, &x)` is rejected | Paylaşılan değiştirme yok / No shared mutation |
| Copy-on-write | Kopyalama ucuz / Copies are cheap |

Ayrıntılar / Details: [rehber §15](docs/tr/rehber.md#15-bellek-modeli-alang-nasıl-güvenli-kalır) · [guide §15](docs/en/guide.md#15-the-memory-model-how-alang-stays-safe)

## Proje yapısı / Project layout

```text
src/
  lexer.rs      sözcük çözümleyici / tokenizer
  parser.rs     ayrıştırıcı → AST / parser → AST
  checker.rs    tip denetimi, generic örnekleme / type checking, generic instantiation
  codegen.rs    C kodu üretimi, sahiplik / C code generation, ownership
  types.rs      tip ortamı / type environment
  prelude.al    standart prelude (alang ile yazılmış) / standard prelude (written in alang)
  runtime/      C çalışma zamanı / C runtime
examples/       örnek programlar (+ beklenen çıktılar) / example programs (+ expected output)
tests/          hata, panik ve bellek testleri / error, panic and memory tests
docs/           belgeler / documentation (tr, en)
editors/vscode  VS Code eklentisi / extension
site/           web sitesi üreticisi / website generator
```

## Testler / Tests

`cargo test` şunları doğrular / verifies:

- her örnek beklenen çıktıyı verir / every example produces its expected output
- hatalı programlar doğru mesajla reddedilir / invalid programs are rejected with the right message
- çalışma zamanı hataları panik verir / runtime errors panic
- AddressSanitizer + UBSan altında bellek hatası yoktur / no memory errors under AddressSanitizer + UBSan
- macOS `leaks` ile bellek sızıntısı yoktur / no memory leaks (macOS `leaks`)
- belgelerdeki her kod örneği derlenir / every code example in the docs compiles

## Lisans / License

MIT, bkz. / see [LICENSE](LICENSE)
