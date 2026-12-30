trait Kaynak<T> {
    fn al(self) -> T;
}

trait Sayici<T>: Kaynak<T> {
    fn say(self) -> int {
        return 1;
    }
}

struct Kutu<T> {
    v: T,
}

impl<T> Kaynak<T> for Kutu<T> {
    fn al(self) -> T {
        return self.v;
    }
}

impl<T> Sayici<T> for Kutu<T> {}

fn f<T, K: Sayici<T>>(k: K) -> T {
    let _n = k.say();
    return k.al();
}

fn main() {
    print(f(Kutu { v: 9 }));
}
