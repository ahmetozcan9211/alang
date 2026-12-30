// Kapanışlar, fonksiyon tipleri ve dizi metotları

fn uygula_n(f: fn(int) -> int, n: int, x: int) -> int {
    var sonuc = x;
    for _i in 0..n {
        sonuc = f(sonuc);
    }
    return sonuc;
}

fn carpici(k: int) -> fn(int) -> int {
    return fn(x) => x * k;
}

fn bilesim(f: fn(int) -> int, g: fn(int) -> int) -> fn(int) -> int {
    return fn(x) => g(f(x));
}

struct Kural {
    ad: str,
    uyar: fn(int) -> bool,
}

fn main() {
    let uc_kat = carpici(3);
    print(uc_kat(7));
    print(uygula_n(fn(x) => x + 2, 5, 0));
    print(bilesim(uc_kat, fn(x) => x - 1)(10));

    let sayilar = [5, 12, 7, 20, 3, 8];
    print(sayilar.filter(fn(x) => x % 2 == 0).map(fn(x) => x / 2));
    print(sayilar.fold(0, fn(a, x) => a + x));
    print(sayilar.find(fn(x) => x > 10));

    let kurallar = [
        Kural { ad: "çift", uyar: fn(x) => x % 2 == 0 },
        Kural { ad: "büyük", uyar: fn(x) => x >= 10 },
    ];
    for k in kurallar {
        print("{k.ad}: {sayilar.count(k.uyar)}");
    }

    var kelimeler = ["armut", "kiraz", "üzüm", "elma", "muz"];
    kelimeler.sort_by(fn(a, b) => a.len() - b.len());
    print(kelimeler);

    // Map ile kelime uzunluklarını grupla
    var gruplar: Map<int, [str]> = Map::new();
    kelimeler.each(fn(k) => print("- " + k));
    for k in kelimeler {
        var g = gruplar.get_or(k.len(), []);
        g.push(k);
        gruplar.set(k.len(), g);
    }
    print(gruplar);
}
