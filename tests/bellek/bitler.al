const BAYRAK_A: int = 1;
const BAYRAK_B: int = 2;
const BAYRAK_C: int = 4;

fn fnv1a(s: str) -> int {
    var h = 1469598103934665603;
    for i in 0..s.len() {
        h = h ^ s.byte(i);
        // 64 bit çarpma taşmasın diye düşük 32 biti ile çarp
        h = (h & 0xffffffff) * 16777619 & 0x7fffffffffffffff;
    }
    return h;
}

fn main() {
    print(12 & 10);
    print(12 | 3);
    print(12 ^ 10);
    print(1 << 10);
    print(1024 >> 3);
    print(-16 >> 2);
    print(!0);
    print(!5);
    print(1 << 63);
    print(3 + 4 << 1);
    print(1 | 2 == 3);
    var f = BAYRAK_A | BAYRAK_C;
    print(f & BAYRAK_B != 0);
    f |= BAYRAK_B;
    f &= !BAYRAK_A;
    f ^= BAYRAK_C;
    print(f);
    print(true ^ false);
    print(true & false);
    let o: Option<Option<int>> = Some(Some(1 << 4));
    print(o);
    print(fnv1a("merhaba"));
    var x = 0;
    for i in 0..8 {
        if i % 2 == 0 {
            x = x | (1 << i);
        }
    }
    print(x);
    let xs = [5, 3, 9];
    print(xs.map(fn(v) => v >> 1));
}
