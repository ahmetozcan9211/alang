// beklenen: 'g::yardim' özel bir fonksiyon; yalnızca tanımlandığı dosyada kullanılabilir (dışarıya açmak için başına 'pub' yazın)
import "moduller/gizli.al" as g;

fn main() {
    print(g::yardim(1));
}
