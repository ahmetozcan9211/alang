// beklenen: 'g::Hesap' tipinin 'bakiye' alanı özel; yalnızca tanımlandığı dosyada kullanılabilir (dışarıya açmak için alanın başına 'pub' yazın)
import "moduller/gizli.al" as g;

fn main() {
    let h = g::Hesap::yeni("ada");
    print(h.bakiye);
}
