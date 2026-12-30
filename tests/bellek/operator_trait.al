struct Vek {
    x: float,
    y: float,
}

impl Add for Vek {
    fn add(self, o: Vek) -> Vek {
        return Vek { x: self.x + o.x, y: self.y + o.y };
    }
}

impl Sub for Vek {
    fn sub(self, o: Vek) -> Vek {
        return Vek { x: self.x - o.x, y: self.y - o.y };
    }
}

impl Neg for Vek {
    fn neg(self) -> Vek {
        return Vek { x: -self.x, y: -self.y };
    }
}

impl Show for Vek {
    fn show(self) -> str {
        return "({self.x}, {self.y})";
    }
}

struct Para {
    kurus: int,
}

impl Mul for Para {
    fn mul(self, o: Para) -> Para {
        return Para { kurus: self.kurus * o.kurus / 100 };
    }
}

impl Rem for Para {
    fn rem(self, o: Para) -> Para {
        return Para { kurus: self.kurus % o.kurus };
    }
}

fn topla<T: Add>(xs: [T], bas: T) -> T {
    var s = bas;
    for x in xs {
        s += x;
    }
    return s;
}

fn main() {
    let a = Vek { x: 1.0, y: 2.0 };
    let b = Vek { x: 0.5, y: -1.0 };
    print((a + b).show());
    print((a - b - b).show());
    print((-a).show());
    var c = a;
    c += b;
    c -= Vek { x: 10.0, y: 10.0 };
    print(c.show());
    var vs = [a, b];
    vs[1] += a;
    print(vs[1].show());
    print(topla([a, b, a], Vek { x: 0.0, y: 0.0 }).show());
    print(topla([1, 2, 3], 0));
    print(topla(["a", "b"], ">"));
    print(topla([1.5, 2.5], 0.0));
    let p = Para { kurus: 250 } * Para { kurus: 200 };
    print(p.kurus);
    print((Para { kurus: 250 } % Para { kurus: 100 }).kurus);
}
