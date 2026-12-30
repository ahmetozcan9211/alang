enum Sekil {
    Daire(float),
    Kare(float),
    Nokta,
}

fn ad(s: Sekil) -> str {
    return match s {
        Daire(_) => "daire",
        Kare(k) => {
            let t = "kare";
            "{t} {k}"
        }
        Nokta => "nokta",
    };
}

fn isaret(n: int) -> int {
    return if n > 0 { 1 } else if n < 0 { -1 } else { 0 };
}

fn ilk_cift(xs: [int]) -> Option<int> {
    for x in xs {
        let c = if x % 2 == 0 { x } else { continue };
        return Some(c);
    }
    return None;
}

fn bul(xs: [str], hedef: str) -> int {
    var i = 0;
    while true {
        let x = if i < xs.len() { xs[i] } else { break };
        if x == hedef {
            return i;
        }
        i += 1;
    }
    return -1;
}

fn ayristir(s: str) -> Result<int, str> {
    let n = match parse_int(s) {
        Some(n) => n,
        None => return Err("sayı değil: {s}"),
    };
    let m = if n > 100 { return Err("büyük") } else { n * 2 };
    return Ok(m);
}

fn ic_ice(o: Option<int>) -> str {
    let s = {
        let Some(x) = o else { return "yok"; };
        x
    };
    return "var {s}";
}

fn main() {
    print(ad(Daire(1.0)));
    print(ad(Kare(2.5)));
    print(ad(Nokta));
    print([isaret(5), isaret(-3), isaret(0)]);
    print(ilk_cift([1, 3, 6, 8]));
    print(ilk_cift([1, 3]));
    print(bul(["a", "b", "c"], "c"));
    print(bul(["a"], "z"));
    print(ayristir("21"));
    print(ayristir("x"));
    print(ayristir("500"));
    let xs = [1, 2, 3, 4].map(fn(x) => if x % 2 == 0 { "çift" } else { "tek" });
    print(xs);
    let etiket = "değer: {if xs.len() > 3 { "çok" } else { "az" }}";
    print(etiket);
    var toplam = 0;
    for i in 0..5 {
        toplam += match i {
            0 | 1 => 10,
            _ => i,
        };
    }
    print(toplam);
    let liste = if toplam > 10 { [1, 2] } else { [] };
    print(liste);
    let k: Option<str> = if toplam > 100 { Some("x") } else { None };
    print(k);
    print(ic_ice(Some(4)));
    print(ic_ice(None));
    if toplam > 0 { print("pozitif") } else { print("değil") }
    let b = match toplam > 20 { true => "evet", false => "hayır" };
    print(b);
}
