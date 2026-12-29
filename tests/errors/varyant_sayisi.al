// beklenen: 'Some' varyantı 1 değer taşır, desende 2 verildi
fn main() {
    let x = Some(1);
    match x {
        Some(a, b) => print(a),
        None => print(0),
    }
}
