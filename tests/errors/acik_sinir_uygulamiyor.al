// beklenen: 'P' tipi 'Kaynak' trait'ini uygulamıyor (K: Kaynak<T> gerekli)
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
struct P {
    x: int,
}

fn main() {
    print(cek(P { x: 1 }));
}
