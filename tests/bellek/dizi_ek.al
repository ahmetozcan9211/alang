// Ek dizi metotları.

struct P {
    x: int,
}

impl Ord for P {
    fn cmp(self, o: P) -> int {
        return self.x - o.x;
    }
}

struct V {
    x: int,
    y: int,
}

impl Add for V {
    fn add(self, o: V) -> V {
        return V { x: self.x + o.x, y: self.y + o.y };
    }
}

impl Zero for V {
    fn zero() -> V {
        return V { x: 0, y: 0 };
    }
}

fn main() {
    let xs = [4, 1, 7, 3];
    let bos: [int] = [];
    print(xs.first());
    print(xs.last());
    print(bos.first());
    print(bos.is_empty());
    var ys = [1, 2];
    ys.extend([3, 4]);
    print(ys);
    print(xs.concat([9]));
    print(xs.rev());
    print(xs);
    print([1, 2, 3, 4, 5].chunks(2));
    print([1, 2, 3, 4].windows(3));
    print([1, 1, 2, 2, 2, 1].dedup());
    print(xs.min());
    print(xs.max());
    print(bos.max());
    print(["armut", "elma", "ayva"].sorted());
    print(xs.sorted().binary_search(4));
    print(xs.sorted().binary_search(5));
    print(xs.sum());
    print([1.5, 2.25].sum());
    print([P { x: 3 }, P { x: 1 }].min().unwrap().x);
    print([V { x: 1, y: 2 }, V { x: 10, y: 20 }].sum());
    let bosv: [V] = [];
    print(bosv.sum());
    print([u8(200), u8(50)].sum());
}
