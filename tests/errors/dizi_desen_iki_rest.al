// beklenen: en fazla bir '..'
fn main() {
    let xs = [1, 2, 3];
    match xs {
        [a, .., b, ..] => print(a + b),
        _ => print("başka"),
    }
}
