// beklenen: dizi deseni kullanılamaz
fn main() {
    let n = 5;
    match n {
        [a, ..] => print(a),
        _ => print("başka"),
    }
}
