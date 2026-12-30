// examples/moduller.al tarafından içe aktarılan modül
pub const PI: float = 3.141592653589793;

pub struct Daire {
    pub r: float,
}

impl Daire {
    pub fn alan(self) -> float {
        return PI * self.r * self.r;
    }

    pub fn cevre(self) -> float {
        return 2.0 * PI * self.r;
    }
}
