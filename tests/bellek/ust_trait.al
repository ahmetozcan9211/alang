trait Adli {
    fn ad(self) -> str;
}

trait Selamlar: Adli + Show {
    fn selam(self) -> str {
        return "merhaba {self.ad()}";
    }
}

struct Kisi {
    isim: str,
}

impl Adli for Kisi {
    fn ad(self) -> str {
        return self.isim;
    }
}

impl Show for Kisi {
    fn show(self) -> str {
        return "<{self.isim}>";
    }
}

impl Selamlar for Kisi {}

fn tanit<T: Selamlar>(x: T) {
    // üst trait'lerin metotları da kullanılabilir
    print("{x.selam()} / {x.ad()} / {x.show()}");
    yalniz_ad(x);
}

fn yalniz_ad<T: Adli>(x: T) {
    print(x.ad());
}

fn main() {
    tanit(Kisi { isim: "Ada" });
}
