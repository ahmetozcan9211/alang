// beklenen: 'dyn' tipinde trait argümanı tip parametresi ('U') olamaz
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

fn f<U>(x: dyn D<U>) {
}

fn main() {
}
