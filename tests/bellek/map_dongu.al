fn main() {
    var m: Map<str, int> = Map::new();
    m.set("a", 1);
    m.set("b", 2);
    var t = 0;
    for (k, v) in m {
        t += v;
        write("{k}={v} ");
    }
    print("");
    print(t);
    let s = Set::from([3, 1, 3]);
    var n = 0;
    for x in s {
        n += x;
    }
    print(n);
}
