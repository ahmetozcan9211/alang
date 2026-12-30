fn not(p: int) -> str {
    return match p {
        90..=100 => "AA",
        80..90 => "BA",
        50..=79 => "geçti",
        0..50 => "kaldı",
        -10..=-1 => "eksi",
        _ => "geçersiz",
    };
}

fn main() {
    for p in [100, 85, 50, 49, -5, 120] {
        print("{p}: {not(p)}");
    }
    var t = 0;
    for i in 1..=10 {
        t += i;
    }
    print(t);
    let b: u8 = 200;
    match b {
        0..=127 => print("ascii"),
        _ => print("üst yarı"),
    }
    match (3, "x") {
        (1..=5, s) if s == "x" => print("küçük x"),
        _ => print("başka"),
    }
}
