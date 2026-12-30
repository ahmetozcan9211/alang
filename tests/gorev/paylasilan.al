fn sayac_yap() -> fn() -> int {
    let s = Shared::new(0);
    return fn() => s.update(fn(n) => n + 1);
}

fn main() {
    let sayac = Shared::new(0);
    let artir = fn() {
        sayac.update(fn(n) => n + 1);
    };
    artir();
    artir();
    print(sayac.get());
    let say = sayac_yap();
    say();
    print(say());
    // görevler arası
    let toplam = Shared::new(0);
    var gs: [Task<void>] = [];
    for _i in 0..8 {
        gs.push(spawn(fn() {
            for _k in 0..1000 {
                toplam.update(fn(n) => n + 1);
            }
        }));
    }
    for g in gs {
        g.join();
    }
    print(toplam.get());
    let log: Shared<[str]> = Shared::new([]);
    let ekle = fn(s: str) {
        log.update(fn(l) {
            var m = l;
            m.push(s);
            m
        });
    };
    ekle("a");
    ekle("b");
    print(log.get());
    log.set(["sıfır"]);
    print(log.get());
}
