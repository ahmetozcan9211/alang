// Generic çağrılarda beklenen dönüş tipi, tipi kendinden belli olmayan argümanlara aktarılır.

fn ayni<T>(x: T) -> T {
    return x;
}

fn ikile<T>(a: T, b: T) -> [T] {
    return [a, b];
}

fn main() {
    let a: [int] = ayni([]);
    print(a.len());
    let b: Option<str> = ayni(None);
    print(b.is_none());
    let c: [[str]] = ikile([], ["x"]);
    print(c);
    let d: Shared<[float]> = Shared::new([]);
    d.update(fn(l) {
        var m = l;
        m.push(1.5);
        m
    });
    print(d.get());
}
