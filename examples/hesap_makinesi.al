// Küçük bir hesap makinesi: sözcük çözümleyici + özyinelemeli ayrıştırıcı.
// enum, match, Result, '?' ve inout'un birlikte kullanımını gösterir.

enum Token {
    Sayi(int),
    Arti,
    Eksi,
    Carpi,
    Bolu,
    AcParantez,
    KapaParantez,
}

fn rakam_mi(c: str) -> bool {
    return "0123456789".contains(c) && c.len() == 1;
}

fn sozcukle(metin: str) -> Result<[Token], str> {
    var tokenlar: [Token] = [];
    let harfler = metin.chars();
    var i = 0;
    while i < harfler.len() {
        let c = harfler[i];
        if c == " " {
            i += 1;
            continue;
        }
        if rakam_mi(c) {
            var n = 0;
            while i < harfler.len() && rakam_mi(harfler[i]) {
                n = n * 10 + parse_int(harfler[i]).unwrap();
                i += 1;
            }
            tokenlar.push(Sayi(n));
            continue;
        }
        match c {
            "+" => tokenlar.push(Arti),
            "-" => tokenlar.push(Eksi),
            "*" => tokenlar.push(Carpi),
            "/" => tokenlar.push(Bolu),
            "(" => tokenlar.push(AcParantez),
            ")" => tokenlar.push(KapaParantez),
            _ => return Err("beklenmeyen karakter '{c}'"),
        }
        i += 1;
    }
    return Ok(tokenlar);
}

struct Ayristirici {
    tokenlar: [Token],
    konum: int,
}

impl Ayristirici {
    fn bak(self) -> Option<Token> {
        if self.konum < self.tokenlar.len() {
            return Some(self.tokenlar[self.konum]);
        }
        return None;
    }

    // ifade := terim (('+' | '-') terim)*
    fn ifade(inout self) -> Result<int, str> {
        var sol = self.terim()?;
        while true {
            match self.bak() {
                Some(Arti) => {
                    self.konum += 1;
                    sol += self.terim()?;
                }
                Some(Eksi) => {
                    self.konum += 1;
                    sol -= self.terim()?;
                }
                _ => break,
            }
        }
        return Ok(sol);
    }

    // terim := carpan (('*' | '/') carpan)*
    fn terim(inout self) -> Result<int, str> {
        var sol = self.carpan()?;
        while true {
            match self.bak() {
                Some(Carpi) => {
                    self.konum += 1;
                    sol *= self.carpan()?;
                }
                Some(Bolu) => {
                    self.konum += 1;
                    let sag = self.carpan()?;
                    if sag == 0 {
                        return Err("sıfıra bölme");
                    }
                    sol /= sag;
                }
                _ => break,
            }
        }
        return Ok(sol);
    }

    // carpan := sayı | '-' carpan | '(' ifade ')'
    fn carpan(inout self) -> Result<int, str> {
        let t = self.bak();
        self.konum += 1;
        match t {
            Some(Sayi(n)) => return Ok(n),
            Some(Eksi) => return Ok(-self.carpan()?),
            Some(AcParantez) => {
                let v = self.ifade()?;
                match self.bak() {
                    Some(KapaParantez) => {
                        self.konum += 1;
                        return Ok(v);
                    }
                    _ => return Err("')' bekleniyordu"),
                }
            }
            _ => return Err("sayı ya da '(' bekleniyordu"),
        }
    }
}

fn hesapla(metin: str) -> Result<int, str> {
    var a = Ayristirici { tokenlar: sozcukle(metin)?, konum: 0 };
    let sonuc = a.ifade()?;
    if a.konum != a.tokenlar.len() {
        return Err("fazladan karakter var");
    }
    return Ok(sonuc);
}

fn main() {
    let ornekler = ["1 + 2 * 3", "(1 + 2) * 3", "100 / (4 - 4)", "-(2 + 3) * 4", "2 * (3 + 4", "7 & 3", "42"];
    for o in ornekler {
        match hesapla(o) {
            Ok(v) => print("{o} = {v}"),
            Err(e) => print("{o} -> hata: {e}"),
        }
    }
}
