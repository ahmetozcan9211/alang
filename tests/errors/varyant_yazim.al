// beklenen: bunu mu demek istediniz: 'Kirmizi'?
enum Renk {
    Kirmizi,
    Mavi,
}

fn main() {
    let r = Renk::Mavi;
    match r {
        Mavi => print("mavi"),
        Kirmzi => print("kırmızı"),
    }
}
