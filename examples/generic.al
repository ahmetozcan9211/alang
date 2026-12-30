// Generic tipler, metotlar ve Map
struct Yigin<T> {
    elemanlar: [T],
}

impl<T> Yigin<T> {
    fn yeni() -> Yigin<T> {
        return Yigin { elemanlar: [] };
    }

    fn it(inout self, x: T) {
        self.elemanlar.push(x);
    }

    fn cek(inout self) -> Option<T> {
        if self.elemanlar.len() == 0 {
            return None;
        }
        return Some(self.elemanlar.pop());
    }

    fn boyut(self) -> int {
        return self.elemanlar.len();
    }
}

struct Cift<A, B> {
    ilk: A,
    ikinci: B,
}

fn takas_et<A, B>(c: Cift<A, B>) -> Cift<B, A> {
    return Cift { ilk: c.ikinci, ikinci: c.ilk };
}

fn en_buyuk<T: Ord>(xs: [T]) -> Option<T> {
    if xs.len() == 0 {
        return None;
    }
    var m = xs[0];
    for x in xs {
        if x > m {
            m = x;
        }
    }
    return Some(m);
}

struct Nokta {
    x: int,
    y: int,
}

impl Nokta {
    fn yeni(x: int, y: int) -> Nokta {
        return Nokta { x: x, y: y };
    }

    fn uzaklik_kare(self, o: Nokta) -> int {
        let dx = self.x - o.x;
        let dy = self.y - o.y;
        return dx * dx + dy * dy;
    }

    fn tasi(inout self, dx: int, dy: int) {
        self.x += dx;
        self.y += dy;
    }
}

fn main() {
    var y: Yigin<str> = Yigin::yeni();
    y.it("a");
    y.it("b");
    y.it("c");
    print(y.boyut());
    print(y.cek());
    print(y);

    var sayilar: Yigin<int> = Yigin::yeni();
    sayilar.it(10);
    print(sayilar.cek().unwrap() * 2);
    print(sayilar.cek());

    let c = Cift { ilk: 1, ikinci: "bir" };
    print(takas_et(c));

    print(en_buyuk([3, 9, 2]));
    print(en_buyuk(["elma", "zeytin", "armut"]));
    print(en_buyuk([1.5, 0.5]));
    let bos: [int] = [];
    print(en_buyuk(bos));

    print(min(3, 7));
    print(max("a", "b"));

    var p = Nokta::yeni(1, 2);
    p.tasi(2, 2);
    print(p);
    print(p.uzaklik_kare(Nokta::yeni(0, 0)));

    var notlar: Map<str, int> = Map::new();
    notlar.set("Ali", 85);
    notlar.set("Ayşe", 92);
    notlar.set("Ali", 90);
    print(notlar.get("Ali"));
    print(notlar.get("Mehmet"));
    print(notlar.len());
    print(notlar.keys());
    print(notlar.has("Ayşe"));
    print(notlar.remove("Ali"));
    print(notlar.len());
    print(notlar.get_or("Ali", 0));
}
