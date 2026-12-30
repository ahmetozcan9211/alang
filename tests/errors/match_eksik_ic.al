// beklenen: match tüm durumları kapsamıyor (eksik: Some(None))
fn main() {
    let s: Option<Option<int>> = None;
    match s {
        Some(Some(_)) => print(1),
        None => print(2),
    }
}
