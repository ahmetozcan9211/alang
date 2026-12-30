struct Sayac {
    n: int,
    son: int,
}

impl Sayac {
    fn next(inout self) -> Option<int> {
        if self.n >= self.son {
            return None;
        }
        self.n += 1;
        return Some(self.n);
    }
}

fn bul(tablo: [[int]], hedef: int) -> Option<(int, int)> {
    var sonuc: Option<(int, int)> = None;
    'dis: for i in 0..tablo.len() {
        for j in 0..tablo[i].len() {
            if tablo[i][j] == hedef {
                sonuc = Some((i, j));
                break 'dis;
            }
        }
    }
    return sonuc;
}

fn sonsuz() -> int {
    var k = 0;
    'a: loop {
        loop {
            k += 1;
            if k > 5 {
                break 'a;
            }
        }
    }
    return k;
}

fn main() {
    let t = [[1, 2], [3, 4], [5, 6]];
    print(bul(t, 4));
    print(bul(t, 9));
    var ciftler: [str] = [];
    'satir: for (i, satir) in t.enumerate() {
        for x in satir {
            if x % 2 == 1 {
                continue 'satir;
            }
            ciftler.push("{i}:{x}");
        }
    }
    print(ciftler);
    print(sonsuz());
    var adim = 0;
    'w: while adim < 10 {
        adim += 1;
        let ad = "s{adim}";
        for m in ["a", "b"] {
            if adim == 3 {
                continue 'w;
            }
            if adim == 5 {
                break 'w;
            }
            write("{ad}{m} ");
        }
    }
    print("");
    'it: for a in 0..10 {
        for b in (Sayac { n: 0, son: 4 }) {
            if b == 2 {
                continue 'it;
            }
            if a == 2 {
                break 'it;
            }
            write("{a}{b} ");
        }
    }
    print("");
    'it2: for b in (Sayac { n: 0, son: 4 }) {
        for c in ["x", "y"] {
            if b == 3 {
                break 'it2;
            }
            write("{b}{c} ");
        }
    }
    print("");
}
