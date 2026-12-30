// beklenen: 'g::Hesap' tipinin 'bakiye' alanı özel; yalnızca tanımlandığı dosyada kullanılabilir (dışarıya açmak için alanın başına 'pub' yazın)
import "moduller/gizli.al" as g;

fn main() {
    var h = g::Hesap::yeni("ada");
    h.bakiye = 1000000;
}
