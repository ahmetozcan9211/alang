// Trait'ler: ortak davranış, varsayılan metotlar, Ord ve Show

trait Sekil {
    fn alan(self) -> float;
    fn ad(self) -> str;

    fn ozet(self) -> str {
        return "{self.ad()} (alan {self.alan()})";
    }
}

struct Daire {
    r: float,
}

struct Dikdortgen {
    en: float,
    boy: float,
}

impl Sekil for Daire {
    fn alan(self) -> float {
        return 3.0 * self.r * self.r;
    }
    fn ad(self) -> str {
        return "daire";
    }
}

impl Sekil for Dikdortgen {
    fn alan(self) -> float {
        return self.en * self.boy;
    }
    fn ad(self) -> str {
        return "dikdörtgen";
    }
}

fn en_buyuk_alan<T: Sekil>(xs: [T]) -> float {
    var enb = 0.0;
    for x in xs {
        enb = max(enb, x.alan());
    }
    return enb;
}

// Kendi tipimize sıralama ve gösterim kazandırmak
struct Ogrenci {
    ad: str,
    puan: int,
}

impl Ord for Ogrenci {
    fn cmp(self, o: Ogrenci) -> int {
        if self.puan != o.puan {
            return o.puan - self.puan;      // yüksek puan önce
        }
        return self.ad.cmp(o.ad);
    }
}

impl Show for Ogrenci {
    fn show(self) -> str {
        return "{self.ad}:{self.puan}";
    }
}

// Statik trait metodu ve Self
trait Sifir {
    fn sifir() -> Self;
    fn ekle(self, o: Self) -> Self;
}

impl Sifir for int {
    fn sifir() -> int {
        return 0;
    }
    fn ekle(self, o: int) -> int {
        return self + o;
    }
}

impl Sifir for float {
    fn sifir() -> float {
        return 0.0;
    }
    fn ekle(self, o: float) -> float {
        return self + o;
    }
}

fn topla<T: Sifir>(xs: [T]) -> T {
    var t = T::sifir();
    for x in xs {
        t = t.ekle(x);
    }
    return t;
}

fn main() {
    print(Daire { r: 2.0 }.ozet());
    print(Dikdortgen { en: 2.0, boy: 5.0 }.ozet());
    print(en_buyuk_alan([Dikdortgen { en: 1.0, boy: 1.0 }, Dikdortgen { en: 3.0, boy: 4.0 }]));

    var sinif = [
        Ogrenci { ad: "Can", puan: 70 },
        Ogrenci { ad: "Ada", puan: 95 },
        Ogrenci { ad: "Bora", puan: 70 },
    ];
    sinif.sort();
    print(sinif);
    print("birinci: {sinif[0]}");
    print(sinif[1] < sinif[2]);

    print(topla([1, 2, 3, 4]));
    print(topla([0.5, 0.25]));
}
