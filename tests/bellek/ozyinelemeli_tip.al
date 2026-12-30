// özyinelemeli tipler: enum'dan geçen döngüler doğrudan yazılabilir

enum Ifade {
    Sayi(int),
    Topla(Ifade, Ifade),
    Carp(Ifade, Ifade),
    Eksi(Ifade),
}

fn hesapla(e: Ifade) -> int {
    return match e {
        Sayi(n) => n,
        Topla(a, b) => hesapla(a) + hesapla(b),
        Carp(a, b) => hesapla(a) * hesapla(b),
        Eksi(a) => -hesapla(a),
    };
}

fn goster(e: Ifade) -> str {
    return match e {
        Sayi(n) => "{n}",
        Topla(a, b) => "({goster(a)} + {goster(b)})",
        Carp(a, b) => "{goster(a)} * {goster(b)}",
        Eksi(a) => "-{goster(a)}",
    };
}

enum Liste<T> {
    Bos,
    Dugum(T, Liste<T>),
}

fn liste<T>(xs: [T]) -> Liste<T> {
    var l: Liste<T> = Bos;
    var i = xs.len() - 1;
    while i >= 0 {
        l = Dugum(xs[i], l);
        i -= 1;
    }
    return l;
}

fn uzunluk<T>(l: Liste<T>) -> int {
    var n = 0;
    var k = l;
    while let Dugum(_, sonraki) = k {
        n += 1;
        k = sonraki;
    }
    return n;
}

struct Hucre {
    deger: int,
    sonraki: Option<Hucre>,
}

fn zincir(n: int) -> Option<Hucre> {
    var h: Option<Hucre> = None;
    for i in 0..n {
        h = Some(Hucre { deger: n - i, sonraki: h });
    }
    return h;
}

fn ikinci(h: Option<Hucre>) -> Option<int> {
    let a = h?;
    let b = a.sonraki?;
    return Some(b.deger);
}

fn toplam(h: Option<Hucre>) -> int {
    var t = 0;
    var k = h;
    while let Some(c) = k {
        t += c.deger;
        k = c.sonraki;
    }
    return t;
}

fn main() {
    let e = Topla(Sayi(2), Carp(Sayi(3), Eksi(Sayi(4))));
    print(goster(e));
    print(hesapla(e));
    print(e);
    let e2 = Topla(Sayi(2), Carp(Sayi(3), Eksi(Sayi(4))));
    print(e == e2);
    print(e == Sayi(2));
    print(hash(e) == hash(e2));
    var m: Map<Ifade, str> = Map::new();
    m.set(e, "ilk");
    print(m.get(e2));
    let l = liste([1, 2, 3]);
    print(l);
    print(uzunluk(l));
    print(uzunluk(liste(["a"])));
    let z = zincir(4);
    print(toplam(z));
    print(ikinci(z));
    print(ikinci(zincir(1)));
    print(ikinci(None));
    let uzun = zincir(10000);
    print(toplam(uzun));
    let g = spawn(fn() => hesapla(e) + uzunluk(l));
    print(g.join());
    var kopya = l;
    kopya = Dugum(0, kopya);
    print(uzunluk(kopya));
    print(uzunluk(l));
}
