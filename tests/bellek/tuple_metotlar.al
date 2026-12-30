fn main() {
    let xs = ["a", "b", "c"];
    for (i, x) in xs.enumerate() {
        print("{i}={x}");
    }
    print([1, 2, 3].zip(["bir", "iki"]));
    var m: Map<str, int> = Map::new();
    m.set("elma", 3);
    m.set("armut", 5);
    m.remove("elma");
    m.set("kiraz", 1);
    for (k, v) in m.items() {
        print("{k}: {v}");
    }
}
