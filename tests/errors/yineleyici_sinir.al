// beklenen: tip parametresine sınır ekleyin: T: Iterator<Eleman>
fn f<T>(x: T) {
    for a in x {
        print(a);
    }
}

fn main() {
    f(1);
}
