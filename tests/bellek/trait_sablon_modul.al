import "moduller/kaynak.al" as lib;

struct Sar<T> {
    ic: [T],
}

impl<T> lib::Kaynak<[T]> for Sar<T> {
    fn al(self) -> [T] {
        return self.ic;
    }
}

fn say<K: lib::Kaynak<[int]>>(k: K) -> int {
    return k.al().len();
}

fn main() {
    let k = lib::Kutu { v: 2.5 };
    print(k.iki());
    let s = Sar { ic: [1, 2, 3] };
    print(s.iki());
    print(say(s));
    let d: dyn lib::Kaynak<str> = lib::Kutu { v: "x" };
    print(d.iki());
}
