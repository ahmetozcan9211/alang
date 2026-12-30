trait Sekil {
    fn alan(self) -> float;
    fn ad(self) -> str;
    fn olcekle(self, k: float) -> float {
        return self.alan() * k;
    }
}

struct Daire {
    r: float,
}

struct Kare {
    a: float,
}

enum Ucgen {
    Dik(float, float),
}

impl Sekil for Daire {
    fn alan(self) -> float {
        return 3.0 * self.r * self.r;
    }
    fn ad(self) -> str {
        return "daire";
    }
}

impl Sekil for Kare {
    fn alan(self) -> float {
        return self.a * self.a;
    }
    fn ad(self) -> str {
        return "kare";
    }
}

impl Sekil for Ucgen {
    fn alan(self) -> float {
        return match self {
            Dik(a, b) => a * b / 2.0,
        };
    }
    fn ad(self) -> str {
        return "üçgen";
    }
}

trait Etiketli: Show {
    fn etiket(self) -> str;
}

struct Urun {
    ad: str,
    fiyat: int,
}

impl Show for Urun {
    fn show(self) -> str {
        return "{self.ad} ({self.fiyat} TL)";
    }
}

impl Etiketli for Urun {
    fn etiket(self) -> str {
        return self.ad.upper();
    }
}

fn toplam_alan(xs: [dyn Sekil]) -> float {
    return xs.fold(0.0, fn(t, s) => t + s.alan());
}

fn en_buyuk(xs: [dyn Sekil]) -> dyn Sekil {
    var b = xs[0];
    for s in xs {
        if s.alan() > b.alan() {
            b = s;
        }
    }
    return b;
}

fn main() {
    var sekiller: [dyn Sekil] = [Daire { r: 1.0 }, Kare { a: 3.0 }];
    sekiller.push(Dik(3.0, 4.0));
    for s in sekiller {
        print("{s.ad()}: {s.alan()} / iki kat: {s.olcekle(2.0)}");
    }
    print(toplam_alan(sekiller));
    let b = en_buyuk(sekiller);
    print("en büyük: {b.ad()}");
    print(sekiller);
    print(sekiller[0] == sekiller[0]);
    print(sekiller[0] == sekiller[1]);
    let d1: dyn Sekil = Daire { r: 1.0 };
    let d2: dyn Sekil = Daire { r: 1.0 };
    print(d1 == d2);
    print(hash(d1) == hash(Daire { r: 1.0 }));
    let e: [dyn Etiketli] = [Urun { ad: "elma", fiyat: 5 }];
    print(e);
    print(e[0].etiket());
    print(e[0].show());
    var m: Map<str, dyn Sekil> = Map::new();
    m.set("k", Kare { a: 2.0 });
    print(m.get("k").unwrap().alan());
    let o: Option<dyn Sekil> = Some(Kare { a: 1.0 });
    print(o);
    let t = spawn(fn() => toplam_alan(sekiller));
    print(t.join());
}
