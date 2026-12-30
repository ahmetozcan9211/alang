// beklenen: eksik: [_, _, ..]
fn main() {
    let xs = [1, 2, 3];
    match xs {
        [] => print("boş"),
        [x] => print(x),
    }
}
