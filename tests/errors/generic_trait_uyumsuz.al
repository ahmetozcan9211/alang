// beklenen: 'd' metodunun 'bool' sonucu veren bir uygulaması yok
trait D<T> {
    fn d(self) -> T;
}

struct M {
    v: int,
}

impl D<str> for M {
    fn d(self) -> str {
        return "s";
    }
}

impl D<int> for M {
    fn d(self) -> int {
        return 1;
    }
}

fn main() {
    let m = M { v: 1 };
    let b: bool = m.d();
}
