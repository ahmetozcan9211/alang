// beklenen: fonksiyonlar karşılaştırılamaz
fn a(x: int) -> int { return x; }
fn main() {
    let f = a;
    print(f == a);
}
