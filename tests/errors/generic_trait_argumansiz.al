// beklenen: 'D' trait'i 1 tip argümanı alır: 'D<...>' yazın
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

fn f<T: D>(x: T) {
}

fn main() {
}
