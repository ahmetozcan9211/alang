fn sinif(x: Option<int>) -> str {
    return match x {
        Some(n) if n < 0 => "negatif",
        Some(0) => "sıfır",
        Some(n) if n % 2 == 0 => "çift {n}",
        Some(n) => "tek {n}",
        None => "yok",
    };
}

fn main() {
    for v in [Some(-3), Some(0), Some(4), Some(7), None] {
        print(sinif(v));
    }
    let ad = "alang";
    match (ad.len(), ad) {
        (n, s) if n > 10 => print("uzun {s}"),
        (_, "alang") => print("bizim dil"),
        _ => print("başka"),
    }
    var toplam = 0;
    for i in 0..10 {
        match i {
            k if k % 3 == 0 => {
                toplam += k;
            }
            _ => {}
        }
    }
    print(toplam);
    let xs = ["a", "bb", "ccc"];
    for s in xs {
        match s.len() {
            1 | 2 if s != "a" => print("kısa {s}"),
            _ => print("diğer {s}"),
        }
    }
}
