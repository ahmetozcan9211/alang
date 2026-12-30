// beklenen: 'Tas' tipi 'Hayvan' trait'ini uygulamıyor
trait Hayvan {
    fn ses(self) -> str;
}
struct Tas { }
fn main() {
    let k: dyn Hayvan = Tas { };
}
