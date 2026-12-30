// beklenen: 'alan' metodunun imzası 'Sekil' trait'indekiyle uyuşmuyor; beklenen: fn alan(self) -> float
trait Sekil {
    fn alan(self) -> float;
}
struct Kare { a: float }
impl Sekil for Kare {
    fn alan(self) -> int {
        return 1;
    }
}
fn main() {}
