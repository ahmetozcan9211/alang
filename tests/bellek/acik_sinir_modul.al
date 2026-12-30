import "moduller/kaynak.al" as lib;

struct Depo<T> {
    xs: [T],
}

impl<T> Depo<T> {
    fn ekle<K: lib::Kaynak<T>>(self, k: K) -> Depo<T> {
        var xs = self.xs;
        xs.push(k.al());
        return Depo { xs: xs };
    }
}

fn cek<T, K: lib::Kaynak<T>>(k: K) -> [T] {
    return k.iki();
}

fn main() {
    print(cek(lib::Kutu { v: true }));
    let d = Depo { xs: [1] }.ekle(lib::Kutu { v: 2 }).ekle(lib::Kutu { v: 3 });
    print(d.xs);
}
