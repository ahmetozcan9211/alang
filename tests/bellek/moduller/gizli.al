const ADIM: int = 10;

pub const SINIR: int = 100;

struct Ic {
    n: int,
}

pub struct Sayac {
    pub deger: int,
}

pub trait Adli {
    fn ad(self) -> str;
}

trait Gizli {
    fn gizli(self) -> int;
}

impl Gizli for Sayac {
    fn gizli(self) -> int {
        return self.deger * 2;
    }
}

impl Sayac {
    pub fn yeni() -> Sayac {
        return Sayac { deger: yardim(0) };
    }
    pub fn artir(self) -> Sayac {
        return Sayac { deger: self.ic_artir() };
    }
    fn ic_artir(self) -> int {
        let i = Ic { n: self.deger };
        return i.n + ADIM;
    }
    pub fn iki_kat(self) -> int {
        return self.gizli();
    }
}

fn yardim(x: int) -> int {
    return x + 1;
}

pub fn adlar<T: Adli>(xs: [T]) -> [str] {
    var out: [str] = [];
    for x in xs {
        out.push(etiket(x.ad()));
    }
    return out;
}

fn etiket(s: str) -> str {
    return "<" + s + ">";
}

pub struct Hesap {
    pub ad: str,
    bakiye: int,
}

impl Hesap {
    pub fn yeni(ad: str) -> Hesap {
        return Hesap { ad: ad, bakiye: 100 };
    }
    pub fn bakiye(self) -> int {
        return self.bakiye;
    }
}
