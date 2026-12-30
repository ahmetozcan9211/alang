// beklenen: bunu mu demek istediniz: 'uzunluk'?
struct Vektor {
    x: float,
}

impl Vektor {
    fn uzunluk(self) -> float {
        return self.x;
    }
}

fn main() {
    let v = Vektor { x: 2.0 };
    print(v.uzunlk());
}
