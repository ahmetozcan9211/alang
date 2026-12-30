// beklenen: match tüm durumları kapsamıyor (eksik: (true, false))
fn main() {
    match (true, false) {
        (true, true) => print(1),
        (false, _) => print(2),
    }
}
