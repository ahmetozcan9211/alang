import "a.al" as a;
pub struct B { a: a::A }
pub fn sar(n: int) -> B {
    return B { a: a::yap(n) };
}
