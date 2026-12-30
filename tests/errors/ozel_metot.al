// beklenen: 'g::Sayac::ic_artir' özel bir metot; yalnızca tanımlandığı dosyada kullanılabilir (dışarıya açmak için başına 'pub' yazın)
import "moduller/gizli.al" as g;

fn main() {
    let s = g::Sayac::yeni();
    print(s.ic_artir());
}
