struct Kisi {
    ad: str,
    yas: int,
}

fn main() {
    let xs = [3, 1, 3, 2, 1, 4];
    print(xs.unique());
    print(xs.take(2));
    print(xs.take(100));
    print(xs.take(-1));
    print(xs.skip(4));
    print(xs.skip(10));
    print([1, 2, 3].flat_map(fn(x) => [x, x * 10]));
    let (cift, tek) = xs.partition(fn(x) => x % 2 == 0);
    print(cift);
    print(tek);
    print([[1, 2], [], [3]].flatten());
    print(["elma", "armut", "erik", "ayva"].group_by(fn(s) => s.substr(0, 1)));
    var ks = [Kisi { ad: "Ali", yas: 30 }, Kisi { ad: "Can", yas: 20 }, Kisi { ad: "Ece", yas: 30 }];
    ks.sort_by_key(fn(k) => k.yas);
    print(ks.map(fn(k) => k.ad));
    ks.sort_by_key(fn(k) => k.ad);
    print(ks.map(fn(k) => k.ad));
    print(ks.min_by_key(fn(k) => k.yas).map(fn(k) => k.ad));
    print(ks.max_by_key(fn(k) => k.yas).map(fn(k) => k.ad));
    let bos: [int] = [];
    print(bos.max_by_key(fn(x) => x));
    print(["bb", "a", "ccc"].min_by_key(fn(s) => s.len()));
}
