// Tembel yineleyici adaptörleri: map, filter, take, skip, take_while, enumerate, zip, chain, fold...

struct Sayac {
    n: int,
}

impl Iterator<int> for Sayac {
    fn next(inout self) -> Option<int> {
        self.n += 1;
        return Some(self.n);
    }
}

fn ilk_ciftler<I: Iterator<int>>(it: I, n: int) -> [int] {
    return it.filter(fn(x) => x % 2 == 0).take(n).collect();
}

fn toplam<I: Iterator<int>>(it: I) -> int {
    return it.fold(0, fn(a, x) => a + x);
}

trait Ikile {
    fn ad(self) -> str;

    // trait metotları kendi tip parametrelerini alabilir
    fn ikile<V>(self, x: V) -> [V] {
        return [x, x];
    }
}

struct Ayna {}

impl Ikile for Ayna {
    fn ad(self) -> str {
        return "ayna";
    }
}

fn main() {
    let xs = [5, 3, 8, 1, 9, 2];
    print(xs.iter().filter(fn(x) => x > 2).map(fn(x) => x * 10).collect());
    print(range(0, 10).skip(7).collect());
    print(range(1, 100).take_while(fn(x) => x * x < 30).collect());
    print(iterate(1, fn(x) => x * 2).take(8).collect());
    for (i, s) in ["a", "b", "c"].iter().enumerate() {
        print("{i}: {s}");
    }
    print(range(0, 3).zip(["x", "y", "z", "w"].iter()).collect());
    print(range(0, 2).chain(range(10, 12)).collect());
    print(range(1, 11).fold(0, fn(a, x) => a + x));
    print(Sayac { n: 0 }.find(fn(x) => x % 7 == 0));
    print(xs.iter().position(fn(x) => x == 8));
    print(xs.iter().any(fn(x) => x > 8));
    print(xs.iter().all(fn(x) => x > 0));
    print(range(0, 5).nth(3));
    print(range(0, 5).last());
    print(range(5, 5).last());
    print(range(0, 1000000).filter(fn(x) => x % 3 == 0).count());
    range(0, 3).map(fn(x) => "satır {x}").each(fn(s) => print(s));
    print(ilk_ciftler(range(1, 100), 3));
    print(ilk_ciftler([7, 4, 6, 8, 10].iter(), 2));
    print(toplam(range(0, 5).map(fn(x) => x * x)));
    for x in range(0, 6).filter(fn(n) => n % 2 == 1).map(fn(n) => n * 100) {
        print(x);
    }
    let a = Ayna {};
    print(a.ikile(3));
    print(a.ikile("x"));
    let d: dyn Ikile = a;
    print(d.ad());
    let it: dyn Iterator<int> = range(0, 3);
    print(it.count());
}
