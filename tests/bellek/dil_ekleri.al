// let-else, metin yerleştirmede tırnak, beklenen tipten varyant çıkarımı, bayt işlemleri.

enum Renk {
    Kirmizi,
    Yok,
}

enum Kutu {
    Dolu(str),
    Yok,
}

fn ilk_sayi(s: str) -> Option<int> {
    for p in s.split(",") {
        let Some(n) = parse_int(p.trim()) else { continue; };
        return Some(n);
    }
    return None;
}

fn uzunluk(k: Kutu) -> int {
    let Dolu(s) = k else { return -1; };
    let n = s.len();
    return n;
}

fn yas(m: Map<str, int>, ad: str) -> str {
    let Some(y) = m.get(ad) else {
        return "{ad} bilinmiyor";
    };
    return "{ad}: {y}";
}

fn bos() -> Kutu {
    // 'Yok' iki enum'da var: dönüş tipinden Kutu::Yok seçilir
    return Yok;
}

fn main() {
    print(ilk_sayi("a, b, 42, 7"));
    print(ilk_sayi("x"));
    print(uzunluk(Dolu("merhaba")));
    print(uzunluk(bos()));
    var m: Map<str, int> = Map::new();
    m.set("Ada", 36);
    print(yas(m, "Ada"));
    print(yas(m, "Alan"));
    let r: Renk = Yok;
    print(r);
    let ks: [Kutu] = [Yok, Dolu("x")];
    print(ks);
    print("toplam: {m.get_or("Ada", 0) + 1}, ad: {"Ada".upper()}, {{düz}}");
    let s = "aç";
    print("{s.byte(0)} {s.byte(1)} {s.byte(2)} {s.len()}");
    print(chr(231) + chr(128512) + chr(65));
    print(from_byte(195) + from_byte(167));
    var i = 0;
    while true {
        i += 1;
        let Some(_) = ilk_sayi("{i}") else { break; };
        if i == 3 {
            break;
        }
    }
    print(i);
}
