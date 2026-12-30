import "a.al" as a;
pub struct B { pub a: a::A }
pub fn sar(n: int) -> B {
    return B { a: a::yap(n) };
}
