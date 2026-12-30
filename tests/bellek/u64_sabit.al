const EN_BUYUK: u64 = 18446744073709551615;

fn main() {
    let a: u64 = 18446744073709551615;
    let b: u64 = 0xFFFF_FFFF_FFFF_FFFF;
    let c: u64 = 9223372036854775808;
    print(a);
    print(a == b);
    print(c);
    print(c - 1);
    print(EN_BUYUK / 2);
    let d: u64 = 1;
    print(d + 18000000000000000000);
    print([c, 12345678901234567890]);
}
