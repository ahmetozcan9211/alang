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
12. [Trait'ler](#12-traitler)
13. [Kapanışlar](#13-kapanışlar)
14. [Map ve Set](#14-map-ve-set)
15. [Modüller](#15-modüller)
16. [Giriş/çıkış](#16-girişçıkış)
17. [Bellek modeli: alang nasıl güvenli kalır?](#17-bellek-modeli-alang-nasıl-güvenli-kalır)
18. [Derleyiciyi kullanmak](#18-derleyiciyi-kullanmak)
19. [Sırada ne var?](#19-sırada-ne-var)

---

## 1. Kurulum ve ilk program

> Hiçbir şey kurmadan denemek isterseniz [playground](https://ahmetozcan9211.github.io/alang/tr/playground.html) sayfasını açın: alang doğrudan tarayıcıda çalışır. Bu rehberdeki çalıştırılabilir örneklerin yanındaki **▶ Çalıştır** bağlantısı da örneği playground'da açar.

alang derleyicisi Rust ile yazılmıştır ve programlarınızı C'ye çevirir. Gerekenler:

- [Rust](https://rustup.rs) (derleyiciyi derlemek için)
- Bir C derleyicisi (GCC ya da Clang uyumlu): macOS'ta `xcode-select --install`, Linux'ta `gcc` ya da `clang`, Windows'ta aşağıdakilerden biri

C derleyicisi yalnızca `alang run` ve `alang build` için gerekir; `alang check` ve `alang interp` onsuz çalışır.

```sh
cd alang
cargo build --release
# isterseniz PATH'e ekleyin:
cp target/release/alang /usr/local/bin/
```

**Windows'ta:** MSVC (`cl.exe`) desteklenmez; GCC ya da Clang uyumlu bir derleyici gerekir. Seçenekler:

- [LLVM](https://github.com/llvm/llvm-project/releases) kurun (`winget install LLVM.LLVM`); `clang` PATH'e eklenir.
- [MSYS2](https://www.msys2.org) ile MinGW-w64 GCC kurun (`pacman -S mingw-w64-ucrt-x86_64-gcc`) ve `...\msys64\ucrt64\bin` klasörünü PATH'e ekleyin.
- Tek dosyalık [Zig](https://ziglang.org/download/) arşivini açın ve derleyici olarak gösterin: `set CC=zig cc` (PowerShell'de `$env:CC = "zig cc"`).

`CC` verilmemişse alang sırayla `cc`, `gcc` ve `clang` komutlarını dener. Derleyici `target\release\alang.exe` olur; onu PATH'teki bir klasöre kopyalayın.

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
alang build merhaba.al      # ./merhaba dosyasını üretir (Windows'ta merhaba.exe)
./merhaba
```

> **VS Code kullanıyorsanız:** `editors/vscode` klasörünü `~/.vscode/extensions/alang.alang` olarak kopyalayın ya da bağlayın (`ln -s "$PWD/editors/vscode" ~/.vscode/extensions/alang.alang`) ve VS Code'u yeniden başlatın. Renklendirmenin yanında yazarken hatalar altı çizili görünür, üzerine gelince tip bilgisi çıkar ve tanıma gidebilirsiniz ([Bölüm 18](#18-derleyiciyi-kullanmak)).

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

**Dışlayıcılık kuralı:** Aynı değişken bir çağrıya iki kez `inout` olarak geçirilemez. `takas(&x, &x)` derleme hatasıdır. Bu kural, iki farklı adın aynı belleği göstermesini (aliasing) imkânsız kılar. Ayrıntılar [Bölüm 17](#17-bellek-modeli-alang-nasıl-güvenli-kalır)'te.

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

`sort()` `int`, `float` ve `str` dizilerinde ve `Ord` trait'ini uygulayan her tipin dizisinde çalışır ([Bölüm 12](#12-traitler)). Kapanış alan `map`, `filter`, `fold` gibi metotlar [Bölüm 13](#13-kapanışlar)'te.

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
fn en_buyuk<T: Ord>(xs: [T]) -> Option<T> {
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

`T`'nin ne olduğunu derleyici argümanlardan çıkarır. `T: Ord` bir **trait sınırıdır**: "`T` hangi tip olursa olsun `>` ile karşılaştırılabilmeli" demektir. Sınır olmadan generic gövdede `>` kullanılamaz, çünkü her tip sıralanabilir değildir. Trait'leri [Bölüm 12](#12-traitler)'de ayrıntılı göreceğiz.

Generic fonksiyonlar iki kez denetlenir: önce `T` henüz bilinmezken (yalnızca sınırların izin verdiği işlemler kullanılabilir), sonra her somut tip için. Derleyici her tip için ayrı bir kopya üretir, bu yüzden çalışma zamanında hiçbir ek maliyet yoktur.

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

Prelude'da hazır generic fonksiyonlar da bulunur: `min(a, b)` ve `max(a, b)` (ikisi de `T: Ord` ister).

---

## 12. Trait'ler

Trait, birden fazla tipin paylaştığı bir **davranışı** tanımlar: "alanı hesaplanabilir", "metne çevrilebilir", "sıralanabilir" gibi. Trait yalnızca metot imzalarını, isterseniz varsayılan gövdeleri de içerir. Tipler bu metotları `impl Trait for Tip` ile sağlar.

### Trait tanımlamak ve uygulamak

```alang
trait Sekil {
    fn alan(self) -> float;
    fn ad(self) -> str;

    // varsayılan metot: uygulayan tip isterse kendi sürümünü yazar
    fn tanit(self) -> str {
        return "{self.ad()}, alan {self.alan()}";
    }
}

struct Daire {
    r: float,
}

struct Dikdortgen {
    en: float,
    boy: float,
}

impl Sekil for Daire {
    fn alan(self) -> float {
        return 3.14159 * self.r * self.r;
    }
    fn ad(self) -> str {
        return "daire";
    }
}

impl Sekil for Dikdortgen {
    fn alan(self) -> float {
        return self.en * self.boy;
    }
    fn ad(self) -> str {
        return "dikdörtgen";
    }
    fn tanit(self) -> str {
        return "{self.en} x {self.boy} dikdörtgen";
    }
}

fn main() {
    let d = Daire { r: 1.0 };
    let k = Dikdortgen { en: 2.0, boy: 3.0 };
    print(d.tanit());      // daire, alan 3.14159
    print(k.tanit());      // 2.0 x 3.0 dikdörtgen
    print(k.alan());       // 6.0
}
```

- Gövdesi olmayan (`;` ile biten) metotlar **zorunludur**. Uygulamada eksik kalırsa derleyici hangi metodun eksik olduğunu söyler.
- Gövdesi olan metotlar **varsayılandır**: uygulayan tip yazmazsa trait'teki sürüm kullanılır.
- Uygulamadaki imza trait'tekiyle birebir aynı olmalıdır (parametreler, `inout self` ve dönüş tipi).
- Trait metotları tipin kendi metotları gibi çağrılır. Bir tipte aynı adda iki metot olamaz.

### Trait sınırları

Generic bir fonksiyonda `T: Trait` yazarak "`T`, bu trait'i uygulayan herhangi bir tip olabilir" dersiniz. Fonksiyonun içinde `T` tipindeki değerlerin yalnızca sınırların sağladığı metotları kullanılabilir:

```alang
trait Sekil {
    fn alan(self) -> float;
}

struct Kare {
    a: float,
}

impl Sekil for Kare {
    fn alan(self) -> float {
        return self.a * self.a;
    }
}

fn toplam_alan<T: Sekil>(xs: [T]) -> float {
    var t = 0.0;
    for x in xs {
        t = t + x.alan();
    }
    return t;
}

fn main() {
    print(toplam_alan([Kare { a: 1.0 }, Kare { a: 2.0 }]));   // 5.0
}
```

Birden fazla sınır `+` ile yazılır: `fn f<T: Show + Ord>(x: T)`. Sınırı karşılamayan bir tiple çağırırsanız hata çağrının yapıldığı yerde verilir:

```text
hata: 'Nokta' tipi 'Sekil' trait'ini uygulamıyor ('toplam_alan' için T: Sekil gerekli; 'impl Sekil for Nokta' ekleyin)
```

Generic gövdeler ayrıca `T` henüz bilinmeden de denetlenir. Sınır yazmadan `x.alan()` çağırırsanız, fonksiyon hiç çağrılmasa bile hatayı görürsünüz:

```text
hata: 'T' tipinin 'alan' adında bir metodu yok; trait sınırı ekleyin: T: Sekil
```

`==` ve `!=` her tipte yapısal olarak çalışır; bunlar için sınır gerekmez. `print`, `to_str` ve `"{x}"` de her tipte kullanılabilir.

### Hazır trait'ler: Ord ve Show

Prelude iki trait tanımlar:

| Trait | Metot | Sağladıkları |
|---|---|---|
| `Ord` | `fn cmp(self, other: Self) -> int` | `<`, `<=`, `>`, `>=`, `sort()`, `min`, `max` |
| `Show` | `fn show(self) -> str` | `print`, `to_str` ve `"{x}"` bu gösterimi kullanır |

`int`, `float` ve `str` zaten `Ord` uygular. `cmp`, `self` daha küçükse negatif, eşitse 0, daha büyükse pozitif bir sayı döndürmelidir:

```alang
struct Surum {
    ana: int,
    alt: int,
}

impl Ord for Surum {
    fn cmp(self, o: Surum) -> int {
        if self.ana != o.ana {
            return self.ana - o.ana;
        }
        return self.alt - o.alt;
    }
}

impl Show for Surum {
    fn show(self) -> str {
        return "v{self.ana}.{self.alt}";
    }
}

fn main() {
    var s = [Surum { ana: 2, alt: 0 }, Surum { ana: 1, alt: 10 }, Surum { ana: 1, alt: 2 }];
    s.sort();
    print(s);                       // [v1.2, v1.10, v2.0]
    print(s[0] < s[1]);             // true
    print(max(s[0], s[2]));         // v2.0
    print("en yeni: {s[2]}");       // en yeni: v2.0
    print(Some(s[0]));              // Some(v1.2)
}
```

`Show` iç içe değerlerde de kullanılır: `[Surum]` ya da `Option<Surum>` yazdırılırken her eleman kendi `show` metoduyla gösterilir. `Show` uygulamayan tipler varsayılan gösterimle yazılır (`Surum { ana: 1, alt: 2 }`).

### Self ve statik metotlar

Trait içinde `Self`, trait'i uygulayan tipin yerine geçer. `self` almayan metotlar **statiktir**; generic kodda `T::metot()` biçiminde çağrılır. Trait'leri yerleşik tipler (`int`, `float`, `bool`, `str`, `[T]`) için de uygulayabilirsiniz:

```alang
trait Bos {
    fn bos() -> Self;
    fn birlestir(self, o: Self) -> Self;
}

impl Bos for int {
    fn bos() -> int {
        return 0;
    }
    fn birlestir(self, o: int) -> int {
        return self + o;
    }
}

impl Bos for str {
    fn bos() -> str {
        return "";
    }
    fn birlestir(self, o: str) -> str {
        return self + o;
    }
}

fn hepsini_birlestir<T: Bos>(xs: [T]) -> T {
    var sonuc = T::bos();
    for x in xs {
        sonuc = sonuc.birlestir(x);
    }
    return sonuc;
}

fn main() {
    print(hepsini_birlestir([1, 2, 3]));         // 6
    print(hepsini_birlestir(["a", "b", "c"]));   // abc
}
```

`Self` normal `impl` bloklarında da kullanılabilir: `fn yeni(x: int) -> Self { return Self { x: x }; }`.

### Generic impl'ler

Bir trait'i generic bir tip için, tip parametrelerine sınır koyarak uygulayabilirsiniz:

```alang
struct Kutu<T> {
    icerik: T,
}

impl<T: Show> Show for Kutu<T> {
    fn show(self) -> str {
        return "Kutu(" + self.icerik.show() + ")";
    }
}

struct Elma {
    agirlik: int,
}

impl Show for Elma {
    fn show(self) -> str {
        return "{self.agirlik} g elma";
    }
}

fn main() {
    print(Kutu { icerik: Elma { agirlik: 150 } });   // Kutu(150 g elma)
    print(Kutu { icerik: 5 });                       // Kutu { icerik: 5 }
}
```

`Kutu<T>` yalnızca `T` de `Show` uyguluyorsa `Show` uygular. `int` `Show` uygulamadığı için `Kutu<int>` varsayılan gösterimle yazılır.

**Alıştırma 12.1:** `ses(self) -> str` ve `ad(self) -> str` metotları olan bir `Hayvan` trait'i tanımlayın. `Kedi` ve `Kopek` için uygulayın. Bir dizideki her hayvan için `"<ad> der ki <ses>"` yazdıran generic bir `koro` fonksiyonu yazın.

---

## 13. Kapanışlar

Kapanış (closure), değer gibi taşınabilen isimsiz bir fonksiyondur ve `fn` ile yazılır:

```alang
fn main() {
    let cift = fn(x: int) -> int {
        return x * 2;
    };
    let kare = fn(x: int) => x * x;     // kısa biçim: => ifade
    print(cift(5));                      // 10
    print(kare(5));                      // 25
}
```

- Blok biçiminde (`{ ... }`) dönüş tipi `->` ile yazılır. Yazılmazsa ilk `return` deyiminden çıkarılır.
- Kısa biçimde (`=> ifade`) dönüş tipi ifadeden çıkarılır.
- Beklenen tip biliniyorsa parametre tipleri yazılmayabilir (aşağıya bakın).

### Fonksiyon tipleri

Fonksiyonların da tipi vardır: `fn(int) -> int`, iki `str` alıp `bool` döndüren `fn(str, str) -> bool` ya da değer döndürmeyen `fn(int)`. Fonksiyonlar parametre olarak geçirilebilir, döndürülebilir; değişkenlerde, dizilerde ve struct alanlarında saklanabilir. Adlı fonksiyonlar ve metotlar (`Nokta::uzunluk`) da değer olarak kullanılabilir:

```alang
fn iki_kez(f: fn(int) -> int, x: int) -> int {
    return f(f(x));
}

fn bir_ekle(x: int) -> int {
    return x + 1;
}

fn main() {
    print(iki_kez(bir_ekle, 5));             // 7
    print(iki_kez(fn(x) => x * 10, 5));      // 500
    let islemler = [bir_ekle, fn(x: int) => x - 1];
    print(islemler[1](10));                  // 9
}
```

`fn(x) => x * 10` yazarken `x`'in tipini yazmadık: `iki_kez` bir `fn(int) -> int` beklediği için derleyici bunu biliyor.

### Yakalama: değerler kopyalanır

Kapanışlar çevrelerindeki değişkenleri kullanabilir. alang'da yakalama **kopyalayarak** yapılır: kapanış, oluşturulduğu andaki değerin kopyasını saklar. Değişkeni sonradan değiştirmek kapanışı etkilemez; kapanış da yakaladığı değeri değiştiremez:

```alang
fn toplayici(n: int) -> fn(int) -> int {
    return fn(x) => x + n;      // n kopyalanır
}

fn main() {
    let on_ekle = toplayici(10);
    print(on_ekle(5));          // 15

    var ad = "Ada";
    let selam = fn() => "Merhaba " + ad;
    ad = "Alan";
    print(selam());             // Merhaba Ada
    print(ad);                  // Alan
}
```

Bu kural alang'ın bellek modelini korur. Kapanışlar referans saklamaz; bu yüzden bir kapanış ne kadar yaşarsa yaşasın sarkan referans oluşamaz ve lifetime gerekmez. Yakalanan bir değeri değiştirmeye çalışırsanız:

```text
hata: 'sayac' kapanış tarafından yakalandı; kapanışlar değerleri kopyalayarak yakalar ve bu kopyalar değiştirilemez
```

Değişen bir durum gerekiyorsa değeri parametre olarak verin ve yeni değeri döndürün (`fold` bunu sizin için yapar).

### Dizilerle kapanışlar

Prelude dizilere kapanış alan metotlar ekler:

```alang
fn main() {
    let xs = [1, 2, 3, 4, 5, 6];
    print(xs.map(fn(x) => x * x));                 // [1, 4, 9, 16, 25, 36]
    print(xs.filter(fn(x) => x % 2 == 0));         // [2, 4, 6]
    print(xs.fold(0, fn(acc, x) => acc + x));      // 21
    print(xs.any(fn(x) => x > 5));                 // true
    print(xs.all(fn(x) => x > 0));                 // true
    print(xs.count(fn(x) => x > 2));               // 4
    print(xs.find(fn(x) => x > 3));                // Some(4)
    print(xs.position(fn(x) => x == 3));           // Some(2)

    var kelimeler = ["zeytin", "elma", "kiraz"];
    kelimeler.sort_by(fn(a, b) => a.len() - b.len());
    print(kelimeler);                              // ["elma", "kiraz", "zeytin"]

    ["a", "b"].each(fn(s) => print("> " + s));    // "> a" ve "> b" satırları
}
```

| Metot | Açıklama |
|---|---|
| `map(f)` | Her elemana `f` uygulanmış yeni dizi |
| `filter(f)` | Yalnızca `f(x)` doğru olan elemanlar |
| `fold(baslangic, f)` | Soldan sağa biriktirme: `f(f(baslangic, x0), x1)...` |
| `each(f)` | Her eleman için `f`'yi çağırır |
| `any(f)` / `all(f)` | En az biri / hepsi `f`'yi sağlıyor mu? |
| `count(f)` | `f`'yi sağlayan eleman sayısı |
| `find(f)` | `f`'yi sağlayan ilk eleman (`Option<T>`) |
| `position(f)` | `f`'yi sağlayan ilk elemanın indeksi (`Option<int>`) |
| `sort_by(cmp)` | Kararlı sıralama; `cmp(a, b)` negatifse `a` önce gelir (`var` gerekir) |

Bu metotların hepsi prelude'da alang ile yazılmıştır (`impl<T> [T] { ... }`). Siz de yerleşik tiplere kendi metotlarınızı ekleyebilirsiniz: `impl int { fn kare(self) -> int { return self * self; } }`.

### Kapanışlar ve generic'ler

```alang
fn uygula<T, U>(xs: [T], f: fn(T) -> U) -> [U] {
    var sonuc: [U] = [];
    for x in xs {
        sonuc.push(f(x));
    }
    return sonuc;
}

struct Dugme {
    etiket: str,
    tiklaninca: fn(str) -> str,
}

fn main() {
    print(uygula(["a", "bb", "ccc"], fn(s) => s.len()));   // [1, 2, 3]

    let d = Dugme { etiket: "Kaydet", tiklaninca: fn(e) => e + " tıklandı" };
    print(d.tiklaninca(d.etiket));                         // Kaydet tıklandı
}
```

`T = str` argümandan bilindiği için `s`'nin tipini yazmak gerekmez. `U = int` ise kapanışın gövdesinden çıkarılır. Fonksiyon tipindeki bir struct alanı metot gibi çağrılabilir: `d.tiklaninca(...)`.

**Alıştırma 13.1:** Bir `[str]` dizisindeki 3 harften uzun kelimeleri büyük harfe çevirip döndüren `uzunlari_buyut` fonksiyonunu `filter` ve `map` ile yazın.

---

## 14. Map ve Set

`Map<K, V>` anahtarları değerlere eşleyen bir hash tablosudur. Anahtar herhangi bir tip olabilir (`int`, `str`, struct, enum...). Hash değeri her tip için otomatik hesaplanır.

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
    print(notlar);                       // {"Ali": 90, "Ayşe": 92}

    for ad in notlar.keys() {
        print("{ad}: {notlar.get_or(ad, 0)}");
    }
    print(notlar.remove("Ali"));         // Some(90)
}
```

- Ekleme, arama ve silme ortalama sabit zamanda (O(1)) yapılır.
- `keys()` ve `values()` eklenme sırasını verir. `remove()` silinen anahtarın yerine son anahtarı taşır; silmeden sonra sıra değişebilir.
- Diğer metotlar: `is_empty()`, `clear()`, `values()`.

Struct'lar da anahtar olabilir:

```alang
struct Konum {
    x: int,
    y: int,
}

fn main() {
    var harita: Map<Konum, str> = Map::new();
    harita.set(Konum { x: 0, y: 0 }, "başlangıç");
    harita.set(Konum { x: 3, y: 4 }, "hazine");
    print(harita.get(Konum { x: 3, y: 4 }));                          // Some("hazine")
    print(hash(Konum { x: 1, y: 2 }) == hash(Konum { x: 1, y: 2 }));  // true
}
```

### Set

`Set<T>` tekrar etmeyen elemanlardan oluşan bir kümedir:

```alang
fn main() {
    var s = Set::from([3, 1, 3, 2, 1]);
    print(s.len());        // 3
    print(s.has(2));       // true
    s.add(10);
    s.remove(1);
    print(s);              // {3, 10, 2}
    print(s.items());      // [3, 10, 2]
}
```

Metotlar: `Set::new()`, `Set::from(dizi)`, `len()`, `has(x)`, `add(x)`, `remove(x)` (eleman varsa `true` döndürür) ve `items()`.

---

## 15. Modüller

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

## 16. Giriş/çıkış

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

## 17. Bellek modeli: alang nasıl güvenli kalır?

alang'ın Rust ile aynı hedefi var: çöp toplayıcı olmadan bellek güvenliği. Ancak oraya farklı bir yoldan gider.

### Sorun

Bellek hatalarının çoğu **takma adlardan** (aliasing) doğar. İki farklı isim aynı belleği gösterir, biri belleği değiştirir ya da serbest bırakır, diğeri bundan habersiz kalır. Sarkan işaretçiler, kullanım sonrası serbest bırakma (use-after-free) ve veri yarışları bu şekilde oluşur.

Rust bunu **referansları izleyerek** çözer. Borrow checker ve lifetime'lar her referansın ne kadar yaşadığını ve kimin değiştirebildiğini derleme zamanında kanıtlar. Bu yaklaşım güçlüdür ama öğrenmesi zordur.

### alang'ın çözümü: değer semantiği

alang referansların **saklanmasına izin vermez**:

1. **Her değer bağımsızdır.** Atama ve parametre geçirme değeri mantıksal olarak kopyalar. `let b = a;` yazdıktan sonra `a` ve `b` birbirini asla etkilemez.
2. **Referans yalnızca `inout` ile ve yalnızca çağrı süresince vardır.** `inout` parametresi çağrı bitince ortadan kalkar; bir referansı bir değişkende, struct'ta ya da dizide saklamanın yolu yoktur. Kapanışlar da değişkenleri referansla değil, kopyalayarak yakalar. Bu yüzden sarkan referans oluşamaz ve lifetime yazmaya gerek kalmaz.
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

## 18. Derleyiciyi kullanmak

```sh
alang run dosya.al [argümanlar...]   # derle ve çalıştır
alang build dosya.al -o program      # çalıştırılabilir dosya üret
alang check dosya.al                 # yalnızca hataları denetle (hızlı)
alang emit-c dosya.al                # üretilen C kodunu göster
alang interp dosya.al [argümanlar...] # C derleyicisi olmadan yorumlayıcıyla çalıştır
alang lsp                            # dil sunucusu (editörler için)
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

### Editör desteği

`alang lsp`, Language Server Protocol konuşan bir dil sunucusudur. `editors/vscode` klasöründeki eklenti onu kendiliğinden başlatır ve şunları sağlar:

- **Anlık hatalar:** yazarken derleyici hataları kırmızı dalgalı çizgiyle gösterilir; kaydetmeniz gerekmez.
- **Üzerine gelince bilgi:** değişkenin tipi, fonksiyonun imzası, struct'ın alanları.
- **Tanıma git** (F12 ya da Cmd/Ctrl+tık): içe aktarılan dosyalara ve prelude'a da gider.
- **Sembol listesi** (Cmd/Ctrl+Shift+O) ve **tamamlama**.
- **alang: Dosyayı çalıştır** komutu (Cmd/Ctrl+F5).

Eklenti derleyiciyi önce `alang.serverPath` ayarında, sonra çalışma alanındaki `target/release/alang` dosyasında, en son `PATH`'te arar. Neovim, Helix, Zed gibi LSP destekleyen diğer editörlerde komut olarak `alang lsp` vermeniz yeterlidir.

### Yorumlayıcı ve playground

`alang interp`, programı C'ye çevirmek yerine doğrudan yorumlar; bu yüzden C derleyicisi gerektirmez. Çıktısı, panik mesajları ve çıkış kodu `alang run` ile birebir aynıdır (testler bunu her örnek için denetler), ancak derlenmiş programdan daha yavaştır. Hızlı denemeler ve C derleyicisi olmayan ortamlar için uygundur.

Aynı yorumlayıcı WebAssembly'ye derlenerek [playground](https://ahmetozcan9211.github.io/alang/tr/playground.html) sayfasında çalışır: kodu yazdığınız anda hatalar gösterilir, program tarayıcınızda çalışır ve hiçbir sunucuya gönderilmez. Playground'da `import` ve komut satırı argümanları kullanılamaz; dosya işlemleri yalnızca bellekte yapılır; çok derin özyineleme (yaklaşık 1000 seviyenin üstü) tarayıcının yığın sınırına takılabilir. **Paylaş** düğmesi kodu bağlantının içine yerleştirir, **C kodunu göster** ise derleyicinin ürettiği C kodunu gösterir.

### Ortam değişkenleri

- `CC`: kullanılacak C derleyicisi; birden fazla sözcük olabilir, örn. `zig cc` (verilmemişse sırayla `cc`, `gcc`, `clang` denenir)
- `ALANG_CFLAGS`: C derleyicisine eklenecek bayraklar. Örneğin hata ayıklamak için:

```sh
ALANG_CFLAGS="-g -fsanitize=address" alang run program.al
```

---

## 19. Sırada ne var?

- `examples/` klasöründeki programları inceleyin. `hesap_makinesi.al` (sözcük çözümleyici ve ayrıştırıcı), `hayat_oyunu.al`, `kelime_sayaci.al`, `traitler.al` ve `kapanislar.al` dilin özelliklerini birlikte kullanır.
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

<details>
<summary>12.1</summary>

```alang
trait Hayvan {
    fn ad(self) -> str;
    fn ses(self) -> str;
}

struct Kedi { isim: str }
struct Kopek { isim: str }

impl Hayvan for Kedi {
    fn ad(self) -> str { return self.isim; }
    fn ses(self) -> str { return "miyav"; }
}

impl Hayvan for Kopek {
    fn ad(self) -> str { return self.isim; }
    fn ses(self) -> str { return "hav"; }
}

fn koro<T: Hayvan>(hs: [T]) {
    for h in hs {
        print("{h.ad()} der ki {h.ses()}");
    }
}

fn main() {
    koro([Kedi { isim: "Tekir" }, Kedi { isim: "Pamuk" }]);
    koro([Kopek { isim: "Karabaş" }]);
}
```

Bir dizinin elemanları aynı tipte olmalıdır; bu yüzden kediler ve köpekler ayrı dizilerde. Farklı tipleri tek dizide tutmak için bir enum kullanın.
</details>

<details>
<summary>13.1</summary>

```alang
fn uzunlari_buyut(xs: [str]) -> [str] {
    return xs.filter(fn(k) => k.len() > 3).map(fn(k) => k.upper());
}

fn main() {
    print(uzunlari_buyut(["bir", "masa", "ve", "kalem"]));   // ["MASA", "KALEM"]
}
```
</details>
