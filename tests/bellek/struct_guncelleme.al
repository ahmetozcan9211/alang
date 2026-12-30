struct Ayar {
    ad: str,
    boyut: int,
    renkli: bool,
    etiketler: [str],
}

struct Kutu<T> {
    deger: T,
    adet: int,
}

fn varsayilan() -> Ayar {
    return Ayar { ad: "yok", boyut: 10, renkli: false, etiketler: ["a"] };
}

fn main() {
    let v = varsayilan();
    let a = Ayar { ad: "özel", ..v };
    let b = Ayar { boyut: 99, renkli: true, ..varsayilan() };
    print(a);
    print(b);
    print(v);
    let ad = "kısa";
    let boyut = 3;
    let c = Ayar { ad, boyut, ..a };
    print(c);
    let k = Kutu { deger: "x", adet: 1 };
    let k2 = Kutu { adet: 5, ..k };
    print(k2);
    let k3: Kutu<int> = Kutu { deger: 7, ..Kutu { deger: 0, adet: 2 } };
    print(k3);
    var xs = [a, b];
    xs[0] = Ayar { etiketler: ["yeni"], ..xs[0] };
    print(xs[0].etiketler);
    let t = Ayar { ..v };
    print(t == v);
}
