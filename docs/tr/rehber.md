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
19. [Standart kütüphane: ağ, HTTP, JSON, süreçler, dosyalar](#19-standart-kütüphane-ağ-http-json-süreçler-dosyalar)
20. [Projeler ve paketler](#20-projeler-ve-paketler)
21. [C ile birlikte çalışma (FFI)](#21-c-ile-birlikte-çalışma-ffi)
22. [Görevler: eşzamanlılık](#22-görevler-eşzamanlılık)
23. [Testler](#23-testler)
24. [Sırada ne var?](#24-sırada-ne-var)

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

### Matematik fonksiyonları

`abs`, `sqrt`, `pow`, `floor`, `ceil`, `round`, `trunc`, trigonometri (`sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`), hiperbolik fonksiyonlar, `exp`, `ln`, `log10`, `log2`, `cbrt` ve `hypot` yerleşiktir; `PI` ve `TAU` sabitleri hazırdır:

```alang
fn main() {
    let r = 2.0;
    print("alan: {PI * r * r:.2}");        // alan: 12.57
    print("{sin(PI / 6.0):.3}");           // 0.500
    print("{hypot(3.0, 4.0)}");            // 5.0
    print("{ln(exp(1.0))}");               // 1.0
}
```

### Taşma güvenliği

Tamsayı taşması, sıfıra bölme ve geçersiz dizi indeksi gibi durumlar alang'da **tanımsız davranış değildir**. Program anlaşılır bir mesajla durur ("panik"):

```text
panik: toplama taşması
```

Panikle biten bir program 101 çıkış koduyla sonlanır.

Taşmanın beklendiği yerlerde (hash fonksiyonları, sayaçlar) tamsayı metotlarını kullanın: `wrapping_add`, `wrapping_sub` ve `wrapping_mul` sonucu tipin bit genişliğinde sarar; `checked_add`, `checked_sub` ve `checked_mul` taşmada `None` döndürür:

```alang
fn main() {
    let m = 9223372036854775807;
    print(m.wrapping_add(1));       // -9223372036854775808
    print(m.checked_add(1));        // None
    print(20.checked_mul(5));       // Some(100)
    let b: u8 = 250;
    print(b.wrapping_add(10));      // 4
}
```

### Bit işlemleri

Tamsayılar bit düzeyinde de işlenebilir. Sayılar onaltılık (`0xff`), sekizlik (`0o17`) ve ikilik (`0b1010`) olarak da yazılabilir:

```alang
const OKU: int = 0b001;
const YAZ: int = 0b010;
const CALISTIR: int = 0b100;

fn main() {
    print(0b1100 & 0b1010);   // 8   (ve)
    print(0b1100 | 0b0011);   // 15  (veya)
    print(0b1100 ^ 0b1010);   // 6   (özel veya)
    print(1 << 10);           // 1024
    print(-16 >> 2);          // -4  (işaret korunur)
    print(!0);                // -1  (int üzerinde ! bitleri tersine çevirir)
    print(0xff);              // 255

    var izin = OKU | YAZ;
    print(izin & YAZ != 0);   // true
    izin &= !YAZ;             // YAZ bitini temizle
    izin |= CALISTIR;
    print(izin);              // 5
}
```

Kaydırma miktarı 0 ile 63 arasında olmalıdır; değilse program panikle durur. `&`, `|` ve `^` bool değerlerde de kullanılabilir (kısa devre yapmadan).

İşleç önceliği (yüksekten düşüğe): `!` ve tekli `-`, ardından `* / %`, `+ -`, `<< >>`, `&`, `^`, `|`, `< <= > >=`, `== !=`, `&&`, `||`.

---

### Sabit genişlikli tamsayılar

`int` çoğu iş için yeterlidir. Bayt verileri, dosya biçimleri, ağ protokolleri ve C kütüphaneleri için belirli genişlikte tamsayılar da vardır: `i8`, `i16`, `i32`, `u8`, `u16`, `u32` ve `u64` (`i64`, `int`'in diğer adıdır):

```alang
fn main() {
    let a: u8 = 200;          // sabitin tipi bağlamdan gelir
    let b: u8 = 55;
    print(a + b);             // 255
    print(a << 1);            // 144 (dışarı kayan bitler atılır)
    print(!a);                // 55
    let c: i8 = -128;
    print(c);                 // -128
    let d = u16(300);         // int'ten dönüşüm: aralık dışıysa panik
    print(to_int(d) + 1);     // 301: geri dönüşüm
    let e: u64 = !0;
    print(e);                 // 18446744073709551615
    let xs: [u8] = [104, 105];
    print(xs);                // [104, 105]
}
```

- Farklı tamsayı tipleri karışmaz: `u8 + int` hatadır. Dönüşümü siz yaparsınız: `u8(x)`, `i32(x)`, ... ve `to_int(x)`. Dönüşüm değer sığmıyorsa panik verir.
- Taşma (`255 + 1` bir `u8` için) ve işaretsiz tiplerde sıfırın altına inmek panik verir. İşaretsiz tiplere `-` uygulanamaz.
- Sabitler beklenen tipe uyar: `let b: u8 = 200;`, `x + 1` (x bir `u8` ise 1 de `u8`'dir). Sığmayan sabit derleme hatasıdır. `i64` aralığını aşan sayılar yalnızca `u64` beklenen yerde yazılabilir: `let m: u64 = 18446744073709551615;`.
- Hepsi `Ord` uygular; `min`, `max`, `sort()`, `Map` anahtarı ve C fonksiyonlarıyla (`extern fn`) kullanılabilir.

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

Metne yerleştirilen ifade herhangi bir tipte olabilir; diziler, struct'lar ve enum'lar okunaklı biçimde yazılır. Süslü parantezin içinde metin de kullanabilirsiniz: `"{ad.replace("a", "e")}"`.

Kaçış dizileri: `\n` (satır sonu), `\t`, `\r`, `\0`, `\\`, `\"`, `\x41` (ASCII karakter, en fazla `\x7F`) ve `\u{1F600}` (herhangi bir Unicode karakteri).

### Biçimlendirme

İfadenin ardından `:` ile bir biçim belirteci yazılabilir:

```alang
fn main() {
    let pi = 3.14159;
    print("{pi:.2}");          // 3.14     (virgülden sonra 2 basamak)
    print("[{42:5}]");         // [   42]  (5 karakter genişlik; sayılar sağa yaslanır)
    print("[{"ab":5}]");       // [ab   ]  (metinler sola yaslanır)
    print("[{"ab":>5}]");      // [   ab]
    print("[{"ab":*^6}]");     // [**ab**] (ortala, '*' ile doldur)
    print("{7:03}");           // 007      (sıfırla doldur)
    print("{5:+}");            // +5       (işareti her zaman yaz)
    print("{255:x} {255:X} {5:b} {8:o}");   // ff FF 101 10
}
```

Belirtecin genel biçimi `[[dolgu]hiza][+][0][genişlik][.hassasiyet][tür]`:

| Parça | Anlamı |
|---|---|
| `<`, `>`, `^` | sola, sağa, ortaya yasla; önüne bir dolgu karakteri yazılabilir (`*^9`) |
| `+` | pozitif sayılarda da işaret yaz |
| `0` | genişliği işaretten sonra sıfırlarla doldur |
| genişlik | en az bu kadar karakter (Unicode karakter sayısı) |
| `.n` | float'larda virgülden sonra `n` basamak (yuvarlanır) |
| `x`, `X`, `b`, `o` | tamsayıları on altılık, büyük harfli on altılık, ikilik ya da sekizlik tabanda yaz |

Genişlik her tipte kullanılabilir; bir struct ya da dizi de önce metne çevrilip hizalanır.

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

Satır ve sözcük işleme için de hazır metotlar vardır:

```alang
fn main() {
    let metin = "ad: Ada\nyaş: 36\n";
    for satir in metin.lines() {
        if let Some((k, v)) = satir.split_once(": ") {
            print("{k} = {v}");
        }
    }
    print("  bir  iki üç ".split_whitespace());  // ["bir", "iki", "üç"]
    print("rapor.txt".strip_suffix(".txt"));     // Some("rapor")
    print("a/b/c".rfind("/"));                   // Some(3)
    print("çiğ".char_count());                   // 3 (len() 5 bayt)
}
```

Metinler hakkında bilmeniz gerekenler:

- `len()` ve `substr()` **bayt** tabanlıdır. Türkçe karakterler UTF-8'de 2 bayt yer kaplar. Karakter karakter çalışmak için `chars()` kullanın.
- `upper()` ve `lower()` tüm alfabelerin harflerini dönüştürür (`"ışık".upper()` → `"IŞIK"`, `"İSTANBUL".lower()` → `"istanbul"`). Unicode'un birebir eşlemeleri kullanılır: büyük hâli birden fazla harf olan harf (`ß`) olduğu gibi kalır. Dönüşüm dile bağlı değildir: `i` harfi Türkçedeki gibi `İ` değil, `I` olur.
- Metinler değiştirilemez. Metotlar yeni bir metin döndürür.

Karşılaştırma için `==`, `!=`, `<`, `>` kullanılabilir; `<` ve `>` sözlük sırasına göre karşılaştırır.

### Baytlar ve karakter kodları

```alang
fn main() {
    let s = "aç";
    print(s.byte(0));          // 97: i. baytın değeri (0-255)
    print(chr(231));           // "ç": Unicode kod noktasından karakter
    print(from_byte(65));      // "A": tek baytlık metin
}
```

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

`if` bir **değer** de üretebilir. Her dalın son satırı, noktalı virgül olmadan yazılmış bir ifadedir ve o dalın değeridir:

```alang
fn main() {
    let not = 75;
    let harf = if not >= 90 { "AA" } else if not >= 70 { "BB" } else { "CC" };
    print(harf);                        // BB
    let mutlak = if not < 0 { -not } else { not };
    print("{mutlak} {if mutlak > 50 { "geçti" } else { "kaldı" }}");
}
```

Değer olarak kullanılan `if`'in `else` dalı olmalıdır ve dalların tipi aynı olmalıdır. Bir dal değer üretmek yerine `return`, `break`, `continue` ya da `panic(...)` ile çıkabilir:

```alang
fn ilk_negatif(xs: [int]) -> int {
    for x in xs {
        let n = if x < 0 { x } else { continue };
        return n;
    }
    return 0;
}

fn main() {
    print(ilk_negatif([3, -2, -5]));    // -2
    let toplam = {
        let a = 2;
        let b = 3;
        a * b                           // blok ifadesi: son satır bloğun değeridir
    };
    print(toplam);                      // 6
}
```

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

`write`, `print` gibidir ama satır sonuna geçmez. Üst sınırı da dahil etmek için `a..=b` yazın: `for i in 1..=10` 1'den 10'a kadar döner.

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

Sonsuz döngü için `loop { ... }` yazılır (`while true { ... }` ile aynıdır); döngüden `break` ya da `return` ile çıkılır:

```alang
fn main() {
    var n = 1;
    loop {
        n *= 2;
        if n > 100 {
            break;
        }
    }
    print(n);    // 128
}
```

İç içe döngülerde dıştaki döngüye bir etiket verilip `break 'etiket;` ya da `continue 'etiket;` ile doğrudan ona atlanabilir:

```alang
fn main() {
    let tablo = [[1, 2], [3, 4], [5, 6]];
    'ara: for i in 0..tablo.len() {
        for j in 0..tablo[i].len() {
            if tablo[i][j] == 4 {
                print("buldum: {i}, {j}");   // buldum: 1, 1
                break 'ara;                  // iki döngüden birden çık
            }
        }
    }
}
```

Etiket `'` ile başlayan bir addır ve `while`, `loop` ya da `for`'un önüne `'ad:` biçiminde yazılır.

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

### Kısa yazım ve güncelleme

Alanla aynı adlı bir değişken varsa `ad: ad` yerine yalnızca `ad` yazılabilir. `..taban` ise verilmeyen alanları başka bir değerden kopyalar (sonda yazılır):

```alang
struct Ayar {
    ad: str,
    boyut: int,
    renkli: bool,
}

fn main() {
    let ad = "rapor";
    let v = Ayar { ad, boyut: 10, renkli: false };   // ad: ad
    let b = Ayar { boyut: 12, ..v };                 // ad ve renkli v'den
    print(b);    // Ayar { ad: "rapor", boyut: 12, renkli: false }
    print(v);    // v değişmez
}
```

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

### Tuple'lar

Ad vermeye değmeyecek küçük değer grupları için tuple kullanılır. Tipi `(int, str)` gibi yazılır; elemanlara `.0`, `.1`, ... ile ulaşılır:

```alang
fn bol(a: int, b: int) -> (int, int) {
    return (a / b, a % b);
}

fn main() {
    let t = (1, "bir", true);
    print(t);                      // (1, "bir", true)
    print(t.1);                    // bir
    let (q, r) = bol(17, 5);       // açma
    print("{q} kalan {r}");        // 3 kalan 2
    match bol(9, 3) {
        (n, 0) => print("tam: {n}"),
        (n, k) => print("{n} kalan {k}"),
    }
    for (i, x) in ["a", "b"].enumerate() {
        print("{i}={x}");          // 0=a, 1=b
    }
    var ciftler = [(2, "b"), (1, "z"), (1, "a")];
    ciftler.sort();                // elemanlara göre sırayla karşılaştırılır
    print(ciftler);                // [(1, "a"), (1, "z"), (2, "b")]
}
```

- Tuple'lar 2 ile 8 eleman arasıdır ve diğer değerler gibi kopyalanır, karşılaştırılır (`==`, `<`), hash'lenir; `Map` anahtarı olabilir.
- `let (a, b) = ...;`, `var (a, b) = ...;` ve `for (a, b) in ...` açar; iç içe tuple'lar ve `_` yazılabilir. `match`, `if let` ve `let ... else` içinde tuple desenleri (`(n, 0)`) kullanılabilir.
- Dizilerin `enumerate()` ve `zip(diger)` metotları, `Map`'in `items()` metodu tuple dizisi döndürür. `for (k, v) in m` doğrudan `m.items()` üzerinde döner; `for x in s` de bir `Set`'in elemanlarını gezer.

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

- Varyantlara `Sekil::Daire(1.0)` biçiminde ya da kısaca `Daire(1.0)` biçiminde erişilir. Aynı ad birden fazla enum'da varsa kısa yazım, beklenen tip belliyse (dönüş tipi, tip notu, parametre) o enum'u seçer; belli değilse tam adı yazmanız istenir.
- `match` bir değeri desenlerle karşılaştırır. Eşleşen ilk kol çalışır.
- Kol gövdesi tek bir deyim (`=> return x,`) ya da süslü parantezli bir blok (`=> { ... }`) olabilir.
- `match` da bir değer üretebilir; her kolun değeri, kolun (son) ifadesidir:

```alang
enum Yon {
    Kuzey,
    Guney,
    Dogu,
    Bati,
}

fn main() {
    let y = Dogu;
    let derece = match y {
        Kuzey => 0,
        Dogu => 90,
        Guney => 180,
        Bati => {
            let tam = 360;
            tam - 90
        }
    };
    print(derece);                      // 90
}
```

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
| `1..=5`, `0..10` | tamsayı aralığı (`..=` üst sınır dahil, `..` hariç) |
| `(d1, d2)` | tuple deseni |

`int` ve `str` üzerindeki `match` ifadeleri bir `_` kolu gerektirir (aralıklar da sonlu sayıldığından). Derleyici iç içe desenleri de inceler: `Some(0)` ve `None` kolları varken `Some(_)` eksikse hata mesajı tam olarak eksik deseni gösterir.

### Koşullu kollar ve aralıklar

Bir kolun ardından `if KOŞUL` yazılabilir; kol yalnızca desen eşleşir **ve** koşul doğruysa seçilir. Koşul, desenin bağladığı değişkenleri kullanabilir:

```alang
fn not(p: int) -> str {
    return match p {
        90..=100 => "AA",
        80..90 => "BA",          // 80..89
        50..=79 => "geçti",
        n if n < 0 => "geçersiz",
        _ => "kaldı",
    };
}

fn main() {
    let x: Option<int> = Some(4);
    match x {
        Some(n) if n % 2 == 0 => print("çift {n}"),
        Some(n) => print("tek {n}"),
        None => print("yok"),
    }
    print(not(85));
}
```

Koşullu kollar kapsayıcılık hesabına katılmaz: derleyici koşulun ne zaman doğru olacağını bilemez, bu yüzden koşulsuz bir kol (ya da `_`) yine gerekir.

### Dizi desenleri

Diziler de desenle açılabilir. `[a, b]` tam iki elemanlı bir diziyle eşleşir; `..` aradaki elemanları atlar, `..ad` ise onları yeni bir diziye bağlar:

```alang
fn toplam(xs: [int]) -> int {
    return match xs {
        [] => 0,
        [ilk, ..geri] => ilk + toplam(geri),
    };
}

fn komut(args: [str]) -> str {
    return match args {
        ["yardım"] | ["-h"] => "kullanım: prog <komut>",
        ["ekle", ad] => "ekleniyor: {ad}",
        [ilk, .., son] if ilk == son => "uçlar aynı",
        [k, ..] => "bilinmeyen komut: {k}",
        [] => "komut yok",
    };
}

fn main() {
    print(toplam([1, 2, 3]));     // 6
    print(komut(["ekle", "elma"]));
    let [ilk, ..] = [10, 20, 30] else { return; };
    print(ilk);                   // 10
}
```

Derleyici dizi desenlerinin kapsayıcılığını uzunluğa göre denetler: yukarıdaki `toplam` için `[]` ve `[ilk, ..geri]` her diziyi kapsar. `[ilk, ..geri]` kolunda `geri` elemanların bir kopyasıdır; büyük dizilerde döngü ya da indeks kullanmak daha hızlıdır.

### Özyinelemeli enum'lar

Bir enum kendini içerebilir; ağaçlar, listeler ve ifade ağaçları doğrudan yazılır:

```alang
enum Ifade {
    Sayi(int),
    Topla(Ifade, Ifade),
    Carp(Ifade, Ifade),
}

fn hesapla(e: Ifade) -> int {
    return match e {
        Sayi(n) => n,
        Topla(a, b) => hesapla(a) + hesapla(b),
        Carp(a, b) => hesapla(a) * hesapla(b),
    };
}

struct Hucre {
    deger: int,
    sonraki: Option<Hucre>,     // bağlı liste: döngü Option'dan geçer
}

fn main() {
    let e = Topla(Sayi(2), Carp(Sayi(3), Sayi(4)));
    print(hesapla(e));          // 14
    let l = Hucre { deger: 1, sonraki: Some(Hucre { deger: 2, sonraki: None }) };
    print(l.sonraki);           // Some(Hucre { deger: 2, sonraki: None })
}
```

Derleyici böyle enum'ları yığında, referans sayılan düğümler olarak saklar; kopyalamak ucuzdur. Kendini yalnızca struct'lar üzerinden içeren bir tip (`struct A { b: B }`, `struct B { a: A }`) ise sonsuz boyutlu olacağından hatadır.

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
| `unwrap_or(varsayılan)`, `unwrap_or_else(f)` | `unwrap_or(varsayılan)`, `unwrap_or_else(f)` |
| `map(f)`: değer varsa dönüştürür | `map(f)`: başarı değerini dönüştürür |
| `and_then(f)`: `f` de Option döndürür | `and_then(f)`: `f` de Result döndürür |
| `filter(f)`, `or(o)`, `or_else(f)`, `is_some_and(f)` | `map_err(f)`, `or_else(f)`, `is_ok_and(f)` |
| `ok_or(hata)`: `Result<T, E>`'ye çevirir | `ok()`, `err()`: `Option`'a çevirir |

> `unwrap()` "burada hata olamaz" demektir. Emin değilseniz `match`, `unwrap_or` ya da `?` kullanın.

Birleştiriciler küçük adımları `match` yazmadan zincirlemeyi sağlar:

```alang
fn yas(s: str) -> Result<int, str> {
    return parse_int(s.trim())
        .ok_or("sayı değil: '{s}'")
        .and_then(fn(n) => if n >= 0 { Ok(n) } else { Err("negatif yaş") });
}

fn main() {
    print(yas(" 42 "));                                   // Ok(42)
    print(yas("-1"));                                     // Err("negatif yaş")
    print(yas("x").map_err(fn(e) => "geçersiz: {e}"));    // Err("geçersiz: sayı değil: 'x'")
    print(yas("7").map(fn(n) => n + 1).unwrap_or(0));     // 8
}
```

### let ... else

Bir değeri desenle açıp, eşleşmezse fonksiyondan (ya da döngüden) çıkmak için `let ... else` kullanılır. `else` bloğu `return`, `break`, `continue`, `panic` ya da `exit` ile bitmelidir; desende bağlanan adlar bloğun geri kalanında kullanılabilir:

```alang
fn yas_bul(satir: str) -> Result<int, str> {
    let Some(i) = satir.find("=") else {
        return Err("'=' yok: {satir}");
    };
    let Some(yas) = parse_int(satir.substr(i + 1, satir.len())) else {
        return Err("sayı değil");
    };
    return Ok(yas);
}

fn main() {
    print(yas_bul("yas=36"));
    print(yas_bul("yas"));
}
```

### if let ve while let

Tek bir desenle ilgileniyorsanız `match` yerine `if let` daha kısadır. `while let`, desen eşleştiği sürece döner:

```alang
fn al(inout xs: [int]) -> Option<int> {
    if xs.len() == 0 {
        return None;
    }
    return Some(xs.pop());
}

fn main() {
    let x: Option<int> = Some(4);
    if let Some(v) = x {
        print(v * 10);                                  // 40
    } else {
        print("yok");
    }
    let n = if let Some(v) = x { v + 1 } else { 0 };    // ifade olarak da kullanılabilir
    print(n);                                           // 5
    var yigin = [1, 2, 3];
    while let Some(t) = al(&yigin) {
        print(t);                                       // 3, 2, 1
    }
}
```

`if let DESEN = x { A } else { B }`, `match x { DESEN => A, _ => B }` ile aynıdır; `else if let` zincirlenebilir.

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

Sınırlar uzadığında imzayı okunur tutmak için onları `where` yan tümcesine taşıyabilirsiniz. `where`, dönüş tipinden sonra (impl'lerde trait ve tip adından sonra) gövdenin `{`'sinden önce gelir ve `<...>` içindeki sınırlarla birleşir:

```alang
fn ozetle<K, V>(k: K, v: V) -> str
where
    K: Ord,
    V: Show,
{
    return to_str(k) + " = " + v.show();
}

struct Ad {
    s: str,
}

impl Show for Ad {
    fn show(self) -> str {
        return self.s;
    }
}

struct Kutu<T> {
    v: T,
}

impl<T> Show for Kutu<T> where T: Show {
    fn show(self) -> str {
        return "Kutu(" + self.v.show() + ")";
    }
}

fn main() {
    print(ozetle(1, Kutu { v: Ad { s: "a" } }));   // 1 = Kutu(a)
}
```

`where` bir anahtar kelime değildir; değişken adı olarak da kullanılabilir.

Bir tip parametresi yalnızca tek bir parametrede kullanılıyorsa adını hiç yazmadan `impl Trait` diyebilirsiniz. `fn f(x: impl Sekil)` ile `fn f<T: Sekil>(x: T)` aynıdır; her `impl` ayrı (adsız) bir tip parametresidir, yani iki `impl Show` parametresi farklı tipler alabilir:

```alang
fn yan_yana(a: impl Show, b: impl Show) -> str {
    return a.show() + " " + b.show();
}

fn topla(it: impl Iterator<int>) -> int {
    return it.fold(0, fn(t, x) => t + x);
}

fn main() {
    print(topla(range(1, 5)));   // 10
}
```

`impl Trait` yalnızca parametre tipinin en dışında yazılabilir (`[impl Show]` geçersizdir); dönüş tipinde kullanılamaz.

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

### İşleç aşırı yükleme

`+`, `-`, `*`, `/`, `%` ve tekli `-` işleçleri kendi tipleriniz için tanımlanabilir. Bunun için prelude'daki `Add`, `Sub`, `Mul`, `Div`, `Rem` ve `Neg` trait'lerini uygulayın; `a + b` ifadesi `a.add(b)`, `-a` ise `a.neg()` olur:

```alang
struct Vek {
    x: float,
    y: float,
}

impl Add for Vek {
    fn add(self, o: Vek) -> Vek {
        return Vek { x: self.x + o.x, y: self.y + o.y };
    }
}

impl Neg for Vek {
    fn neg(self) -> Vek {
        return Vek { x: -self.x, y: -self.y };
    }
}

fn topla<T: Add>(xs: [T], bas: T) -> T {
    var s = bas;
    for x in xs {
        s += x;              // s = s.add(x)
    }
    return s;
}

fn main() {
    let a = Vek { x: 1.0, y: 2.0 };
    var b = a + a;
    b += -a;
    print("{b.x} {b.y}");                // 1.0 2.0
    print(topla([1, 2, 3], 0));          // 6: int de Add uygular
    print(topla(["a", "b"], ">"));       // >ab
}
```

Sayı tipleri (`int`, `i8`…`u64`, `float`) bu trait'lerin hepsini, `str` ise `Add`'i uygular; bu sayede `T: Add` gibi sınırlarla sayılar ve kendi tipleriniz için tek bir generic fonksiyon yazılabilir. `+=`, `-=` gibi bileşik atamalar da aynı metotları kullanır. İki işlenen aynı tipte olmalıdır, sonuç da o tiptedir.

### Yineleyiciler

`next(inout self) -> Option<T>` metodu olan her tip `for` ile gezilebilir: döngü her turda `next()`'i çağırır ve `None` gelince biter. Prelude'daki `Iterator<T>` trait'i bu metodu generic kodda sınır olarak kullanmayı sağlar ve hazır `collect()` ile `count()` metotlarını ekler:

```alang
struct Geri {
    n: int,
}

impl Iterator<int> for Geri {
    fn next(inout self) -> Option<int> {
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        return Some(self.n + 1);
    }
}

fn topla<I: Iterator<int>>(it: I) -> int {
    var t = 0;
    for x in it {
        t += x;
    }
    return t;
}

fn main() {
    for x in Geri::yeni(3) {
        write("{x} ");               // 3 2 1
    }
    print("");
    print(topla(Geri::yeni(4)));     // 10
    print(Geri::yeni(2).collect());  // [2, 1]
}

impl Geri {
    fn yeni(n: int) -> Geri {
        return Geri { n: n };
    }
}
```

`for` yineleyicinin bir kopyasını gezer (değer semantiği): döngüden sonra özgün değişken değişmemiştir. Sonsuz yineleyiciler de yazılabilir; döngüden `break` ile çıkılır.

### Tembel yineleyici zincirleri

`Iterator<T>` uygulayan her tip, eleman üretmeden yeni bir yineleyici döndüren **adaptörleri** de kazanır: `map`, `filter`, `take`, `skip`, `take_while`, `enumerate`, `zip`, `chain`. Elemanlar yalnızca istendiğinde (`for`, `collect`, `fold`...) üretilir; bu yüzden sonsuz yineleyicilerle de çalışırlar. `xs.iter()` bir dizinin, `range(a, b)` tamsayıların, `iterate(başlangıç, f)` ise `başlangıç, f(başlangıç), ...` sonsuz dizisinin yineleyicisidir:

```alang
fn main() {
    let xs = [5, 3, 8, 1, 9, 2];
    print(xs.iter().filter(fn(x) => x > 2).map(fn(x) => x * 10).collect());   // [50, 30, 80, 90]
    print(iterate(1, fn(x) => x * 2).take(6).collect());                       // [1, 2, 4, 8, 16, 32]
    print(range(1, 100).take_while(fn(x) => x * x < 30).collect());            // [1, 2, 3, 4, 5]
    for (i, s) in ["a", "b"].iter().enumerate() {
        print("{i}: {s}");
    }
    print(range(1, 11).fold(0, fn(acc, x) => acc + x));                        // 55
    print(range(0, 1000000).filter(fn(x) => x % 3 == 0).count());              // 333334
}
```

Tüketiciler yineleyiciyi sonuna kadar (ya da sonuç belli olunca) okur: `collect`, `count`, `fold`, `each`, `any`, `all`, `find`, `position`, `nth`, `last`. Dizilerin `map`/`filter` metotları ise hemen yeni bir dizi üretir; tek adımlık dönüşümlerde onlar, uzun zincirlerde ve sonsuz kaynaklarda yineleyiciler uygundur.

Trait metotları kendi tip parametrelerini alabilir (`fn map<V>(self, f: fn(T) -> V) -> ...`). Böyle generic metotlar `dyn` üzerinden çağrılamaz; çünkü her tip argümanı için ayrı kod üretilir.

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

### Üst trait'ler

Bir trait başka trait'leri gerektirebilir: `trait Selamlar: Adli + Show` yazıldığında, `Selamlar`'ı uygulayan her tip `Adli` ve `Show`'u da uygulamak zorundadır. Karşılığında `T: Selamlar` sınırı olan generic kod üst trait'lerin metotlarını da kullanabilir:

```alang
trait Adli {
    fn ad(self) -> str;
}

trait Selamlar: Adli {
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

impl Selamlar for Kisi {}

fn tanit<T: Selamlar>(x: T) {
    print("{x.selam()} ({x.ad()})");
}

fn main() {
    tanit(Kisi { isim: "Ada" });   // merhaba Ada (Ada)
}
```

`impl Adli for Kisi` unutulursa derleyici bunu söyler. Üst trait zinciri döngü oluşturamaz.

### Trait nesneleri: dyn

Generic'ler her tip için ayrı kod üretir; bu hızlıdır ama bir dizideki bütün elemanlar aynı tipte olmalıdır. Farklı tipleri tek bir yerde tutmak için **trait nesnesi** kullanılır: `dyn Sekil`, `Sekil`'i uygulayan *herhangi* bir tipin değeridir. Metot çağrısı çalışma anında, değerin gerçek tipine göre seçilir (dinamik dağıtım):

```alang
trait Sekil {
    fn alan(self) -> float;
    fn ad(self) -> str;
}

struct Daire {
    r: float,
}

struct Kare {
    a: float,
}

impl Sekil for Daire {
    fn alan(self) -> float {
        return 3.0 * self.r * self.r;
    }
    fn ad(self) -> str {
        return "daire";
    }
}

impl Sekil for Kare {
    fn alan(self) -> float {
        return self.a * self.a;
    }
    fn ad(self) -> str {
        return "kare";
    }
}

fn toplam(xs: [dyn Sekil]) -> float {
    var t = 0.0;
    for s in xs {
        t = t + s.alan();
    }
    return t;
}

fn main() {
    var sekiller: [dyn Sekil] = [Daire { r: 1.0 }, Kare { a: 2.0 }];
    sekiller.push(Kare { a: 3.0 });
    for s in sekiller {
        print("{s.ad()}: {s.alan()}");
    }
    print(toplam(sekiller));   // 16.0
    print(sekiller[1]);        // Kare { a: 2.0 }
}
```

Kurallar:

- Beklenen tip `dyn T` olduğunda (`let`, fonksiyon argümanı, dizi elemanı, struct alanı, `return`), `T`'yi uygulayan bir değer kendiliğinden çevrilir.
- `dyn T` üzerinden `T`'nin ve üst trait'lerinin metotları çağrılabilir. Yalnızca `self` alan ve imzasının başka bir yerinde `Self` geçmeyen metotlar bu şekilde çağrılabilir; statik metotlar, `inout self` ve `-> Self` döndüren metotlar çağrılamaz.
- `dyn T` değerleri diğer değerler gibi kopyalanır, karşılaştırılır (`==` gerçek tipler ve değerler aynıysa doğrudur), yazdırılır, `Map` anahtarı ya da görevlere (`spawn`) aktarılabilir.
- Generic bir `T: Sekil` sınırına `dyn Sekil` de uyar.

Hangisini seçmeli? Tip kümesi sabit ve sizin elinizdeyse **enum**, performans önemliyse **generic**, dışarıdan yeni tiplerin eklenebilmesi gerekiyorsa **dyn**.

### Generic trait'ler

Trait'ler de tip parametresi alabilir. `Donustur<T>`, her `T` için ayrı bir trait gibidir; bu yüzden bir tip aynı generic trait'i farklı argümanlarla birden çok kez uygulayabilir:

```alang
trait Donustur<T> {
    fn donustur(self) -> T;
}

trait Kimden<T> {
    fn kimden(x: T) -> Self;
}

struct Metre {
    v: float,
}

impl Donustur<str> for Metre {
    fn donustur(self) -> str {
        return "{self.v} m";
    }
}

impl Donustur<float> for Metre {
    fn donustur(self) -> float {
        return self.v;
    }
}

impl Kimden<int> for Metre {
    fn kimden(x: int) -> Metre {
        return Metre { v: to_float(x) };
    }
}

impl Kimden<str> for Metre {
    fn kimden(x: str) -> Metre {
        return Metre { v: to_float(x.len()) };
    }
}

fn etiket<T: Donustur<str>>(x: T) -> str {
    return "[" + x.donustur() + "]";
}

fn main() {
    let m = Metre { v: 2.5 };
    let s: str = m.donustur();      // beklenen tip seçer
    let f: float = m.donustur();
    print(s);                       // 2.5 m
    print(f + 1.0);                 // 3.5
    print(Metre::kimden(3));        // argüman tipi seçer: Metre { v: 3.0 }
    print(Metre::kimden("abcd"));   // Metre { v: 4.0 }
    print(etiket(m));               // [2.5 m]
}
```

- Hangi uygulamanın çağrılacağı önce argümanların tiplerine, yetmezse beklenen sonuç tipine göre seçilir. İkisi de belirlemiyorsa derleyici "belirsiz" der ve bir tip notu ister.
- Sınırlarda, `dyn`'da ve üst trait'lerde argümanlar yazılır: `T: Donustur<str>`, `dyn Donustur<str>`, `trait Sayici<T>: Kaynak<T>`.
- Generic bir trait argümansız kullanılamaz (`T: Donustur` hatadır).
- `impl` başlığında trait argümanı, impl'in tip parametrelerini içerebilir. Böyle bir uygulama her uyan tip için geçerlidir:

```alang
trait Kaynak<T> {
    fn al(self) -> T;
    fn iki(self) -> [T] {
        return [self.al(), self.al()];
    }
}

struct Kutu<T> {
    v: T,
}

impl<T> Kaynak<T> for Kutu<T> {
    fn al(self) -> T {
        return self.v;
    }
}

fn topla<K: Kaynak<int>>(k: K) -> int {
    return k.al() + 1;
}

fn main() {
    let k = Kutu { v: 5 };
    print(k.iki());                     // [5, 5]
    print(topla(k));                    // 6: Kutu<int>, Kaynak<int>'i uygular
    let d: dyn Kaynak<str> = Kutu { v: "a" };
    print(d.al());                      // a
}
```

- Sınırlarda trait argümanı, fonksiyonun tip parametrelerini içerebilir. `T` o zaman, verilen tipin uyguladığı trait'ten çıkarılır:

```alang
trait Kaynak<T> {
    fn al(self) -> T;
}

struct Kutu<T> {
    v: T,
}

impl<T> Kaynak<T> for Kutu<T> {
    fn al(self) -> T {
        return self.v;
    }
}

fn cek<T, K: Kaynak<T>>(k: K) -> [T] {
    return [k.al(), k.al()];
}

fn main() {
    print(cek(Kutu { v: 5 }));       // [5, 5]: K = Kutu<int>, dolayısıyla T = int
    print(cek(Kutu { v: "a" }));     // ["a", "a"]
}
```

- Tip aynı trait'i birden fazla argümanla uyguluyorsa `T` sonucun tip notundan çıkarılır (`let x: int = cek(s);`); not yoksa derleyici sorar.
- `dyn` tiplerinde trait argümanları somut olmalıdır: `dyn Kaynak<int>` yazılır, `dyn Kaynak<T>` yazılamaz.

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

- Blok biçiminde (`{ ... }`) dönüş tipi `->` ile yazılabilir. Bloğun son satırı noktalı virgülsüz bir ifadeyse kapanışın değeri odur: `fn(x: int) { let y = x * x; y + 1 }`. Yazılmazsa dönüş tipi ilk `return` deyiminden ya da bu son ifadeden çıkarılır. Son satır `;` ile biterse kapanış değer döndürmez.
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
hata: 'sayac' kapanış tarafından yakalandı; kapanışlar değerleri kopyalayarak yakalar ve bu kopyalar değiştirilemez (paylaşılan, değiştirilebilir bir değer için Shared::new(...) kullanın)
```

Değişen bir durum gerekiyorsa çoğu zaman en temizi, değeri parametre olarak verip yeni değeri döndürmektir (`fold` bunu sizin için yapar). Durumun gerçekten kapanışla birlikte yaşaması gerekiyorsa `Shared<T>` kullanın. `Shared<T>` bir **tanıtıcıdır**: kopyaları (kapanışların yakaladıkları dahil) aynı değeri gösterir. Değere `get()` ile kopyası alınarak ulaşılır, `set(v)` ile değiştirilir; `update(f)` değeri `f(değer)` ile bölünmeden değiştirir ve yeni değeri döndürür:

```alang
fn sayac_yap() -> fn() -> int {
    let n = Shared::new(0);
    return fn() => n.update(fn(x) => x + 1);
}

fn main() {
    let say = sayac_yap();
    say();
    say();
    print(say());               // 3

    let kayit: Shared<[str]> = Shared::new([]);
    let yaz = fn(s: str) {
        kayit.update(fn(l) {
            var m = l;
            m.push(s);
            m
        });
    };
    yaz("başladı");
    yaz("bitti");
    print(kayit.get());         // ["başladı", "bitti"]
}
```

Değer hücrenin içinde kalır, dışarı yalnızca kopyası çıkar; bu yüzden sarkan referans yine oluşamaz. Her işlem kilit altında yapıldığından `Shared` görevler arasında da güvenle paylaşılır (bölüm 22). `update`'e verilen fonksiyon aynı hücreye erişmemelidir; erişirse kilitlenir.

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
| `enumerate()` | `(indeks, eleman)` çiftleri (`[(int, T)]`) |
| `zip(diger)` | İki dizinin elemanlarını eşleştirir (`[(T, U)]`); kısa olanın uzunluğunda biter |

Kapanış almayan yardımcılar da vardır:

```alang
fn main() {
    let xs = [4, 1, 7, 3];
    print(xs.sum());                       // 15
    print(xs.max());                       // Some(7)
    print(xs.sorted());                    // [1, 3, 4, 7] (xs değişmez)
    print(xs.first());                     // Some(4)
    print([1, 2, 3, 4, 5].chunks(2));      // [[1, 2], [3, 4], [5]]
    print([1, 2, 3].windows(2));           // [[1, 2], [2, 3]]
    print([1, 1, 2, 1].dedup());           // [1, 2, 1]
    print([3, 1, 3, 2].unique());          // [3, 1, 2]
    print(xs.take(2));                     // [4, 1]
    print(xs.skip(3));                     // [3]
    print([[1, 2], [3]].flatten());        // [1, 2, 3]
}
```

Anahtar fonksiyonu alanlar da işe yarar:

```alang
struct Kisi {
    ad: str,
    yas: int,
}

fn main() {
    var ks = [Kisi { ad: "Ali", yas: 30 }, Kisi { ad: "Can", yas: 20 }];
    ks.sort_by_key(fn(k) => k.yas);                             // yaşa göre (kararlı)
    print(ks.map(fn(k) => k.ad));                               // ["Can", "Ali"]
    print(ks.max_by_key(fn(k) => k.yas).map(fn(k) => k.ad));    // Some("Ali")

    let (cift, tek) = [1, 2, 3, 4].partition(fn(x) => x % 2 == 0);
    print(cift);                                                // [2, 4]
    print(tek);                                                 // [1, 3]
    print([1, 2].flat_map(fn(x) => [x, x]));                    // [1, 1, 2, 2]
    print(["elma", "erik", "armut"].group_by(fn(s) => s.len()));   // {4: ["elma", "erik"], 5: ["armut"]}
}
```

`min`, `max`, `sorted` ve `binary_search` için elemanların `Ord` uygulaması gerekir; `sum` için `Add` ve `Zero` (sayı tiplerinin hepsi uygular, kendi tiplerinize de yazabilirsiniz).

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
- Sıra eşitliği etkilemez: aynı girdilere sahip iki map (ve aynı elemanlara sahip iki küme) `==` ile eşittir.
- Diğer metotlar: `is_empty()`, `clear()`, `values()`, `items()`, `extend(diğer)`.

Sayma ve süzme için hazır metotlar da vardır:

```alang
fn main() {
    var say: Map<str, int> = Map::new();
    for k in "elma armut elma".split(" ") {
        say.update(k, 0, fn(n) => n + 1);   // yoksa 0'dan başlar
    }
    print(say);                              // {"elma": 2, "armut": 1}

    var m = Map::from([("a", 1), ("b", 2), ("c", 3)]);
    m.retain(fn(k, v) => v % 2 == 1);        // yalnızca tek değerler kalır
    print(m);                                // {"a": 1, "c": 3}
    print(m.map_values(fn(v) => v * 10));    // {"a": 10, "c": 30}
}
```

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

Metotlar: `Set::new()`, `Set::from(dizi)`, `len()`, `is_empty()`, `has(x)`, `add(x)`, `remove(x)` (eleman varsa `true` döndürür), `clear()` ve `items()`. Küme işlemleri yeni bir küme döndürür:

```alang
fn main() {
    let a = Set::from([1, 2, 3]);
    let b = Set::from([2, 3, 4]);
    print(a.union(b));          // {1, 2, 3, 4}
    print(a.intersection(b));   // {2, 3}
    print(a.difference(b));     // {1}
    print(Set::from([2]).is_subset(a));   // true
}
```

---

## 15. Modüller

Programınızı birden fazla dosyaya bölebilirsiniz. `import`, belirtilen dosyanın `pub` ile işaretlenmiş tanımlarını (fonksiyonlar, tipler, trait'ler, sabitler) kullanılabilir hale getirir:

```text
// geometri.al
pub const PI: float = 3.141592653589793;

pub struct Daire { pub r: float }

impl Daire {
    pub fn alan(self) -> float { return PI * self.r * self.r; }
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
- Bu biçimde içe aktarılan adlar ortak bir alanda bulunur; böyle iki dosyada aynı adda iki fonksiyon tanımlanamaz.

### Ad alanları: import ... as

Büyük programlarda ve paketlerde adların çakışmaması için modülü bir adla içe aktarın. Modülün adlarına o zaman `ad::` önekiyle ulaşılır:

```text
// ana.al
import "geometri.al" as geo;

struct Daire { cap: int }       // geometri.al'daki Daire ile çakışmaz

fn main() {
    let d = geo::Daire { r: 2.0 };
    print(d.alan());
    print(geo::PI);
    let s: [geo::Daire] = [d];
    print(s.len());
}
```

- Fonksiyonlar `geo::f(...)`, tipler `geo::Tip`, statik metotlar `geo::Tip::yeni()`, varyantlar `geo::Varyant` ya da `geo::Enum::Varyant`, trait'ler `geo::Trait` ve sabitler `geo::SABIT` biçiminde yazılır. Bu yazımlar desenlerde de kullanılabilir (`geo::Bos => ...`).
- Metotlar tiplerine bağlıdır; `d.alan()` için önek gerekmez.
- `as` ile içe aktarılan modülün adları içe aktaran dosyada öneksiz görünmez. Modülün kendisi kendi adlarını öneksiz kullanır.
- Modül adları küçük harfle başlar. Aynı dosya farklı adlarla birden fazla kez içe aktarılabilir; yine bir kez yüklenir.
- Standart kütüphane ve paketler de böyle içe aktarılabilir: `import "std/json" as json;`, `import "sqlite" as sql;`.
- Değerler yazdırılırken modül öneki gösterilmez (`Daire { r: 2.0 }`), hata mesajlarında gösterilir (`geo::Daire`).

### Görünürlük: pub

Bir dosyadaki tanımlar varsayılan olarak **özeldir**: yalnızca o dosyada kullanılabilir. Başka dosyalardan kullanılması gerekenlerin başına `pub` yazılır. Böylece bir modül yardımcı fonksiyonlarını ve iç tiplerini gizleyebilir, dışarıya yalnızca kendi arayüzünü açar:

```text
// sayac.al
pub struct Sayac { deger: int }

impl Sayac {
    pub fn yeni() -> Sayac { return Sayac { deger: 0 }; }
    pub fn artir(self) -> Sayac { return Sayac { deger: adim(self.deger) }; }
    fn sifirla(self) -> Sayac { return Sayac { deger: 0 }; }   // özel metot
}

fn adim(x: int) -> int { return x + 1; }                      // özel fonksiyon
```

```text
// ana.al
import "sayac.al" as s;

fn main() {
    let c = s::Sayac::yeni().artir();
    print(c);
    // s::adim(1)  →  hata: 's::adim' özel bir fonksiyon; yalnızca tanımlandığı dosyada kullanılabilir
}
```

- `pub` şunlara yazılabilir: `fn`, `struct`, `enum`, `trait`, `const` ve `impl` bloklarındaki metotlar (`pub fn`).
- Bir `pub` enum'un varyantları da görünürdür. Struct alanları ise ayrıca `pub` ister: `pub struct Hesap { pub ad: str, bakiye: int }`. Özel bir alan başka dosyadan okunamaz, değiştirilemez ve struct o dosyada `Hesap { ... }` biçiminde kurulamaz; değer, modülün `pub` bir fonksiyonuyla (`Hesap::yeni(...)`) oluşturulur. Böylece modül, tipinin iç kurallarını koruyabilir.
- `impl Trait for Tip` bloklarındaki metotlara `pub` yazılmaz: trait'in kendisi kadar görünürler. Özel bir trait'in metotları başka dosyadan çağrılamaz.
- Kural `as` ile ya da onsuz içe aktarılan dosyaların hepsinde geçerlidir. Tek dosyalık programlarda `pub` gerekmez.
- Modülün `pub` bir generic fonksiyonu, içinde özel yardımcılarını kullanabilir; çağıran dosyanın kendi özel tipleriyle de çalışır.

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
alang test dosya.al                  # test_ fonksiyonlarını çalıştır (bölüm 23)
alang fmt dosya.al                   # kodu standart biçime getir (--check: yalnızca denetle)
alang doc dosya.al -o api.html       # yorumlardan API belgesi üret
alang lsp                            # dil sunucusu (editörler için)
alang new ad / add / remove / fetch / update   # projeler ve paketler (bölüm 20)
alang version
```

### Belge üretmek

`alang doc`, kaynak koddaki yorumlardan API belgesi üretir. Bir öğenin (fonksiyon, tip, trait, sabit, metot) hemen üstündeki `//` satırları onun açıklamasıdır; dosyanın başındaki, ardından boş satır gelen yorum bloğu modülün açıklamasıdır. Yorumda dört boşlukla girintilenen satırlar (ya da ```` ``` ```` arasındaki satırlar) kod örneği olarak gösterilir:

```alang
// Geometri yardımcıları.
//
//     let p = Nokta { x: 3.0, y: 4.0 };
//     print(p.uzunluk());   // 5.0

// İki boyutlu nokta.
pub struct Nokta {
    pub x: float,
    pub y: float,
}

impl Nokta {
    // Başlangıç noktasına uzaklık.
    pub fn uzunluk(self) -> float {
        return sqrt(self.x * self.x + self.y * self.y);
    }
}

fn main() {}
```

```sh
alang doc geo.al                 # Markdown, standart çıktıya
alang doc geo.al -o api.md       # Markdown dosyası
alang doc -o api.html            # projenin tamamı, tek sayfalık HTML
alang doc std/json               # standart kütüphane modülünün belgesi
```

Yalnızca `pub` öğeler (ve struct'ların `pub` alanları) belgelenir; `--all` hepsini gösterir. Giriş dosyasının içe aktardığı yerel dosyalar (`import "geo.al";`) da aynı belgeye eklenir. Bir tipin metotları tipin altında, uyguladığı trait'ler "Uygular" satırında listelenir.

### Hata mesajlarını okumak

```text
hata: 'x' değiştirilemez; değiştirmek için 'var' ile tanımlayın (parametreler için 'inout')
 --> program.al:3:5
  |
3 |     x = 2;
  |     ^
```

Her hata dosya adını, satır ve sütun numarasını, ilgili kaynak satırını ve sorunun tam yerini gösteren bir işaretçiyi içerir. Derleyici bir seferde birden fazla hatayı raporlar (her fonksiyon için ilk hatayı). Tanımsız bir değişken, fonksiyon, tip, alan, metot ya da varyant adı yazdığınızda, yakın bir ad varsa önerilir:

```text
hata: tanımsız değişken 'topalm'; bunu mu demek istediniz: 'toplam'?
```

Derleyici, hiç kullanılmayan yerel değişkenler (`let`, `for` değişkeni, desen adları) için **uyarı** verir; uyarılar derlemeyi durdurmaz. Bir değişkeni bilerek kullanmıyorsanız adını `_` ile başlatın (`for _i in 0..3`). Editörde uyarılar sarı çizgiyle gösterilir.

```text
uyarı: 'sonuc' değişkeni kullanılmıyor (bilerek kullanılmıyorsa adını '_sonuc' yapın)
```

### Editör desteği

`alang lsp`, Language Server Protocol konuşan bir dil sunucusudur. `editors/vscode` klasöründeki eklenti onu kendiliğinden başlatır ve şunları sağlar:

- **Anlık hatalar:** yazarken derleyici hataları kırmızı dalgalı çizgiyle gösterilir; kaydetmeniz gerekmez.
- **Üzerine gelince bilgi:** değişkenin tipi, fonksiyonun imzası, struct'ın alanları.
- **Tanıma git** (F12 ya da Cmd/Ctrl+tık): içe aktarılan dosyalara ve prelude'a da gider.
- **Sembol listesi** (Cmd/Ctrl+Shift+O) ve **tamamlama**.
- **Biçimlendirme** (Shift+Alt+F): `alang fmt` ile aynı.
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

- `ALANG_LANG`: mesaj dili, `tr` (varsayılan) ya da `en`. Derleyici hataları, komut çıktıları ve panik mesajları İngilizce olur. Aynı şeyi komut satırında `--lang en` da yapar:

```sh
alang --lang en check program.al
# error: type mismatch: expected 'int', found 'bool'
```

Programın kendi verisi değişmez: `panic("...")` ile yazdığınız metinler ve kütüphanelerin `Err(...)` ile döndürdüğü metinler (örneğin JSON ayrıştırma hataları) olduğu gibi kalır; böylece programın davranışı ortam değişkenine bağlı olmaz. VS Code eklentisinde dil `alang.language` ayarıyla seçilir (`auto` editörün dilini izler); playground ise sayfanın dilini kullanır.

---

## 19. Standart kütüphane: ağ, HTTP, JSON, süreçler, dosyalar

Her programda hazır olan yerleşiklerin yanında, derleyiciyle birlikte gelen modüller vardır. Bunlar yalnızca `import` edildiğinde yüklenir:

| Modül | İçerik |
|---|---|
| `std/net` | TCP istemci ve sunucu (`TcpStream`, `TcpListener`), UDP (`UdpSocket`), DNS (`resolve`) |
| `std/http` | HTTP istemcisi (`http_get`, `http_post`, `http_request`), HTTP sunucusu (`HttpServer`), adres yardımcıları |
| `std/json` | JSON ayrıştırma ve üretme (`json_parse`, `Json`) |
| `std/process` | başka programları çalıştırma (`run_process`), ortam değişkenleri (`env_var`), bekleme (`sleep_ms`) |
| `std/fs` | klasörler ve dosya bilgileri (`create_dir`, `list_dir`, `path_exists`, `remove_path`...) |

### JSON

```alang
import "std/json";

fn main() {
    let v = json_parse("{{\"ad\": \"Ada\", \"diller\": [\"tr\", \"en\"]}}").unwrap();
    print(v.get("ad").unwrap().as_str().unwrap());    // Ada
    print(v.get("diller").unwrap().len());            // 2

    let cevap = json_object()
        .with("tamam", Bool(true))
        .with("sayi", Num(3.0))
        .with("liste", json_array().push(Str("a")));
    print(cevap);            // {"tamam":true,"sayi":3,"liste":["a"]}
    print(cevap.pretty());   // girintili
}
```

`Json` bir enum'dur: `Null`, `Bool(bool)`, `Num(float)`, `Str(str)`, `Arr([Json])`, `Obj([JsonField])`. Değerleri `match` ile de açabilirsiniz. Metindeki süslü parantezlerin `{{` ve `}}` ile yazıldığına dikkat edin.

### HTTP istemcisi

```alang
import "std/http";

fn main() {
    match http_get("https://example.com/") {
        Ok(r) => {
            print(r.status);                                   // 200
            print(r.header("content-type").unwrap_or("?"));
            print(r.body.len());
        }
        Err(e) => print("istek başarısız: {e}"),
    }
}
```

- `http_get(adres)` yönlendirmeleri (en fazla 5) izler; `http_post(adres, içerik_tipi, gövde)` ve `http_request(yöntem, adres, başlıklar, gövde)` izlemez.
- Yanıt: `status`, `reason`, `headers` (küçük harfli anahtarlarla `Map<str, str>`), `body`; `header(ad)` ve `ok()` metotları.
- `http://` adresleri doğrudan TCP ile istenir. `https://` adresleri için sistemdeki `curl` programı kullanılır; curl macOS'ta, Windows 10 ve sonrasında ve çoğu Linux dağıtımında hazır gelir.

### HTTP sunucusu

```alang
import "std/http";

fn yanitla(r: HttpRequest) -> HttpResponse {
    if r.path == "/" {
        let ad = r.param("ad").unwrap_or("dünya");
        return HttpResponse::html(200, "<h1>Merhaba, {ad}!</h1>");
    }
    return HttpResponse::text(404, "bulunamadı");
}

fn main() {
    let sunucu = HttpServer::bind("127.0.0.1", 8080).unwrap();
    print("http://127.0.0.1:{sunucu.port()}/?ad=alang adresini açın");
    sunucu.serve(yanitla);
}
```

`serve` istekleri sırayla, sonsuza kadar karşılar; `handle_one` tek bir isteği karşılar. İstek: `method`, `path`, `query`, `headers`, `body`, `peer`; `param(ad)` sorgu parametresini, `form(ad)` form gövdesindeki alanı verir. Yanıt oluşturmak için `HttpResponse::text`, `html`, `json`, `new` ve `with_header` kullanılır.

### TCP ve UDP

```alang
import "std/net";

fn main() {
    let dinleyici = TcpListener::bind("127.0.0.1", 0).unwrap();   // 0: boş bir port
    var istemci = TcpStream::connect("127.0.0.1", dinleyici.port()).unwrap();
    var baglanti = dinleyici.accept().unwrap();

    istemci.write("merhaba\n").unwrap();
    print(baglanti.read_line().unwrap());   // merhaba

    istemci.close();
    baglanti.close();
    dinleyici.close();
}
```

- `TcpStream`: `connect`, `connect_timeout`, `write`, `read(n)`, `read_line`, `read_exact(n)`, `read_all`, `set_timeout(ms)`, `peer`, `local_port`, `close`.
- `TcpListener`: `bind(host, port)`, `accept`, `port`, `close`. Host `"127.0.0.1"` yalnızca bu makineyi, `"0.0.0.0"` tüm ağ arayüzlerini dinler.
- `UdpSocket`: `bind`, `send_to(host, port, veri)`, `recv_from(n)` (`UdpPacket { data, from }` döndürür), `set_timeout`, `port`, `close`.
- `resolve("example.com")` adresleri döndürür.
- Bağlantılar kendiliğinden kapanmaz; işiniz bitince `close()` çağırın. Kapatılmış bir bağlantı kullanılırsa işlem `Err` döner. Zaman aşımı dolunca işlem `Err("zaman aşımı")` döner.

### Süreçler ve ortam

```text
import "std/process";

fn main() {
    let r = run_process("git", ["--version"]).unwrap();
    print(r.code);          // çıkış kodu
    print(r.stdout);        // standart çıktı
    print(r.stderr);
    let girdili = run_process_input("sort", [], "b\na\n").unwrap();
    print(env_var("HOME").unwrap_or("?"));
    sleep_ms(100);
}
```

Program PATH'te aranır ve kabuk kullanılmadan çalıştırılır, bu yüzden argümanlar olduğu gibi iletilir; kabuk özellikleri gerekiyorsa programı `"sh", ["-c", "..."]` biçiminde çalıştırın.

### Dosya sistemi

```alang
import "std/fs";

fn main() {
    create_dir("veri/2025").unwrap();               // üst klasörlerle birlikte
    write_file(join_path("veri/2025", "a.txt"), "bir\n").unwrap();
    append_file("veri/2025/a.txt", "iki\n").unwrap();
    print(list_dir("veri/2025").unwrap());          // ["a.txt"]
    print(path_exists("veri") && is_dir("veri"));
    remove_path("veri/2025/a.txt").unwrap();
    remove_path("veri/2025").unwrap();              // yalnızca boş klasörler
    remove_path("veri").unwrap();
}
```

> Playground'da `std/json` çalışır; ağ, süreç ve dosya sistemi modülleri tarayıcıda kullanılamaz. Yorumlayıcı (`alang interp`) bu modüllerin hepsini destekler.

---

## 20. Projeler ve paketler

Tek dosyalık programlar için bir şey gerekmez. Birden fazla dosyası ya da bağımlılığı olan programlar için bir **proje** oluşturun:

```sh
alang new uygulama
cd uygulama
alang run
```

`alang new` şu dosyaları oluşturur:

```toml
# alang.toml
[package]
name = "uygulama"
version = "0.1.0"
main = "main.al"

[dependencies]
```

Proje klasöründe (ya da alt klasörlerinde) `alang run`, `build`, `check`, `test` ve `interp` komutlarına dosya vermeniz gerekmez; `main` alanındaki dosya kullanılır. `alang build` çıktıyı proje adıyla üretir.

### Bağımlılık eklemek

Paketler git depolarından ya da yerel klasörlerden gelir:

```sh
alang add sqlite --git https://github.com/ahmetozcan9211/alang --dir packages/sqlite
alang add yardimci --git https://github.com/kisi/yardimci --tag v1.2.0
alang add yerel --path ../yerel-paket
```

Kodda paketi adıyla içe aktarın:

```text
import "sqlite";            // paketin lib.al dosyası
import "sqlite/ek.al";      // paketin içindeki başka bir dosya
```

- `--tag`, `--branch` ya da `--rev` verilmezse deponun varsayılan dalı kullanılır. `--dir`, paketin deponun içindeki klasörüdür.
- `alang add`, `alang.toml` dosyasına bir satır ekler, paketi indirir ve **`alang.lock`** kilit dosyasına paketin tam commit kimliğini yazar. Kilit dosyasını depoya ekleyin: projeyi başka bir makinede derleyen herkes aynı sürümleri kullanır.
- Paketler önbelleğe indirilir (macOS'ta `~/Library/Caches/alang`, Linux'ta `~/.cache/alang`, Windows'ta `%LOCALAPPDATA%\alang`; `ALANG_CACHE` ile değiştirilebilir). Eksik paketler `alang run` sırasında kendiliğinden indirilir.
- Paketlerin kendi bağımlılıkları da indirilir. Tüm adlar ortak bir alanda bulunduğundan iki farklı paket aynı adı taşıyamaz.
- Paketleri indirmek için `git` kurulu olmalıdır.

| Komut | İşlev |
|---|---|
| `alang new <ad>` | yeni proje klasörü |
| `alang init` | bulunduğunuz klasörü proje yapar |
| `alang add <ad> --git <adres> [--tag t \| --branch b \| --rev r] [--dir klasör]` | git bağımlılığı |
| `alang add <ad> --path <klasör>` | yerel bağımlılık |
| `alang remove <ad>` | bağımlılığı kaldırır |
| `alang fetch` | kilit dosyasındaki sürümleri indirir |
| `alang update [ad...]` | bağımlılıkları en son sürümlerine günceller |

### Paket yazmak

Bir paket, kök klasöründe `lib.al` dosyası olan bir klasördür (kendi bağımlılıkları varsa yanında bir `alang.toml` de bulunur). `lib.al` paketin fonksiyonlarını, tiplerini ve trait'lerini tanımlar (dışarıya açılacakların başına `pub` yazılır); başka dosyaları `import` edebilir. Paketi bir git deposuna koyup etiketlemeniz (`git tag v1.0.0`) yeterlidir. Örnek için depodaki `packages/sqlite` klasörüne bakın.

### SQLite paketi

alang deposundaki `packages/sqlite`, SQLite veritabanını kullanmanızı sağlar. SQLite paketin içinde gelir ve ilk kullanımda bir kez derlenir (birkaç saniye sürer; sonra önbellekten kullanılır).

```text
import "sqlite";

fn main() {
    let db = Db::open("defter.db").unwrap();
    db.exec("CREATE TABLE IF NOT EXISTS kisi (ad TEXT NOT NULL, yas INTEGER)").unwrap();
    db.execute("INSERT INTO kisi VALUES (?, ?)", [Text("Ada"), Int(36)]).unwrap();
    for r in db.query("SELECT ad, yas FROM kisi WHERE yas > ?", [Int(30)]).unwrap() {
        print("{r.get_str("ad").unwrap()}: {r.get_int("yas").unwrap()}");
    }
    db.close();
}
```

- `Db::open(yol)`, `Db::memory()`; `exec(sql)` parametresiz ve birden fazla deyim çalıştırır; `execute(sql, parametreler)` tek bir deyimi `?` parametreleriyle çalıştırır ve değişen satır sayısını döndürür; `query` satırları, `query_one` ilk satırı döndürür; `last_insert_id()`, `close()`.
- Parametreler ve hücreler `SqlValue` tipindedir: `Null`, `Int(int)`, `Float(float)`, `Text(str)`, `Blob(str)`. Parametreleri her zaman `?` ile verin; SQL metnine değer eklemeyin.
- Satır (`Row`): `get(sütun)`, `get_int`, `get_float`, `get_str`, `at(i)`, `len()`.

---

## 21. C ile birlikte çalışma (FFI)

alang, C ile yazılmış fonksiyonları doğrudan çağırabilir. Böylece C kütüphanelerini alang paketlerine sarabilirsiniz (SQLite paketi de böyle yazılmıştır).

```text
extern include "yardim.c";                    // üretilen koda eklenir
extern object "hesap.c" "-DHIZLI=1";          // ayrıca derlenir (bayraklar isteğe bağlı)
extern lib "m";                               // -lm ile bağlanır
extern lib "windows:ws2_32";                  // yalnızca Windows'ta

extern fn kare(x: int) -> int;
extern fn selam(ad: str) -> str;
extern fn bol(a: int, b: int) -> Result<int, str>;
```

- **`extern fn`** C fonksiyonunu bildirir; adı C'deki adla aynıdır. Çağrısı sıradan bir fonksiyon çağrısı gibidir.
- **`extern include "dosya.c"`**: C dosyası üretilen koda metin olarak eklenir. Bu dosyalar alang'ın çalışma zamanı tiplerini ve yardımcılarını (`AlStr`, `al_str_c`, `AlBuf`, `T_As`...) kullanabilir ve fonksiyonlarını `static` tanımlayabilir.
- **`extern object "dosya.c" "bayraklar"`**: C dosyası ayrıca derlenip programa bağlanır. Derlenmiş hali, içeriğe ve derleyiciye göre önbelleğe alınır; büyük C kütüphaneleri için uygundur.
- **`extern lib "ad"`**: sistem kütüphanesini bağlar. `windows:`, `unix:`, `linux:` ya da `macos:` öneki kütüphaneyi yalnızca o platformda bağlar.
- Yollar, `extern` satırını içeren dosyanın klasörüne göredir. `"std/handles.c"`, standart kütüphanenin tanıtıcı tablosunu (C nesnelerini `int` olarak programa vermek için) ekler.

Tipler ve C karşılıkları:

| alang | C |
|---|---|
| `int` | `int64_t` |
| `float` | `double` |
| `bool` | `bool` |
| `str` (parametre) | `AlStr *` (ödünç; `s->data`, `s->len`, `s->data` NUL ile biter) |
| `str` (dönüş) | `AlStr *` (yeni; örn. `al_str_c("...")`, `al_str_new(p, n)`) |
| `[str]` (parametre) | `T_As *` (boş dizi `NULL` olabilir; `a->len`, `a->data[i]`) |
| dönüş yok | `void` |
| `Result<T, str>` | `bool f(..., T *out, AlStr **err)`: başarıda `*out` doldurulur ve `true`, hatada `*err` doldurulur ve `false` döner |

```text
/* yardim.c */
static AlStr *selam(AlStr *ad) {
    AlBuf b = {0};
    al_buf_cstr(&b, "merhaba, ");
    al_buf_str(&b, ad);
    return al_buf_finish(&b);
}
static bool bol(int64_t a, int64_t b, int64_t *out, AlStr **err) {
    if (b == 0) { *err = al_str_c("sıfıra bölünemez"); return false; }
    *out = a / b;
    return true;
}
```

C kodu alang'ın güvenlik denetimlerinin dışındadır: hatalı bir C fonksiyonu programı çökertebilir. Yorumlayıcı (`alang interp`) ve playground C kodu çalıştıramaz; standart kütüphanenin C fonksiyonları yorumlayıcıda Rust ile yeniden yazılmıştır.

---

## 22. Görevler: eşzamanlılık

`spawn` bir fonksiyonu ayrı bir thread'de, programın geri kalanıyla **aynı anda** çalıştırır ve bir `Task<T>` döndürür. `join()` görevin bitmesini bekler ve sonucunu verir:

```alang
fn fib(n: int) -> int {
    return if n < 2 { n } else { fib(n - 1) + fib(n - 2) };
}

fn main() {
    let a = spawn(fn() => fib(30));
    let b = spawn(fn() => fib(31));
    print(a.join() + b.join());   // iki hesap aynı anda yapılır
}
```

### Veri yarışı neden olamaz?

Görev, yakaladığı değerlerin **kendi kopyasını** alır. alang'da referans saklanamadığı için görevlerin paylaştığı hiçbir değişken yoktur; biri değiştirirken diğerinin okuduğu bir bellek yoktur. Bu yüzden kilit (mutex) gerekmez ve veri yarışı dilde yazılamaz:

```alang
fn main() {
    var liste = [1, 2, 3];
    let t = spawn(fn() => {
        var l = liste;          // görevin kendi kopyası
        l.push(100);
        l
    });
    liste.push(4);              // ana programın kopyası
    print(t.join());            // [1, 2, 3, 100]
    print(liste);               // [1, 2, 3, 4]
}
```

Görevler sonuçlarını `join()` ile geri verir; iletişim bu kadar basittir.

### Birçok görev ve par_map

```alang
fn main() {
    var gorevler: [Task<int>] = [];
    for i in 1..5 {
        gorevler.push(spawn(fn() => i * i));
    }
    var toplam = 0;
    for g in gorevler {
        toplam += g.join();
    }
    print(toplam);                                   // 30

    // par_map, işi işlemci sayısı kadar göreve böler; sonuçların sırası korunur
    let kareler = par_map([1, 2, 3, 4, 5, 6], fn(x) => x * x);
    print(kareler);                                  // [1, 4, 9, 16, 25, 36]
    print(cpu_count() > 0);                          // işlemci sayısı
}
```

- `spawn(f)`: `f` parametre almayan bir fonksiyondur (`fn() => ...` ya da `fn() { ... }`). Değer döndürmeyen görevlerin `join()`'i de değer döndürmez.
- `t.join()` ya da `t.detach()` bir görev için **bir kez** çağrılabilir. `detach()` görevi bekletmeden bırakır (sonucu atılır); program bittiğinde bitmemiş görevler de durur.
- Bir görevde panik olursa tüm program `panik: ...` mesajıyla sonlanır.
- Aynı anda yazdıran görevlerin satırları birbirine karışmaz, ama hangi satırın önce geleceği belli değildir.

### Kanallar

Görevlerin çalışırken birbirine değer göndermesi için **kanal** kullanılır. `Chan<T>` sınırsız bir kuyruktur: `send` ile gönderilen değerler, gönderildikleri sırayla `recv` ile alınır. `recv`, bir değer gelene dek bekler; kanal `close` ile kapatılıp boşaldığında `None` döndürür:

```alang
fn main() {
    let isler: Chan<int> = Chan::new();
    let sonuclar: Chan<str> = Chan::new();
    var iscler: [Task<void>] = [];
    for _w in 0..3 {
        iscler.push(spawn(fn() {
            while true {
                let Some(n) = isler.recv() else { break };
                sonuclar.send("{n} * {n} = {n * n}");
            }
        }));
    }
    for n in 1..6 {
        isler.send(n);
    }
    isler.close();          // işçiler kuyruk boşalınca döngüden çıkar
    for t in iscler {
        t.join();
    }
    sonuclar.close();
    var satirlar: [str] = [];
    while true {
        let Some(s) = sonuclar.recv() else { break };
        satirlar.push(s);
    }
    satirlar.sort();
    print(satirlar.len());  // 5
    print(satirlar[0]);     // 1 * 1 = 1
}
```

- Kanal bir **tanıtıcıdır**: kopyaları (örneğin görevlerin yakaladığı kopyalar) aynı kanalı gösterir. Kanaldan geçen *değerler* ise `spawn` yakalamaları gibi kopyalanır; alıcı gönderenle hiçbir şey paylaşmaz.
- `try_recv()` beklemez: hazır bir değer yoksa hemen `None` döndürür.
- Kapalı bir kanala `send` ya da ikinci bir `close` panik verir.
- Değer döndürmeyen görevlerin tipi `Task<void>`'dir.

### Paylaşılan sayaçlar: Shared

Görevlerin ortak bir değeri değiştirmesi gerekiyorsa `Shared<T>` kullanılır (bölüm 13). Her işlem kilit altında yapılır; `update` oku-değiştir-yaz adımlarını bölünmeden yapar, bu yüzden aşağıdaki program her zaman 8000 yazdırır:

```alang
fn main() {
    let toplam = Shared::new(0);
    var gorevler: [Task<void>] = [];
    for _g in 0..8 {
        gorevler.push(spawn(fn() {
            for _i in 0..1000 {
                toplam.update(fn(n) => n + 1);
            }
        }));
    }
    for t in gorevler {
        t.join();
    }
    print(toplam.get());    // 8000
}
```

`toplam.set(toplam.get() + 1)` yazmak ise yanlıştır: iki görev aynı değeri okuyup aynı sonucu yazabilir. Değer kopyalanarak girip çıktığı için bu bir mantık hatasıdır, bellek hatası değil; yine de birlikte değişmesi gereken her şeyi tek bir `update` içinde yapın.

### Paralel HTTP sunucusu

`HttpServer::serve_parallel` her bağlantıyı ayrı bir görevde işler; yavaş bir istemci diğerlerini bekletmez:

```text
import "std/http";

fn handle(r: HttpRequest) -> HttpResponse {
    return HttpResponse::text(200, "merhaba");
}

fn main() {
    let server = HttpServer::bind("0.0.0.0", 8080).unwrap();
    server.serve_parallel(handle);
}
```

> **Yorumlayıcıda** (`alang interp` ve playground) görevler tek thread'de, sonuçları gerektiğinde (`join`, `detach` ya da boş bir kanaldan `recv`) sırayla çalışır. Görevler değer paylaşmadığı için sonuçlar aynıdır, yalnızca çıktı sırası değişebilir. Karşılıklı olarak birbirini bekleyen görevler (örneğin aynı programdaki bir sunucu ve istemcisi) yorumlayıcıda çalışmaz. Gerçek eşzamanlılık için `alang run` ya da `alang build` kullanın.

---

## 23. Testler

`test_` ile başlayan, parametre almayan fonksiyonlar testtir. `alang test` hepsini ayrı süreçlerde çalıştırır; biri paniklerse (örneğin bir `assert` tutmazsa) diğerleri yine çalışır:

```alang
fn topla(a: int, b: int) -> int {
    return a + b;
}

fn test_topla() {
    assert(topla(2, 2) == 4);
}

fn test_negatif() {
    assert(topla(-1, 1) == 0, "eksi bir ile bir toplamı sıfır olmalı");
}

fn main() {
    print(topla(1, 2));
}
```

```text
$ alang test topla.al
topla.al (2 test)
  ok          test_topla (3 ms)
  ok          test_negatif (2 ms)

sonuç: 2 başarılı, 0 başarısız
```

- Dosya verilirse o dosyadaki testler, bir projede dosya verilmezse giriş dosyasındaki ve `tests/` klasöründeki her `.al` dosyasındaki testler çalıştırılır.
- Başarısız testin çıktısı ve panik mesajı gösterilir; bir test bile başarısızsa komut 1 koduyla çıkar.
- Testler `main` fonksiyonu olmadan da yazılabilir; `tests/` klasöründeki dosyalar projenin dosyalarını `import` edebilir.

---

## 24. Sırada ne var?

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
