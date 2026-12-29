// beklenen: '?' yalnızca Option döndüren fonksiyonlarda kullanılabilir
fn main() {
    let x = parse_int("5")?;
    print(x);
}
