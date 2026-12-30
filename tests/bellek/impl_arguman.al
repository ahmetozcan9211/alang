struct Ad {
    s: str,
}

impl Show for Ad {
    fn show(self) -> str {
        return self.s;
    }
}

fn goster(x: impl Show) -> str {
    return "<" + x.show() + ">";
}

fn ikisi(a: impl Show, b: impl Show) -> str {
    return a.show() + b.show();
}

fn topla(it: impl Iterator<int>) -> int {
    return it.fold(0, fn(a, b) => a + b);
}

fn en(xs: [int], f: impl Ord) -> bool {
    return xs.len() > 0 && f == f;
}

fn main() {
    print(goster(Ad { s: "a" }));
    print(ikisi(Ad { s: "x" }, Kutu { v: 1 }.ad()));
    print(topla(range(1, 5)));
    print(en([1], 3));
    ek();
}

struct Kutu<T> {
    v: T,
}

impl<T> Kutu<T> {
    fn ad(self) -> Ad {
        return Ad { s: "k" };
    }
}

fn hepsi<T>(it: impl Iterator<T>) -> [T] {
    var out: [T] = [];
    for x in it {
        out.push(x);
    }
    return out;
}

struct S {
    n: int,
}

impl S {
    fn ekle(self, it: impl Iterator<int>) -> int {
        return self.n + it.fold(0, fn(a, b) => a + b);
    }
}

fn ek() {
    print(hepsi(range(0, 3)));
    print(hepsi(["a", "b"].iter()));
    print(S { n: 100 }.ekle(range(1, 4)));
}
