// beklenen: '..taban' struct değişmezinin son öğesi olmalı
struct P {
    x: int,
    y: int,
}

fn main() {
    let q = P { x: 1, y: 2 };
    let p = P { ..q, x: 2 };
    print(p);
}
