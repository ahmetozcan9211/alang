// Sahiplik/bellek uç durumları: AddressSanitizer ve leaks ile denetlenir.
struct Kisi {
    ad: str,
    etiketler: [str],
}

enum Agac {
    Yaprak(int),
    Dal([Agac]),
}

fn toplam(a: Agac) -> int {
    match a {
        Yaprak(n) => return n,
        Dal(cocuklar) => {
            var t = 0;
            for c in cocuklar {
                t += toplam(c);
            }
            return t;
        }
    }
}

fn bul(xs: [str], hedef: str) -> Option<str> {
    for x in xs {
        let buyuk = x.upper();
        if x == hedef {
            return Some(buyuk);
        }
    }
    return None;
}

fn zincir(s: str) -> Result<str, str> {
    let n = parse_int(s).ok_or_err()?;
    return Ok("sayı: {n}");
}

fn ekle_sonek(inout s: str, sonek: str) {
    s += sonek;
}

fn uzun(xs: [Kisi]) -> [str] {
    var r: [str] = [];
    for k in xs {
        if k.ad.len() < 3 {
            continue;
        }
        for e in k.etiketler {
            if e == "dur" {
                break;
            }
            r.push(k.ad + ":" + e);
        }
    }
    return r;
}

fn main() {
    var kisiler = [
        Kisi { ad: "Ali", etiketler: ["a", "b", "dur", "c"] },
        Kisi { ad: "Ay", etiketler: ["x"] },
        Kisi { ad: "Zeynep", etiketler: ["k"] },
    ];
    let yedek = kisiler;
    kisiler[0].etiketler.push("yeni");
    kisiler[0].ad = "Veli";
    ekle_sonek(&kisiler[2].ad, "!");
    print(uzun(kisiler));
    print(uzun(yedek));
    print(yedek[0]);

    let agac = Agac::Dal([Yaprak(1), Dal([Yaprak(2), Yaprak(3)]), Yaprak(4)]);
    print(toplam(agac));
    print(agac);

    print(bul(["ab", "cd"], "cd"));
    print(bul(["ab"], "zz"));
    print(zincir("12"));
    print(zincir("x"));

    var s = "";
    for i in 0..5 {
        s = s + to_str(i);
        s += ",";
    }
    print(s);

    var m: Map<str, [int]> = Map::new();
    m.set("a", [1]);
    m.set("b", []);
    let eski = m.get("a");
    m.set("a", [1, 2, 3]);
    print(eski);
    print(m.get("a"));
    print(m.remove("b"));
    print(m);

    var kopyalar: [[str]] = [];
    let temel = ["x", "y"];
    for i in 0..3 {
        var k = temel;
        k.push("{i}");
        kopyalar.push(k);
    }
    print(kopyalar);
    print(temel);

    var sayac = 0;
    while sayac < 3 {
        let gecici = "tur {sayac}";
        sayac += 1;
        if sayac == 2 {
            continue;
        }
        print(gecici);
    }
    let x = "a" + "b" + "c" + "{sayac}" + "d".repeat(2);
    print(x);
    print(f("q", g()));
}

fn g() -> str {
    return "G";
}

fn f(a: str, b: str) -> str {
    return a + b;
}

impl<T> Option<T> {
    fn ok_or_err(self) -> Result<T, str> {
        match self {
            Some(v) => return Ok(v),
            None => return Err("değer yok"),
        }
    }
}
