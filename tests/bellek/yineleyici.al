struct Sayac {
    simdi: int,
    son: int,
}

impl Sayac {
    fn next(inout self) -> Option<int> {
        if self.simdi >= self.son {
            return None;
        }
        self.simdi += 1;
        return Some(self.simdi);
    }
}

fn sayac(n: int) -> Sayac {
    return Sayac { simdi: 0, son: n };
}

fn ciftler<T>(xs: [T]) -> Ciftler<T> {
    return Ciftler { xs: xs, i: 0 };
}

struct Fib {
    a: int,
    b: int,
}

impl Fib {
    fn yeni() -> Fib {
        return Fib { a: 0, b: 1 };
    }

    fn next(inout self) -> Option<int> {
        let r = self.a;
        self.a = self.b;
        self.b = r + self.b;
        return Some(r);
    }
}

struct Ciftler<T> {
    xs: [T],
    i: int,
}

impl<T> Ciftler<T> {
    fn next(inout self) -> Option<(T, T)> {
        if self.i + 1 >= self.xs.len() {
            return None;
        }
        self.i += 1;
        return Some((self.xs[self.i - 1], self.xs[self.i]));
    }
}

fn main() {
    for n in sayac(3) {
        print(n);
    }
    var t = 0;
    for f in Fib::yeni() {
        if f > 100 {
            break;
        }
        if f % 2 == 1 {
            continue;
        }
        t += f;
    }
    print(t);
    for (a, b) in ciftler(["x", "y", "z"]) {
        print("{a}-{b}");
    }
    let s = Sayac { simdi: 0, son: 2 };
    for i in s {
        for j in s {
            write("{i}{j} ");
        }
    }
    print("");
    print(s.simdi);
}
