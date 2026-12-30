fn main() {
    let ortak = ["a", "b", "c"].map(fn(x) => x.repeat(3));
    let m = {
        var m: Map<str, int> = Map::new();
        m.set("x", 1);
        m
    };
    var ts: [Task<int>] = [];
    for i in 0..64 {
        ts.push(spawn(fn() => {
            var s = "";
            for j in 0..200 {
                s = s + ortak[j % 3];
            }
            var mm = m;
            mm.set("g{i}", i);
            print("görev {i}");
            s.len() + mm.len()
        }));
    }
    var toplam = 0;
    for t in ts {
        toplam += t.join();
    }
    print(toplam);
    print(ortak);
}
