// beklenen: match tüm durumları kapsamıyor (eksik: Mavi)
enum Renk { Kirmizi, Yesil, Mavi }
fn main() {
    let r = Renk::Yesil;
    match r {
        Kirmizi => print(1),
        Yesil => print(2),
    }
}
