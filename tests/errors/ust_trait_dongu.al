// beklenen: döngü
trait A: B {
    fn a(self) -> int;
}
trait B: A {
    fn b(self) -> int;
}
fn main() { }
