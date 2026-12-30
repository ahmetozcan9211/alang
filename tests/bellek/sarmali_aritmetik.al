fn fnv1a(s: str) -> u64 {
    var h: u64 = 14695981039346656037;
    for i in 0..s.len() {
        h = h ^ u64(s.byte(i));
        h = h.wrapping_mul(1099511628211);
    }
    return h;
}

fn main() {
    let m = 9223372036854775807;
    print(m.wrapping_add(1));
    print((-m - 1).wrapping_sub(1));
    print(m.wrapping_mul(2));
    print(m.checked_add(1));
    print(m.checked_add(-1));
    print(5.checked_mul(7));
    let b: u8 = 250;
    print(b.wrapping_add(10));
    print(b.checked_add(5));
    print(b.checked_add(6));
    let z: u8 = 0;
    print(z.wrapping_sub(1));
    print(z.checked_sub(1));
    let k: i8 = -128;
    print(k.wrapping_sub(1));
    print(k.wrapping_mul(-1));
    print(k.checked_mul(-1));
    let big: u64 = 18446744073709551615;
    print(big.wrapping_add(2));
    print(big.checked_mul(2));
    print(big.wrapping_mul(big));
    print(fnv1a("merhaba"));
    print(fnv1a(""));
    match 100.checked_sub(200) {
        Some(v) => print("fark {v}"),
        None => print("taşma"),
    }
}
