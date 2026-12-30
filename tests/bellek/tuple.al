fn bol(a: int, b: int) -> (int, int) {
    return (a / b, a % b);
}

fn en_kucuk_buyuk(xs: [int]) -> Option<(int, int)> {
    if xs.len() == 0 {
        return None;
    }
    var lo = xs[0];
    var hi = xs[0];
    for x in xs {
        lo = min(lo, x);
        hi = max(hi, x);
    }
    return Some((lo, hi));
}

fn main() {
    let t = (1, "bir", true);
    print(t);
    print(t.0 + 1);
    print(t.1);
    let (q, r) = bol(17, 5);
    print("{q} kalan {r}");
    var (a, b) = (10, 20);
    a += 1;
    print(a + b);
    let ic = ((1, 2), "x");
    print(ic.0.1);
    let ((x, _), s) = ic;
    print("{x}{s}");
    match bol(9, 3) {
        (n, 0) => print("tam: {n}"),
        (n, k) => print("{n} kalan {k}"),
    }
    if let Some((lo, hi)) = en_kucuk_buyuk([4, 9, 1, 7]) {
        print("{lo}..{hi}");
    }
    var ciftler = [(3, "c"), (1, "a"), (2, "b"), (1, "0")];
    ciftler.sort();
    print(ciftler);
    print((1, 2) == (1, 2));
    print((1, 2) < (1, 3));
    var m: Map<(int, int), str> = Map::new();
    m.set((0, 1), "kuzey");
    print(m.get((0, 1)));
    let f = fn(p: (int, int)) => p.0 * p.1;
    print(f((6, 7)));
    let kopya = t;
    print(kopya == t);
    ek();
}

fn takas<A, B>(p: (A, B)) -> (B, A) {
    return (p.1, p.0);
}

fn numarala<T>(xs: [T]) -> [(int, T)] {
    var out: [(int, T)] = [];
    for i in 0..xs.len() {
        out.push((i, xs[i]));
    }
    return out;
}

fn ek() {
    print(takas((1, "a")));
    for (i, s) in numarala(["x", "y"]) {
        print("{i}:{s}");
    }
}
