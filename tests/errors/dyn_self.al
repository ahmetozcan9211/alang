// beklenen: 'klon' metodu 'dyn Hayvan' üzerinden çağrılamaz
trait Hayvan {
    fn ses(self) -> str;
    fn klon(self) -> Self;
}
struct Kedi { ad: str }
impl Hayvan for Kedi {
    fn ses(self) -> str { return "miyav"; }
    fn klon(self) -> Self { return self; }
}
fn main() {
    let k: dyn Hayvan = Kedi { ad: "tekir" };
    let c = k.klon();
}
