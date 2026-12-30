// beklenen: üst trait'i 'Adli' uygulanmamış
trait Adli {
    fn ad(self) -> str;
}
trait Selamlar: Adli {
    fn selam(self) -> str;
}
struct Kisi { ad: str }
impl Selamlar for Kisi {
    fn selam(self) -> str { return "merhaba"; }
}
fn main() {
    print(Kisi { ad: "Ada" }.selam());
}
