// beklenen: 'g::Ic' özel bir tip; yalnızca tanımlandığı dosyada kullanılabilir (dışarıya açmak için başına 'pub' yazın)
import "moduller/gizli.al" as g;

fn f(x: g::Ic) -> int {
    return x.n;
}

fn main() {
}
