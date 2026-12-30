import "a.al" as a;
struct B { a: a::A }
fn sar(n: int) -> B {
    return B { a: a::yap(n) };
}
