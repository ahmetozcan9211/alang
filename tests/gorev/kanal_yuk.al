// 8 üretici, her biri 2000 mesaj; tek tüketici hepsini toplar
fn main() {
    let c: Chan<[int]> = Chan::new();
    var ts: [Task<void>] = [];
    for p in 0..8 {
        ts.push(spawn(fn() {
            for i in 0..2000 {
                c.send([p, i]);
            }
        }));
    }
    var n = 0;
    var top = 0;
    while n < 16000 {
        let Some(m) = c.recv() else { break };
        top += m[1];
        n += 1;
    }
    for t in ts {
        t.join();
    }
    c.close();
    print(n);
    print(top);
    print(c.recv());
}
