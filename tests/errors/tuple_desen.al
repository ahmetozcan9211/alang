// beklenen: '(int, int)' tuple'ı 2 eleman taşır, desende 3 verildi
fn main() {
    match (1, 2) {
        (a, b, c) => print(a),
    }
}
