enum Sekil {
    Daire(float),
    Kare(float),
    Bos,
}

fn alan(s: Sekil) -> float {
    if let Daire(r) = s {
        return 3.0 * r * r;
    } else if let Kare(k) = s {
        return k * k;
    }
    return 0.0;
}

fn cek(inout xs: [int]) -> Option<int> {
    if xs.len() == 0 {
        return None;
    }
    return Some(xs.pop());
}

fn main() {
    let x: Option<int> = Some(4);
    if let Some(v) = x {
        print(v * 10);
    }
    let y: Option<int> = None;
    if let Some(v) = y {
        print(v);
    } else {
        print("yok");
    }
    let n = if let Some(v) = x { v + 1 } else { 0 };
    print(n);
    print(alan(Daire(1.0)));
    print(alan(Kare(3.0)));
    print(alan(Bos));
    var yigin = [1, 2, 3, 4, 5];
    var toplam = 0;
    while let Some(t) = cek(&yigin) {
        if t == 2 {
            continue;
        }
        toplam += t;
    }
    print(toplam);
    let r: Result<int, str> = Err("kötü");
    if let Err(m) = r {
        print("hata: {m}");
    }
    var i = 0;
    let xs = [Some(1), Some(2), None, Some(9)];
    while let Some(v) = xs[i] {
        print(v);
        i += 1;
    }
}
