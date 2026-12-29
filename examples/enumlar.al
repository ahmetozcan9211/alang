// enum, match, Option ve Result
enum Sekil {
    Daire(float),
    Dikdortgen(float, float),
    Nokta,
}

fn alan(s: Sekil) -> float {
    match s {
        Daire(r) => return 3.14159 * r * r,
        Dikdortgen(w, h) => return w * h,
        Nokta => return 0.0,
    }
}

fn bol(a: int, b: int) -> Result<int, str> {
    if b == 0 {
        return Err("sıfıra bölünemez");
    }
    return Ok(a / b);
}

// '?' hatayı otomatik olarak yukarı iletir
fn hesapla(a: int, b: int, c: int) -> Result<int, str> {
    let x = bol(a, b)?;
    let y = bol(x, c)?;
    return Ok(x + y);
}

fn ilk_cift(xs: [int]) -> Option<int> {
    for x in xs {
        if x % 2 == 0 {
            return Some(x);
        }
    }
    return None;
}

fn gun_adi(n: int) -> str {
    match n {
        1 => return "Pazartesi",
        6 | 7 => return "Hafta sonu",
        _ => return "Hafta içi",
    }
}

fn main() {
    let sekiller = [Sekil::Daire(1.0), Dikdortgen(2.0, 3.5), Nokta];
    for s in sekiller {
        print("{s} -> alan {alan(s)}");
    }

    print(hesapla(100, 5, 2));     // Ok(30)
    print(hesapla(1, 0, 2));       // Err("sıfıra bölünemez")

    match hesapla(10, 2, 0) {
        Ok(v) => print("sonuç {v}"),
        Err(e) => print("hata: {e}"),
    }

    let c = ilk_cift([1, 3, 6, 7, 8]);
    print(c);
    print(c.unwrap());
    print(ilk_cift([1, 3]).unwrap_or(-1));
    print(ilk_cift([1]).is_none());

    let sayi = parse_int("42");
    match sayi {
        Some(n) => print(n + 1),
        None => print("sayı değil"),
    }
    print(parse_int("abc"));
    print(parse_float("2.5"));

    print(gun_adi(1));
    print(gun_adi(7));
    print(gun_adi(3));

    let b = true;
    match b {
        true => print("doğru"),
        false => print("yanlış"),
    }

    let isim = "ali";
    match isim {
        "ali" => print("Ali bulundu"),
        _ => print("başkası"),
    }

    let x: Option<int> = None;
    print(x == None);
    print(Some(3) == Some(3));
}
