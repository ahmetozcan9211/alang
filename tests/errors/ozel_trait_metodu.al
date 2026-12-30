// beklenen: 'g::Gizli' özel bir trait; yalnızca tanımlandığı dosyada kullanılabilir (dışarıya açmak için başına 'pub' yazın)
import "moduller/gizli.al" as g;

fn main() {
    let s = g::Sayac { deger: 5 };
    print(s.gizli());
}
