fn hesapla(n: int) -> int {
    if n > 3 {
        panic("görev içinde hata: {n}");
    }
    return n;
}

fn main() {
    let t = spawn(fn() => hesapla(5));
    print(t.join());
}
