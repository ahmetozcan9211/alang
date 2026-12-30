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

fn iki<T, K: Kaynak<T>>(k: K) -> [T] {
    let a = cek(k);
    return [a, k.al()];
}

fn hepsi<T: Show, K: Kaynak<T>>(ks: [K]) -> str {
    var s = "";
    for k in ks {
        s = s + k.al().show() + ";";
    }
    return s;
}

struct P {
    x: int,
}

impl Show for P {
    fn show(self) -> str {
        return "P{self.x}";
    }
}

fn main() {
    print(cek(Kutu { v: 5 }));
    print(cek(Sayac { n: 2 }));
    print(iki(Kutu { v: "a" }));
    print(iki(Sayac { n: 7 }));
    print(hepsi([Kutu { v: P { x: 1 } }, Kutu { v: P { x: 2 } }]));
    let x: float = cek(Kutu { v: 1.5 });
    print(x);
}
