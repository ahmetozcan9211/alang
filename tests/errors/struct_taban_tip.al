// beklenen: '..' tabanı 'P' tipinde olmalı, 'Q' verildi
struct P {
    x: int,
    y: int,
}

struct Q {
    x: int,
}

fn main() {
    let q = Q { x: 1 };
    let p = P { x: 2, ..q };
    print(p);
}
