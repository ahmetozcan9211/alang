import "moduller/gizli.al" as g;

// main dosyasının kendi özel tipi, modülün generic fonksiyonuna verilir
struct Kedi {
    isim: str,
}

impl g::Adli for Kedi {
    fn ad(self) -> str {
        return self.isim;
    }
}

fn yardim(x: int) -> int {
    return x * 1000;
}

fn main() {
    let s = g::Sayac::yeni().artir().artir();
    print(s.iki_kat());
    print(g::SINIR);
    print(g::adlar([Kedi { isim: "tekir" }, Kedi { isim: "pamuk" }]));
    print(yardim(2));
    hesap();
}

fn hesap() {
    let h = g::Hesap::yeni("ada");
    print(h.ad);
    print(h.bakiye());
}
