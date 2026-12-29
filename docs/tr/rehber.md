# alang Öğrenme Rehberi

Bu rehber alang'ı sıfırdan öğretir. Her bölüm bir öncekinin üzerine kurulur. Bölüm sonlarındaki alıştırmaları yapmanızı öneririz. Rehberdeki tüm örnekler derleyicinin testlerinden geçmiştir; kopyalayıp doğrudan çalıştırabilirsiniz.

Dilin tüm ayrıntılarına bakmak isterseniz [Dil Başvuru Kılavuzu](referans.md)'na göz atın.

## İçindekiler

1. [Kurulum ve ilk program](#1-kurulum-ve-ilk-program)
2. [Değişkenler ve tipler](#2-değişkenler-ve-tipler)
3. [İşleçler](#3-işleçler)
4. [Metinler](#4-metinler)
5. [Kontrol akışı](#5-kontrol-akışı)
6. [Fonksiyonlar](#6-fonksiyonlar)
7. [Diziler](#7-diziler)
8. [Struct'lar ve metotlar](#8-structlar-ve-metotlar)
9. [Enum'lar ve match](#9-enumlar-ve-match)
10. [Hata yönetimi: Option, Result ve ?](#10-hata-yönetimi-option-result-ve-)
11. [Generic'ler](#11-genericler)
12. [Map (sözlük)](#12-map-sözlük)
13. [Modüller](#13-modüller)
14. [Giriş/çıkış](#14-girişçıkış)
15. [Bellek modeli: alang nasıl güvenli kalır?](#15-bellek-modeli-alang-nasıl-güvenli-kalır)
16. [Derleyiciyi kullanmak](#16-derleyiciyi-kullanmak)
17. [Sırada ne var?](#17-sırada-ne-var)

---

## 1. Kurulum ve ilk program

alang derleyicisi Rust ile yazılmıştır ve programlarınızı C'ye çevirir. Gerekenler:

- [Rust](https://rustup.rs) (derleyiciyi derlemek için)
- Bir C derleyicisi: macOS'ta `xcode-select --install`, Linux'ta `gcc` ya da `clang`

```sh
cd alang
cargo build --release
# isterseniz PATH'e ekleyin:
cp target/release/alang /usr/local/bin/
```

`merhaba.al` adında bir dosya oluşturun:

```alang
fn main() {
    print("Merhaba, dünya!");
}
```

Çalıştırın:

```sh
alang run merhaba.al
```

Bu kadar. Her alang programı bir `main` fonksiyonuyla başlar. `print` verdiğiniz değeri yazar ve satır sonuna geçer.

Çalıştırılabilir bir dosya üretmek için `build` komutunu kullanın:

```sh
alang build merhaba.al      # ./merhaba dosyasını üretir
./merhaba
```

> **VS Code kullanıyorsanız:** `editors/vscode` klasörünü `~/.vscode/extensions/alang.alang-1.0.0` olarak kopyalayın ya da bağlayın. `.al` dosyaları renklendirilir.

---

## 2. Değişkenler ve tipler

### let ve var

```alang
fn main() {
    let ad = "Ayşe";     // değiştirilemez
    var yas = 30;        // değiştirilebilir
    yas = yas + 1;
    print(ad);
    print(yas);
}
```

- `let` ile tanımlanan değişken **değiştirilemez**. Yanlışlıkla değiştirmeye çalışırsanız derleyici sizi uyarır.
- `var` ile tanımlanan değişken değiştirilebilir.

Varsayılan olarak `let` kullanın; `var`'ı yalnızca gerçekten değiştireceğiniz değerler için kullanın. Bu alışkanlık kodu okunur ve güvenli tutar.

### Temel tipler

| Tip | Açıklama | Örnek |
|---|---|---|
| `int` | 64 bit işaretli tamsayı | `42`, `-7`, `1_000_000` |
| `float` | 64 bit ondalıklı sayı | `3.14`, `2.5e-3` |
| `bool` | doğru/yanlış | `true`, `false` |
| `str` | UTF-8 metin | `"merhaba"` |

alang tipleri kendisi çıkarır, ama isterseniz açıkça yazabilirsiniz:

```alang
fn main() {
    let a: int = 10;
    let b: float = 2.5;
    let c: bool = true;
    let d: str = "alang";
    print("{a} {b} {c} {d}");
}
```

### Sabitler

Program genelinde kullanılan değerler için `const` kullanılır. Sabitler fonksiyonların dışında tanımlanır ve tipleri her zaman yazılır:

```alang
const PI: float = 3.14159;
const MAKS_DENEME: int = 3;

fn main() {
    print(PI * 2.0);
    print(MAKS_DENEME);
}
```

### Gölgeleme yok

Bazı dillerin aksine alang aynı adı iki kez tanımlamaya izin vermez:

```alang
fn main() {
    let x = 1;
    // let x = 2;   // HATA: 'x' zaten tanımlı (alang gölgelemeye izin vermez)
    print(x);
}
```

Bu kural bir adın her zaman tek bir şeyi göstermesini sağlar.

### Yorumlar

```alang
// tek satırlık yorum
/* çok
   satırlı yorum */
fn main() {}
```

**Alıştırma 2.1:** Adınızı, yaşınızı ve boyunuzu (metre, `float`) değişkenlere koyup tek bir satırda yazdırın.

---

## 3. İşleçler

```alang
fn main() {
    print(7 + 3);     // 10
    print(7 - 3);     // 4
    print(7 * 3);     // 21
    print(7 / 3);     // 2   (tamsayı bölmesi)
    print(7 % 3);     // 1   (kalan)
    print(7.0 / 2.0); // 3.5

    print(3 < 5 && 5 < 10);   // true
    print(!(1 == 1) || false); // false

    var n = 10;
    n += 5;    // n = n + 5
    n -= 3;
    n *= 2;
    n /= 4;
    n %= 4;
    print(n);
}
```

### int ve float karışmaz

alang int ve float'ı gizlice birbirine çevirmez. Dönüşümü siz yaparsınız:

```alang
fn main() {
    let adet = 3;
    let fiyat = 2.5;
    // let toplam = adet * fiyat;          // HATA
    let toplam = to_float(adet) * fiyat;  // 7.5
    print(toplam);
    print(to_int(7.9));                   // 7 (kesirli kısım atılır)
}
```

### Taşma güvenliği

Tamsayı taşması, sıfıra bölme ve geçersiz dizi indeksi gibi durumlar alang'da **tanımsız davranış değildir**. Program anlaşılır bir mesajla durur ("panik"):

```text
panik: toplama taşması
```

Panikle biten bir program 101 çıkış koduyla sonlanır.

İşleç önceliği (yüksekten düşüğe): `!` ve tekli `-`, ardından `* / %`, `+ -`, `< <= > >=`, `== !=`, `&&`, `||`.

---

## 4. Metinler

```alang
fn main() {
    let ad = "Dünya";
    let selam = "Merhaba, " + ad + "!";   // birleştirme
    print(selam);

    // metne değer yerleştirme: süslü parantez içine herhangi bir ifade
    let x = 6;
    print("{x} kere 7 = {x * 7}");
    print("düz süslü parantez için çift yazın: {{ }}");
}
```

Metne yerleştirilen ifade herhangi bir tipte olabilir; diziler, struct'lar ve enum'lar okunaklı biçimde yazılır. Tek kısıt şu: süslü parantezin içinde tırnak işareti kullanamazsınız. Gerekirse değeri önce bir değişkene koyun.

### Metin metotları

```alang
fn main() {
    let s = "  Merhaba alang  ";
    print(s.trim());                  // "Merhaba alang"
    print(s.trim().upper());          // "MERHABA ALANG"
    print(s.trim().lower());
    print(s.len());                   // bayt sayısı
    print(s.contains("alang"));       // true
    print("a,b,c".split(","));        // ["a", "b", "c"]
    print("kedi".replace("k", "t"));  // "tedi"
    print("ab".repeat(3));            // "ababab"
    print("merhaba".substr(0, 3));    // "mer"
    print("merhaba".starts_with("me"));
    print("merhaba".ends_with("ba"));
    print("merhaba".find("ha"));      // Some(3)
    print("çiğ".chars());             // ["ç", "i", "ğ"]
}
```

Metinler hakkında bilmeniz gerekenler:

- `len()` ve `substr()` **bayt** tabanlıdır. Türkçe karakterler UTF-8'de 2 bayt yer kaplar. Karakter karakter çalışmak için `chars()` kullanın.
- `upper()` ve `lower()` yalnızca ASCII harfleri dönüştürür.
- Metinler değiştirilemez. Metotlar yeni bir metin döndürür.

Karşılaştırma için `==`, `!=`, `<`, `>` kullanılabilir; `<` ve `>` sözlük sırasına göre karşılaştırır.

---

## 5. Kontrol akışı

### if / else

```alang
fn main() {
    let not = 75;
    if not >= 90 {
        print("AA");
    } else if not >= 70 {
        print("BB");
    } else {
        print("geliştirilmeli");
    }
}
```

Koşulun etrafına parantez gerekmez, ama süslü parantezler zorunludur. Koşul mutlaka `bool` olmalıdır; `if 1 { }` geçersizdir.

### while

```alang
fn main() {
    var i = 0;
    while i < 3 {
        print(i);
        i += 1;
    }
}
```

### for: aralık ve dizi üzerinde

```alang
fn main() {
    for i in 0..5 {          // 0, 1, 2, 3, 4  (5 hariç)
        write("{i} ");
    }
    print("");

    let meyveler = ["elma", "armut", "kiraz"];
    for m in meyveler {
        print(m);
    }

    for _ in 0..2 {          // değişkene ihtiyacınız yoksa _
        print("tekrar");
    }
}
```

`write`, `print` gibidir ama satır sonuna geçmez.

### break ve continue

```alang
fn main() {
    for i in 0..10 {
        if i % 2 == 0 {
            continue;   // çift sayıları atla
        }
        if i > 7 {
            break;      // döngüden çık
        }
        print(i);
    }
}
```

Sonsuz döngü için `while true { ... }` yazılır; döngüden `break` ya da `return` ile çıkılır.

**Alıştırma 5.1:** 1'den 30'a kadar sayıları yazdırın. 3'e bölünenler yerine "Fizz", 5'e bölünenler yerine "Buzz", ikisine birden bölünenler yerine "FizzBuzz" yazın.

---

## 6. Fonksiyonlar

```alang
fn topla(a: int, b: int) -> int {
    return a + b;
}

fn selamla(ad: str) {
    print("Merhaba {ad}");
}

fn main() {
    print(topla(2, 3));
    selamla("Ali");
}
```

- Parametre tipleri her zaman yazılır.
- Dönüş tipi `->` ile belirtilir. Değer döndürmeyen fonksiyonlarda dönüş tipi yazılmaz.
- Değer döndüren bir fonksiyon her yolda `return` etmelidir; derleyici bunu denetler.
- Fonksiyonlar dosyada hangi sırada tanımlandıklarından bağımsız olarak çağrılabilir.

### Özyineleme

```alang
fn faktoriyel(n: int) -> int {
    if n <= 1 {
        return 1;
    }
    return n * faktoriyel(n - 1);
}

fn main() {
    print(faktoriyel(10));
}
```

### Parametreler kopyadır; inout yerinde değiştirir

Fonksiyona geçirilen değer fonksiyonun **kendi kopyasıdır** ve fonksiyon içinde değiştirilemez. Çağıranın değişkenini değiştirmek istiyorsanız parametreyi `inout` olarak işaretleyin ve çağırırken başına `&` koyun:

```alang
fn arttir(inout n: int) {
    n += 1;
}

fn takas(inout a: str, inout b: str) {
    let t = a;
    a = b;
    b = t;
}

fn main() {
    var sayac = 0;
    arttir(&sayac);
    arttir(&sayac);
    print(sayac);       // 2

    var x = "sol";
    var y = "sağ";
    takas(&x, &y);
    print("{x} {y}");   // sağ sol
}
```

`&` işaretini çağrıda yazmak zorunludur. Böylece kodu okuyan biri bir değişkenin değişebileceğini çağrıya bakarak anlar.

**Dışlayıcılık kuralı:** Aynı değişken bir çağrıya iki kez `inout` olarak geçirilemez. `takas(&x, &x)` derleme hatasıdır. Bu kural, iki farklı adın aynı belleği göstermesini (aliasing) imkânsız kılar. Ayrıntılar [Bölüm 15](#15-bellek-modeli-alang-nasıl-güvenli-kalır)'te.

---

## 7. Diziler

`[T]` T tipinde elemanlardan oluşan, büyüyüp küçülebilen bir dizidir.

```alang
fn main() {
    var sayilar = [5, 3, 8];
    sayilar.push(1);              // sona ekle
    print(sayilar);               // [5, 3, 8, 1]
    print(sayilar[0]);            // 5
    sayilar[1] = 30;              // elemanı değiştir
    print(sayilar.len());         // 4

    let son = sayilar.pop();      // sondan çıkar: 1
    sayilar.insert(0, 99);        // başa ekle
    let ilk = sayilar.remove(0);  // 0. elemanı çıkar: 99
    print("{son} {ilk} {sayilar}");

    sayilar.sort();
    print(sayilar);               // [5, 8, 30]
    print(sayilar.contains(8));   // true
    print(sayilar.index_of(30));  // Some(2)
    print(sayilar.slice(0, 2));   // [5, 8]
    sayilar.reverse();
    print(sayilar + [1, 2]);      // birleştirme

    let bos: [str] = [];          // boş dizinin tipi yazılmalı
    print(bos.len());

    let kelimeler = ["a", "b", "c"];
    print(kelimeler.join("-"));   // "a-b-c"
}
```

Sınır dışı indeks programı panikle durdurur, bellek bozulmaz:

```text
panik: indeks sınır dışı: indeks 3, uzunluk 3
```

### Diziler değerdir

Bu, alang'ın en önemli özelliklerinden biridir: **bir diziyi başka bir değişkene atamak onu kopyalar.**

```alang
fn main() {
    var a = [1, 2, 3];
    let b = a;        // b, a'nın kopyası
    a.push(4);
    print(a);         // [1, 2, 3, 4]
    print(b);         // [1, 2, 3]   (değişmedi)
}
```

Bu kopyalama ucuzdur. alang diziyi gerçekten yalnızca biri onu değiştirdiğinde kopyalar (copy-on-write). Fonksiyonlara büyük diziler geçirmekten çekinmeyin.

### İç içe diziler

```alang
fn main() {
    var izgara: [[int]] = [];
    for i in 0..3 {
        var satir: [int] = [];
        for j in 0..3 {
            satir.push(i * 3 + j);
        }
        izgara.push(satir);
    }
    izgara[1][1] = 0;
    print(izgara);
}
```

**Alıştırma 7.1:** Bir `[int]` alıp en büyük ve en küçük elemanın farkını döndüren `aralik` fonksiyonunu yazın.

---

## 8. Struct'lar ve metotlar

Struct, ilgili değerleri tek bir tipte toplar:

```alang
struct Ogrenci {
    ad: str,
    notlar: [int],
}

fn ortalama(o: Ogrenci) -> float {
    var toplam = 0;
    for n in o.notlar {
        toplam += n;
    }
    return to_float(toplam) / to_float(o.notlar.len());
}

fn main() {
    var o = Ogrenci { ad: "Zeynep", notlar: [90, 85] };
    o.notlar.push(100);
    print(o);                 // Ogrenci { ad: "Zeynep", notlar: [90, 85, 100] }
    print(o.ad);
    print(ortalama(o));
}
```

Struct'lar da değerdir: `let kopya = o;` bağımsız bir kopya oluşturur. Aynı tipteki iki struct `==` ile karşılaştırılabilir.

### impl ile metotlar

```alang
struct Dikdortgen {
    en: float,
    boy: float,
}

impl Dikdortgen {
    // statik fonksiyon (self yok): Dikdortgen::kare(3.0)
    fn kare(kenar: float) -> Dikdortgen {
        return Dikdortgen { en: kenar, boy: kenar };
    }

    // self: değeri okur
    fn alan(self) -> float {
        return self.en * self.boy;
    }

    // inout self: değeri yerinde değiştirir
    fn buyut(inout self, kat: float) {
        self.en *= kat;
        self.boy *= kat;
    }
}

fn main() {
    var d = Dikdortgen::kare(2.0);
    print(d.alan());     // 4.0
    d.buyut(3.0);        // d 'var' olmalı
    print(d);            // Dikdortgen { en: 6.0, boy: 6.0 }
}
```

- `self` parametresi değeri okur (bir kopya).
- `inout self` parametresi değeri yerinde değiştirir. Bu tür metotlar yalnızca `var` ile tanımlanmış değişkenler üzerinde çağrılabilir. Burada `&` yazmanız gerekmez; metot çağrısı bunu kendisi yapar.
- `self` almayan fonksiyonlar `Tip::fonksiyon(...)` biçiminde çağrılır.

---

## 9. Enum'lar ve match

Enum, bir değerin alabileceği seçenekleri tanımlar. Seçenekler (varyantlar) değer taşıyabilir:

```alang
enum Sekil {
    Daire(float),
    Dikdortgen(float, float),
    Nokta,
}

fn alan(s: Sekil) -> float {
    match s {
        Daire(r) => return 3.14159 * r * r,
        Dikdortgen(en, boy) => return en * boy,
        Nokta => return 0.0,
    }
}

fn main() {
    let sekiller = [Sekil::Daire(1.0), Dikdortgen(2.0, 3.0), Nokta];
    for s in sekiller {
        print("{s}: {alan(s)}");
    }
}
```

- Varyantlara `Sekil::Daire(1.0)` biçiminde ya da (ad başka bir enum'da yoksa) kısaca `Daire(1.0)` biçiminde erişilir.
- `match` bir değeri desenlerle karşılaştırır. Eşleşen ilk kol çalışır.
- Kol gövdesi tek bir deyim (`=> return x,`) ya da süslü parantezli bir blok (`=> { ... }`) olabilir.

### Kapsayıcılık

Derleyici `match`'in **tüm durumları** kapsadığını denetler:

```text
hata: match tüm durumları kapsamıyor (eksik: Nokta); eksikleri ekleyin ya da '_' kolu kullanın
```

Böylece enum'a yeni bir varyant eklediğinizde güncellenmesi gereken her yeri derleyici size gösterir.

### Desen türleri

```alang
enum Komut {
    Git(int, int),
    Soyle(str),
    Dur,
}

fn calistir(k: Komut) {
    match k {
        Git(0, 0) => print("yerinde kal"),       // iç içe sabit desen
        Git(x, _) => print("x = {x}'e git"),     // _ : önemsiz
        Soyle("merhaba") => print("selam!"),
        Soyle(metin) => print(metin),
        Dur => print("dur"),
    }
}

fn gun(n: int) -> str {
    match n {
        1 => return "Pazartesi",
        6 | 7 => return "Hafta sonu",            // birden fazla desen
        _ => return "Hafta içi",                 // geri kalan her şey
    }
}

fn main() {
    calistir(Git(0, 0));
    calistir(Git(5, 2));
    calistir(Soyle("merhaba"));
    calistir(Soyle("nasılsın"));
    calistir(Dur);
    print(gun(7));
}
```

Desen türleri:

| Desen | Anlamı |
|---|---|
| `_` | her şeyle eşleşir |
| `x` | her şeyle eşleşir ve değeri `x`'e bağlar |
| `42`, `-1`, `"metin"`, `true` | sabit değerle eşleşir |
| `Varyant`, `Varyant(p1, p2)` | varyantla eşleşir; alt desenler iç içe olabilir |
| `Enum::Varyant(...)` | tam adla yazılmış varyant |
| `d1 \| d2` | desenlerden biriyle eşleşir (değişken bağlayamaz) |

`int` ve `str` üzerindeki `match` ifadeleri bir `_` kolu gerektirir. İç içe sabit içeren kollar (`Some(0)` gibi) kapsayıcılık hesabında o varyantı tam kapsamış sayılmaz.

---

## 10. Hata yönetimi: Option, Result ve ?

alang'da `null` yoktur ve istisna (exception) mekanizması yoktur. Bunların yerine iki standart enum kullanılır.

### Option: değer olabilir de olmayabilir de

```text
enum Option<T> { Some(T), None }
```

```alang
fn ilk_cift(xs: [int]) -> Option<int> {
    for x in xs {
        if x % 2 == 0 {
            return Some(x);
        }
    }
    return None;
}

fn main() {
    match ilk_cift([1, 3, 4]) {
        Some(x) => print("bulundu: {x}"),
        None => print("yok"),
    }
    print(ilk_cift([1, 3]).unwrap_or(-1));   // -1
    print(ilk_cift([2]).unwrap());           // 2
    print(ilk_cift([1]).is_none());          // true
}
```

### Result: başarı ya da hata

```text
enum Result<T, E> { Ok(T), Err(E) }
```

```alang
fn bol(a: int, b: int) -> Result<int, str> {
    if b == 0 {
        return Err("sıfıra bölünemez");
    }
    return Ok(a / b);
}

fn main() {
    match bol(10, 2) {
        Ok(v) => print("sonuç {v}"),
        Err(e) => print("hata: {e}"),
    }
    print(bol(1, 0));              // Err("sıfıra bölünemez")
}
```

### ? operatörü

`?`, hata durumunu otomatik olarak yukarı iletir. Değer `Err` (ya da `None`) ise fonksiyon hemen o hatayla döner. Aksi halde içindeki değeri verir:

```alang
fn bol(a: int, b: int) -> Result<int, str> {
    if b == 0 {
        return Err("sıfıra bölünemez");
    }
    return Ok(a / b);
}

fn hesapla(a: int, b: int, c: int) -> Result<int, str> {
    let x = bol(a, b)?;      // hata varsa burada döner
    let y = bol(x, c)?;
    return Ok(x + y);
}

fn main() {
    print(hesapla(100, 5, 2));   // Ok(30)
    print(hesapla(1, 0, 2));     // Err("sıfıra bölünemez")
}
```

`?` yalnızca aynı türü (Option içinde Option, Result içinde aynı hata tipli Result) döndüren fonksiyonlarda kullanılabilir.

### Yardımcı metotlar

| Option | Result |
|---|---|
| `is_some()`, `is_none()` | `is_ok()`, `is_err()` |
| `unwrap()`: değer yoksa panik | `unwrap()`, `unwrap_err()` |
| `expect("mesaj")` | `expect("mesaj")` |
| `unwrap_or(varsayılan)` | `unwrap_or(varsayılan)` |
| | `ok()`: `Option<T>`'ye çevirir |

> `unwrap()` "burada hata olamaz" demektir. Emin değilseniz `match`, `unwrap_or` ya da `?` kullanın.

---

## 11. Generic'ler

Generic'ler aynı kodu farklı tiplerle kullanmanızı sağlar.

### Generic fonksiyonlar

```alang
fn en_buyuk<T>(xs: [T]) -> Option<T> {
    if xs.len() == 0 {
        return None;
    }
    var m = xs[0];
    for x in xs {
        if x > m {
            m = x;
        }
    }
    return Some(m);
}

fn main() {
    print(en_buyuk([3, 9, 2]));              // Some(9)
    print(en_buyuk(["elma", "zeytin"]));     // Some("zeytin")
    print(en_buyuk([1.5, 0.5]));             // Some(1.5)
}
```

`T`'nin ne olduğunu derleyici argümanlardan çıkarır. Generic fonksiyonlar **şablon** gibi çalışır: her tip için ayrı bir kopya üretilir ve o tiple denetlenir. `en_buyuk` fonksiyonunu `>` ile karşılaştırılamayan bir tiple çağırırsanız hata çağrının yapıldığı tip için raporlanır. Çalışma zamanında hiçbir ek maliyet yoktur.

### Generic struct'lar ve metotlar

```alang
struct Yigin<T> {
    elemanlar: [T],
}

impl<T> Yigin<T> {
    fn yeni() -> Yigin<T> {
        return Yigin { elemanlar: [] };
    }

    fn it(inout self, x: T) {
        self.elemanlar.push(x);
    }

    fn cek(inout self) -> Option<T> {
        if self.elemanlar.len() == 0 {
            return None;
        }
        return Some(self.elemanlar.pop());
    }
}

fn main() {
    var y: Yigin<str> = Yigin::yeni();   // T = str (tip notundan)
    y.it("a");
    y.it("b");
    print(y.cek());                      // Some("b")
}
```

### Tip çıkarımı

Derleyici tip parametrelerini argümanlardan ve beklenen tipten çıkarır. Çıkaramazsa tip notu ister:

```alang
fn main() {
    let a: Option<int> = None;   // None tek başına yetmez: tip notu gerekli
    let b = Some(5);             // Option<int> olduğu belli
    print(a == None);
    print(b);
}
```

Prelude'da hazır generic fonksiyonlar da bulunur: `min(a, b)` ve `max(a, b)`.

---

## 12. Map (sözlük)

`Map<K, V>` anahtarları değerlere eşler:

```alang
fn main() {
    var notlar: Map<str, int> = Map::new();
    notlar.set("Ali", 85);
    notlar.set("Ayşe", 92);
    notlar.set("Ali", 90);               // günceller

    print(notlar.get("Ali"));            // Some(90)
    print(notlar.get("Mehmet"));         // None
    print(notlar.get_or("Mehmet", 0));   // 0
    print(notlar.has("Ayşe"));           // true
    print(notlar.len());                 // 2

    for ad in notlar.keys() {
        print("{ad}: {notlar.get(ad).unwrap()}");
    }
    print(notlar.remove("Ali"));         // Some(90)
}
```

Map anahtarları eklenme sırasını korur. Mevcut uygulama basittir: arama doğrusal zamanda (O(n)) yapılır. Birkaç bin elemana kadar idealdir.

---

## 13. Modüller

Programınızı birden fazla dosyaya bölebilirsiniz. `import` belirtilen dosyadaki her şeyi (fonksiyonlar, tipler, sabitler) kullanılabilir hale getirir:

```text
// geometri.al
const PI: float = 3.141592653589793;

struct Daire { r: float }

impl Daire {
    fn alan(self) -> float { return PI * self.r * self.r; }
}
```

```text
// ana.al
import "geometri.al";

fn main() {
    let d = Daire { r: 2.0 };
    print(d.alan());
}
```

- Yol, `import` deyimini içeren dosyanın klasörüne göre çözülür.
- Bir dosya birden fazla kez içe aktarılırsa yalnızca bir kez yüklenir.
- Tüm adlar ortak bir alanda bulunur; farklı dosyalarda aynı adda iki fonksiyon tanımlanamaz.

Tam bir örnek için `examples/moduller.al` dosyasına bakın.

---

## 14. Giriş/çıkış

```alang
fn main() {
    // komut satırı argümanları: alang run program.al bir iki
    let argumanlar = args();
    print(argumanlar);

    // dosyaya yazma ve dosyadan okuma
    match write_file("not.txt", "satır 1\nsatır 2") {
        Ok(n) => print("{n} bayt yazıldı"),
        Err(e) => print("yazılamadı: {e}"),
    }
    match read_file("not.txt") {
        Ok(icerik) => print(icerik.split("\n")),
        Err(e) => print("okunamadı: {e}"),
    }
}
```

Klavyeden (standart girişten) satır okumak için:

```alang
fn main() {
    write("Adınız: ");
    match read_line() {
        Some(ad) => print("Merhaba {ad}!"),
        None => print("giriş yok"),
    }
}
```

`read_line()` giriş bittiğinde `None` döndürür. Bu sayede tüm girişi bir döngüyle okuyabilirsiniz:

```alang
fn main() {
    var toplam = 0;
    while true {
        match read_line() {
            Some(satir) => toplam += parse_int(satir.trim()).unwrap_or(0),
            None => break,
        }
    }
    print("toplam: {toplam}");
}
```

Diğer yardımcılar: `parse_int(s)` ve `parse_float(s)` bir `Option` döndürür. `to_str(x)` herhangi bir değeri metne çevirir. `rand(a, b)` a ile b arasında (ikisi dahil) rastgele bir tamsayı üretir. `clock_ms()` milisaniye cinsinden zamanı verir. `exit(kod)` programı sonlandırır.

---

## 15. Bellek modeli: alang nasıl güvenli kalır?

alang'ın Rust ile aynı hedefi var: çöp toplayıcı olmadan bellek güvenliği. Ancak oraya farklı bir yoldan gider.

### Sorun

Bellek hatalarının çoğu **takma adlardan** (aliasing) doğar. İki farklı isim aynı belleği gösterir, biri belleği değiştirir ya da serbest bırakır, diğeri bundan habersiz kalır. Sarkan işaretçiler, kullanım sonrası serbest bırakma (use-after-free) ve veri yarışları bu şekilde oluşur.

Rust bunu **referansları izleyerek** çözer. Borrow checker ve lifetime'lar her referansın ne kadar yaşadığını ve kimin değiştirebildiğini derleme zamanında kanıtlar. Bu yaklaşım güçlüdür ama öğrenmesi zordur.

### alang'ın çözümü: değer semantiği

alang referansların **saklanmasına izin vermez**:

1. **Her değer bağımsızdır.** Atama ve parametre geçirme değeri mantıksal olarak kopyalar. `let b = a;` yazdıktan sonra `a` ve `b` birbirini asla etkilemez.
2. **Referans yalnızca `inout` ile ve yalnızca çağrı süresince vardır.** `inout` parametresi çağrı bitince ortadan kalkar; bir referansı bir değişkende, struct'ta ya da dizide saklamanın yolu yoktur. Bu yüzden sarkan referans oluşamaz ve lifetime yazmaya gerek kalmaz.
3. **Dışlayıcılık kuralı.** Bir değişken aynı çağrıya iki kez `inout` geçirilemez. Böylece bir fonksiyonun içinde iki farklı adın aynı değeri göstermesi imkânsız olur.

### Peki kopyalamak yavaş değil mi?

Değil. Diziler ve metinler **referans sayımı** ve **copy-on-write** ile tutulur:

- `let b = a;` gerçekte yalnızca bir sayacı artırır. Veri paylaşılır.
- Biri paylaşılan diziyi değiştirmek istediğinde (`a.push(4)`) ve dizinin başka bir sahibi varsa, önce kopya alınır. Tek sahip varsa değişiklik yerinde yapılır.
- Bir değerin son sahibi kapsam dışına çıktığında bellek **hemen** geri verilir. Çöp toplayıcı ve duraklama yoktur; bellek kullanımı belirlenimcidir.

Dışarıdan bakıldığında her şey kopyalanıyormuş gibi davranır, gerçekte ise yalnızca gerektiğinde kopyalama yapılır.

### Çalışma zamanı güvenliği

Derleme zamanında yakalanamayan durumlar tanımsız davranış yerine kontrollü bir **panik** üretir:

- tamsayı taşması ve sıfıra bölme
- dizi sınırı dışına erişim ve geçersiz aralık
- boş diziden `pop()`
- `None` ya da `Err` üzerinde `unwrap()`
- başarısız `assert`

### Rust ile karşılaştırma

| | Rust | alang |
|---|---|---|
| Bellek güvenliği | evet | evet |
| Çöp toplayıcı | yok | yok |
| Lifetime notasyonu | gerekebilir | hiç yok |
| Referans saklama | evet (borrow checker denetler) | hayır (`inout` yalnızca çağrı süresince) |
| Paylaşılan değiştirme | `&mut` kuralları | dışlayıcılık kuralı |
| Kopyalamanın maliyeti | açıkça `.clone()` | otomatik ve ucuz (copy-on-write) |
| Öğrenme eğrisi | dik | yumuşak |

Bu modelin bir bedeli de var: döngüsel veri yapıları (çift yönlü bağlı liste, ebeveynini gösteren ağaç düğümü) doğrudan kurulamaz. Bunlar indekslerle kurulur; örneğin düğümler bir dizide tutulur ve birbirlerini indeks numarasıyla gösterir. Bu teknik oyun motorlarında ve derleyicilerde zaten yaygın olarak kullanılır.

---

## 16. Derleyiciyi kullanmak

```sh
alang run dosya.al [argümanlar...]   # derle ve çalıştır
alang build dosya.al -o program      # çalıştırılabilir dosya üret
alang check dosya.al                 # yalnızca hataları denetle (hızlı)
alang emit-c dosya.al                # üretilen C kodunu göster
alang version
```

### Hata mesajlarını okumak

```text
hata: 'x' değiştirilemez; değiştirmek için 'var' ile tanımlayın (parametreler için 'inout')
 --> program.al:3:5
  |
3 |     x = 2;
  |     ^
```

Her hata dosya adını, satır ve sütun numarasını, ilgili kaynak satırını ve sorunun tam yerini gösteren bir işaretçiyi içerir. Derleyici bir seferde birden fazla hatayı raporlar (her fonksiyon için ilk hatayı).

### Ortam değişkenleri

- `CC`: kullanılacak C derleyicisi (varsayılan `cc`)
- `ALANG_CFLAGS`: C derleyicisine eklenecek bayraklar. Örneğin hata ayıklamak için:

```sh
ALANG_CFLAGS="-g -fsanitize=address" alang run program.al
```

---

## 17. Sırada ne var?

- `examples/` klasöründeki programları inceleyin. `hesap_makinesi.al` (sözcük çözümleyici ve ayrıştırıcı), `hayat_oyunu.al` ve `kelime_sayaci.al` dilin özelliklerini birlikte kullanır.
- Ayrıntılar için [Dil Başvuru Kılavuzu](referans.md)'na bakın.
- Kendi projelerinizi yazın: bir yapılacaklar listesi, bir metin tabanlı oyun, bir JSON ayrıştırıcı...

### Alıştırma çözümleri

<details>
<summary>2.1</summary>

```alang
fn main() {
    let ad = "Deniz";
    let yas = 25;
    let boy = 1.75;
    print("{ad}, {yas} yaşında, {boy} m");
}
```
</details>

<details>
<summary>5.1: FizzBuzz</summary>

```alang
fn main() {
    for i in 1..31 {
        if i % 15 == 0 {
            print("FizzBuzz");
        } else if i % 3 == 0 {
            print("Fizz");
        } else if i % 5 == 0 {
            print("Buzz");
        } else {
            print(i);
        }
    }
}
```
</details>

<details>
<summary>7.1</summary>

```alang
fn aralik(xs: [int]) -> int {
    var enb = xs[0];
    var enk = xs[0];
    for x in xs {
        enb = max(enb, x);
        enk = min(enk, x);
    }
    return enb - enk;
}

fn main() {
    print(aralik([4, 9, 1, 7]));   // 8
}
```
</details>
