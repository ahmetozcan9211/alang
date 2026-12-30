struct Is {
    no: int,
    ad: str,
}

fn main() {
    // üretici-tüketici
    let c: Chan<int> = Chan::new();
    let ure = spawn(fn() {
        for i in 0..5 {
            c.send(i * i);
        }
        c.close();
    });
    var top = 0;
    while true {
        match c.recv() {
            Some(x) => top += x,
            None => break,
        }
    }
    ure.join();
    print("toplam {top}");

    // işçi havuzu
    let isler: Chan<Is> = Chan::new();
    let sonuclar: Chan<str> = Chan::new();
    var iscler: [Task<int>] = [];
    for _w in 0..4 {
        iscler.push(spawn(fn() => {
            var n = 0;
            while true {
                let Some(j) = isler.recv() else { break };
                sonuclar.send("{j.no}:{j.ad.upper()}");
                n += 1;
            }
            n
        }));
    }
    let adlar = ["elma", "armut", "kiraz", "erik", "incir", "ayva"];
    for i in 0..adlar.len() {
        isler.send(Is { no: i, ad: adlar[i] });
    }
    isler.close();
    var toplam_is = 0;
    for t in iscler {
        toplam_is += t.join();
    }
    sonuclar.close();
    var hepsi: [str] = [];
    while true {
        let Some(s) = sonuclar.recv() else { break };
        hepsi.push(s);
    }
    hepsi.sort();
    print(hepsi);
    print("iş sayısı {toplam_is}");

    // try_recv
    let b: Chan<[int]> = Chan::new();
    print(b.try_recv());
    b.send([1, 2]);
    print(b.try_recv());
    b.close();
    print(b.recv());
}
