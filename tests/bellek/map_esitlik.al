struct Kap {
    ad: str,
    s: Set<int>,
}

enum E {
    Bos,
    Dolu(Map<str, int>),
}

fn main() {
    let a = Set::from([1, 2, 3]);
    let b = Set::from([3, 2, 1]);
    print(a == b);
    print(a != Set::from([1, 2]));
    print(hash(a) == hash(b));
    print([a, b] == [b, a]);
    print([a].contains(b));
    print([Set::from([9]), b].index_of(a));
    print(Some(a) == Some(b));
    print(Kap { ad: "x", s: a } == Kap { ad: "x", s: b });
    print(Kap { ad: "x", s: a } == Kap { ad: "y", s: b });
    var m1: Map<str, int> = Map::new();
    m1.set("a", 1);
    m1.set("b", 2);
    let m2 = Map::from([("b", 2), ("a", 1)]);
    print(E::Dolu(m1) == E::Dolu(m2));
    print(E::Dolu(m1) == E::Bos);
    let m3 = Map::from([("b", 3), ("a", 1)]);
    print(m1 == m3);
    // kümeler kümesi: anahtar olarak sıradan bağımsız
    var ss: Set<Set<int>> = Set::new();
    ss.add(a);
    ss.add(b);
    ss.add(Set::from([7]));
    print(ss.len());
    print(ss.has(Set::from([2, 1, 3])));
    var mm: Map<str, Map<str, int>> = Map::new();
    mm.set("k", m1);
    var mm2: Map<str, Map<str, int>> = Map::new();
    mm2.set("k", m2);
    print(mm == mm2);
    print(hash(m1));
    print(hash(Set::from([5, 6])));
    let e: Map<int, int> = Map::new();
    var f: Map<int, int> = Map::new();
    f.set(1, 1);
    f.remove(1);
    print(e == f);
}
