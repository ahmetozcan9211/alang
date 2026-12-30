import "moduller/sayici.al" as lib;

struct Kelimeler {
    s: str,
}

impl lib::Kaynak<str> for Kelimeler {
    fn al(self) -> [str] {
        return self.s.split(" ");
    }
}

impl lib::Sayici<str> for Kelimeler {}

fn toplam<T: lib::Sayici<int>>(x: T) -> int {
    return x.al().fold(0, fn(a, b) => a + b) + x.say();
}

fn main() {
    let l = lib::Liste { xs: [1, 2, 3] };
    print(l.say());
    print(toplam(l));
    let k = Kelimeler { s: "bir iki üç dört" };
    print(k.say());
    let ds: [dyn lib::Sayici<str>] = [k];
    print(ds[0].say());
    print(ds[0].al());
}
