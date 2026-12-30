// Trait ve kapanışların kenar durumları: inout self, Show enum, int metotları, yakalama.
trait Sayac {
    fn artir(inout self);
    fn deger(self) -> int;
    fn iki_artir(inout self) {
        self.artir();
        self.artir();
    }
}
struct S { n: int }
impl Sayac for S {
    fn artir(inout self) { self.n += 1; }
    fn deger(self) -> int { return self.n; }
}
fn calistir<T: Sayac>(inout x: T) -> int {
    x.iki_artir();
    return x.deger();
}
enum Renk { Kirmizi, Ozel(str) }
impl Show for Renk {
    fn show(self) -> str {
        match self {
            Kirmizi => return "kırmızı",
            Ozel(s) => return "özel:" + s,
        }
    }
}
impl int {
    fn kare(self) -> int { return self * self; }
}
struct Nokta { x: int, y: int }
impl Nokta {
    fn yeni(x: int, y: int) -> Self { return Self { x: x, y: y }; }
    fn toplam(self) -> int { return self.x + self.y; }
}
fn yap(n: int) -> fn(int) -> int {
    return fn(x) => x * n;
}
fn ekle_hepsi(inout xs: [int], k: int) -> fn() -> [int] {
    xs.push(k);
    return fn() => xs;
}
fn ilk_cift(xs: [int]) -> Option<int> {
    let f = fn(v: [int]) -> Option<int> {
        let i = v.position(fn(x) => x % 2 == 0)?;
        return Some(v[i] * 100);
    };
    return f(xs);
}
fn kullanilmayan<T: Ord>(a: T, b: T) -> bool {
    return a <= b;
}
fn main() {
    var s = S { n: 0 };
    print(calistir(&s));
    print(s.n);
    print(Kirmizi);
    print([Ozel("mavi"), Kirmizi]);
    print(7.kare());
    print(Nokta::yeni(2, 3).toplam());
    print([Nokta::yeni(1, 1), Nokta::yeni(2, 5)].map(Nokta::toplam));
    print(yap(3)(4));
    var fs: [fn() -> int] = [];
    for i in 0..3 {
        let m = "döngü {i}";
        fs.push(fn() => i * 10 + m.len());
    }
    print(fs.map(fn(f) => f()));
    var xs = [1];
    let g = ekle_hepsi(&xs, 2);
    xs.push(99);
    print(g());
    print(xs);
    print(ilk_cift([1, 3, 4, 6]));
    print(ilk_cift([1, 3]));
    var islemler: Map<str, fn(int, int) -> int> = Map::new();
    islemler.set("+", fn(a, b) => a + b);
    islemler.set("*", fn(a, b) => a * b);
    let carp = islemler.get("*").unwrap();
    print(carp(6, 7));
    print(islemler.get_or("+", fn(a, b) => 0)(1, 2));
    let r = fn(x: int) -> str {
        match x {
            0 => return "sıfır",
            _ => return "başka",
        }
    };
    print(r(0) + r(5));
    print(kullanilmayan(1, 2));
    let bos = fn() {};
    bos();
    print(to_str(fn(x: int) => x));
    let nested = [[1, 2], [3]].map(fn(v) => v.map(fn(x) => x + 1));
    print(nested);
    print([10.0, 100.0, 1e15, 1e16, 0.00001, -20.0]);
}
