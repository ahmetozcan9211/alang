// Metindeki kelimeleri sayar: Map, split, sort ve struct kullanımı.
struct Sayim {
    kelime: str,
    adet: int,
}

fn temizle(k: str) -> str {
    var s = k.lower();
    for isaret in [".", ",", "!", "?", ";", ":"] {
        s = s.replace(isaret, "");
    }
    return s;
}

fn main() {
    let metin = "Bir varmış bir yokmuş. Evvel zaman içinde, kalbur saman içinde! Bir gün bir kedi varmış.";
    var sayac: Map<str, int> = Map::new();
    for ham in metin.split(" ") {
        let k = temizle(ham);
        if k == "" {
            continue;
        }
        sayac.set(k, sayac.get_or(k, 0) + 1);
    }

    var liste: [Sayim] = [];
    for k in sayac.keys() {
        liste.push(Sayim { kelime: k, adet: sayac.get(k).unwrap() });
    }

    // adede göre azalan, eşitlikte alfabetik sıralama (eklemeli sıralama)
    for i in 1..liste.len() {
        var j = i;
        while j > 0 && once_gelir(liste[j], liste[j - 1]) {
            let t = liste[j];
            liste[j] = liste[j - 1];
            liste[j - 1] = t;
            j -= 1;
        }
    }

    print("Toplam {liste.len()} farklı kelime");
    for s in liste.slice(0, 5) {
        print("{s.kelime}: {s.adet}");
    }
}

fn once_gelir(a: Sayim, b: Sayim) -> bool {
    if a.adet != b.adet {
        return a.adet > b.adet;
    }
    return a.kelime < b.kelime;
}
