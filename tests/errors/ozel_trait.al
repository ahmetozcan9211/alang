// beklenen: 'g::Gizli' özel bir trait; yalnızca tanımlandığı dosyada kullanılabilir (dışarıya açmak için başına 'pub' yazın)
import "moduller/gizli.al" as g;

struct A {
}

impl g::Gizli for A {
    fn gizli(self) -> int {
        return 1;
    }
}

fn main() {
}
