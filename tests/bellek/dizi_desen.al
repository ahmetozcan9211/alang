// Dizi desenleri: [a, b], [ilk, ..geri], [a, .., z]

fn toplam(xs: [int]) -> int {
    return match xs {
        [] => 0,
        [ilk, ..geri] => ilk + toplam(geri),
    };
}

fn tarif(xs: [int]) -> str {
    return match xs {
        [] => "boş",
        [x] => "tek eleman: {x}",
        [a, b] => "iki eleman: {a}, {b}",
        [0, ..] => "sıfırla başlıyor",
        [ilk, .., son] if ilk == son => "uçlar eşit ({ilk})",
        [ilk, ..orta, son] => "{ilk} ... {son} (ortada {orta.len()})",
    };
}

fn komut(args: [str]) -> str {
    return match args {
        ["yardım"] | ["-h"] => "kullanım: prog <komut>",
        ["ekle", ad] => "ekleniyor: {ad}",
        ["sil", ..adlar] if adlar.len() > 0 => "siliniyor: {adlar.len()} öğe",
        [k, ..] => "bilinmeyen komut: {k}",
        [] => "komut yok",
    };
}

enum Agac {
    Yaprak(int),
    Dal([Agac]),
}

fn derinlik(a: Agac) -> int {
    return match a {
        Agac::Yaprak(_) => 1,
        Agac::Dal([]) => 1,
        Agac::Dal([tek]) => 1 + derinlik(tek),
        Agac::Dal([ilk, ..geri]) => {
            let x = 1 + derinlik(ilk);
            let y = derinlik(Agac::Dal(geri));
            if x > y { x } else { y }
        }
    };
}

fn main() {
    print(toplam([1, 2, 3, 4, 5]));
    let bos: [int] = [];
    for xs in [bos, [7], [1, 2], [0, 5, 6], [3, 9, 3], [1, 2, 3, 4]] {
        print(tarif(xs));
    }
    print(komut(["-h"]));
    print(komut(["ekle", "elma"]));
    print(komut(["sil", "a", "b"]));
    print(komut(["sil"]));
    print(komut([]));
    // iç içe: metin dizisi Option içinde
    let o: Option<[str]> = Some(["x", "y", "z"]);
    if let Some([_, ..kalan]) = o {
        print(kalan);
    }
    // tuple içinde dizi deseni
    let cift = ([1, 2], "a");
    match cift {
        ([a, b], s) => print("{a}{b}{s}"),
        (_, s) => print(s),
    }
    let ag = Agac::Dal([Agac::Yaprak(1), Agac::Dal([Agac::Yaprak(2), Agac::Dal([Agac::Yaprak(3)])])]);
    print(derinlik(ag));
    // iç içe diziler
    let m = [[1, 2], [3]];
    match m {
        [[a, ..], [b]] => print(a + b),
        _ => print("yok"),
    }
    // let-else
    let [ilk, ..] = [10, 20, 30] else { return; };
    print(ilk);
}
