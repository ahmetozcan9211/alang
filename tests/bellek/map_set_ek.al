fn main() {
    var say: Map<str, int> = Map::new();
    for w in "a b a c b a".split(" ") {
        say.update(w, 0, fn(n) => n + 1);
    }
    print(say);
    var m = Map::from([("x", 1), ("y", 2), ("z", 3), ("x", 10)]);
    print(m);
    m.retain(fn(k, v) => v != 2);
    print(m);
    print(m.get("z"));
    print(m.has("y"));
    m.set("y", 5);
    print(m.get("y"));
    var e: Map<str, int> = Map::new();
    e.set("q", 7);
    m.extend(e);
    print(m);
    let s = m.map_values(fn(v) => "#{v}");
    print(s);
    print(s.get("q"));
    let a = Set::from([1, 2, 3]);
    let b = Set::from([2, 3, 4]);
    print(a.union(b));
    print(a.intersection(b));
    print(a.difference(b));
    print(Set::from([2]).is_subset(a));
    print(a.is_subset(b));
    var c = a;
    c.clear();
    print(c.is_empty());
    print(a.len());
}
