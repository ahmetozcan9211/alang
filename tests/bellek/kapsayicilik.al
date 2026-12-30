enum Sekil {
    Daire(float),
    Kare(float),
    Bos,
}

fn f(a: bool, b: bool) -> int {
    match (a, b) {
        (true, true) => return 1,
        (true, false) => return 2,
        (false, _) => return 3,
    }
}

fn g(s: Option<Sekil>) -> str {
    match s {
        Some(Daire(_)) => return "daire",
        Some(Kare(k)) => return "kare {k}",
        Some(Bos) => return "boş",
        None => return "yok",
    }
}

fn h(x: Option<int>) -> int {
    return match x {
        Some(0) => 100,
        Some(n) => n,
        None => -1,
    };
}

fn main() {
    print(f(true, false));
    print(f(false, true));
    print(g(Some(Kare(2.0))));
    print(g(None));
    print(h(Some(0)));
    print(h(Some(7)));
}
