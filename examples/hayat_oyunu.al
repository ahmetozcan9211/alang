// Conway'in Hayat Oyunu: iki boyutlu diziler ve döngüler.
const GENISLIK: int = 10;
const YUKSEKLIK: int = 8;

fn bos_izgara() -> [[bool]] {
    var izgara: [[bool]] = [];
    for _ in 0..YUKSEKLIK {
        var satir: [bool] = [];
        for _ in 0..GENISLIK {
            satir.push(false);
        }
        izgara.push(satir);
    }
    return izgara;
}

fn komsu_sayisi(izgara: [[bool]], y: int, x: int) -> int {
    var n = 0;
    for dy in -1..2 {
        for dx in -1..2 {
            if dy == 0 && dx == 0 {
                continue;
            }
            // kenarlar sarmalanır (torus)
            let yy = (y + dy + YUKSEKLIK) % YUKSEKLIK;
            let xx = (x + dx + GENISLIK) % GENISLIK;
            if izgara[yy][xx] {
                n += 1;
            }
        }
    }
    return n;
}

fn adim(izgara: [[bool]]) -> [[bool]] {
    var yeni = bos_izgara();
    for y in 0..YUKSEKLIK {
        for x in 0..GENISLIK {
            let n = komsu_sayisi(izgara, y, x);
            let canli = izgara[y][x];
            yeni[y][x] = (canli && (n == 2 || n == 3)) || (!canli && n == 3);
        }
    }
    return yeni;
}

fn ciz(izgara: [[bool]]) {
    for satir in izgara {
        var s = "";
        for h in satir {
            if h {
                s += "#";
            } else {
                s += ".";
            }
        }
        print(s);
    }
}

fn main() {
    var izgara = bos_izgara();
    // planör (glider)
    izgara[0][1] = true;
    izgara[1][2] = true;
    izgara[2][0] = true;
    izgara[2][1] = true;
    izgara[2][2] = true;
    for nesil in 0..3 {
        print("nesil {nesil}:");
        ciz(izgara);
        izgara = adim(izgara);
    }
}
