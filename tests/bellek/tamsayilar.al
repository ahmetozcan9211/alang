const MASKE: u8 = 0xf0;
const ALT: i8 = -128;

struct Piksel {
    r: u8,
    g: u8,
    b: u8,
}

fn parlaklik(p: Piksel) -> u8 {
    let t = to_int(p.r) + to_int(p.g) + to_int(p.b);
    return u8(t / 3);
}

fn crc_benzeri(xs: [u8]) -> u32 {
    var h: u32 = 0xffffffff;
    for x in xs {
        h = h ^ u32(x);
        for _k in 0..8 {
            if h & 1 == 1 {
                h = (h >> 1) ^ 0xedb88320;
            } else {
                h = h >> 1;
            }
        }
    }
    return !h;
}

fn main() {
    let a: u8 = 200;
    let b: u8 = 55;
    print(a + b);
    print(a - b);
    print(a & MASKE);
    print(a | 1);
    print(a >> 4);
    print(a << 1);
    print(!a);
    print(ALT);
    let c: i8 = -5;
    print(-c);
    print(c * 20);
    let big: u64 = !0;
    print(big);
    print(big >> 60);
    print(big / 3);
    let x: i32 = 70000;
    print(x * 30000);
    print(i16(-300));
    print(u16(65535));
    print(to_int(u64(5)) + 1);
    print(to_float(a) / 2.0);
    print(parlaklik(Piksel { r: 255, g: 128, b: 1 }));
    let bs: [u8] = [104, 105];
    print(bs);
    print(crc_benzeri([1, 2, 3]));
    var s: [u16] = [300, 5, 70];
    s.sort();
    print(s);
    print(a > b);
    print(1 + a);
    let o: Option<u8> = Some(7);
    print(o);
    var m: Map<u8, str> = Map::new();
    m.set(3, "üç");
    print(m.get(3));
    print(hash(a) == hash(200));
    match b {
        55 => print("elli beş"),
        _ => print("?"),
    }
    var acc: u32 = 1;
    acc *= 3;
    acc += 4;
    acc |= 8;
    print(acc);
    print("{a} ve {big}");
}
