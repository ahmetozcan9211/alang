// beklenen: 'donustur' çağrısı belirsiz: birden fazla uygulama uyuyor (Donustur<[T]>, Donustur<str>); sonucu bir tip notuyla belirtin (örn. let x: int = ...)
trait Donustur<T> {
    fn donustur(self) -> T;
}

struct Sayi {
    n: int,
}

impl Donustur<str> for Sayi {
    fn donustur(self) -> str {
        return "sayı {self.n}";
    }
}

struct Liste<T> {
    xs: [T],
}

impl<T: Show> Donustur<[str]> for Liste<T> {
    fn donustur(self) -> [str] {
        return self.xs.map(fn(x) => x.show());
    }
}

impl<T> Donustur<[T]> for Sayi {
    fn donustur(self) -> [T] {
        return [];
    }
}

struct P {
    k: int,
}

impl Show for P {
    fn show(self) -> str {
        return "P{self.k}";
    }
}

fn main() {
    let s = Sayi { n: 3 };
    let a = s.donustur();
    print(a);
    let b: [int] = s.donustur();
    print(b.len());
    let l = Liste { xs: [P { k: 1 }, P { k: 2 }] };
    print(l.donustur());
    let d: dyn Donustur<[str]> = l;
    print(d.donustur());
}
