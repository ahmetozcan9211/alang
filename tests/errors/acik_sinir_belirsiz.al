// beklenen: 'Sayac' tipi 'Kaynak' trait'ini birden fazla argümanla uyguluyor; 'T' çıkarılamıyor, tip notuyla belirtin
trait Kaynak<T> {
    fn al(self) -> T;
}

struct Kutu<T> {
    v: T,
}

impl<T> Kaynak<T> for Kutu<T> {
    fn al(self) -> T {
        return self.v;
    }
}

struct Sayac {
    n: int,
}

impl Kaynak<str> for Sayac {
    fn al(self) -> str {
        return "sayaç {self.n}";
    }
}

fn cek<T, K: Kaynak<T>>(k: K) -> T {
    return k.al();
}
impl Kaynak<int> for Sayac {
    fn al(self) -> int {
        return self.n;
    }
}

fn main() {
    let s = Sayac { n: 4 };
    let a: int = cek(s);
    let b: str = cek(s);
    print(a + 1);
    print(b);
    print(cek(s));
}
