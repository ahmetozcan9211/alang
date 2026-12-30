// beklenen: 'Kutu' için 'Kaynak' trait'inin 'ver' metodu uygulanmamış
trait Kaynak<T> {
    fn al(self) -> T;
    fn ver(self, x: T);
}

struct Kutu<T> {
    v: T,
}

impl<T> Kaynak<T> for Kutu<T> {
    fn al(self) -> T {
        return self.v;
    }
}

fn main() {
    print(Kutu { v: 1 }.al());
}
