trait Kaynak<T> {
    fn al(self) -> T;
    fn iki(self) -> [T] {
        return [self.al(), self.al()];
    }
}

struct Kutu<T> {
    v: T,
}

impl<T> Kaynak<T> for Kutu<T> {
    fn al(self) -> T {
        return self.v;
    }
}

struct Cift<A, B> {
    a: A,
    b: B,
}

impl<A, B> Kaynak<A> for Cift<A, B> {
    fn al(self) -> A {
        return self.a;
    }
}

fn topla<K: Kaynak<int>>(k: K) -> int {
    return k.al() + k.iki().len();
}

fn main() {
    let k = Kutu { v: 5 };
    print(k.al());
    print(k.iki());
    let s = Kutu { v: "a" };
    print(s.iki());
    print(topla(k));
    print(topla(Cift { a: 10, b: "x" }));
    let ds: [dyn Kaynak<str>] = [s, Cift { a: "c", b: 1.5 }];
    for d in ds {
        print(d.al());
    }
}
