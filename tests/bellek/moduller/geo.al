const PI: float = 3.0;

struct Nokta {
    x: float,
    y: float,
}

enum Sekil {
    Daire(Nokta, float),
    Kare(Nokta, float),
    Bos,
}

trait Alanli {
    fn alan(self) -> float;
}

impl Nokta {
    fn yeni(x: float, y: float) -> Nokta {
        return Nokta { x: x, y: y };
    }
    fn kaydir(self, d: float) -> Self {
        return Nokta { x: self.x + d, y: self.y + d };
    }
}

impl Alanli for Sekil {
    fn alan(self) -> float {
        return match self {
            Daire(_, r) => PI * r * r,
            Sekil::Kare(_, a) => kare(a),
            Bos => 0.0,
        };
    }
}

fn kare(a: float) -> float {
    return a * a;
}

fn hepsi(xs: [Sekil]) -> float {
    var t = 0.0;
    for s in xs {
        t += s.alan();
    }
    return t;
}

// yerel değişken modül adını gölgeler
fn golge() -> float {
    let kare = fn(x: float) => x + 1.0;
    return kare(1.0);
}
