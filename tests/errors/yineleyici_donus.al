// beklenen: next() metodu Option<T> döndürmeli
struct A {
    n: int,
}

impl A {
    fn next(inout self) -> int {
        return self.n;
    }
}

fn main() {
    for x in (A { n: 1 }) {
        print(x);
    }
}
