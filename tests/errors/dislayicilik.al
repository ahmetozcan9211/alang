// beklenen: dışlayıcılık kuralı
fn takas(inout a: int, inout b: int) {
    let t = a;
    a = b;
    b = t;
}

fn main() {
    var x = 1;
    takas(&x, &x);
}
