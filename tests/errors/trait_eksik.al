// beklenen: 'Nokta' için 'Goster' trait'inin 'goster' metodu uygulanmamış
trait Goster {
    fn goster(self) -> str;
}
struct Nokta { x: int }
impl Goster for Nokta {
}
fn main() {}
