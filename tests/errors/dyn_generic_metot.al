// beklenen: üzerinden çağrılamaz (statik, generic
fn main() {
    let it: dyn Iterator<int> = range(0, 3);
    print(it.fold(0, fn(a, x) => a + x));
}
