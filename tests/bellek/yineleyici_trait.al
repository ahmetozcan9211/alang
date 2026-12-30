struct Geri {
    n: int,
}

impl Iterator<int> for Geri {
    fn next(inout self) -> Option<int> {
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        return Some(self.n + 1);
    }
}

struct Harfler {
    s: [str],
    i: int,
}

impl Iterator<str> for Harfler {
    fn next(inout self) -> Option<str> {
        if self.i >= self.s.len() {
            return None;
        }
        self.i += 1;
        return Some(self.s[self.i - 1]);
    }
}

fn topla<I: Iterator<int>>(it: I) -> int {
    var t = 0;
    for x in it {
        t += x;
    }
    return t;
}

fn ilk<T, I: Iterator<T>>(it: I) -> Option<T> {
    var k = it;
    return k.next();
}

fn main() {
    print(topla(Geri { n: 4 }));
    print(Geri { n: 3 }.collect());
    print(Geri { n: 5 }.count());
    let h = Harfler { s: "çay".chars(), i: 0 };
    print(h.collect());
    print(ilk(h));
    print(ilk(Geri { n: 0 }));
    for x in (Geri { n: 2 }).collect() {
        print(x);
    }
}
