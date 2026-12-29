// Struct'lar, değer semantiği ve inout
struct Nokta {
    x: int,
    y: int,
}

struct Dikdortgen {
    sol_ust: Nokta,
    sag_alt: Nokta,
}

fn alan(d: Dikdortgen) -> int {
    let en = d.sag_alt.x - d.sol_ust.x;
    let boy = d.sag_alt.y - d.sol_ust.y;
    return en * boy;
}

// inout: çağıranın değişkenini yerinde değiştirir
fn kaydir(inout p: Nokta, dx: int, dy: int) {
    p.x = p.x + dx;
    p.y = p.y + dy;
}

fn takas(inout a: int, inout b: int) {
    let t = a;
    a = b;
    b = t;
}

fn main() {
    var p = Nokta { x: 1, y: 2 };
    let kopya = p;          // değer semantiği: kopya bağımsızdır
    kaydir(&p, 10, 20);
    print(p.x);             // 11
    print(kopya.x);         // 1

    let d = Dikdortgen {
        sol_ust: Nokta { x: 0, y: 0 },
        sag_alt: Nokta { x: 4, y: 5 },
    };
    print(alan(d));         // 20

    var a = 1;
    var b = 2;
    takas(&a, &b);
    print(a);               // 2
    print(b);               // 1
}
