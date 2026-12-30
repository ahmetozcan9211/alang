import "b.al" as b;
struct A { n: int }
fn yap(n: int) -> A {
    if n > 0 {
        return b::sar(n - 1).a;
    }
    return A { n: 100 };
}
