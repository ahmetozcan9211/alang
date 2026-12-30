// beklenen: tip parametresine sınır ekleyin: T: Add
fn iki<T>(x: T) -> T {
    return x + x;
}

fn main() {
    print(iki(2));
}
