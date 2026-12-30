import "moduller/geo.al" as geo;
import "moduller/cizim.al" as cz;

struct Nokta {
    ad: str,
}

fn kare(x: int) -> int {
    return x * x;
}

fn ciz(n: geo::Nokta) -> str {
    return "({n.x}, {n.y})";
}

fn main() {
    let n = geo::Nokta::yeni(1.0, 2.0);
    print(ciz(n.kaydir(1.0)));
    let m = geo::Nokta { x: 5.0, y: 6.0 };
    print(m);
    let s: [geo::Sekil] = [geo::Daire(n, 1.0), geo::Sekil::Kare(m, 2.0), geo::Bos];
    print(geo::hepsi(s));
    for x in s {
        match x {
            geo::Daire(_, r) => print("daire {r}"),
            geo::Sekil::Kare(p, _) => print("kare {p.x}"),
            geo::Bos => print("boş"),
        }
    }
    print(geo::PI);
    print(geo::kare(3.0));
    print(cz::kare(3.0));
    print(kare(3));
    print(Nokta { ad: "yerel" });
    print(cz::Nokta { piksel: 7 });
    print(geo::golge());
    let f = geo::kare;
    print(f(2.0));
    let a: dyn geo::Alanli = geo::Kare(m, 3.0);
    print(a.alan());
    let Some(t) = Some(geo::Bos) else { return };
    print(t == geo::Sekil::Bos);
    ikinci();
}

// iç içe modüller, generic'ler, trait'ler, döngüsel içe aktarma
import "moduller/model.al" as model;
import "moduller/yigin.al" as y;
import "moduller/yigin.al" as y2;
import "moduller/a.al" as a;
import "moduller/c.al";

struct Kisi {
    ad: str,
}

impl y::Adli for Kisi {
    fn ad(self) -> str {
        return "kişi " + self.ad;
    }
}

fn adlar<T: y::Adli>(xs: [T]) -> [str] {
    return xs.map(fn(x: T) => x.ad());
}

fn ikinci() {
    let d = model::depo();
    print(d);
    print(y::ilk(d));
    let b: y2::Yigin<int> = y::Yigin::bos();
    print(b.it(1).it(2));
    print(adlar([Kisi { ad: "Ada" }]));
    print(adlar(d.xs));
    let z: [dyn y::Adli] = [Kisi { ad: "Can" }, model::Urun { ad: "kiraz" }];
    for k in z {
        print(k.ad());
    }
    print(a::yap(2));
    let x: a::A = c_yap();
    print(x.n);
}
