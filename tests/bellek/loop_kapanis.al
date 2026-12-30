fn uygula(f: fn(int) -> int, x: int) -> int {
    return f(x);
}

fn main() {
    var i = 0;
    loop {
        i += 1;
        if i == 3 {
            continue;
        }
        if i > 5 {
            break;
        }
        print(i);
    }
    let kare = fn(x: int) {
        let y = x * x;
        y + 1
    };
    print(kare(4));
    print(uygula(fn(x) { x * 10 }, 7));
    let erken = fn(x: int) {
        if x < 0 {
            return 0;
        }
        x * 2
    };
    print(erken(-3));
    print(erken(5));
    let selam = fn() { print("selam") };
    selam();
    let xs = [3, 1, 2];
    print(xs.map(fn(x) { x + 1 }));
    let ad = fn() { "alang" };
    print(ad());
    var sayac = 0;
    let artir = fn() { sayac + 1 };
    sayac = artir();
    print(sayac);
}

fn sayi() -> int {
    var n = 0;
    loop {
        n += 7;
        if n > 20 {
            return n;
        }
    }
}
