import "b.al" as b;
pub struct A { pub n: int }
pub fn yap(n: int) -> A {
    if n > 0 {
        return b::sar(n - 1).a;
    }
    return A { n: 100 };
}
