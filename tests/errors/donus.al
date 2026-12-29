// beklenen: her yolda değer döndürmüyor
fn f(n: int) -> int {
    if n > 0 {
        return 1;
    }
}

fn main() {
    print(f(1));
}
