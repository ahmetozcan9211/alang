// beklenen: 'f' fonksiyonu her yolda değer döndürmüyor
fn f() -> int {
    'a: loop {
        loop {
            break 'a;
        }
    }
}

fn main() {
    print(f());
}
