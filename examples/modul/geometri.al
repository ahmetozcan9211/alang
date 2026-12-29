// examples/moduller.al tarafından içe aktarılan modül
const PI: float = 3.141592653589793;

struct Daire {
    r: float,
}

impl Daire {
    fn alan(self) -> float {
        return PI * self.r * self.r;
    }

    fn cevre(self) -> float {
        return 2.0 * PI * self.r;
    }
}
