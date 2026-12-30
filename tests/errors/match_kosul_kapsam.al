// beklenen: match tüm durumları kapsamıyor (eksik: Some(_)); eksikleri ekleyin ya da '_' kolu kullanın
fn main() {
    let x: Option<int> = None;
    match x {
        Some(n) if n > 0 => print(n),
        None => print(0),
    }
}
