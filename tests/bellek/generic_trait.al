trait Donustur<T> {
    fn donustur(self) -> T;
}

trait Kimden<T> {
    fn kimden(x: T) -> Self;
}

trait Topla<R> {
    fn topla(self, o: R) -> Self;
    fn iki_kez(self, o: R) -> Self {
        return self.topla(o).topla(o);
    }
}

struct Metre {
    v: float,
}

struct Santim {
    v: int,
}

impl Donustur<str> for Metre {
    fn donustur(self) -> str {
        return "{self.v} m";
    }
}

impl Donustur<float> for Metre {
    fn donustur(self) -> float {
        return self.v;
    }
}

impl Donustur<Santim> for Metre {
    fn donustur(self) -> Santim {
        return Santim { v: to_int(self.v * 100.0) };
    }
}

impl Kimden<int> for Metre {
    fn kimden(x: int) -> Metre {
        return Metre { v: to_float(x) };
    }
}

impl Kimden<str> for Metre {
    fn kimden(x: str) -> Metre {
        return Metre { v: to_float(x.len()) };
    }
}

impl Topla<Metre> for Metre {
    fn topla(self, o: Metre) -> Metre {
        return Metre { v: self.v + o.v };
    }
}

impl Topla<Santim> for Metre {
    fn topla(self, o: Santim) -> Metre {
        return Metre { v: self.v + to_float(o.v) / 100.0 };
    }
}

impl Donustur<str> for int {
    fn donustur(self) -> str {
        return "#{self}";
    }
}

fn yazi<T: Donustur<str>>(x: T) -> str {
    return "[" + x.donustur() + "]";
}

fn hepsi(xs: [dyn Donustur<str>]) {
    for x in xs {
        print(x.donustur());
    }
}

fn main() {
    let m = Metre { v: 2.5 };
    let s: str = m.donustur();
    let f: float = m.donustur();
    let c: Santim = m.donustur();
    print(s);
    print(f);
    print(c);
    print(Metre::kimden(3));
    print(Metre::kimden("abcd"));
    print(m.topla(Metre { v: 1.0 }));
    print(m.topla(Santim { v: 50 }));
    print(m.iki_kez(Santim { v: 25 }));
    print(yazi(m));
    print(yazi(42));
    hepsi([m, 7]);
}
