// import ile başka dosyaları kullanma ve sabitler
import "modul/geometri.al";

const SELAM: str = "Geometri modülü";
const ADET: int = 3;

fn main() {
    print(SELAM);
    for i in 1..ADET + 1 {
        let d = Daire { r: to_float(i) };
        print("r={d.r} alan={round(d.alan() * 100.0) / 100.0} çevre={round(d.cevre() * 100.0) / 100.0}");
    }
    print(sqrt(16.0));
    print(pow(2.0, 10.0));
    print(abs(-5));
    print(to_int(3.99));
    print(floor(-2.5));
    print(to_str(12) + to_str(true) + to_str(1.5));
}
