import "yigin.al" as yg;

pub struct Urun {
    pub ad: str,
}

impl Show for Urun {
    fn show(self) -> str {
        return "<{self.ad}>";
    }
}

impl yg::Adli for Urun {
    fn ad(self) -> str {
        return self.ad;
    }
}

pub fn depo() -> yg::Yigin<Urun> {
    let b: yg::Yigin<Urun> = yg::Yigin::bos();
    return b.it(Urun { ad: "elma" }).it(Urun { ad: "armut" });
}
