// beklenen: bu dal bir değer üretmiyor
fn main() {
    let x = if true { 1 } else { print(2); };
    print(x);
}
