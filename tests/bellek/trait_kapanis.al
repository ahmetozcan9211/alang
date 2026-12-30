// Trait'ler, kapanışlar, hash Map ve Set için kapsamlı test (bellek testlerinde de çalışır).

trait Sekil {
    fn alan(self) -> float;
    fn ad(self) -> str;
    fn tanit(self) -> str {
        return "{self.ad()}: {self.alan()}";
    }
}

struct Daire {
    r: float,
}

struct Kare {
    a: float,
    etiket: str,
}

impl Sekil for Daire {
    fn alan(self) -> float {
        return 3.0 * self.r * self.r;
    }
    fn ad(self) -> str {
        return "daire";
    }
}

impl Sekil for Kare {
    fn alan(self) -> float {
        return self.a * self.a;
    }
    fn ad(self) -> str {
        return "kare " + self.etiket;
    }
    fn tanit(self) -> str {
        return "[{self.ad()}]";
    }
}

fn toplam_alan<T: Sekil>(xs: [T]) -> float {
    var t = 0.0;
    for x in xs {
        t = t + x.alan();
    }
    return t;
}

fn hepsini_tanit<T: Sekil>(xs: [T]) -> [str] {
    return xs.map(fn(x) => x.tanit());
}

// Show: print ve metin yerleştirme bunu kullanır (iç içe değerlerde de)
struct Para {
    kurus: int,
}

impl Show for Para {
    fn show(self) -> str {
        let tl = self.kurus / 100;
        let k = self.kurus % 100;
        if k < 10 {
            return "{tl},0{k} TL";
        }
        return "{tl},{k} TL";
    }
}

// Ord: <, > ve sort() kullanıcı tipinde
struct Surum {
    ana: int,
    alt: int,
}

impl Ord for Surum {
    fn cmp(self, o: Surum) -> int {
        if self.ana != o.ana {
            return self.ana - o.ana;
        }
        return self.alt - o.alt;
    }
}

impl Show for Surum {
    fn show(self) -> str {
        return "v{self.ana}.{self.alt}";
    }
}

// statik trait metodu ve Self
trait Sifir {
    fn sifir() -> Self;
    fn topla(self, o: Self) -> Self;
}

impl Sifir for int {
    fn sifir() -> int {
        return 0;
    }
    fn topla(self, o: int) -> int {
        return self + o;
    }
}

impl Sifir for str {
    fn sifir() -> str {
        return "";
    }
    fn topla(self, o: str) -> str {
        return self + o;
    }
}

fn hepsini_topla<T: Sifir>(xs: [T]) -> T {
    var acc = T::sifir();
    for x in xs {
        acc = acc.topla(x);
    }
    return acc;
}

// generic impl ve sınırlı impl
struct Kutu<T> {
    deger: T,
}

impl<T: Show> Show for Kutu<T> {
    fn show(self) -> str {
        return "Kutu<{self.deger.show()}>";
    }
}

// fonksiyon döndüren fonksiyonlar ve yakalama
fn toplayici(n: int) -> fn(int) -> int {
    return fn(x) => x + n;
}

fn iki_kez(f: fn(int) -> int, x: int) -> int {
    return f(f(x));
}

fn cift(x: int) -> int {
    return x * 2;
}

struct Dugme {
    ad: str,
    tikla: fn(str) -> str,
}

fn uygula<T, U>(xs: [T], f: fn(T) -> U) -> [U] {
    return xs.map(f);
}

fn main() {
    // trait'ler
    let d = Daire { r: 1.0 };
    let k = Kare { a: 2.0, etiket: "büyük" };
    print(d.tanit());
    print(k.tanit());
    print(toplam_alan([Daire { r: 1.0 }, Daire { r: 2.0 }]));
    print(hepsini_tanit([k, Kare { a: 1.0, etiket: "küçük" }]));

    // Show
    let p = Para { kurus: 1205 };
    print(p);
    print("fiyat: {Para { kurus: 99 }}");
    print([Para { kurus: 100 }, Para { kurus: 250 }]);
    print(Some(p));
    print(to_str(Para { kurus: 7 }));
    print(Kutu { deger: Para { kurus: 500 } });

    // Ord
    var surumler = [Surum { ana: 2, alt: 0 }, Surum { ana: 1, alt: 9 }, Surum { ana: 1, alt: 10 }];
    surumler.sort();
    print(surumler);
    print(Surum { ana: 1, alt: 2 } < Surum { ana: 1, alt: 3 });
    print(max(Surum { ana: 3, alt: 1 }, Surum { ana: 2, alt: 8 }));
    print(min("armut", "elma"));

    // statik trait metodu
    print(hepsini_topla([1, 2, 3, 4]));
    print(hepsini_topla(["a", "b", "c"]));

    // kapanışlar
    let artir = toplayici(10);
    print(artir(5));
    print(iki_kez(artir, 1));
    print(iki_kez(cift, 3));
    let carp = 3;
    let kat = fn(x: int) -> int { return x * carp; };
    print([1, 2, 3].map(kat));
    print([1, 2, 3, 4, 5, 6].filter(fn(x) => x % 2 == 0));
    print([1, 2, 3, 4].fold(0, fn(a, x) => a + x));
    print(["a", "bb", "ccc"].map(fn(s) => s.len()));
    print([3, 1, 2].any(fn(x) => x > 2));
    print([3, 1, 2].all(fn(x) => x > 2));
    print([5, 8, 13].count(fn(x) => x > 6));
    print([5, 8, 13].find(fn(x) => x > 6));
    print([5, 8, 13].position(fn(x) => x == 13));
    print(uygula(["x", "y"], fn(s) => s + s));
    var kelimeler = ["zeytin", "elma", "kiraz", "ayva"];
    kelimeler.sort_by(fn(a, b) => a.len() - b.len());
    print(kelimeler);
    [1, 2].each(fn(x) => print("öğe {x}"));

    // yakalama değer kopyasıdır
    var sayac = 1;
    let goster = fn() => sayac;
    sayac = 100;
    print(goster());

    // kapanış içinde kapanış, metin yakalama
    let on_ek = "<<";
    let sarici = fn(s: str) -> fn(str) -> str {
        return fn(t) => on_ek + s + t;
    };
    let f = sarici("a");
    print(f("b"));
    print(sarici("x")("y"));

    // fonksiyon alanı olan struct
    let b = Dugme { ad: "tamam", tikla: fn(s) => "tıklandı: " + s };
    print(b.tikla(b.ad));
    let fs = [cift, artir, fn(x: int) => x - 1];
    print(fs.map(fn(g) => g(10)));

    // Map
    var m: Map<str, int> = Map::new();
    for i in 0..200 {
        m.set("k{i}", i * i);
    }
    print(m.len());
    print(m.get("k15"));
    print(m.get("yok"));
    for i in 0..150 {
        m.remove("k{i}");
    }
    print(m.len());
    print(m.get("k199"));
    print(m.get("k10"));
    m.set("k10", 1);
    print(m.get_or("k10", -1));
    print(m.keys().len());
    var toplam = 0;
    for v in m.values() {
        toplam += v;
    }
    print(toplam);

    // struct anahtarlı Map
    var konum: Map<Surum, str> = Map::new();
    konum.set(Surum { ana: 1, alt: 0 }, "eski");
    konum.set(Surum { ana: 2, alt: 0 }, "yeni");
    print(konum.get(Surum { ana: 2, alt: 0 }));
    print(hash(Surum { ana: 1, alt: 0 }) == hash(Surum { ana: 1, alt: 0 }));

    // Set
    var s = Set::from([3, 1, 3, 2, 1]);
    print(s.len());
    print(s.has(2));
    s.add(10);
    print(s.remove(1));
    print(s.remove(1));
    print(s.items());
}
